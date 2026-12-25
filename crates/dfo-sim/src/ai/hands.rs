//! The hands of a fighter that the computer plays. Its trees choose a script of keys; pressing them does the rest, as
//! it does for a player. The format is explained in the original's own notes (`docs/PARITY.md`, "Fighters").

use super::{Mind, Moment, SHY_MS, THERE, View};
use crate::{
    actor::{Actor, Control, Id, Press, State},
    body::{Habits, Sort},
    commands::{Strokes, Trigger},
    fighters::Role,
    room::{Event, Room, Show},
    rules::Rng,
    script::{Arrival, NO_SIDE},
};
use dfo_data::{Cue, Key, KeyStep, Until, Value};
use std::{
    collections::{HashMap, VecDeque},
    sync::Arc,
};

/// Two presses of the same direction this close together make one run.
const DOUBLE_MS: f32 = 400.0;
/// A step that waits for something other than time gives up after this long.
const PATIENCE_MS: f32 = 3000.0;
/// Nobody says more than one thing in this time, nor something about standing about more often than in the other.
/// Both are guesses.
const BREATH_MS: f32 = 3000.0;
const IDLE_MS: f32 = 8000.0;
/// From how far a shot is seen coming, how fast it has to be, how far off its line is out of its way, how far one steps
/// aside and how long nothing else counts then. All ours.
const SHOT_SEEN: f32 = 350.0;
const SHOT_SPEED: f32 = 100.0;
const SHOT_WIDTH: f32 = 25.0;
const SIDESTEP: f32 = 45.0;
/// How long they stay aside once it has flown past.
const DODGE_MS: f32 = 100.0;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Finger {
    On(Press),
    Way(i8, i8),
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Hands {
    /// Which script is being played, and what is left of it.
    script: Option<u8>,
    steps: VecDeque<KeyStep>,
    wait: Option<(Until, f32)>,
    down: Vec<(Finger, f32)>,
    /// Blows of a combo it still wants to reach.
    combo: Option<u8>,
    strokes: Strokes,
    /// The last direction to either side, and how long ago.
    tapped: Option<(i8, f32)>,
    runs: bool,
    rests: HashMap<u8, f32>,
    item_rest: [f32; 6],
    items_used: [u32; 6],
    greeted: bool,
    /// The skill it was doing a moment ago.
    doing: Option<u16>,
    breath_ms: f32,
    idle_ms: f32,
}

/// What keys do besides moving the fighter.
enum Deed {
    Item(u8),
    Make(KeyStep),
}

impl Hands {
    pub(super) fn playing(&self) -> bool {
        self.wait.is_some() || !self.steps.is_empty()
    }

    pub(super) fn stop(&mut self) {
        self.steps.clear();
        self.down.clear();
        (self.wait, self.combo, self.script, self.runs) = (None, None, None, false);
    }

    pub(super) fn script(&self) -> Option<u8> {
        self.script
    }

    pub(super) fn rests(&self, script: usize) -> bool {
        u8::try_from(script).is_ok_and(|n| self.rests.contains_key(&n))
    }

    /// Whether what is on a key from 1 to 6 has to rest or is used up.
    pub(super) fn item_rests(&self, role: &Role, key: u8) -> bool {
        let at = usize::from(key.clamp(1, 6)) - 1;
        let left = role.items.get(at).and_then(Option::as_ref).map_or(0, |(_, n)| n.saturating_sub(self.items_used[at]));
        self.item_rest[at] > 0.0 || left == 0
    }

    fn pass(&mut self, dt_ms: f32) {
        self.strokes.pass(dt_ms);
        self.down.iter_mut().for_each(|(_, left)| *left -= dt_ms);
        self.down.retain(|(_, left)| *left > 0.0);
        self.rests.values_mut().for_each(|left| *left -= dt_ms);
        self.rests.retain(|_, left| *left > 0.0);
        self.item_rest.iter_mut().for_each(|left| *left = (*left - dt_ms).max(0.0));
        self.tapped.iter_mut().for_each(|(_, ago)| *ago += dt_ms);
        self.wait.iter_mut().for_each(|(_, ms)| *ms += dt_ms);
        (self.breath_ms, self.idle_ms) = (self.breath_ms - dt_ms, self.idle_ms - dt_ms);
    }

    fn begin(&mut self, n: u8, steps: &[KeyStep], rest_ms: f32) {
        self.stop();
        self.script = Some(n);
        self.steps = steps.iter().cloned().collect();
        if rest_ms > 0.0 {
            self.rests.insert(n, rest_ms);
        }
    }

    /// Whether the next step may begin; `None` if it has to wait.
    fn ready(&self, me: &Actor, target: Option<&Actor>, rng: &mut Rng) -> Option<bool> {
        let Some((until, ms)) = self.wait else { return Some(true) };
        let gap = target.map(|t| (t.pos[0] - me.pos[0]).hypot(t.pos[1] - me.pos[1]));
        let met = match until {
            Until::Time(wanted) => return (ms >= wanted).then_some(true),
            Until::Now => return Some(true),
            Until::Chance(n, of) => return Some(rng.between(0.0, of.max(1.0)) < n),
            Until::Far(n) => gap.is_none_or(|gap| gap >= n),
            Until::Near(n) => gap.is_some_and(|gap| gap <= n),
            Until::High(n) => me.pos[2] >= n,
            Until::Frame(n) => me.frame >= n as usize,
        };
        if met { Some(true) } else { (ms >= PATIENCE_MS).then_some(false) }
    }

    fn press(&mut self, key: &Key, ms: f32, me: &Actor, target: Option<&Actor>, role: &Role) -> (Option<Press>, Option<Deed>) {
        let ahead: i8 = if me.left { -1 } else { 1 };
        let quick = |n: u8| role.who.quick.get(usize::from(n)).map(|(skill, _)| Press::Skill(*skill));
        let typed = |hands: &mut Self, trigger| {
            let known = me.skills.values().filter(|l| l.info.active).map(|l| (l.skill, l.info.command.as_slice()));
            let skills = hands.strokes.skills(known, trigger, me.left);
            skills.inspect(|_| hands.strokes.clear()).map(|skills| Press::Typed { skills, key: trigger })
        };
        let press = match key {
            Key::Nothing => None,
            Key::Attack => typed(self, Trigger::Attack).or(Some(Press::Attack)),
            Key::Jump => typed(self, Trigger::Jump).or(Some(Press::Jump)),
            Key::Skill => typed(self, Trigger::Skill),
            Key::Buff => typed(self, Trigger::Buff),
            Key::Quick(n) => quick(*n),
            Key::Direct(skill) => Some(Press::Skill(*skill)),
            Key::Item(n) => return (None, Some(Deed::Item(*n))),
            Key::Combo(blows) => {
                self.combo = Some(*blows);
                None
            }
            Key::Up | Key::Down | Key::Left | Key::Right | Key::Forward | Key::Backward | Key::Target { .. } => {
                let way = match key {
                    Key::Up => (0, -1),
                    Key::Down => (0, 1),
                    Key::Left => (-1, 0),
                    Key::Right => (1, 0),
                    Key::Forward => (ahead, 0),
                    Key::Target { away, x, y } => {
                        let off = target.map_or([0.0; 2], |t| [t.pos[0] - me.pos[0], t.pos[1] - me.pos[1]]);
                        let sign = |on: bool, off: f32, still: f32| match on && off.abs() > still {
                            true if *away => -off.signum() as i8,
                            true => off.signum() as i8,
                            false => 0,
                        };
                        (sign(*x, off[0], 0.0), sign(*y, off[1], THERE))
                    }
                    _ => (-ahead, 0),
                };
                self.go(way, ms, me.left);
                None
            }
        };
        if let Some(press) = press {
            self.down.push((Finger::On(press), ms.max(1.0)));
        }
        (press, None)
    }

    fn go(&mut self, (x, y): (i8, i8), ms: f32, left: bool) {
        // Another direction takes the place of the one before.
        self.down.retain(|(finger, _)| !matches!(finger, Finger::Way(..)));
        if x != 0 {
            self.runs = self.tapped.is_some_and(|(before, ago)| before == x && ago <= DOUBLE_MS);
            self.tapped = Some((x, 0.0));
        }
        self.strokes.hold(0, 0, left);
        self.strokes.hold(x, y, left);
        self.down.push((Finger::Way(x, y), ms.max(1.0)));
    }

    /// The keys of this tick.
    fn play(&mut self, me: &Actor, target: Option<&Actor>, role: &Role, rng: &mut Rng) -> (Control, Vec<Deed>) {
        let (mut presses, mut deeds) = (Vec::new(), Vec::new());
        // Some steps take no time at all, and a script may repeat them.
        for _ in 0..200 {
            match self.ready(me, target, rng) {
                None => break,
                Some(false) => {
                    self.stop();
                    break;
                }
                Some(true) => (self.wait, self.combo) = (None, None),
            }
            let Some(step) = self.steps.pop_front() else {
                self.stop();
                break;
            };
            match step {
                // Some skills are for those who are being hit.
                KeyStep::Press { checks: true, ref key, .. } if interrupted(me) && !answers(me, role, key) => {
                    self.stop();
                    break;
                }
                KeyStep::Press { key, ms, until, .. } => {
                    let (press, deed) = self.press(&key, ms, me, target, role);
                    presses.extend(press);
                    deeds.extend(deed);
                    self.wait = Some((until, 0.0));
                }
                KeyStep::Repeat(0, _) => {}
                KeyStep::Repeat(n, body) => {
                    self.steps.push_front(KeyStep::Repeat(n - 1, body.clone()));
                    body.into_iter().rev().for_each(|step| self.steps.push_front(step));
                }
                KeyStep::Choose(ways) => {
                    let mut pick = rng.between(0.0, ways.iter().map(|(weight, _)| weight).sum());
                    let way = ways.into_iter().find(|(weight, _)| {
                        pick -= weight;
                        pick <= 0.0
                    });
                    way.into_iter().flat_map(|(_, steps)| steps).rev().for_each(|step| self.steps.push_front(step));
                }
                KeyStep::Exit => {
                    self.stop();
                    break;
                }
                make @ KeyStep::Make { .. } => deeds.push(Deed::Make(make)),
            }
        }
        // Enough blows, if it knows as many.
        if self.combo.is_some_and(|n| matches!(me.state, State::Attack(blow) if blow + 1 >= n)) {
            self.combo = None;
        }
        let on = |(finger, _): &(Finger, f32)| if let Finger::On(press) = finger { Some(*press) } else { None };
        let way = self.down.iter().find_map(|(f, _)| if let Finger::Way(x, y) = f { Some((*x, *y)) } else { None });
        let (x, y) = way.unwrap_or_default();
        if way.is_none() {
            self.strokes.hold(0, 0, me.left);
        }
        let mut held: Vec<Press> = self.down.iter().filter_map(on).collect();
        held.extend(self.combo.map(|_| Press::Attack));
        (Control { x, y, run: self.runs && x != 0, presses, held, backwards: false }, deeds)
    }
}

/// Whether this key is a skill that it can use even so.
fn answers(me: &Actor, role: &Role, key: &Key) -> bool {
    let skill = match key {
        Key::Direct(skill) => Some(*skill),
        Key::Quick(n) => role.who.quick.get(usize::from(*n)).map(|(skill, _)| *skill),
        _ => None,
    };
    skill.and_then(|s| me.skills.get(&s)).is_some_and(|l| me.opens(l))
}

/// Somebody else decides what it does just now.
fn interrupted(me: &Actor) -> bool {
    matches!(me.state, State::Flinch | State::Thrown | State::Lying | State::GetUp | State::Bound | State::Dead)
        || me.held.is_some()
}

fn roll(value: &Value, rng: &mut Rng) -> f32 {
    match value {
        Value::Number(n) => *n,
        Value::Between(a, b) => rng.between(*a, *b),
        Value::OneOf(all) => all.get(rng.below(all.len().max(1) as u32) as usize).copied().unwrap_or(0.0),
        Value::Variable(_) | Value::Now => 0.0,
    }
}

impl Room {
    /// One of its lines for this moment, perhaps.
    pub(crate) fn speak(&mut self, id: Id, mind: &mut Mind, now: impl Fn(Cue) -> bool) {
        let Some(role) = self.actors.get(&id).and_then(|a| a.body.role.clone()) else { return };
        if mind.hands.breath_ms > 0.0 {
            return;
        }
        let lines = role.who.lines.iter().filter(|l| now(l.cue));
        if let Some(line) = lines.into_iter().find(|l| self.rng.percent(l.chance)) {
            mind.hands.breath_ms = BREATH_MS;
            self.events.push(Event::Show { by: id, show: Show::Say(line.text.clone()) });
        }
    }

    /// Its last words, whatever it said before.
    pub(crate) fn speak_last(&mut self, id: Id, cue: Cue) {
        self.speak(id, &mut Mind::default(), |c| c == cue);
    }

    pub(super) fn play_one(&mut self, id: Id, mind: &mut Mind, role: &Arc<Role>, thinks: bool, dt_ms: f32) {
        mind.hands.pass(dt_ms);
        if !std::mem::replace(&mut mind.hands.greeted, true) {
            self.speak(id, mind, |c| c == Cue::Appear);
        }
        let doing = if let State::Skill(skill, _) = self.actors[&id].state { Some(skill) } else { None };
        if std::mem::replace(&mut mind.hands.doing, doing) != doing && doing.is_some() {
            self.answer_by_keys(id, mind, Moment::Casting, doing);
        }
        let me = &self.actors[&id];
        let target = me.target.and_then(|t| self.actors.get(&t));
        if mind.hands.playing() {
            let (control, deeds) = mind.hands.play(me, target, role, &mut self.rng);
            if let Some(me) = self.actors.get_mut(&id) {
                me.control = control;
            }
            deeds.into_iter().for_each(|deed| self.do_deed(id, mind, role, deed));
            return;
        }
        let body = me.body.clone();
        let (Some(habits), true) = (&body.habits, me.can_act()) else {
            self.actors.get_mut(&id).expect("looked up above").control = Control::default();
            return;
        };
        if thinks {
            self.decide(id, mind, role, habits);
            if mind.hands.playing() {
                return;
            }
            if mind.hands.idle_ms <= 0.0 {
                mind.hands.idle_ms = IDLE_MS;
                self.speak(id, mind, |c| c == Cue::Stand);
            }
        }
        if let Some(ms) = self.dodge(id, mind, role) {
            mind.move_ms = ms;
        }
        let me = &self.actors[&id];
        if mind.move_ms <= 0.0 {
            mind.move_ms = habits.move_think_ms.max(16.0);
            let v = View { me, target: me.target.and_then(|t| self.actors.get(&t)), all: &self.actors };
            if let Some(goal) = mind.goal(&v, habits, &self.ground, &mut self.rng) {
                mind.path = self.way_for(me, goal);
            }
        }
        let control = mind.walk(me);
        self.actors.get_mut(&id).expect("looked up above").control = control;
    }

    /// Step out of the way of a shot that comes along its line, as often as its `[far attack reaction rate]` says.
    /// The notes call that how it answers attacks from afar; that this means getting out of the way is ours. How long
    /// it had better stay there comes back.
    fn dodge(&mut self, id: Id, mind: &mut Mind, role: &Role) -> Option<f32> {
        let me = &self.actors[&id];
        mind.shots.retain(|shot| self.actors.contains_key(shot));
        let coming = |a: &&Actor| {
            let gap = me.pos[0] - a.pos[0];
            let near = gap.abs() < SHOT_SEEN && (me.pos[1] - a.pos[1]).abs() < SHOT_WIDTH;
            let foe = a.sort() == Sort::Object && a.team != me.team && a.team != NO_SIDE && a.swing.is_some();
            foe && near && a.vel[0].abs() > SHOT_SPEED && a.vel[0] * gap > 0.0 && !mind.shots.contains(&a.id)
        };
        let shot = self.actors.values().find(coming)?;
        let (depth, ms) = (shot.pos[1], (me.pos[0] - shot.pos[0]) / shot.vel[0] * 1000.0 + DODGE_MS);
        mind.shots.push(shot.id);
        if !self.rng.percent(role.who.wary) {
            return None;
        }
        let me = &self.actors[&id];
        let away = if me.pos[1] < depth { -1.0 } else { 1.0 };
        let ways = [away, -away].map(|way| [me.pos[0], me.pos[1] + way * SIDESTEP]);
        let way = ways.into_iter().find(|spot| self.ground.fits(*spot, me.reach, false))?;
        mind.run = false;
        mind.path = vec![way];
        Some(ms)
    }

    /// Ask its trees what to do next: press keys, or go somewhere.
    fn decide(&mut self, id: Id, mind: &mut Mind, role: &Arc<Role>, habits: &Habits) {
        mind.think_ms = habits.think_ms.max(16.0);
        let Some(minds) = &habits.minds else { return };
        let me = &self.actors[&id];
        let v = View { me, target: me.target.and_then(|t| self.actors.get(&t)), all: &self.actors };
        let keys = mind.answer(&minds.action.nodes, &v, Moment::Thinking, &mut self.rng);
        if let Some(n) = keys.filter(|n| *n >= 0.0 && me.age_ms > SHY_MS)
            && self.press_keys(id, mind, role, n as u8)
        {
            return;
        }
        let me = &self.actors[&id];
        let v = View { me, target: me.target.and_then(|t| self.actors.get(&t)), all: &self.actors };
        mind.run = mind.answer(&minds.movement.nodes, &v, Moment::Thinking, &mut self.rng) == Some(1.0);
        (mind.friend, mind.fellow, mind.object, mind.bound) = (None, None, None, None);
        let plan = mind.answer(&minds.destination.nodes, &v, Moment::Thinking, &mut self.rng);
        if let Some(plan) = plan.filter(|p| (0.0..14.0).contains(p)) {
            mind.choose_plan(plan as u8, habits, &mut self.rng);
        }
        self.hasten(id, mind);
    }

    fn hasten(&mut self, id: Id, mind: &mut Mind) {
        let Some(me) = self.actors.get_mut(&id) else { return };
        for (skill, share) in mind.hasten.drain(..) {
            me.cooldowns.iter_mut().filter(|(s, _)| *s == skill).for_each(|(_, left)| *left *= share);
        }
    }

    /// Begin a script of keys, unless it has to rest.
    fn press_keys(&mut self, id: Id, mind: &mut Mind, role: &Role, n: u8) -> bool {
        let Some(keys) = role.who.keys.get(usize::from(n)).filter(|k| !k.steps.is_empty()) else { return false };
        if mind.hands.rests(n.into()) {
            return false;
        }
        mind.path.clear();
        mind.hands.begin(n, &keys.steps, keys.rest_ms);
        self.speak(id, mind, |c| c == Cue::Keys(Some(n)) || c == Cue::Keys(None));
        true
    }

    /// Something hit it, it hit someone or it began a skill; `with` is the skill it did that with.
    pub(super) fn answer_by_keys(&mut self, id: Id, mind: &mut Mind, moment: Moment, with: Option<u16>) {
        let Some(me) = self.actors.get(&id).filter(|a| a.alive()) else { return };
        let body = me.body.clone();
        let (Some(role), Some(habits)) = (&body.role, &body.habits) else { return };
        let script = mind.hands.script();
        match moment {
            Moment::Struck => {
                mind.last_attack = with.unwrap_or(0);
                self.speak(id, mind, |c| c == Cue::Strike(None) || script.is_some() && c == Cue::Strike(script));
            }
            Moment::Casting => mind.last_attack = with.unwrap_or(0),
            _ => self.speak(id, mind, |c| c == Cue::Hurt),
        }
        let Some(minds) = &habits.minds else { return };
        let me = &self.actors[&id];
        let v = View { me, target: me.target.and_then(|t| self.actors.get(&t)), all: &self.actors };
        let answer = mind.answer(&minds.event.nodes, &v, moment, &mut self.rng).filter(|n| *n >= 0.0);
        // A blow with many hits begins what follows it only once.
        if let Some(n) = answer.map(|n| n as u8).filter(|n| script != Some(*n)) {
            self.press_keys(id, mind, role, n);
        }
        self.hasten(id, mind);
    }

    fn do_deed(&mut self, id: Id, mind: &mut Mind, role: &Role, deed: Deed) {
        match deed {
            Deed::Item(n) => {
                let at = usize::from(n).min(5);
                let Some(Some((item, _))) = role.items.get(at) else { return };
                if !mind.hands.item_rests(role, n + 1) && self.use_item(id, &item.effects) {
                    mind.hands.items_used[at] += 1;
                    mind.hands.item_rest[at] = item.cooldown_ms;
                }
            }
            Deed::Make(KeyStep::Make { monster, index, level, pos, from_me, turned, particle }) => {
                let off = pos.each_ref().map(|v| roll(v, &mut self.rng));
                let Some(me) = self.actors.get(&id) else { return };
                let base = if from_me { me.pos } else { [0.0; 3] };
                let ahead = if from_me { me.forward() } else { 1.0 };
                let sort = if monster { Sort::Monster } else { Sort::Object };
                let first = Arrival {
                    level: if level > 0 { level as u32 } else { me.stats.level },
                    pos: [base[0] + off[0] * ahead, base[1] + off[1], base[2] + off[2]],
                    left: me.left && (turned || from_me),
                    ..Arrival::of(me, sort, index)
                };
                match particle {
                    Some(file) => self.throw_out(&file, first),
                    None => self.arrivals.push(first),
                }
            }
            Deed::Make(_) => {}
        }
    }
}
