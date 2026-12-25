//! Runs the rules in `.act` scripts: when this happens, do that. How the
//! original does it is written down in `docs/PARITY.md`, "Monster scripts".

use crate::{
    actor::{Actor, Id, State},
    body::{Motion, Scripts, Sort},
    code::Learned,
    guns::GunKit,
    room::{Event, Room, Show},
    rules::{Rng, hit_stun_ms},
};
use dfo_data::{
    Clause, Command, Deed, Facing, Happening, Kind, Landing, Order, Origin, Particle, Place, Rank, Side, Spawn, Switch,
    Term, Thrown, Value, Who,
};
use rhai::Dynamic;
use std::{collections::HashMap, sync::Arc};

pub const CHARACTERS: u8 = 0;
pub const MONSTERS: u8 = 100;
pub const NEUTRAL: u8 = 200;
/// The side of what a fighter leaves to be struck by its own side only, such as the Nen Master's flowers: they count
/// what struck them and never fall, nobody takes them for an enemy and they do not think.
pub const NO_SIDE: u8 = 250;
/// What `[team]` in a script means by "the same as whoever made it".
const PARTY: i32 = -1;

/// What the engine remembers about one trigger of a script.
#[derive(Debug, Clone)]
pub(crate) struct Rule {
    pub enabled: bool,
    pub count: u32,
    /// Tests of the frame count once for every pass of the animation.
    pub fired: bool,
}

impl Rule {
    pub fn all(scripts: &Scripts) -> HashMap<Motion, Vec<Self>> {
        let rule = |enabled| Self { enabled, count: 0, fired: false };
        scripts.iter().map(|(m, a)| (*m, a.triggers.iter().map(|t| rule(t.enabled)).collect())).collect()
    }
}

/// The run of one script from its start to its end.
#[derive(Debug, Clone, Default)]
pub(crate) struct Run {
    /// Goes up whenever another script starts, so that the old one stops.
    pub serial: u32,
    /// Its start was not reported yet.
    pub fresh: bool,
    /// Frames shown since the rules were last looked at, and whether the animation started over.
    pub passed: Vec<(usize, bool)>,
    /// What follows when the animation ends.
    pub then: Option<(Deed, Option<[f32; 2]>)>,
    /// Counts down to a behaviour.
    pub cast: Option<(f32, usize)>,
}

impl Run {
    pub fn begin(&mut self) {
        *self = Self { serial: self.serial.wrapping_add(1), fresh: true, passed: vec![(0, false)], ..Self::default() };
    }
}

/// Kept in a place by someone's script, as when carried or thrown.
#[derive(Debug, Clone)]
pub(crate) struct Held {
    pub by: Id,
    /// Ends together with this run of the holder's script.
    pub serial: u32,
    pub place: Place,
    pub ms: f32,
    pub term_ms: f32,
}

/// Whatever flies covers this much of its way in depth. Source: the table at 00faf2d8.
pub(crate) const DEPTH: f32 = 0.29;

/// The way a particle file sends an object.
#[derive(Debug, Clone)]
pub struct Flight {
    pub path: Arc<Particle>,
    ms: f32,
    turn: f32,
    tilt: f32,
    left: bool,
    fall: f32,
    /// How much faster or slower than the file says.
    rate: f32,
    /// Slides along the ground by now.
    down: bool,
}

/// Where in its source's area something starts. The file's own `[creation pos]` is
/// only for the original's editor: whoever makes a source also places it.
pub fn scatter(path: &Particle, rng: &mut Rng) -> [f32; 3] {
    let [x, y, z] = path.area.map(|size| rng.between(-size / 2.0, size / 2.0));
    [x, y * DEPTH, z]
}

/// How much more or less than a file says its values are, as a share.
pub fn vary(path: &Particle, rng: &mut Rng) -> f32 {
    rng.between(-path.vary, path.vary) / 200.0
}

impl Flight {
    pub fn new(path: Arc<Particle>, left: bool, rng: &mut Rng) -> Self {
        let [mut turn, mut tilt, _] = path.angle;
        if path.round_spread {
            let around = rng.between(0.0, std::f32::consts::TAU);
            let off = rng.between(0.0, path.spread[0] / 2.0);
            turn += off * around.cos();
            tilt += off * around.sin();
        } else {
            turn += rng.between(-path.spread[0], path.spread[0]) / 2.0;
            tilt += rng.between(-path.spread[1], path.spread[1]) / 2.0;
        }
        let rate = 1.0 + vary(&path, rng);
        Self { path, ms: 0.0, turn: turn.to_radians(), tilt: tilt.to_radians(), left, fall: 0.0, rate, down: false }
    }

    /// Turn it aside and tilt it up by some degrees.
    pub(crate) fn bend(&mut self, [turn, tilt]: [f32; 2]) {
        self.turn += turn.to_radians();
        self.tilt += tilt.to_radians();
    }

    /// How fast it goes along each axis, after another `dt` seconds.
    pub fn speed(&mut self, dt: f32) -> [f32; 3] {
        self.ms += dt * 1000.0;
        self.fall += self.path.gravity * dt;
        let [x, y, z] = self.path.speed(self.ms).map(|v| v * self.rate);
        // Tilt it up or down first, then turn it towards or away from the viewer.
        let (along, up) = (x * self.tilt.cos() - z * self.tilt.sin(), x * self.tilt.sin() + z * self.tilt.cos());
        let (ahead, aside) =
            (along * self.turn.cos() - y * self.turn.sin(), along * self.turn.sin() + y * self.turn.cos());
        [if self.left { -ahead } else { ahead }, aside * DEPTH, up - self.fall]
    }

