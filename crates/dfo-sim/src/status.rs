//! Status effects: freeze, poison, stun and so on. The rules and their numbers
//! are the original's (`docs/PARITY.md`, "Status effects").

use crate::{
    actor::{Actor, Id, State},
    body::{Motion, Sort},
    room::{Event, Room},
    rules::Stats,
    script::apart,
};
use serde::{Deserialize, Serialize};

/// In the original's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Status {
    Slow,
    Freeze,
    Poison,
    Stun,
    Curse,
    Blind,
    Lightning,
    Stone,
    Sleep,
    Burn,
    WeaponBreak,
    Bleeding,
    Haste,
    Bless,
    Element,
    Confuse,
    Hold,
    ArmorBreak,
}

impl Status {
    pub const ALL: [(Self, &str); 18] = [
        (Self::Slow, "slow"),
        (Self::Freeze, "freeze"),
        (Self::Poison, "poison"),
        (Self::Stun, "stun"),
        (Self::Curse, "curse"),
        (Self::Blind, "blind"),
        (Self::Lightning, "lightning"),
        (Self::Stone, "stone"),
        (Self::Sleep, "sleep"),
        (Self::Burn, "burn"),
        (Self::WeaponBreak, "weapon break"),
        (Self::Bleeding, "bleeding"),
        (Self::Haste, "haste"),
        (Self::Bless, "bless"),
        (Self::Element, "element"),
        (Self::Confuse, "confuse"),
        (Self::Hold, "hold"),
        (Self::ArmorBreak, "armor break"),
    ];

    /// Its bit in [`Actor::status_bits`].
    pub fn bit(self) -> u32 {
        1 << Self::ALL.iter().position(|(s, _)| *s == self).unwrap_or(31)
    }

    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.iter().find(|(_, n)| *n == name.trim()).map(|(s, _)| *s)
    }

    /// Its time grows with the level of the effect.
    fn lasts_by_level(self) -> bool {
        !matches!(
            self,
            Self::Poison
                | Self::Curse
                | Self::Lightning
                | Self::Burn
                | Self::Bleeding
                | Self::Haste
                | Self::Bless
                | Self::Element
        )
    }

    /// Whoever has it cannot do anything.
    pub fn binds(self) -> bool {
        matches!(self, Self::Freeze | Self::Stun | Self::Stone | Self::Sleep | Self::Hold)
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Ailment {
    pub status: Status,
    pub ms: f32,
    pub total_ms: f32,
    /// What they mean depends on the status.
    pub power: [f32; 4],
    pub level: f32,
    pub by: Option<Id>,
    /// Damage dealt so far, and time until the next.
    dealt: f32,
    tick_ms: f32,
    spread_ms: f32,
}

/// Chance and time change by this share for each level between the effect and its
/// target, and the chance by this many points on top.
const PER_LEVEL: f32 = 0.05;
const POINTS_PER_LEVEL: f32 = 0.5;
const DAMAGE_EVERY_MS: f32 = 500.0;
const BURN_RANGE: f32 = 200.0;

impl Actor {
    pub(crate) fn has(&self, status: Status) -> bool {
        self.ailments.iter().any(|a| a.status == status)
    }

    /// How many kinds of bad states it is in.
    pub(crate) fn ailing(&self) -> usize {
        let bad = |s: &Status| !matches!(s, Status::Haste | Status::Bless | Status::Element);
        Status::ALL.iter().filter(|(s, _)| bad(s) && self.has(*s)).count()
    }

    pub fn suffers(&self, name: &str) -> bool {
        Status::named(name).is_some_and(|s| self.has(s))
    }

    /// What ails it, for showing.
    /// All it suffers from, one bit each.
    pub fn status_bits(&self) -> u32 {
        self.statuses().fold(0, |bits, s| bits | s.bit())
    }

    pub fn statuses(&self) -> impl Iterator<Item = Status> + '_ {
        self.ailments.iter().map(|a| a.status)
    }

    pub(crate) fn change_by_ailments(&self, stats: &mut Stats) {
        for a in &self.ailments {
            let [first, second, third, fourth] = a.power;
            let sign = if matches!(a.status, Status::Slow | Status::Curse) { -1.0 } else { 1.0 };
            match a.status {
                Status::Slow | Status::Haste => {
                    stats.move_speed *= (1.0 + sign * first / 100.0).max(0.0);
                    stats.attack_speed *= (1.0 + sign * second / 100.0).max(0.1);
                }
                Status::Curse | Status::Bless => {
                    stats.strength = (stats.strength + sign * first).max(0.0);
                    stats.vitality = (stats.vitality + sign * second).max(0.0);
                    stats.intelligence = (stats.intelligence + sign * third).max(0.0);
                    stats.spirit = (stats.spirit + sign * fourth).max(0.0);
                }
                _ => {}
            }
        }
    }

    /// End what matches, up to this level; -1 is any.
    pub(crate) fn cure(&mut self, what: impl Fn(Status) -> bool, level: i32) {
        let before = self.ailments.len();
        self.ailments.retain(|a| !what(a.status) || (level >= 0 && a.level > level as f32));
        if self.ailments.len() != before {
            self.refresh_stats();
            self.obey_ailments();
        }
    }

    /// Stay bound, or get free again once nothing holds it.
    fn obey_ailments(&mut self) {
        let falls = matches!(self.state, State::Flinch | State::Thrown | State::Lying);
        let held = [Status::Freeze, Status::Stone, Status::Hold].into_iter().any(|s| self.has(s));
        if self.state == State::Bound {
            if self.held.is_none() && !self.ailments.iter().any(|a| a.status.binds()) {
                self.stand();
            }
        } else if held || (self.has(Status::Stun) && !falls && self.state != State::GetUp) {
            self.set(State::Bound, Motion::Damage(0));
            (self.vel[0], self.vel[1]) = (0.0, 0.0);
        } else if self.has(Status::Sleep) && !falls {
            self.set(State::Bound, Motion::Down);
            self.frame = self.body.down_frames[1];
            self.vel = [0.0; 3];
        }
    }
}

