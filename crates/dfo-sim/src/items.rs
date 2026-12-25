//! What potions, throwing stones and other items do when they are used.

use crate::{
    actor::{Act, ActStep, Actor, Id, State},
    body::{Motion, Sort},
    room::{Event, Room},
    rules::{Boost, damage},
    script::{Arrival, NO_SIDE},
    status::Status,
};
use dfo_data::{AttackInfo, DamageType, Effect, Element, HitKind};
use std::sync::Arc;

/// Health or mana coming back bit by bit.
#[derive(Debug, Clone)]
pub(crate) struct Mending {
    mana: bool,
    left: f32,
    ms: f32,
}

/// The "skill" of throwing an item. No real one has this number.
pub const THROWING: u16 = u16::MAX;
/// Where the hand lets go, as with goblins that throw.
const HAND: [f32; 2] = [20.0, 60.0];

impl Actor {
    pub(crate) fn mend(&mut self, dt_ms: f32) {
        if self.mending.is_empty() && self.shields.is_empty() {
            return;
        }
        for m in &mut self.mending {
            let part = if m.ms > dt_ms { m.left * dt_ms / m.ms } else { m.left };
            (m.left, m.ms) = (m.left - part, m.ms - dt_ms);
            let (now, most) =
                if m.mana { (&mut self.mp, self.stats.mp_max) } else { (&mut self.hp, self.stats.hp_max) };
            *now = (*now + part).min(most.max(*now));
        }
        self.mending.retain(|m| m.ms > 0.0);
        self.shields.iter_mut().for_each(|(_, ms)| *ms -= dt_ms);
        self.shields.retain(|(_, ms)| *ms > 0.0);
    }

    /// Protected for a while, whatever it does.
    pub(crate) fn shield(&self) -> DamageType {
        let has = |kind| self.shields.iter().any(|(s, _)| *s == kind);
        [DamageType::Unbreakable, DamageType::SuperArmor].into_iter().find(|s| has(*s)).unwrap_or(DamageType::Normal)
    }

    fn begin_throw(&mut self, object: i32, particle: &str, motion: u8) {
        let pair = |n: u8| [Motion::Throw(2 * n - 2), Motion::Throw(2 * n - 1)];
        let known = pair(motion).iter().all(|m| self.body.clips.contains_key(m));
        let [ready, go] = pair(if known { motion } else { 1 });
        let step = |motion, launch| ActStep { motion, launch };
        let steps = vec![step(ready, None), step(go, Some((object, particle.to_owned())))];
        self.turn();
        self.vel = [0.0; 3];
        self.begin_step(Arc::new(Act { skill: THROWING, steps }), 0);
    }
}

impl Room {
    /// Use an item, each effect with whether it is for the whole party. `false` if that is not possible now.
    pub fn use_item(&mut self, by: Id, effects: &[(Effect, bool)]) -> bool {
        let Some(user) = self.actors.get(&by).filter(|a| a.alive()) else { return false };
        let team = user.team;
        let free = user.can_act() && !matches!(user.state, State::Jump | State::JumpReady);
        if !free && effects.iter().any(|(e, _)| matches!(e, Effect::Throw { .. })) {
            return false;
        }
        for (effect, party) in effects {
            let fellow = |a: &&Actor| a.id == by || (*party && a.team == team && a.sort() == Sort::Player && a.alive());
            let targets: Vec<Id> = self.actors.values().filter(fellow).map(|a| a.id).collect();
            for to in targets {
                self.take_effect(to, effect);
            }
        }
        true
    }

