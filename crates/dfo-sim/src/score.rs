//! Points for style and technique, and the rank they make. The rules, weights and
//! limits are the original's (its code at 0051bca0, 0051c2d0 and 0051b920).

use crate::{Event, Id, TICK};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// What a blow was besides a hit.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Feats {
    /// The target was already thrown through the air.
    pub aerial: bool,
    /// It was attacking.
    pub counter: bool,
    /// It looked the other way.
    pub behind: bool,
    /// It fell, with at least this much of its health too much.
    pub overkill: bool,
}

/// How much more than the rest of the target's health makes an overkill.
pub const OVERKILL: f32 = 0.3;
/// Hits follow each other within this time.
pub(crate) const COMBO_MS: f32 = 1500.0;
/// Fewer hits than this are no combo.
const LONG_COMBO: u32 = 5;
/// The most that style can bring, and technique.
pub const MOST: f32 = 70.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Combo,
    Aerial,
    Overkill,
    Counter,
    Behind,
}

impl Kind {
    /// The most this brings, and the rate at which it does.
    fn worth(self) -> (f32, f32) {
        match self {
            Self::Combo => (30.0, 0.3),
            Self::Aerial => (30.0, 0.5),
            Self::Overkill => (30.0, 1.5),
            Self::Counter | Self::Behind => (20.0, 1.0),
        }
    }
}

/// Hits in a row.
#[derive(Debug, Clone, Copy, Default)]
struct Row {
    hits: u32,
    left_ms: f32,
}

impl Row {
    fn add(&mut self) {
        self.hits += 1;
        self.left_ms = COMBO_MS;
    }

    /// How many there were, once it is over.
    fn end(&mut self, passed_ms: f32) -> Option<u32> {
        self.left_ms -= passed_ms;
        (self.hits > 0 && self.left_ms <= 0.0).then(|| std::mem::take(&mut self.hits))
    }
}

/// The score of one way through a dungeon, for everyone in it together.
#[derive(Debug, Clone, Default)]
pub struct Tally {
    /// Monsters met so far, which the points are shared out over.
    pub monsters: u32,
    /// Blows taken.
    pub taken: u32,
    sums: BTreeMap<Kind, f32>,
    rows: BTreeMap<Id, [Row; 2]>,
}

/// Who a blow comes from or goes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Who {
    Player,
    Monster,
    Other,
}

impl Tally {
    /// Returns whether the points changed.
    pub fn step(&mut self, events: &[Event], who: impl Fn(Id) -> Who) -> bool {
        let points = |t: &Self| (t.taken, t.sums.values().sum::<f32>());
        let before = points(self);
        for event in events {
            let Event::Hit { by, to, amount, feats, .. } = event else { continue };
            match (who(*by), who(*to)) {
                _ if *amount <= 0.0 => {}
                (_, Who::Player) => self.taken += 1,
                (Who::Player, Who::Monster) => self.landed(*by, *feats),
                _ => {}
            }
        }
        self.end_rows(TICK * 1000.0);
        before != points(self)
    }

    /// Nothing more will come, so what is still going counts now.
    pub fn finish(&mut self) {
        self.end_rows(COMBO_MS);
    }

    fn end_rows(&mut self, passed_ms: f32) {
        for rows in self.rows.values_mut() {
            if let Some(hits) = rows[0].end(passed_ms).filter(|n| *n >= LONG_COMBO) {
                *self.sums.entry(Kind::Combo).or_default() += hits as f32;
            }
            if let Some(hits) = rows[1].end(passed_ms) {
                *self.sums.entry(Kind::Aerial).or_default() += hits as f32;
            }
        }
    }

    fn landed(&mut self, by: Id, feats: Feats) {
        let rows = self.rows.entry(by).or_default();
        rows[0].add();
        if feats.aerial {
            rows[1].add();
        }
        for (kind, done) in
            [(Kind::Overkill, feats.overkill), (Kind::Counter, feats.counter), (Kind::Behind, feats.behind)]
        {
            if done {
                *self.sums.entry(kind).or_default() += 1.0;
            }
        }
    }