impl Room {
    /// Try to give someone a status effect. The numbers are those of the scripts:
    /// chance in percent, level, time in ms, and up to four strengths.
    pub fn afflict(&mut self, by: Option<Id>, to: Id, name: &str, numbers: &[f32]) {
        if name.trim() == "weakness" {
            return self.weaken(by, to, numbers);
        }
        let Some(status) = Status::named(name) else { return };
        let at = |i: usize| numbers.get(i).copied().unwrap_or(0.0);
        let Some(target) = self.actors.get(&to).filter(|a| a.alive() && !a.untouchable()) else { return };
        let (level, ahead, chance) = self.odds(by, target, at(0), at(1));
        let chance = chance * (1.0 - target.stats.tolerance[status as usize] / 100.0);
        // What cannot be thrown around cannot be frozen or put to sleep either.
        let firm = target.sort() == Sort::Object || target.armor() == dfo_data::DamageType::Unbreakable;
        if at(0) <= 0.0 || (status.binds() && firm) || !self.rng.percent(chance) {
            return;
        }
        let by_level = (1.0 + PER_LEVEL * ahead).max(0.0);
        let ms = at(2) * if status.lasts_by_level() { by_level } else { 1.0 };
        if ms <= 0.0 {
            return;
        }
        let mut power = std::array::from_fn(|i| at(i + 3));
        if matches!(status, Status::Slow | Status::Blind) {
            power[0] *= by_level;
            power[1] *= by_level;
        }
        self.impose(by, to, status, ms, level, power);
    }

    /// Level of an effect, by how many levels it is above its target, and its chance then.
    fn odds(&self, by: Option<Id>, target: &Actor, chance: f32, level: f32) -> (f32, f32, f32) {
        // Level 0 means whatever the attacker's is.
        let own = by.and_then(|id| self.actors.get(&id)).map_or(target.stats.level, |a| a.stats.level) as f32;
        let level = if level > 0.0 { level } else { own };
        let ahead = level - target.stats.level as f32;
        (level, ahead, chance * (1.0 + PER_LEVEL * ahead) + POINTS_PER_LEVEL * ahead)
    }

    /// "Chance, level, how much it hurts, going by the health that is left", as the original's files explain it. It
    /// does not last, and so it never kills.
    fn weaken(&mut self, by: Option<Id>, to: Id, numbers: &[f32]) {
        let &[chance, level, percent, ..] = numbers else { return };
        let Some(target) = self.actors.get(&to).filter(|a| a.alive() && !a.untouchable()) else { return };
        let (_, _, likely) = self.odds(by, target, chance, level);
        let amount = (target.hp * (percent * 0.01).clamp(0.0, 0.99)).floor();
        if target.sort() != Sort::Object && chance > 0.0 && self.rng.percent(likely) {
            self.drain(to, amount, by);
        }
    }

    /// Give someone a status effect by its level alone, with no roll and the time that the original's table gives
    /// that level (code 008b98b0), as a skill does to its own user.
    pub fn suffer(&mut self, to: Id, name: &str, level: f32) {
        let Some(status) = Status::named(name) else { return };
        let Some(library) = self.library.clone() else { return };
        if !self.actors.get(&to).is_some_and(|a| a.alive()) {
            return;
        }
        let ms = library.tables.statuses.ms(status as usize, f64::from(level)) as f32;
        if ms > 0.0 {
            self.impose(None, to, status, ms, level, [0.0; 4]);
        }
    }