    /// Settle what happens at the ground; true once the flight is over.
    pub(crate) fn lands(&mut self, actor: &mut Actor) -> bool {
        if self.path.life_ms > 0.0 && self.ms >= self.path.life_ms {
            actor.gone = true;
            return true;
        }
        if actor.pos[2] > 0.0 || actor.vel[2] >= 0.0 {
            return false;
        }
        // Its program hears of it once.
        let touches = |actor: &mut Actor| actor.cast.iter_mut().for_each(|c| c.landed = true);
        match self.path.landing {
            Landing::Pierce => false,
            Landing::Slide => {
                actor.pos[2] = 0.0;
                if !std::mem::replace(&mut self.down, true) {
                    touches(actor);
                }
                false
            }
            Landing::Stop => {
                touches(actor);
                (actor.pos[2], actor.vel) = (0.0, [0.0; 3]);
                // It stays as long as the file says it lives.
                let left = self.path.life_ms - self.ms;
                actor.life_ms = (self.path.life_ms > 0.0).then_some(left).or(actor.life_ms);
                true
            }
            Landing::Vanish => {
                actor.pos[2] = 0.0;
                actor.gone = true;
                true
            }
        }
    }
}

/// Something that will appear in the room a little later.
#[derive(Debug, Clone)]
pub(crate) struct Arrival {
    pub ms: f32,
    pub sort: Sort,
    pub index: i32,
    pub level: u32,
    pub team: u8,
    pub pos: [f32; 3],
    pub left: bool,
    pub vel: [f32; 3],
    pub path: Option<Arc<Particle>>,
    pub life_ms: Option<f32>,
    pub by: Option<Id>,
    /// For bullets: how they are aimed, and the gun that fired them.
    pub shot: Option<([f32; 2], Arc<GunKit>)>,
    /// For what programs make: the skill behind it, and what they tell it.
    pub given: Option<(Option<Arc<Learned>>, Dynamic)>,
    /// For the summoned: the level of the skill that calls them.
    pub skill_level: f32,
}

impl Arrival {
    /// Something that `maker` makes, where it stands.
    pub fn of(maker: &Actor, sort: Sort, index: i32) -> Self {
        Self {
            ms: 0.0,
            sort,
            index,
            level: maker.stats.level,
            team: maker.team,
            pos: maker.pos,
            left: maker.left,
            vel: [0.0; 3],
            path: None,
            life_ms: None,
            by: Some(maker.id),
            shot: None,
            given: None,
            skill_level: 0.0,
        }
    }
}

/// Numbers that decision trees use for what someone is doing.
pub(crate) fn state_number(a: &Actor) -> u8 {
    match a.state {
        State::Stand | State::Walk | State::Run => 0,
        State::GetUp => 1,
        State::Flinch => 3,
        State::Thrown | State::Lying => 4,
        State::Dead => 5,
        State::Bound => 9,
        State::JumpReady | State::Jump | State::Land => 6,
        State::JumpAttack => 7,
        State::Attack(_) | State::Shoot(_) | State::Skill(..) => 8,
        State::DashAttack => 12,
        State::Custom(_) => 14,
    }
}

fn toward(left: bool) -> f32 {
    if left { -1.0 } else { 1.0 }
}

impl Room {
    /// Look at the rules of every script in the room, once a tick.
    pub(crate) fn run_scripts(&mut self, dt_ms: f32) {
        let (scripted, plain): (Vec<_>, Vec<_>) = self.actors.values_mut().partition(|a| !a.body.scripts.is_empty());
        // Nobody else takes note of the frames these have reached.
        plain.into_iter().filter(|a| a.freeze_ms <= 0.0).for_each(|a| a.run.passed.clear());
        let ids: Vec<Id> = scripted.iter().map(|a| a.id).collect();
        for id in ids {
            self.run_script(id, dt_ms);
        }
    }

    fn run_script(&mut self, id: Id, dt_ms: f32) {
        let Some(me) = self.actors.get_mut(&id).filter(|a| a.freeze_ms <= 0.0 && !a.gone) else { return };
        if std::mem::take(&mut me.run.fresh) {
            let serial = me.run.serial;
            self.happens(id, Happening::Begin, None);
            if self.serial(id) != Some(serial) {
                return;
            }
        }
        let Some(me) = self.actors.get_mut(&id) else { return };
        let serial = me.run.serial;
        if let Some((left, behavior)) = &mut me.run.cast {
            *left -= dt_ms;
            if *left <= 0.0 {
                let behavior = *behavior;
                me.run.cast = None;
                self.behave(id, behavior, &[id]);
            }
        }
        let Some(me) = self.actors.get_mut(&id).filter(|a| a.run.serial == serial) else { return };
        let mut passed = std::mem::take(&mut me.run.passed);
        let script = me.body.scripts.get(&me.motion).cloned();
        for (frame, _) in &passed {
            let Some(script) = &script else { break };
            for (tag, ..) in script.sounds.iter().filter(|s| s.1 == *frame && self.rng.percent(s.2)) {
                self.events.push(Event::Show { by: id, show: Show::Sound(tag.clone()) });
            }
            for (line, ..) in script.speech.iter().filter(|s| s.1 == *frame && self.rng.percent(s.2)) {
                self.events.push(Event::Show { by: id, show: Show::Say(line.clone()) });
            }
        }
        if passed.last().is_none_or(|(frame, _)| *frame != me.frame) {
            passed.push((me.frame, false));
        }
        let rules = me.rules.get(&me.motion).map_or(0, Vec::len);
        for (frame, again) in passed {
            let Some(me) = self.actors.get_mut(&id) else { return };
            if again {
                me.rules.get_mut(&me.motion).into_iter().flatten().for_each(|r| r.fired = false);
            }
            for rule in 0..rules {
                self.try_rule(id, rule, frame, None);
                if self.serial(id) != Some(serial) {
                    return;
                }
            }
        }
        let Some(me) = self.actors.get_mut(&id).filter(|a| a.finished) else { return };
        if let Some((deed, force)) = me.run.then.take() {
            self.happens(id, Happening::End, None);
            if self.serial(id) == Some(serial) {
                self.perform(id, deed, force, id);
            }
        }
    }