    fn points(&self, kinds: &[Kind]) -> f32 {
        let shared = self.monsters.max(1) as f32;
        let one = |kind: &Kind| {
            let (most, rate) = kind.worth();
            let sum = self.sums.get(kind).copied().unwrap_or(0.0);
            (sum / shared * most * rate).min(most)
        };
        kinds.iter().map(one).sum()
    }

    pub fn style(&self) -> f32 {
        self.points(&[Kind::Combo, Kind::Aerial])
    }

    pub fn technique(&self) -> f32 {
        self.points(&[Kind::Overkill, Kind::Counter, Kind::Behind])
    }

    /// How many blows of a row this one has landed so far.
    pub fn hits(&self, by: Id) -> u32 {
        self.rows.get(&by).map_or(0, |rows| rows[0].hits)
    }

    /// What the blows taken cost.
    pub fn loss(&self) -> f32 {
        let each = if self.monsters < 11 { 10.0 } else { 30.0 };
        self.taken as f32 / self.monsters.max(1) as f32 * each
    }

    pub fn total(&self) -> f32 {
        (self.style() + self.technique() - self.loss()).max(0.0)
    }

    pub fn rank(&self) -> Rank {
        Rank::of(self.total())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Rank {
    F,
    E,
    D,
    C,
    B,
    A,
    S,
    SS,
    SSS,
}

impl Rank {
    pub const ALL: [Self; 9] = [Self::F, Self::E, Self::D, Self::C, Self::B, Self::A, Self::S, Self::SS, Self::SSS];

    pub fn of(points: f32) -> Self {
        let need = [35.0, 40.0, 45.0, 55.0, 70.0, 85.0, 95.0, 105.0];
        Self::ALL[need.iter().filter(|n| points >= **n).count()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Glow, Slant, Spark};

    const ME: Id = 1;

    fn hit(by: Id, to: Id, feats: Feats) -> Event {
        let spark =
            Spark { cut: None, slant: Slant::Level, glow: Glow::None, blood: false, counter: false, left: false };
        Event::Hit { by, thrown: false, to, amount: 1.0, critical: false, at: [0.0; 3], spark, feats, sound: None }
    }

    fn who(id: Id) -> Who {
        if id == ME { Who::Player } else { Who::Monster }
    }

    #[test]
    fn points_follow_the_originals_weights() {
        let mut t = Tally { monsters: 20, ..Tally::default() };
        let plain = hit(ME, 9, Feats::default());
        t.step(&vec![plain.clone(); 4], who);
        t.finish();
        assert_eq!(t.style(), 0.0, "four hits are no combo");
        t.step(&vec![plain; 10], who);
        t.finish();
        assert!((t.style() - 10.0 / 20.0 * 30.0 * 0.3).abs() < 1e-3);

        let feats = Feats { overkill: true, counter: true, behind: true, aerial: false };
        t.step(&[hit(ME, 9, feats)], who);
        assert!((t.technique() - (30.0 * 1.5 + 20.0 + 20.0) / 20.0).abs() < 1e-3);

        let before = t.total();
        t.step(&[hit(9, ME, Feats::default())], who);
        assert!((before - t.total() - 30.0 / 20.0).abs() < 1e-3);
    }

    #[test]
    fn each_kind_of_point_has_its_limit() {
        let mut t = Tally { monsters: 1, ..Tally::default() };
        let all = Feats { aerial: true, counter: true, behind: true, overkill: true };
        t.step(&vec![hit(ME, 9, all); 50], who);
        t.finish();
        assert_eq!((t.style(), t.technique()), (60.0, MOST));
        assert_eq!(t.rank(), Rank::SSS);
        assert_eq!([0.0, 35.0, 69.9, 70.0, 104.9].map(Rank::of), [Rank::F, Rank::E, Rank::B, Rank::A, Rank::SS]);
    }
}
