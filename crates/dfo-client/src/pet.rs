//! The creature that goes along with whoever wears one. Where it is only matters once it shows what it can do; the
//! server then has something else stand for it.

use crate::{
    assets::{Assets, Ink},
    paint::{Band, Painter, Spot},
};
use dfo_data::Creature;
use dfo_sim::Id;
use godot::prelude::*;

/// It stays where it is while its owner is no further away than this, along x and y.
const NEAR: [f32; 2] = [85.0, 24.0];
/// How far beside its owner it comes to rest.
const BESIDE: f32 = 55.0;
/// It is simply there again when its owner is further away than this.
const LOST: f32 = 600.0;

#[derive(Clone, Copy, PartialEq)]
enum Gait {
    Stay,
    Walk,
    Run,
}

pub struct Pet {
    pos: [f32; 2],
    left: bool,
    gait: Gait,
    /// When it began to move the way it does.
    since: f64,
    /// What it says, and since when.
    pub says: Option<(String, f64)>,
    /// When it gave its cry.
    cries: Option<f64>,
    /// What it runs for.
    errand: Option<[f32; 2]>,
    /// What stands for it while it performs, and whether that is there yet.
    acts: Option<(Id, bool)>,
}

impl Pet {
    pub fn beside(owner: [f32; 3], left: bool, clock: f64) -> Self {
        let side = if left { BESIDE } else { -BESIDE };
        Self { pos: [owner[0] + side, owner[1] - 2.0], left, gait: Gait::Stay, since: clock, says: None, cries: None, errand: None, acts: None }
    }

    pub fn place(&self) -> [f32; 2] {
        self.pos
    }

    pub fn cry(&mut self, clock: f64) {
        self.cries = Some(clock);
    }

    pub fn act(&mut self, by: Id) {
        self.acts = Some((by, false));
    }

    pub fn go(&mut self, to: [f32; 2]) {
        self.errand = Some(to);
    }

    /// `stands` says where the thing is that performs in its place, if it is there. Returns whether one sees that
    /// instead of the creature, which goes on from where the other ended.
    pub fn follow_performer(&mut self, stands: impl Fn(Id) -> Option<([f32; 2], bool)>) -> bool {
        let Some((by, there)) = self.acts else { return false };
        match stands(by) {
            Some((pos, left)) => {
                (self.pos, self.left, self.acts) = (pos, left, Some((by, true)));
                true
            }
            None => {
                self.acts = self.acts.filter(|_| !there);
                false
            }
        }
    }

    pub fn is_away(&self) -> bool {
        matches!(self.acts, Some((_, true)))
    }

    /// Go after its owner, faster the further behind it is.
    pub fn step(&mut self, creature: &Creature, owner: [f32; 3], left: bool, delta: f32, clock: f64) {
        let away = [self.pos[0] - owner[0], self.pos[1] - owner[1]];
        if away[0].hypot(away[1]) > LOST {
            *self = Self::beside(owner, left, clock);
            return;
        }
        let near = away[0].abs() <= NEAR[0] && away[1].abs() <= NEAR[1];
        if self.gait == Gait::Stay && near && self.errand.is_none() {
            return;
        }
        let aim = self.errand.unwrap_or([owner[0] + BESIDE.copysign(away[0]), owner[1] - 2.0]);
        let way = [aim[0] - self.pos[0], aim[1] - self.pos[1]];
        let hurry = (way[0].abs().max(way[1].abs() * 2.0) / 90.0).clamp(1.0, 3.0);
        for i in 0..2 {
            let most = creature.speed[i] * hurry * delta;
            self.pos[i] += way[i].clamp(-most, most);
        }
        if creature.turns && way[0].abs() > 2.0 {
            self.left = way[0] < 0.0;
        }
        let there = way[0].abs() < 2.0 && way[1].abs() < 2.0;
        if there && self.errand.take().is_some() {
            return;
        }
        let gait = match hurry {
            _ if there => Gait::Stay,
            h if h > 1.4 => Gait::Run,
            _ => Gait::Walk,
        };
        if gait != self.gait {
            (self.gait, self.since) = (gait, clock);
        }
    }

    /// Where its words go.
    pub fn above(&self, assets: &Assets, creature: &Creature) -> Vector2 {
        let high = assets.ani(&creature.stay).and_then(|ani| {
            let f = ani.frames.first()?;
            let (name, frame) = f.image.as_ref()?;
            Some(-(f.pos[1] + assets.picture(name, *frame, Ink::Plain)?.offset.y))
        });
        let high = high.filter(|h| *h > 0.0).unwrap_or(40.0) + 4.0;
        Vector2::new(self.pos[0], self.pos[1] - creature.height - high)
    }

    pub fn paint(&self, assets: &Assets, painter: &mut Painter, creature: &Creature, camera: Vector2, clock: f64, shadow: bool) {
        // While it cries it does nothing else, unless it has to go somewhere.
        let cry = self.cries.filter(|_| self.gait == Gait::Stay).zip(creature.response.as_ref()).and_then(|(since, file)| {
            let ani = assets.ani(file)?;
            let ms = (clock - since) as f32;
            (ms < ani.frames.iter().map(|f| f.delay as f32).sum()).then_some((ani, ms))
        });
        let (file, which) = match self.gait {
            _ if cry.is_some() => (None, 3),
            Gait::Stay => (None, 0),
            Gait::Walk => (creature.walk.as_ref(), 1),
            Gait::Run if creature.run.is_some() => (creature.run.as_ref(), 2),
            Gait::Run => (creature.walk.as_ref(), 1),
        };
        // Without pictures for walking it has the ones for standing.
        let which = if file.is_none() && which != 3 { 0 } else { which };
        let (ani, ms) = match cry {
            Some(cry) => cry,
            None => match assets.ani(file.unwrap_or(&creature.stay)) {
                Some(ani) => (ani, (clock - self.since) as f32),
                None => return,
            },
        };
        let ground = Vector2::new(self.pos[0], self.pos[1]) - camera;
        let at = ground - Vector2::new(0.0, creature.height);
        let spot = Spot { left: self.left, ..Spot::new(Band::Stand, self.pos[1], at) };
        if shadow && let Some((frame, _)) = crate::paint::frame_at(&ani, ms, true) {
            painter.shadow(assets, &ani, frame, &[], Spot { band: Band::Shadow, at: ground, ..spot });
        }
        for (file, order) in [(&creature.under[which], -0.01), (&creature.over[which], 0.01)] {
            if let Some(ani) = file.as_ref().and_then(|f| assets.ani(f)) {
                let y = self.pos[1] + order;
                painter.play(assets, &ani, ms, true, &[], Spot { left: self.left, ..Spot::new(Band::Stand, y, at) });
            }
        }
        painter.play(assets, &ani, ms, true, &[], spot);
    }
}
