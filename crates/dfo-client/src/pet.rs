//! The creature that goes along with whoever wears one. Only the client knows about it.

use crate::{
    assets::Assets,
    paint::{Band, Painter, Spot},
};
use dfo_data::Creature;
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
}

impl Pet {
    pub fn beside(owner: [f32; 3], left: bool, clock: f64) -> Self {
        let side = if left { BESIDE } else { -BESIDE };
        Self { pos: [owner[0] + side, owner[1] - 2.0], left, gait: Gait::Stay, since: clock }
    }

    /// Go after its owner, faster the further behind it is.
    pub fn step(&mut self, creature: &Creature, owner: [f32; 3], left: bool, delta: f32, clock: f64) {
        let away = [self.pos[0] - owner[0], self.pos[1] - owner[1]];
        if away[0].hypot(away[1]) > LOST {
            *self = Self::beside(owner, left, clock);
            return;
        }
        let near = away[0].abs() <= NEAR[0] && away[1].abs() <= NEAR[1];
        if self.gait == Gait::Stay && near {
            return;
        }
        let aim = [owner[0] + BESIDE.copysign(away[0]), owner[1] - 2.0];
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
        let gait = match hurry {
            _ if there => Gait::Stay,
            h if h > 1.4 => Gait::Run,
            _ => Gait::Walk,
        };
        if gait != self.gait {
            (self.gait, self.since) = (gait, clock);
        }
    }

    pub fn paint(&self, assets: &Assets, painter: &mut Painter, creature: &Creature, camera: Vector2, clock: f64, shadow: bool) {
        let file = match self.gait {
            Gait::Stay => None,
            Gait::Walk => creature.walk.as_ref(),
            Gait::Run => creature.run.as_ref().or(creature.walk.as_ref()),
        };
        let Some(ani) = assets.ani(file.unwrap_or(&creature.stay)) else { return };
        let ground = Vector2::new(self.pos[0], self.pos[1]) - camera;
        let ms = (clock - self.since) as f32;
        let at = ground - Vector2::new(0.0, creature.height);
        let spot = Spot { left: self.left, ..Spot::new(Band::Stand, self.pos[1], at) };
        if shadow && let Some((frame, _)) = crate::paint::frame_at(&ani, ms, true) {
            painter.shadow(assets, &ani, frame, &[], Spot { band: Band::Shadow, at: ground, ..spot });
        }
        painter.play(assets, &ani, ms, true, &[], spot);
    }
}