    fn serial(&self, id: Id) -> Option<u32> {
        self.actors.get(&id).filter(|a| !a.gone).map(|a| a.run.serial)
    }

    /// Let the rules that wait for this event run. `other` is who caused it.
    pub(crate) fn happens(&mut self, id: Id, what: Happening, other: Option<Id>) {
        let Some(me) = self.actors.get(&id) else { return };
        let Some(script) = me.body.scripts.get(&me.motion).cloned() else { return };
        let (serial, frame) = (me.run.serial, me.frame);
        for (rule, trigger) in script.triggers.iter().enumerate() {
            if trigger.clauses.contains(&Clause::On(what)) {
                self.try_rule(id, rule, frame, Some((what, other)));
                if self.serial(id) != Some(serial) {
                    return;
                }
            }
        }
    }

    fn try_rule(&mut self, id: Id, rule: usize, frame: usize, event: Option<(Happening, Option<Id>)>) {
        let Some(me) = self.actors.get(&id) else { return };
        let motion = me.motion;
        let Some(script) = me.body.scripts.get(&motion).cloned() else { return };
        let Some(trigger) = script.triggers.get(rule) else { return };
        let Some(memory) = me.rules.get(&motion).and_then(|r| r.get(rule)) else { return };
        let by_frame = trigger.clauses.iter().any(|c| matches!(c, Clause::Frame(..)));
        let spent = trigger.limit.is_some_and(|limit| limit > 0 && memory.count >= limit);
        if !memory.enabled || spent || (by_frame && memory.fired) {
            return;
        }
        let mut seen = vec![id];
        let mut none_is_fine = false;
        for clause in &trigger.clauses {
            match clause {
                Clause::On(what) => {
                    if event.is_none_or(|(e, _)| e != *what) {
                        return;
                    }
                }
                Clause::Frame(from, to) => {
                    if frame < *from || frame > *to {
                        return;
                    }
                }
                Clause::Which(who) => seen = self.who(id, *who, &seen, event.and_then(|(_, o)| o)),
                Clause::Count(how, n) => {
                    if !how.holds(seen.len() as f32, *n) {
                        return;
                    }
                    none_is_fine = seen.is_empty();
                }
                Clause::If(left, how, right) => {
                    let (a, b) = (self.sum(id, motion, left), self.sum(id, motion, right));
                    if !how.holds(a, b) {
                        return;
                    }
                }
                Clause::Pick(count, rank, high) => self.pick(id, &mut seen, *count, *rank, *high),
                Clause::Save(who, slot) => {
                    let found = self.who(id, *who, &seen, event.and_then(|(_, o)| o));
                    if let Some(me) = self.actors.get_mut(&id) {
                        me.saved.insert(*slot, found);
                    }
                }
                Clause::Do(who, number) => {
                    if seen.is_empty() && !none_is_fine {
                        return;
                    }
                    let targets = match who {
                        Who::Target => seen.iter().filter_map(|s| self.target_of(*s)).collect(),
                        _ => self.who(id, *who, &seen, event.and_then(|(_, o)| o)),
                    };
                    let number = self.value(id, motion, number).max(0.0) as usize;
                    let Some(me) = self.actors.get_mut(&id) else { return };
                    let serial = me.run.serial;
                    if let Some(memory) = me.rules.get_mut(&motion).and_then(|r| r.get_mut(rule)) {
                        memory.count += 1;
                        memory.fired = true;
                    }
                    self.behave(id, number, &targets);
                    if self.serial(id) != Some(serial) {
                        return;
                    }
                }
                _ => {
                    let passes: Vec<Id> = seen.iter().copied().filter(|s| self.passes(id, *s, clause)).collect();
                    seen = passes;
                }
            }
        }
    }

    /// Tests that look at one actor at a time.
    fn passes(&self, me: Id, other: Id, clause: &Clause) -> bool {
        let (Some(me), Some(a)) = (self.actors.get(&me), self.actors.get(&other)) else { return false };
        let share = |now: f32, max: f32, n: f32, percent: bool| (now, if percent { max * n / 100.0 } else { n });
        match clause {
            Clause::Height(how, n) => how.holds(a.pos[2], *n),
            Clause::Speed(axis, how, n) => {
                let along = if *axis == 0 { toward(a.left) } else { 1.0 };
                how.holds(a.vel[*axis] * along, *n)
            }
            Clause::Distance(how, n) => how.holds(apart(me, a), *n),
            Clause::Hp(how, n, percent) => {
                let (now, n) = share(a.hp, a.stats.hp_max, *n, *percent);
                how.holds(now, n)
            }
            Clause::Mp(how, n, percent) => {
                let (now, n) = share(a.mp, a.stats.mp_max, *n, *percent);
                how.holds(now, n)
            }
            Clause::Index(list) => list.contains(&a.body.index),
            Clause::Kind(list) => list.iter().any(|k| is_kind(a, *k)),
            Clause::Side(list) => list.iter().any(|s| on_side(me, a, *s)),
            Clause::Category(list) => list.iter().any(|c| a.body.categories.iter().any(|mine| mine == c)),
            Clause::Grabable(wanted) => a.grabable == *wanted,
            Clause::Ahead(wanted) => ((a.pos[0] - me.pos[0]) * toward(me.left) >= 0.0) == *wanted,
            Clause::DamageKind(kind) => me.last_hit_kinds().contains(&kind.as_str()),
            _ => true,
        }
    }

