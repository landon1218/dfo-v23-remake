//! Worn things that do something when something happens, such as a bleeding enemy or a blow taken.

use crate::{
    actor::{Actor, Id, State},
    body::Sort,
    room::{Event, Room},
    script::Arrival,
    status::Status,
};
use dfo_data::{Answer, AttackInfo, Moment, Only, Outcome, Whom};

/// How the blow that set something off changes.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Change {
    percent: f32,
    add: f32,
    /// Share that goes back to whoever struck.
    pub returns: f32,
}

impl Change {
    /// `way` is 1 to make it harder and -1 to make it softer.
    pub fn on(&self, amount: f32, way: f32) -> f32 {
        (amount * (1.0 + way * self.percent / 100.0).max(0.0) + way * self.add).max(1.0).floor()
    }
}

/// What can be asked about the blow.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Blow<'a> {
    pub info: Option<&'a AttackInfo>,
    pub critical: bool,
    pub counter: bool,
    pub behind: bool,
    pub overkill: bool,
    /// The skill that was begun.
    pub skill: Option<u16>,
}

/// So near counts as close up.
const NEAR: f32 = 150.0;
/// Auras are renewed this often and last a little longer.
const AURA_TICKS: u64 = 18;
const AURA_MS: f32 = 500.0;

impl Actor {
    /// What it is doing in the words of the item files.
    fn pose(&self) -> &'static str {
        match self.state {
            State::Run => "dash",
            State::Attack(_) | State::Skill(..) | State::Custom(_) => "attack",
            State::DashAttack => "dash attack",
            State::JumpAttack => "jump attack",
            State::Jump | State::JumpReady => "jump",
            _ => "stand",
        }
    }

    fn ails(&self, name: &str) -> bool {
        self.suffers(name) || (name == "any" && !self.ailments.is_empty())
    }

    fn allows(&self, only: &Only, other: Option<&Self>, blow: &Blow) -> bool {
        match only {
            Only::Kind(kind) => other.is_some_and(|o| match kind.as_str() {
                // Adventurers are people as well.
                "human" if o.sort() == Sort::Player => true,
                _ => o.body.categories.contains(kind),
            }),
            Only::Suffers(status) => other.is_some_and(|o| o.ails(status)),
            Only::Suffering(status) => self.ails(status),
            Only::Critical => blow.critical,
            Only::Counter => blow.counter,
            Only::FromBehind => blow.behind,
            Only::Overkill => blow.overkill,
            Only::Element(element) => blow.info.is_some_and(|i| i.element == *element),
            Only::Attack(kind) => blow.info.is_some_and(|i| i.kind == *kind),
            Only::Doing(pose) => self.pose() == pose,
            Only::Below { mana, percent } => {
                let (now, most) = if *mana { (self.mp, self.stats.mp_max) } else { (self.hp, self.stats.hp_max) };
                now <= most * percent / 100.0
            }
            Only::Skill(job, skill) => *job == self.body.name && blow.skill == Some(*skill),
            Only::Near => other.is_some_and(|o| (o.pos[0] - self.pos[0]).abs() <= NEAR),
        }
    }
}

impl Room {
    /// Something happened to the wearer of these things: see what they make of it.
    pub(crate) fn gear_answers(&mut self, id: Id, when: Moment, other: Option<Id>, blow: &Blow) -> Change {
        let mut change = Change::default();
        let Some(gear) = self.actors.get(&id).map(|a| a.body.gear.clone()) else { return change };
        let answers = &gear.answers;
        for (i, answer) in answers.iter().enumerate().filter(|(_, t)| t.when == when) {
            let Some(me) = self.actors.get(&id) else { break };
            if me.gear_rest.get(i).is_some_and(|ms| *ms > 0.0) {
                continue;
            }
            let foe = other.and_then(|o| self.actors.get(&o));
            let can_pay = |(item, n): &(i32, u32)| me.pockets.get(item).is_some_and(|have| have >= n);
            let fits = answer.only.iter().all(|only| me.allows(only, foe, blow));
            if !fits || !answer.costs.as_ref().is_none_or(can_pay) || !self.rng.percent(answer.chance) {
                continue;
            }
            let Some(me) = self.actors.get_mut(&id) else { break };
            if me.gear_rest.len() < answers.len() {
                me.gear_rest.resize(answers.len(), 0.0);
            }
            me.gear_rest[i] = answer.rest_ms;
            me.spent.extend(answer.costs);
            self.answer(id, other, answer, blow, &mut change);
        }
        change
    }