    fn impose(&mut self, by: Option<Id>, to: Id, status: Status, ms: f32, level: f32, power: [f32; 4]) {
        let mut power = power;
        let player = |id: Id| self.actors.get(&id).is_some_and(|a| a.sort() == Sort::Player);
        let hurts = matches!(status, Status::Poison | Status::Burn | Status::Bleeding | Status::Stone);
        if hurts && by.is_some_and(|by| player(self.origin_of(by))) && player(to) {
            power[0] *= self.library.as_ref().map_or(1.0, |l| l.tables.ailing_players as f32);
        }
        if matches!(status, Status::Poison | Status::Burn | Status::Bleeding | Status::Stone | Status::Lightning)
            && let Some(e) = by.and_then(|by| self.actors.get(&by)).and_then(|a| a.stats.evened)
        {
            power[0] *= e.status;
            // What spreads of a fire.
            if status == Status::Burn {
                power[1] *= e.status;
            }
        }
        let new = Ailment {
            status,
            ms,
            total_ms: ms,
            power,
            level,
            by,
            dealt: 0.0,
            tick_ms: DAMAGE_EVERY_MS,
            spread_ms: power[3],
        };
        let Some(target) = self.actors.get_mut(&to) else { return };
        // One of each kind; the one that lasts longer stays.
        if target.ailments.iter().any(|a| a.status == status && a.ms > ms) {
            return;
        }
        target.ailments.retain(|a| a.status != status);
        target.ailments.push(new);
        target.refresh_stats();
        target.obey_ailments();
        self.events.push(Event::Status { id: to, status, ms });
    }

    pub(crate) fn run_ailments(&mut self, dt_ms: f32) {
        let ids: Vec<Id> = self.actors.values().filter(|a| !a.ailments.is_empty() && a.alive()).map(|a| a.id).collect();
        for id in ids {
            let Some(a) = self.actors.get_mut(&id) else { continue };
            let mut hurts: Vec<(Id, f32, Option<Id>)> = Vec::new();
            let mut spreads = Vec::new();
            for ailment in &mut a.ailments {
                ailment.ms -= dt_ms;
                let over = ailment.ms <= 0.0;
                match ailment.status {
                    Status::Poison | Status::Burn | Status::Bleeding => {
                        ailment.tick_ms -= dt_ms;
                        if ailment.tick_ms > 0.0 && !over {
                            continue;
                        }
                        ailment.tick_ms += DAMAGE_EVERY_MS;
                        // Evenly over its time, so that all of it is dealt at the end.
                        let due = ailment.power[0] * (1.0 - ailment.ms.max(0.0) / ailment.total_ms);
                        hurts.push((id, (due - ailment.dealt).floor(), ailment.by));
                        ailment.dealt += (due - ailment.dealt).floor();
                    }
                    Status::Stone if over => hurts.push((id, ailment.power[0], ailment.by)),
                    _ => {}
                }
                if ailment.status == Status::Burn && ailment.power[1] > 0.0 && ailment.power[3] > 0.0 {
                    ailment.spread_ms -= dt_ms;
                    if ailment.spread_ms <= 0.0 {
                        ailment.spread_ms += ailment.power[3];
                        spreads.push((ailment.power[1], ailment.power[2] != 0.0, ailment.by));
                    }
                }
            }
            let before = a.ailments.len();
            a.ailments.retain(|a| a.ms > 0.0);
            if a.ailments.len() != before {
                a.refresh_stats();
            }
            a.obey_ailments();
            let a = &self.actors[&id];
            for (amount, only_enemies, by) in spreads {
                let side = by.and_then(|by| self.actors.get(&by)).map(|b| b.team);
                let near = self.actors.values().filter(|o| {
                    let spared = only_enemies && side == Some(o.team);
                    o.id != id && o.sort() != Sort::Object && o.alive() && apart(a, o) < BURN_RANGE && !spared
                });
                hurts.extend(near.map(|o| (o.id, amount, by)));
            }
            for (to, amount, by) in hurts {
                self.drain(to, amount, by);
            }
        }
    }

    /// Being hit while shocked hurts more.
    pub(crate) fn shock(&mut self, id: Id) {
        let Some(a) = self.actors.get(&id) else { return };
        let Some(shock) = a.ailments.iter().find(|a| a.status == Status::Lightning) else { return };
        let (times, by) = ((shock.total_ms / DAMAGE_EVERY_MS).max(1.0), shock.by);
        let amount = (shock.power[0] / times).floor();
        self.drain(id, amount, by);
    }

    /// Damage without a blow: from poison, fire and the like.
    pub(crate) fn drain(&mut self, id: Id, amount: f32, by: Option<Id>) {
        let Some(a) = self.actors.get_mut(&id).filter(|a| a.alive() && amount > 0.0) else { return };
        a.hp -= amount;
        let dead = a.hp <= 0.0;
        self.events.push(Event::Hurt { to: id, amount });
        if dead {
            self.kill(id, by);
        }
    }
}