    pub(crate) fn target_of(&self, id: Id) -> Option<Id> {
        let a = self.actors.get(&id)?;
        // What an object fights is what its maker fights.
        let own = a.target.filter(|t| self.actors.get(t).is_some_and(Actor::alive));
        own.or_else(|| self.actors.get(&a.master?)?.target).or_else(|| self.nearest_enemy(id))
    }

    pub(crate) fn nearest_enemy(&self, id: Id) -> Option<Id> {
        let me = self.actors.get(&id)?;
        let enemies = self.actors.values().filter(|a| a.sort() != Sort::Object && a.alive() && a.team != me.team);
        enemies.min_by(|a, b| apart(me, a).total_cmp(&apart(me, b))).map(|a| a.id)
    }

    fn who(&self, id: Id, who: Who, seen: &[Id], other: Option<Id>) -> Vec<Id> {
        let Some(me) = self.actors.get(&id) else { return Vec::new() };
        let all = |test: &dyn Fn(&Actor) -> bool| -> Vec<Id> {
            self.actors.values().filter(|a| a.alive() && !a.gone && test(a)).map(|a| a.id).collect()
        };
        let one = |found: Option<Id>| found.filter(|i| self.actors.contains_key(i)).into_iter().collect();
        match who {
            Who::Me => vec![id],
            Who::Target => one(self.target_of(id)),
            Who::Master => one(me.master),
            Who::LastAttacker => one(me.last_attacker),
            Who::LastStruck => one(me.last_struck),
            Who::Characters => all(&|a| a.sort() == Sort::Player),
            Who::Monsters => all(&|a| a.sort() == Sort::Monster),
            Who::Objects => all(&|a| a.sort() == Sort::Object),
            Who::Companions => Vec::new(),
            Who::OurTeam => all(&|a| a.sort() != Sort::Object && a.team == me.team),
            Who::Enemies => all(&|a| a.sort() != Sort::Object && a.team != me.team),
            Who::MonsterTeam => all(&|a| a.sort() != Sort::Object && a.team == MONSTERS),
            Who::CharacterTeam => all(&|a| a.sort() != Sort::Object && a.team == CHARACTERS),
            Who::Party(..) => me.saved.get(&PARTY).cloned().unwrap_or_default(),
            Who::ChildCreated | Who::Destroyed => one(other),
            Who::Saved(slot) => me.saved.get(&slot).cloned().unwrap_or_default(),
            Who::Checked => seen.to_vec(),
        }
    }

    fn pick(&mut self, id: Id, seen: &mut Vec<Id>, count: usize, rank: Rank, high: bool) {
        let Some(me) = self.actors.get(&id) else { return };
        let mut scored: Vec<(f32, Id)> = Vec::new();
        for other in seen.iter() {
            let Some(a) = self.actors.get(other) else { continue };
            let score = match rank {
                Rank::Random => self.rng.below(1_000_000) as f32,
                Rank::Distance => apart(me, a),
                Rank::Hp => a.hp,
                Rank::Level => a.stats.level as f32,
                Rank::Mp => a.mp,
            };
            scored.push((if high { -score } else { score }, *other));
        }
        scored.sort_by(|a, b| a.0.total_cmp(&b.0));
        *seen = scored.into_iter().take(count).map(|(_, id)| id).collect();
    }

    fn value(&mut self, id: Id, motion: Motion, value: &Value) -> f32 {
        match value {
            Value::Number(n) => *n,
            Value::Between(a, b) => a.min(*b) + self.rng.below((b - a).abs().max(1.0) as u32) as f32,
            Value::OneOf(list) if list.is_empty() => 0.0,
            Value::OneOf(list) => list[self.rng.below(list.len() as u32) as usize],
            Value::Variable(name) => {
                let found = self.actors.get(&id).and_then(|me| me.variables.get(&(motion, name.clone())));
                found.copied().unwrap_or(0.0)
            }
            Value::Now => self.clock_ms(),
        }
    }

    fn values<const N: usize>(&mut self, id: Id, values: &[Value; N]) -> [f32; N] {
        let motion = self.actors.get(&id).map_or(Motion::Waiting, |a| a.motion);
        std::array::from_fn(|i| self.value(id, motion, &values[i]))
    }

    /// Scripts only ever add, subtract, multiply or divide from left to right.
    fn sum(&mut self, id: Id, motion: Motion, terms: &[Term]) -> f32 {
        let (mut total, mut operator) = (0.0, Term::Plus);
        for term in terms {
            let Term::Value(value) = term else {
                operator = term.clone();
                continue;
            };
            let value = self.value(id, motion, value);
            match operator {
                Term::Minus => total -= value,
                Term::Times => total *= value,
                Term::Over => total /= if value == 0.0 { 1.0 } else { value },
                _ => total += value,
            }
        }
        total
    }

    /// Carry out a behaviour of `me`'s current script on each target.
    pub(crate) fn behave(&mut self, me: Id, number: usize, targets: &[Id]) {
        let Some(actor) = self.actors.get(&me) else { return };
        let Some(script) = actor.body.scripts.get(&actor.motion).cloned() else { return };
        let Some(commands) = script.behaviors.get(number) else { return };
        for &target in targets {
            for command in commands {
                self.carry_out(me, target, command);
            }
        }
    }

    /// Position and direction that a command's offset is measured from.
    fn origin(&self, me: Id, to: Id, from: Origin, along: Origin) -> ([f32; 3], bool) {
        let pos = |id: Id| self.actors.get(&id).map_or([0.0; 3], |a| a.pos);
        let left = |id: Id| self.actors.get(&id).is_some_and(|a| a.left);
        let base = match from {
            Origin::Subject => pos(to),
            Origin::Me => pos(me),
            Origin::Map => [0.0; 3],
        };
        let left = match along {
            Origin::Subject => left(to),
            Origin::Me => left(me),
            Origin::Map => false,
        };
        (base, left)
    }