    pub(crate) fn take_effect(&mut self, id: Id, effect: &Effect) {
        let Some(a) = self.actors.get_mut(&id) else { return };
        match effect {
            Effect::Recover { mana, percent, amount, ms } => {
                let most = if *mana { a.stats.mp_max } else { a.stats.hp_max };
                let amount = if *percent { most * amount / 100.0 } else { *amount };
                a.mending.push(Mending { mana: *mana, left: amount, ms: ms.max(1.0) });
                self.events.push(Event::Recovered { id, mana: *mana, amount });
            }
            Effect::Cure { status, level } => {
                let wanted = status.as_deref().map(Status::named);
                // A status without a name of ours, such as silence, cannot be had yet.
                let cured =
                    |s: Status| wanted.is_none_or(|w| w == Some(s)) && !matches!(s, Status::Haste | Status::Bless);
                a.cure(cured, *level);
            }
            Effect::Afflict { status, numbers } => self.afflict(None, id, status, numbers),
            Effect::Change { changes, ms, most } => {
                // Another of the same starts the time anew, for all that work together.
                let mut same = 0;
                a.boosts.iter_mut().filter(|(_, old)| old == changes).for_each(|(left, _)| {
                    *left = *ms;
                    same += 1;
                });
                if same < (*most).max(1) {
                    a.boosts.push((*ms, changes.clone()));
                }
                a.refresh_stats();
            }
            Effect::Gamble { percent } => {
                let amount = (a.stats.hp_max * percent / 100.0).floor();
                if self.rng.percent(50.0) {
                    a.mending.push(Mending { mana: false, left: amount, ms: 1.0 });
                    self.events.push(Event::Recovered { id, mana: false, amount });
                } else {
                    // Bad luck hurts, but does not kill.
                    let amount = amount.min(a.hp - 1.0).max(0.0);
                    a.hp -= amount;
                    self.events.push(Event::Hurt { to: id, amount });
                }
            }
            Effect::Enchant { ms } => {
                let element = 1 + self.rng.below(4);
                a.named.insert("enchant".into(), (*ms, vec![("weapon element".into(), false, element as f32)]));
                a.refresh_stats();
            }
            Effect::Blast { radius, damage, element, flying } => self.blast(id, *radius, *damage, *element, *flying),
            Effect::SuperArmor { ms } => a.shields.push((DamageType::SuperArmor, *ms)),
            Effect::Unbreakable { ms } => a.shields.push((DamageType::Unbreakable, *ms)),
            Effect::Hide { ms } => a.hidden_ms = a.hidden_ms.max(*ms),
            Effect::Summon { index, level, ms, count } | Effect::Companion { index, level, ms, count } => {
                let played = matches!(effect, Effect::Companion { .. });
                let first = Arrival {
                    skill_level: 0.0,
                    given: None,
                    ms: 0.0,
                    sort: if played { Sort::Player } else { Sort::Monster },
                    index: *index,
                    level: if *level < 0 { a.stats.level } else { (*level).max(1) as u32 },
                    team: a.team,
                    pos: a.pos,
                    left: a.left,
                    vel: [0.0; 3],
                    path: None,
                    life_ms: (*ms > 0.0).then_some(*ms),
                    by: Some(id),
                    shot: None,
                };
                for i in 0..(*count).min(20) {
                    let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                    let pos = [first.pos[0] + side * 40.0 * (i / 2 + 1) as f32, first.pos[1], 0.0];
                    self.arrivals.push(Arrival { pos, ..first.clone() });
                }
            }
            Effect::Throw { object, particle, motion } => a.begin_throw(*object, particle, *motion),
        }
    }

    /// Everything around that is against this one is thrown away from it.
    fn blast(&mut self, by: Id, radius: f32, strength: f32, element: Element, flying: bool) {
        let Some(me) = self.actors.get(&by) else { return };
        let (pos, team, stats) = (me.pos, me.team, me.stats.clone());
        let caught = |a: &&Actor| {
            let near = (a.pos[0] - pos[0]).hypot(a.pos[1] - pos[1]) <= radius;
            let foe = a.team != team && a.team != NO_SIDE && a.sort() != Sort::Object;
            near && foe && a.alive() && !a.untouchable() && (!flying || a.pos[2] >= 1.0)
        };
        let targets: Vec<Id> = self.actors.values().filter(caught).map(|a| a.id).collect();
        for to in targets {
            let Some(a) = self.actors.get_mut(&to) else { continue };
            let away = if a.pos[0] < pos[0] { -1.0 } else { 1.0 };
            if a.armor() != DamageType::SuperArmor && !a.pinned() {
                a.left = away > 0.0;
                a.throw(250.0 * away, 250.0);
            }
            if strength > 0.0 {
                let mut info = AttackInfo::parse(&Default::default());
                (info.kind, info.element, info.damage) = (HitKind::Magical, element, strength);
                let amount = damage(&info, Boost::default(), &stats, &a.stats, &mut self.rng).amount;
                self.give_back(to, by, amount);
            }
        }
    }

    /// Let go of what is being thrown.
    pub(crate) fn launch(&mut self) {
        let thrown = self.actors.values_mut().filter_map(|a| Some((a.launch.take()?, a.id)));
        for ((index, particle), id) in thrown.collect::<Vec<_>>() {
            let a = &self.actors[&id];
            let ahead = if a.left { -HAND[0] } else { HAND[0] };
            let first = Arrival {
                skill_level: 0.0,
                given: None,
                ms: 0.0,
                sort: Sort::Object,
                index,
                level: a.stats.level,
                team: a.team,
                pos: [a.pos[0] + ahead, a.pos[1], a.pos[2] + HAND[1]],
                left: a.left,
                vel: [0.0; 3],
                path: None,
                life_ms: None,
                by: Some(id),
                shot: None,
            };
            if particle.is_empty() {
                self.arrivals.push(Arrival { pos: [first.pos[0], a.pos[1], 0.0], ..first });
                continue;
            }
            // Double Throw: a second one follows the first, a little higher.
            if a.named.contains_key("double throw") {
                let mut second = first.clone();
                (second.ms, second.pos[2]) = (100.0, second.pos[2] + 12.0);
                self.throw_out(&particle, second);
            }
            self.throw_out(&particle, first);
        }
    }
}