    fn answer(&mut self, id: Id, other: Option<Id>, answer: &Answer, blow: &Blow, change: &mut Change) {
        for (whom, outcome) in &answer.outcomes {
            let targets = self.meant(id, other, *whom);
            match outcome {
                Outcome::Harder { kind, percent, amount } | Outcome::Softer { kind, percent, amount } => {
                    // Some only count for physical or for magical blows.
                    if kind.is_none_or(|k| blow.info.is_some_and(|i| i.kind == k)) {
                        *(if *percent { &mut change.percent } else { &mut change.add }) += amount;
                    }
                }
                Outcome::Returns(share) => change.returns += share,
                Outcome::Does(effect) => {
                    for to in &targets {
                        self.take_effect(*to, effect);
                    }
                }
                Outcome::Throws { object, at, level, particle } => {
                    // Beside whoever it is for, seen from the wearer.
                    let Some(me) = self.actors.get(&id) else { continue };
                    let from = targets.first().and_then(|t| self.actors.get(t)).unwrap_or(me);
                    let ahead = if me.left { -at[0] } else { at[0] };
                    let pos = [from.pos[0] + ahead, from.pos[1] + at[1], from.pos[2] + at[2]];
                    let first = Arrival { pos, level: *level, ..Arrival::of(me, Sort::Object, *object) };
                    match particle {
                        Some(file) => {
                            self.throw_out(&format!("equipment/character/particle/{}", file.to_lowercase()), first)
                        }
                        None => self.arrivals.push(first),
                    }
                }
                Outcome::Aura { changes, ms, radius } => {
                    let Some(me) = self.actors.get(&id) else { continue };
                    let (pos, team) = (me.pos, me.team);
                    let near = |a: &&mut Actor| {
                        let off = [0, 1].map(|i| a.pos[i] - pos[i]);
                        a.team == team && a.sort() == Sort::Player && off[0].hypot(off[1]) <= *radius
                    };
                    for a in self.actors.values_mut().filter(near) {
                        a.named.insert("aura".into(), (*ms, changes.clone()));
                        a.refresh_stats();
                    }
                }
                Outcome::KnocksDown => {
                    let ahead = self.actors.get(&id).map_or(1.0, Actor::forward);
                    for to in &targets {
                        if let Some(a) = self.actors.get_mut(to).filter(|a| a.alive() && !a.untouchable()) {
                            a.throw(200.0 * ahead, 300.0);
                        }
                    }
                }
                Outcome::Dispels => {
                    for to in &targets {
                        let Some(a) = self.actors.get_mut(to) else { continue };
                        a.cure(|s| matches!(s, Status::Haste | Status::Bless), -1);
                        a.boosts.clear();
                        a.refresh_stats();
                    }
                }
            }
        }
    }

    /// Who has to bear what a thing does.
    fn meant(&self, id: Id, other: Option<Id>, whom: Whom) -> Vec<Id> {
        let Some(me) = self.actors.get(&id) else { return vec![] };
        let far = |a: &Actor| (a.pos[0] - me.pos[0]).hypot(a.pos[1] - me.pos[1]);
        let foes = |reach: f32| -> Vec<&Actor> {
            let foe = |a: &&Actor| a.team != me.team && a.alive() && a.sort() != Sort::Object && far(a) <= reach;
            self.actors.values().filter(foe).collect()
        };
        let by_health = |a: &&Actor, b: &&Actor| a.hp.total_cmp(&b.hp);
        match whom {
            Whom::Myself => vec![id],
            Whom::Other => other.into_iter().collect(),
            Whom::Party => {
                let friend = |a: &&Actor| a.team == me.team && a.sort() == Sort::Player && a.alive();
                self.actors.values().filter(friend).map(|a| a.id).collect()
            }
            Whom::AllEnemies => foes(f32::INFINITY).iter().map(|a| a.id).collect(),
            Whom::Near(reach) => foes(reach).iter().map(|a| a.id).collect(),
            Whom::Weakest(reach) => foes(reach).into_iter().min_by(by_health).map(|a| a.id).into_iter().collect(),
            Whom::Strongest(reach) => foes(reach).into_iter().max_by(by_health).map(|a| a.id).into_iter().collect(),
        }
    }

    /// Back on one's feet with this share of health and mana.
    pub fn revive(&mut self, id: Id, share: f32) {
        let Some(a) = self.actors.get_mut(&id) else { return };
        a.revive(share);
        self.gear_answers(id, Moment::Revived, None, &Blow::default());
    }

    /// Someone takes a share of a blow without being struck.
    pub(crate) fn give_back(&mut self, to: Id, by: Id, amount: f32) {
        let Some(a) = self.actors.get_mut(&to).filter(|a| a.alive() && amount >= 1.0) else { return };
        a.hp -= amount.floor();
        let dies = a.hp <= 0.0;
        self.events.push(Event::Hurt { to, amount: amount.floor() });
        if dies {
            self.kill(to, Some(by));
        }
    }

    /// Time passes for what has to rest, and things that ask for nothing to happen have their turn.
    pub(crate) fn run_gear(&mut self, dt_ms: f32) {
        self.spread_auras();
        let wearer = |a: &&mut Actor| !a.body.gear.answers.is_empty() && a.alive();
        let mut steady = Vec::new();
        for a in self.actors.values_mut().filter(wearer) {
            a.gear_rest.iter_mut().for_each(|ms| *ms = (*ms - dt_ms).max(0.0));
            steady.extend(a.body.gear.answers.iter().any(|t| t.when == Moment::Always).then_some(a.id));
        }
        for id in steady {
            self.gear_answers(id, Moment::Always, None, &Blow::default());
        }
    }

    /// Some things also help whoever of the party is near.
    fn spread_auras(&mut self) {
        if !self.tick.is_multiple_of(AURA_TICKS) {
            return;
        }
        let wearers = self.actors.values().filter(|a| !a.body.gear.auras.is_empty() && a.alive());
        let mut gains = Vec::new();
        for a in wearers {
            for (n, (stat, percent, amount, reach)) in a.body.gear.auras.iter().enumerate() {
                let near = |o: &&Actor| {
                    let far = (o.pos[0] - a.pos[0]).hypot(o.pos[1] - a.pos[1]);
                    o.team == a.team && o.sort() == Sort::Player && far <= *reach
                };
                let change = (stat.clone(), *percent, *amount);
                gains.extend(
                    self.actors.values().filter(near).map(|o| (o.id, format!("aura {} {n}", a.id), change.clone())),
                );
            }
        }
        for (id, name, change) in gains {
            if let Some(a) = self.actors.get_mut(&id) {
                a.named.insert(name, (AURA_MS, vec![change]));
                a.refresh_stats();
            }
        }
    }
}