    fn carry_out(&mut self, me: Id, to: Id, command: &Command) {
        let motion = self.actors.get(&me).map_or(Motion::Waiting, |a| a.motion);
        match command {
            Command::CreateObject(s) => self.spawn(me, to, s, Sort::Object),
            Command::SummonMonster(s) => self.spawn(me, to, s, Sort::Monster),
            // Computer-controlled players come with the parties they fight in.
            Command::SummonCompanion(_) => {}
            Command::SetAction { deed, which, force, at_end } => {
                let which = which.as_ref().map(|v| self.value(me, motion, v) as u8);
                let deed = match (deed, which) {
                    (Deed::Attack(_), Some(n)) => Deed::Attack(n),
                    (Deed::Custom(_), Some(n)) => Deed::Custom(n),
                    _ => *deed,
                };
                match self.actors.get_mut(&to) {
                    Some(target) if *at_end && !target.finished => target.run.then = Some((deed, *force)),
                    _ => self.perform(to, deed, *force, me),
                }
            }
            Command::SetSpeed(axes, along) => {
                let (_, left) = self.origin(me, to, Origin::Subject, *along);
                let speed: [Option<f32>; 3] =
                    std::array::from_fn(|i| axes[i].as_ref().map(|v| self.value(me, motion, v)));
                let Some(a) = self.actors.get_mut(&to) else { return };
                for (axis, speed) in speed.into_iter().enumerate() {
                    if let Some(speed) = speed {
                        a.vel[axis] = if axis == 0 { speed * toward(left) } else { speed };
                    }
                }
            }
            Command::Set(name, terms) => {
                let value = self.sum(me, motion, terms);
                if let Some(a) = self.actors.get_mut(&me) {
                    a.variables.insert((motion, name.clone()), value);
                }
            }
            Command::Face(facing) => {
                let left = self.facing(me, to, *facing);
                if let Some(a) = self.actors.get_mut(&to) {
                    a.left = left;
                }
            }
            Command::Teleport { to: pos, from, along, moves_me } => {
                let (base, left) = self.origin(me, to, *from, *along);
                let [x, y, z] = self.values(me, pos);
                let goal = [base[0] + x * toward(left), base[1] + y, (base[2] + z).max(0.0)];
                let mover = if *moves_me { me } else { to };
                let reach = self.actors.get(&mover).map_or([0.0; 2], |a| a.reach);
                let spot = self.ground.nearest_free([goal[0], goal[1]], reach);
                if let Some(a) = self.actors.get_mut(&mover) {
                    a.pos = [spot[0], spot[1], goal[2]];
                }
            }
            Command::ForcePlace(place) => {
                let Some(holder) = self.actors.get(&me) else { return };
                let (serial, term_ms) = (holder.run.serial, holder.clip().duration_ms());
                let moved = if place.moves_me { me } else { to };
                if let Some(a) = self.actors.get_mut(&moved) {
                    a.held = Some(Held { by: me, serial, place: place.clone(), ms: 0.0, term_ms });
                }
            }
            Command::Run(who, number) => {
                for other in self.who(me, *who, &[to], None) {
                    self.behave(other, *number, &[other]);
                }
            }
            Command::Order { to: order, command, whom, ms } => {
                let Some(team) = self.actors.get(&me).map(|a| a.team) else { return };
                let heard = |a: &&mut Actor| a.id != me && a.team == team && a.sort() == Sort::Monster && a.alive();
                for a in self.actors.values_mut().filter(heard) {
                    // Only some monsters are meant, by their number, unless it is for all.
                    if *whom > 1 && a.body.index != *whom {
                        continue;
                    }
                    match order {
                        Order::Die => a.hp = 0.0,
                        _ => a.orders.push((*command, *ms)),
                    }
                }
            }
            Command::PickParty(..) => {
                let found = self.who(me, Who::Characters, &[], None);
                let chosen = (!found.is_empty()).then(|| found[self.rng.below(found.len() as u32) as usize]);
                if let Some(a) = self.actors.get_mut(&me) {
                    a.saved.insert(PARTY, chosen.into_iter().collect());
                }
            }
            Command::PickTarget => {
                let found = self.who(me, Who::Enemies, &[], None);
                let chosen = (!found.is_empty()).then(|| found[self.rng.below(found.len() as u32) as usize]);
                if let Some(a) = self.actors.get_mut(&me) {
                    a.target = chosen.or(a.target);
                }
            }
            Command::Status(name, numbers) => {
                self.afflict(Some(me), to, name, numbers);
            }
            Command::Hurt(_) => self.hurt(to, me),
            Command::Shake { .. }
            | Command::Flash(_)
            | Command::Particle(..)
            | Command::Sound(_)
            | Command::Say(_)
            | Command::Tint { .. }
            | Command::Outline(..) => self.show(me, to, command),
            Command::Cosmetic(_) => {}
            _ => self.alter(me, to, command),
        }
    }

    /// Commands that only change something about one actor.
    fn alter(&mut self, me: Id, to: Id, command: &Command) {
        let Some(puller) = self.actors.get(&me).map(|a| a.pos) else { return };
        let Some(a) = self.actors.get_mut(&to) else { return };
        match command {
            Command::Destroy => a.gone = true,
            Command::ChangeAction { deed, file } => {
                if let Some(new) = a.body.extras.get(file).copied() {
                    a.swaps.insert(Motion::from(*deed), new);
                }
            }
            Command::SetFall(speed) => a.fall_speed = Some(-speed),
            Command::Switch { deed, trigger, to } => {
                let motion = deed.map_or(a.motion, |d| a.actual(Motion::from(d)));
                let start = a.body.scripts.get(&motion).and_then(|s| s.triggers.get(*trigger)).map(|t| t.enabled);
                let Some(rule) = a.rules.get_mut(&motion).and_then(|r| r.get_mut(*trigger)) else { return };
                match to {
                    Switch::On => rule.enabled = true,
                    Switch::Off => rule.enabled = false,
                    Switch::Reset => {
                        *rule = Rule { enabled: start.unwrap_or(true), count: 0, fired: false };
                    }
                }
            }
            Command::AttackBoxes(to) => match to {
                Switch::On => a.harmless = false,
                Switch::Off => a.harmless = true,
                // Whoever was hit can be hit again.
                Switch::Reset => {
                    a.harmless = false;
                    a.swing.iter_mut().for_each(|s| s.done.clear());
                }
            },
            Command::ChangeAttack(file) => {
                let found = match file {
                    Some(file) => a.body.other_attacks.get(file).cloned(),
                    None => a.body.attacks.get(&a.motion).cloned(),
                };
                a.swing = found.map(crate::Swing::new);
            }
            Command::SetFrame(frame) => a.set_frame(*frame),
            Command::Cast(ms, behavior) => {
                a.run.cast = Some((*ms, *behavior));
                self.events.push(Event::Show { by: to, show: Show::Casting(*ms) });
            }
            Command::RestoreHp(n, percent) => {
                let gain = if *percent { a.stats.hp_max * n / 100.0 } else { *n };
                a.hp = (a.hp + gain).clamp(0.0, a.stats.hp_max);
            }
            Command::RestoreMp(n, percent) => {
                let gain = if *percent { a.stats.mp_max * n / 100.0 } else { *n };
                a.mp = (a.mp + gain).clamp(0.0, a.stats.mp_max);
            }
            Command::SetHp(n) => a.hp = *n,
            Command::Boost(ms, changes) => {
                // Given again, it starts anew rather than adding up.
                a.boosts.retain(|(_, old)| old != changes);
                a.boosts.push((if *ms > 0.0 { *ms } else { f32::INFINITY }, changes.clone()));
                a.refresh_stats();
            }
            Command::RemoveBoost => {
                a.boosts.clear();
                a.refresh_stats();
            }
            Command::Pull([x, y, ms]) => {
                // Speeds are pixels for each of the original's frames.
                let go = |axis: usize, speed: f32| (puller[axis] - a.pos[axis]).signum() * speed * 60.0;
                a.drift = ([go(0, *x), go(1, *y)], *ms);
            }
            Command::Invincible(on, ms) => a.invincible_ms = length(*on, *ms),
            Command::Hide(on, ms) => a.hidden_ms = length(*on, *ms),
            Command::Grabable(on) => a.grabable = *on,
            Command::SetTeam(team) => a.team = (*team).clamp(0, 255) as u8,
            Command::SetWidth(x, y) => a.reach = [x / 2.0, y / 2.0],
            Command::TurnToTarget(on) => a.turns_to_target = Some(*on),
            _ => {}
        }
    }

    fn show(&mut self, me: Id, to: Id, command: &Command) {
        let pos = self.actors.get(&to).map_or([0.0; 3], |a| a.pos);
        let show = match command {
            Command::Shake { power, ms } => Show::Shake { power: *power, ms: *ms },
            Command::Flash(f) => Show::Flash(*f),
            Command::Particle(file, offset) => {
                let [x, y, z] = self.values(me, offset);
                let left = self.actors.get(&to).is_some_and(|a| a.left);
                let pos = [pos[0] + x * toward(left), pos[1] + y, pos[2] + z];
                Show::Particle { file: file.clone(), pos, left }
            }
            Command::Sound(name) => Show::Sound(name.clone()),
            Command::Say(line) => Show::Say(line.clone()),
            Command::Tint { colour, size, change_ms, life_ms } => {
                Show::Tint { colour: *colour, size: *size, change_ms: *change_ms, life_ms: *life_ms }
            }
            Command::Outline(on, colour) => Show::Outline(on.then_some(*colour)),
            _ => return,
        };
        self.events.push(Event::Show { by: to, show });
    }

    fn facing(&mut self, me: Id, to: Id, facing: Facing) -> bool {
        let left = |id: Id| self.actors.get(&id).is_some_and(|a| a.left);
        match facing {
            Facing::Left => true,
            Facing::Right => false,
            Facing::Random => self.rng.below(2) == 0,
            Facing::ToTarget => {
                let x = |id: Id| self.actors.get(&id).map(|a| a.pos[0]);
                match (self.target_of(to).and_then(x), x(to)) {
                    (Some(target), Some(own)) => target < own,
                    _ => left(to),
                }
            }
            Facing::Reverse => !left(to),
            Facing::Mine => left(me),
            Facing::OppositeMine => !left(me),
        }
    }

    /// Make someone do something, as `[set action]` and endings of scripts ask.
    pub(crate) fn perform(&mut self, id: Id, deed: Deed, force: Option<[f32; 2]>, by: Id) {
        let forward = self.actors.get(&by).map_or(1.0, |a| toward(a.left));
        let Some(a) = self.actors.get_mut(&id) else { return };
        if !a.alive() || a.gone {
            return;
        }
        a.held = None;
        if a.sort() == Sort::Object {
            match deed {
                Deed::Custom(n) => a.begin_custom(n),
                Deed::Die => a.gone = true,
                _ => a.set(State::Stand, Motion::Waiting),
            }
            return;
        }
        match deed {
            Deed::Move | Deed::Stand | Deed::Default | Deed::Guard => a.stand(),
            Deed::Damage(n) => {
                let stun = hit_stun_ms(a.stats.hit_recovery, 1.0);
                a.flinch(stun, force.map_or(0.0, |f| f[0]) * forward, n.saturating_sub(1));
            }
            Deed::Down | Deed::Overturn => {
                let [push, lift] = force.unwrap_or([50.0, 150.0]);
                a.throw(push * forward, lift);
            }
            Deed::Sit => a.set(State::GetUp, Motion::Sit),
            Deed::Die => {
                a.hp = 0.0;
            }
            // Whoever grabs lets go within its own script; this is for when it is interrupted.
            Deed::Hold => a.flinch(3000.0, 0.0, 0),
            Deed::Attack(n) => a.begin_attack(n),
            Deed::Custom(n) => a.begin_custom(n),
        }
    }

    fn spawn(&mut self, me: Id, to: Id, s: &Spawn, sort: Sort) {
        let motion = self.actors.get(&me).map_or(Motion::Waiting, |a| a.motion);
        let (base, left) = self.origin(me, to, s.from, s.along);
        let index = self.value(me, motion, &s.index) as i32;
        let [x, y, z] = self.values(me, &s.pos);
        // Monsters land on the ground unless the script asks for the height as well.
        let floor = if sort == Sort::Monster && !s.above_ground { 0.0 } else { base[2] };
        let mut pos = [base[0] + x * toward(left), base[1] + y, (floor + z).max(0.0)];
        let left = s.facing.map_or(left, |f| self.facing(me, to, f));
        let more = self.value(me, motion, &s.level);
        let Some((maker, subject)) = self.actors.get(&me).zip(self.actors.get(&to)) else { return };
        let level = match sort {
            // Characters' levels say nothing about how strong a monster should be.
            Sort::Monster if subject.sort() == Sort::Player => more,
            Sort::Monster => subject.stats.level as f32 + more,
            _ => maker.stats.level as f32,
        };
        let team = match s.team {
            Some(team) => team.clamp(0, 255) as u8,
            None if s.subject_team => subject.team,
            None => maker.team,
        };
        let mut ms = 0.0;
        if let Some(warning) = &s.warning {
            let [x, y, delay, size] = self.values(me, warning);
            (pos[0], pos[1]) = (pos[0] + x * toward(left), pos[1] + y);
            ms = delay;
            let at = [pos[0], pos[1], 0.0];
            self.events.push(Event::Show { by: me, show: Show::Warning { at, size, ms } });
        }
        let vel = match &s.jump_out {
            Some((speed, turn)) => {
                let [x, y, z] = self.values(me, speed);
                let left = turn.map_or(left, |f| self.facing(me, to, f));
                [x * toward(left), y, z]
            }
            None => [0.0; 3],
        };
        let arrival = Arrival {
            ms,
            sort,
            index,
            level: level.max(1.0) as u32,
            team,
            pos,
            left,
            vel,
            path: None,
            life_ms: s.life_ms,
            by: Some(me),
            shot: None,
            skill_level: 0.0,
            given: None,
        };
        match &s.particle {
            Some(file) => self.throw_out(file, arrival),
            None => self.arrivals.push(arrival),
        }
    }

    /// Send out the objects of a particle file, all at once or one after another.
    pub(crate) fn throw_out(&mut self, file: &str, first: Arrival) {
        let Some(library) = self.library.clone() else { return };
        let Ok(path) = library.particle(file) else { return };
        let by_time = path.rate.map(|rate| rate * path.source_ms / 1000.0).filter(|n| *n >= 1.0);
        let count = if path.max > 0 { path.max } else { by_time.unwrap_or(1.0) as u32 };
        for i in 0..count.min(100) {
            let thrown = match path.things.len() {
                0 => None,
                n if path.in_order => path.things.get(i as usize % n),
                n => path.things.get(self.rng.below(n as u32) as usize),
            };
            let index = match thrown {
                _ if first.index > 0 => first.index,
                Some(Thrown::Object(index)) => *index,
                _ => continue,
            };
            let off = scatter(&path, &mut self.rng);
            let pos =
                [first.pos[0] + off[0] * toward(first.left), first.pos[1] + off[1], (first.pos[2] + off[2]).max(0.0)];
            let wait = path.rate.filter(|r| *r > 0.0).map_or(0.0, |rate| i as f32 * 1000.0 / rate);
            self.arrivals.push(Arrival { ms: first.ms + wait, index, pos, path: Some(path.clone()), ..first.clone() });
        }
    }

    /// Put in what is due.
    pub(crate) fn welcome(&mut self, dt_ms: f32) {
        let Some(library) = self.library.clone() else { return self.arrivals.clear() };
        for mut arrival in std::mem::take(&mut self.arrivals) {
            arrival.ms -= dt_ms;
            if arrival.ms > 0.0 {
                self.arrivals.push(arrival);
                continue;
            }
            // Some fighters go without what their skills would leave behind.
            let maker = arrival.by.and_then(|by| self.actors.get(&by)).and_then(|a| a.body.role.as_ref());
            if arrival.sort == Sort::Object && maker.is_some_and(|r| r.who.withholds.contains(&arrival.index)) {
                continue;
            }
            let body = match arrival.sort {
                Sort::Monster => library.monster(arrival.index, arrival.level, self.difficulty),
                Sort::Player => library.fighter(arrival.index, Some(arrival.level), self.difficulty),
                Sort::Object => library.object(arrival.index, arrival.level),
            };
            let body = match body {
                Ok(body) => body,
                Err(e) => {
                    eprintln!("{e:#}");
                    continue;
                }
            };
            if self.actors.len() > 400 {
                continue;
            }
            let id = self.fresh_id();
            let mut pos = arrival.pos;
            if arrival.sort != Sort::Object {
                let spot = self.ground.nearest_free([pos[0], pos[1]], body.reach);
                pos = [spot[0], spot[1], pos[2]];
            }
            let mut a = Actor::new(id, arrival.team, body, pos);
            (a.left, a.vel, a.life_ms, a.master) = (arrival.left, arrival.vel, arrival.life_ms, arrival.by);
            a.flight = arrival.path.map(|path| Flight::new(path, arrival.left, &mut self.rng));
            a.piercing = a.body.object.as_ref().map_or(0.0, |o| o.piercing);
            if let Some((aim, kit)) = &arrival.shot {
                a.flight.iter_mut().for_each(|f| f.bend(*aim));
                a.piercing = kit.gun.piercing;
                a.hit_sound = Some(kit.gun.hit_sound.clone());
            }
            if let Some(maker) = arrival.by.and_then(|by| self.actors.get(&by)) {
                a.target = maker.target;
                if arrival.sort == Sort::Monster && maker.sort() == Sort::Player {
                    let [physical, magical, health, mana] =
                        library.tables.summoned.map(|each| each as f32 * maker.stats.intelligence);
                    let by_wit = [0.0, 0.0, 0.0, 0.0, health, mana, physical, 0.0, magical, 0.0];
                    let by_skill = a.body.skill_rise.map(|each| each * arrival.skill_level);
                    a.raised = std::array::from_fn(|i| by_wit[i] + by_skill[i]);
                    a.refresh_stats();
                    (a.hp, a.mp) = (a.stats.hp_max, a.stats.mp_max);
                }
                if arrival.sort == Sort::Object {
                    // It hits as hard as its maker, and lasts as long as its own script says.
                    let hp_max = a.stats.hp_max;
                    a.stats = crate::Stats { hp_max, move_speed: 1000.0, attack_speed: 1000.0, ..maker.stats.clone() };
                    a.weapon_hit.clone_from(&maker.weapon_hit);
                    // What Pan Revolver and the like add to the gun's piercing.
                    if arrival.shot.is_some() {
                        a.piercing += maker.stats.gun_piercing;
                    }
                    // Things out of the bag, which neither a skill nor a gun sends off.
                    if let Some(swing) = a.swing.as_mut().filter(|_| arrival.given.is_none() && arrival.shot.is_none())
                    {
                        swing.boost.rate *= 1.0 + maker.stats.throw_attack * 0.01;
                    }
                }
            }
            if let Some(team) = a.body.object.as_ref().and_then(|o| o.team).filter(|_| arrival.by.is_none()) {
                a.team = team.clamp(0, 255) as u8;
            }
            a.given = arrival.given;
            self.add(a);
            self.events.push(Event::Arrived { id });
            self.object_sound(id, "after object create");
            if let Some(by) = arrival.by {
                self.happens(by, Happening::ChildCreated, Some(id));
            }
        }
    }

    /// Keep everyone who is held where their holder wants them.
    pub(crate) fn hold(&mut self, dt_ms: f32) {
        let held: Vec<Id> = self.actors.values().filter(|a| a.held.is_some()).map(|a| a.id).collect();
        for id in held {
            let Some(mut hold) = self.actors.get_mut(&id).and_then(|a| a.held.take()) else { continue };
            if self.serial(hold.by) != Some(hold.serial) {
                continue;
            }
            let (base, left) = self.origin(hold.by, id, hold.place.base, hold.place.along);
            hold.ms += dt_ms;
            let t = (hold.ms / hold.term_ms.max(1.0)).min(1.0);
            let t = if hold.place.easing { 1.0 - (1.0 - t) * (1.0 - t) } else { t };
            let Some(a) = self.actors.get_mut(&id) else { continue };
            let mut goal = a.pos;
            for axis in 0..3 {
                let Some(from) = hold.place.from[axis] else { continue };
                let off = hold.place.to[axis].map_or(from, |to| from + (to - from) * t);
                goal[axis] = base[axis] + if axis == 0 { off * toward(left) } else { off };
            }
            let free = self.ground.fits([goal[0], goal[1]], a.reach, true);
            let stuck = !self.ground.fits([a.pos[0], a.pos[1]], a.reach, true);
            let closer = if stuck {
                let safe = self.ground.nearest_free([a.pos[0], a.pos[1]], a.reach);
                (goal[0] - safe[0]).hypot(goal[1] - safe[1]) < (a.pos[0] - safe[0]).hypot(a.pos[1] - safe[1])
            } else {
                false
            };
            if free || closer {
                (a.pos[0], a.pos[1]) = (goal[0], goal[1]);
            }
            a.pos[2] = goal[2].max(0.0);
            a.vel = [0.0; 3];
            a.held = Some(hold);
        }
    }
}

fn length(on: bool, ms: f32) -> f32 {
    match on {
        true if ms > 0.0 => ms,
        true => f32::INFINITY,
        false => 0.0,
    }
}

pub(crate) fn apart(a: &Actor, b: &Actor) -> f32 {
    (a.pos[0] - b.pos[0]).hypot(a.pos[1] - b.pos[1])
}

fn is_kind(a: &Actor, kind: Kind) -> bool {
    match kind {
        Kind::Object => a.sort() == Sort::Object,
        Kind::Monster => a.sort() == Sort::Monster,
        Kind::Active => a.sort() != Sort::Object,
        Kind::Character => a.sort() == Sort::Player,
        Kind::Companion => a.body.role.is_some(),
        Kind::Trap => false,
        Kind::Collision => a.body.object.as_ref().is_some_and(|o| o.pass == dfo_data::Pass::Nobody),
        Kind::Breakable => a.body.object.as_ref().is_some_and(|o| o.breakable),
    }
}

fn on_side(me: &Actor, a: &Actor, side: Side) -> bool {
    match side {
        Side::Mine => a.team == me.team,
        Side::Enemy => a.team != me.team,
        Side::Characters => a.team == CHARACTERS,
        Side::Monsters => a.team == MONSTERS,
    }
}
