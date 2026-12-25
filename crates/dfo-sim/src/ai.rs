//! How monsters decide what to do. Newer ones answer the questions of their
//! `.ai` trees; older ones pick an attack by weight whose area holds the target.
//! The timing and the kinds of movement are the original's (`docs/PARITY.md`).

pub(crate) mod hands;

use self::hands::Hands;
use crate::{
    actor::{Actor, Control, Id, State},
    body::{Habits, Motion, Sort},
    room::{Event, Ground, Room, Show},
    rules::Rng,
    script::{CHARACTERS, NO_SIDE, apart, state_number},
    status::Status,
};
use dfo_data::{Amount, Ask, Compare, Kind, Looks, Node, Side};
use std::collections::BTreeMap;

/// It holds its attacks for this long after it appears.
const SHY_MS: f32 = 2000.0;
/// Close enough to where it wants to be.
const THERE: f32 = 5.0;
const FLEE: f32 = 400.0;

/// When a tree is asked something.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Moment {
    Thinking,
    Hit,
    Struck,
    /// It has just begun a skill (fighters only).
    Casting,
}

#[derive(Debug, Clone, Default)]
pub struct Mind {
    think_ms: f32,
    move_ms: f32,
    obey_ms: f32,
    /// Older monsters wait this long between attacks.
    attack_ms: f32,
    wander_ms: f32,
    /// For now it ignores its movement plan and does this instead.
    strays: Option<u8>,
    /// Number of the way it moves; see `goal`.
    plan: u8,
    run: bool,
    path: Vec<[f32; 2]>,
    /// Which way it is running away, until it gets there.
    flees_left: Option<bool>,
    /// Where around its target it wants to stand.
    range: [f32; 2],
    range_ms: f32,
    friend: Option<i32>,
    /// The same among the fighters the computer plays (0 is whoever it belongs to), and among things.
    fellow: Option<i32>,
    object: Option<i32>,
    /// How far around whom it follows it moves: front, back, up, down.
    bound: Option<[f32; 4]>,
    /// Whom questions about its party mean.
    member: Option<Id>,
    /// Skills whose rest a tree has just cut to this share.
    hasten: Vec<(u16, f32)>,
    last: f32,
    /// An attack of a monster, or a skill of a fighter.
    last_attack: u16,
    /// It has seen a target before.
    noticed: bool,
    /// Its health when a tree last asked how much it lost.
    hp_seen: Option<f32>,
    /// Only for fighters that press keys.
    hands: Hands,
    /// Shots it has seen coming, whether it got out of their way or not.
    shots: Vec<Id>,
}

/// What it can see of the room.
struct View<'a> {
    me: &'a Actor,
    target: Option<&'a Actor>,
    all: &'a BTreeMap<Id, Actor>,
}

impl Mind {
    pub fn new(rng: &mut Rng) -> Self {
        Self { think_ms: rng.between(0.0, 500.0), move_ms: rng.between(0.0, 500.0), ..Self::default() }
    }

    fn answer(&mut self, nodes: &[Node], v: &View, moment: Moment, rng: &mut Rng) -> Option<f32> {
        for node in nodes {
            match node {
                Node::Answer(n) => return Some(*n),
                Node::Keys(_) => {}
                Node::Ask { ask, yes, no, after } => {
                    let branch = if self.ask(ask, v, moment, rng) { yes } else { no };
                    if let Some(found) = self.answer(branch, v, moment, rng) {
                        return Some(found);
                    }
                    if let Some(found) = self.answer(after, v, moment, rng) {
                        return Some(found);
                    }
                }
            }
        }
        None
    }

    fn ask(&mut self, ask: &Ask, v: &View, moment: Moment, rng: &mut Rng) -> bool {
        let me = v.me;
        let share = |how: &Compare, n: &Amount, now: f32, max: f32| match n {
            Amount::Percent(n) => how.holds(now / max.max(1.0) * 100.0, *n),
            Amount::Points(n) => how.holds(now, *n),
        };
        match ask {
            Ask::Cooling(n) => me.cooldowns.iter().any(|(s, _)| *s == u16::from(*n)),
            Ask::Inside(area) => v.target.is_some_and(|t| inside(me, t, *area)),
            Ask::Around(area) => v.target.is_some_and(|t| around(me, t, *area)),
            Ask::InBox([front, back, up, down, high, low]) => v.target.is_some_and(|t| {
                inside(me, t, [*front, *back, *up, *down]) && (me.pos[2] + low..=me.pos[2] + high).contains(&t.pos[2])
            }),
            Ask::Roll(from, to) => {
                self.last = rng.between(*from, *to);
                true
            }
            Ask::Chance(chance, of) => rng.between(0.0, *of) < *chance,
            Ask::Last(how, n) => how.holds(self.last, *n),
            Ask::TargetDistance(how, n) => v.target.is_some_and(|t| how.holds(apart(me, t), *n)),
            Ask::TargetState(n) => v.target.is_some_and(|t| state_number(t) == *n),
            Ask::MyState(n) => state_number(me) == *n,
            Ask::MyAttack(n) => self.last_attack == u16::from(*n),
            Ask::Struck(yes) => (moment == Moment::Struck) == *yes,
            Ask::Hit(yes) => (moment == Moment::Hit) == *yes,
            Ask::Hp(how, n) => share(how, n, me.hp, me.stats.hp_max),
            Ask::Mp(how, n) => share(how, n, me.mp, me.stats.mp_max),
            Ask::HpFell(percent) => {
                let seen = *self.hp_seen.get_or_insert(me.stats.hp_max);
                let fell = seen - me.hp >= me.stats.hp_max * percent / 100.0;
                if fell {
                    self.hp_seen = Some(me.hp);
                }
                fell
            }
            Ask::Level(from, to) => (*from..=*to).contains(&(me.stats.level as f32)),
            Ask::Command(how, n) => me.orders.iter().any(|(order, _)| how.holds(*order as f32, *n)),
            Ask::Enabled(attack, rule) => {
                let rules = me.rules.get(&me.actual(Motion::Attack(*attack)));
                rules.and_then(|r| r.get(*rule)).is_some_and(|r| r.enabled)
            }
            Ask::Hurt(n) => me.wounds.iter().map(|(_, amount)| amount).sum::<f32>() > *n,
            Ask::Number { area, side, kind, index } => {
                let wanted = |a: &&Actor| {
                    a.id != me.id
                        && a.alive()
                        && inside(me, a, *area)
                        && side.is_none_or(|s| (a.team == me.team) == (s == Side::Mine))
                        && match kind {
                            Some(Kind::Monster) => a.sort() == Sort::Monster,
                            Some(Kind::Character) => a.sort() == Sort::Player,
                            Some(Kind::Object) => a.sort() == Sort::Object,
                            Some(Kind::Companion) => a.body.role.is_some(),
                            Some(_) => false,
                            None => a.sort() != Sort::Object,
                        }
                        && (*index < 0 || a.body.index == *index)
                };
                self.last = v.all.values().filter(wanted).count() as f32;
                true
            }
            Ask::MyStatus(name) => me.suffers(name),
            Ask::TargetStatus(name) => v.target.is_some_and(|t| t.suffers(name)),
            Ask::FaceTarget => v.target.is_some_and(|t| (t.pos[0] < me.pos[0]) == me.left),
            Ask::FollowMonster(index) => {
                self.friend = Some(*index);
                true
            }
            Ask::FollowFighter(index) => {
                self.fellow = Some(*index);
                fellow(v, *index).is_some()
            }
            Ask::FollowObject(index) => {
                self.object = Some(*index);
                true
            }
            Ask::CanUse(skill) => me.skills.get(skill).is_some_and(|l| me.can_pay(l)),
            Ask::SkillOn(skill) => {
                me.buffs.contains_key(skill) || matches!(me.state, State::Skill(now, _) if now == *skill)
            }
            Ask::UsedSkill(skill) => matches!(me.state, State::Skill(now, _) if now == *skill),
            Ask::KeysCooling(name) => {
                let script = me.body.role.as_ref().and_then(|r| r.who.keys_named(name));
                script.is_some_and(|n| self.hands.rests(n))
            }
            Ask::ItemCooling(key) => me.body.role.as_ref().is_none_or(|r| self.hands.item_rests(r, *key)),
            Ask::Member(n) => {
                self.member = member(v, *n);
                true
            }
            Ask::MemberAlive => self.member.and_then(|m| v.all.get(&m)).is_some_and(Actor::alive),
            Ask::MemberHp(how, n) => {
                let member = self.member.and_then(|m| v.all.get(&m)).filter(|m| m.alive());
                member.is_some_and(|m| share(how, n, m.hp, m.stats.hp_max))
            }
            // What skills give others goes by the name of the skill.
            Ask::MemberBuff(_, skill) => {
                let member = self.member.and_then(|m| v.all.get(&m));
                me.skills.get(skill).is_some_and(|l| member.is_some_and(|m| m.named.contains_key(&l.name)))
            }
            Ask::Bound(area) => {
                self.bound = Some(*area);
                true
            }
            Ask::Hasten(skill, share) => {
                self.hasten.push((*skill, *share));
                true
            }
            Ask::Cubes(how, n) => how.holds(crate::fighters::PLENTY as f32, *n),
            Ask::SecondGrowth(how, n) => {
                me.body.role.as_ref().is_some_and(|r| how.holds(r.who.second_growth as f32, *n))
            }
            Ask::Combo(how, n) => how.holds(me.combo.0 as f32, *n),
            Ask::Never => false,
        }
    }

    /// Where its plan leads. The numbers are the original's.
    fn goal(&mut self, v: &View, habits: &Habits, ground: &Ground, rng: &mut Rng) -> Option<[f32; 2]> {
        let at = |a: &Actor| [a.pos[0], a.pos[1]];
        let here = at(v.me);
        // The near side of someone.
        let beside = |a: &Actor, gap: f32| [a.pos[0] + if here[0] < a.pos[0] { -gap } else { gap }, a.pos[1]];
        match self.plan {
            // Straight for the target.
            0 => v.target.map(|t| beside(t, stand_off(v.me, t, habits))),
            1 => v.target.map(|t| beside(t, habits.keep_distance)),
            // Away from it, sideways, until far enough.
            2 => {
                let t = v.target?;
                let gap = t.pos[0] - here[0];
                if gap.abs() > FLEE {
                    self.flees_left = None;
                    return Some(here);
                }
                let free = |x: f32| ground.fits([x, here[1]], v.me.reach, v.me.airborne());
                let mut left = self.flees_left.unwrap_or(gap > 0.0);
                // With its back to a wall it goes past the target instead.
                if !free(here[0] + if left { -20.0 } else { 20.0 }) {
                    left = !left;
                }
                self.flees_left = Some(left);
                Some([here[0] + if left { -FLEE } else { FLEE }, here[1]])
            }
            // Anywhere near the target, or where it is.
            3 | 4 => {
                if self.wander_ms > 0.0 {
                    return None;
                }
                self.wander_ms = 500.0;
                let around = if self.plan == 3 { v.target.map(at).unwrap_or(here) } else { here };
                let spot = [around[0] + rng.between(-250.0, 250.0), around[1] + rng.between(-120.0, 120.0)];
                Some(ground.nearest_free(spot, v.me.reach))
            }
            // To a fellow monster, or staying around it.
            6 | 9 => {
                let friends = v.all.values().filter(|a| {
                    let wanted = self.friend.is_none_or(|index| a.body.index == index);
                    a.id != v.me.id && a.sort() == Sort::Monster && a.team == v.me.team && a.alive() && wanted
                });
                let friend = friends.min_by(|a, b| apart(v.me, a).total_cmp(&apart(v.me, b)))?;
                let gap = if self.plan == 6 { friend.reach[0] } else { 80.0 };
                Some(beside(friend, gap))
            }
            5 | 7 => {
                let friend = fellow(v, self.fellow.unwrap_or(0))?;
                match self.bound.filter(|_| self.plan == 7) {
                    Some(bound) => self.about(friend, bound, v.me, ground, rng),
                    None => Some(beside(friend, if self.plan == 5 { 20.0 } else { 80.0 })),
                }
            }
            8 => {
                let objects = v.all.values().filter(|a| {
                    let wanted = self.object.is_none_or(|index| a.body.index == index);
                    a.sort() == Sort::Object && a.team == v.me.team && wanted
                });
                let object = objects.min_by(|a, b| apart(v.me, a).total_cmp(&apart(v.me, b)))?;
                match self.bound {
                    Some(bound) => self.about(object, bound, v.me, ground, rng),
                    None => Some(beside(object, 60.0)),
                }
            }
            // From the side of the viewer or the far side first, then straight at it.
            10 => v.target.map(|t| {
                let [gap_x, gap_y] = self.range;
                if (t.pos[0] - here[0]).abs() >= gap_x && (t.pos[1] - here[1]).abs() < gap_y {
                    let side = if here[1] < t.pos[1] { -gap_y } else { gap_y };
                    let spot = [t.pos[0], t.pos[1] + side];
                    let free = ground.fits(spot, v.me.reach, v.me.airborne());
                    return if free { spot } else { [t.pos[0], t.pos[1] - side] };
                }
                beside(t, t.reach[0])
            }),
            // At a set distance that varies.
            11 => v.target.map(|t| {
                let [x, y, ..] = habits.keep_range;
                let off = x + self.range[0];
                [t.pos[0] + if here[0] < t.pos[0] { -off } else { off }, t.pos[1] + y + self.range[1]]
            }),
            _ => None,
        }
    }

    /// Somewhere within these distances around someone, another place now and then.
    fn about(&mut self, a: &Actor, bound: [f32; 4], me: &Actor, ground: &Ground, rng: &mut Rng) -> Option<[f32; 2]> {
        if self.wander_ms > 0.0 {
            return None;
        }
        self.wander_ms = 500.0;
        let [front, back, up, down] = bound;
        let x = rng.between(-back, front.max(1.0 - back)) * a.forward();
        let spot = [a.pos[0] + x, a.pos[1] + rng.between(-up, down.max(1.0 - up))];
        Some(ground.nearest_free(spot, me.reach))
    }

    fn choose_plan(&mut self, plan: u8, habits: &Habits, rng: &mut Rng) {
        match plan {
            10 => self.range = [rng.between(50.0, 99.0), rng.between(50.0, 99.0)],
            11 if self.plan != 11 || self.range_ms <= 0.0 => {
                let [_, _, x, y] = habits.keep_range;
                self.range = [rng.between(-x, x), rng.between(-y, y)];
                self.range_ms = 1000.0;
            }
            _ => {}
        }
        if plan != 2 {
            self.flees_left = None;
        }
        self.plan = plan;
    }

    /// Steps towards the current goal.
    fn walk(&mut self, me: &Actor) -> Control {
        // Whoever hits a corner was a little beside the way, if only by a fraction of a pixel.
        let near = if me.blocked { 0.0 } else { THERE };
        let mut control = Control { run: self.run, ..Control::default() };
        while let Some(next) = self.path.first() {
            let gap = [next[0] - me.pos[0], next[1] - me.pos[1]];
            if gap[0].abs() <= THERE && gap[1].abs() <= THERE {
                self.path.remove(0);
                continue;
            }
            control.x = if gap[0].abs() > near { gap[0].signum() as i8 } else { 0 };
            control.y = if gap[1].abs() > near { gap[1].signum() as i8 } else { 0 };
            break;
        }
        control
    }
}

/// Of its own side: 0 is whoever it belongs to or else the closest player, any other number a fighter in the list.
fn fellow<'a>(v: &View<'a>, index: i32) -> Option<&'a Actor> {
    if let Some(master) = v.me.master.and_then(|m| v.all.get(&m)).filter(|_| index == 0) {
        return Some(master);
    }
    let friends = v.all.values().filter(|a| {
        let wanted = a.body.role.as_ref().map_or(index == 0, |r| r.index == index);
        a.id != v.me.id && a.sort() == Sort::Player && a.team == v.me.team && a.alive() && wanted
    });
    friends.min_by(|a, b| apart(v.me, a).total_cmp(&apart(v.me, b)))
}

/// 0 is itself; from 1 on those its file lists, and from -1 down whoever else is on its side.
fn member(v: &View, n: i32) -> Option<Id> {
    match n {
        0 => Some(v.me.id),
        1.. => {
            let party = &v.me.body.role.as_ref()?.who.party;
            let (_, index) = party.iter().find(|(number, _)| *number == n)?;
            fellow(v, *index).map(|a| a.id)
        }
        _ => {
            let others = v.all.values().filter(|a| {
                a.id != v.me.id && a.sort() == Sort::Player && a.team == v.me.team && a.alive()
            });
            others.map(|a| a.id).nth(n.unsigned_abs() as usize - 1)
        }
    }
}

/// Offset ahead and in depth (away from the viewer is negative).
fn offset(me: &Actor, other: &Actor) -> [f32; 2] {
    [(other.pos[0] - me.pos[0]) * me.forward(), other.pos[1] - me.pos[1]]
}

/// Within these distances to the front, the back, the far side and the near side.
fn inside(me: &Actor, other: &Actor, [front, back, up, down]: [f32; 4]) -> bool {
    let [x, y] = offset(me, other);
    x <= front && x >= -back && y >= -up && y <= down
}

/// The same with a hole in the middle: far and near for each side.
fn around(me: &Actor, other: &Actor, a: [f32; 8]) -> bool {
    let hole = [a[1], a[3], a[5], a[7]];
    let [x, y] = offset(me, other);
    let in_hole = x < hole[0] && x > -hole[1] && y > -hole[2] && y < hole[3];
    inside(me, other, [a[0], a[2], a[4], a[6]]) && !in_hole
}

impl Room {
    /// Score everyone it could fight, as the original does, and keep the best.
    fn choose_target(&self, me: &Actor, habits: &Habits) -> Option<Id> {
        let w = &habits.targeting;
        let role = me.body.role.as_ref();
        let none = w.iter().all(|w| *w == 0.0);
        let near = |weight: f32, gap: f32, range: f32| weight * (1.0 - gap / range).max(0.0);
        let hated = me.grudges.iter().max_by(|a, b| a.1.total_cmp(b.1)).map(|(id, _)| *id);
        let score = |a: &Actor| {
            let gap = apart(me, a);
            let hp = a.hp / a.stats.hp_max.max(1.0);
            let attack = |(low, high): (f32, f32)| low + high;
            let more = |weight: f32, mine: f32, theirs: f32| if theirs > mine { weight } else { 0.0 };
            let less = |weight: f32, mine: f32, theirs: f32| if theirs < mine { weight } else { 0.0 };
            let (s, t) = (&me.stats, &a.stats);
            near(if none { 100.0 } else { w[0] }, gap, 640.0)
                + if me.last_attacker == Some(a.id) { w[1] } else { 0.0 }
                + if hated == Some(a.id) { w[2] } else { 0.0 }
                + less(w[5], attack(s.physical_attack), attack(t.physical_attack))
                + more(w[6], attack(s.physical_attack), attack(t.physical_attack))
                + less(w[7], s.physical_defense, t.physical_defense)
                + more(w[8], s.physical_defense, t.physical_defense)
                + less(w[9], attack(s.magical_attack), attack(t.magical_attack))
                + more(w[10], attack(s.magical_attack), attack(t.magical_attack))
                + less(w[11], s.magical_defense, t.magical_defense)
                + more(w[12], s.magical_defense, t.magical_defense)
                + w[13] * (1.0 - hp)
                + w[14] * hp
                + near(w[15], (a.pos[0] - me.pos[0]).abs(), 640.0)
                + near(w[16], (a.pos[1] - me.pos[1]).abs(), 480.0)
                + if a.grabable { w[17] } else { 0.0 }
                + if a.armor() == dfo_data::DamageType::SuperArmor { w[18] } else { 0.0 }
                + w[19] * (a.pos[2] / 480.0).min(1.0)
                + w[20] * (1.0 - t.level as f32 / 100.0)
                + w[21] * t.level as f32 / 100.0
                // So that the nearest wins when nothing else decides.
                + near(0.01, gap, 2000.0)
                + role.map_or(0.0, |r| {
                    let (state, states) = &r.who.favored_states;
                    let (status, statuses) = &r.who.favored_statuses;
                    let suffered = statuses.iter().filter(|s| a.suffers(s)).count() as f32;
                    let state = if states.contains(&state_number(a)) { *state } else { 0.0 };
                    state + status * suffered
                })
        };
        // Whoever is confused that badly takes its own side for enemies as well.
        let turncoat = me.turncoat();
        let seen = |a: &&Actor| {
            let foe = a.team != me.team || turncoat && a.id != me.id;
            let enemy = a.sort() != Sort::Object && foe && a.team != NO_SIDE && a.alive() && a.hidden_ms <= 0.0;
            enemy && (me.stats.sight <= 0.0 || apart(me, a) <= me.stats.sight)
        };
        self.actors.values().filter(seen).map(|a| (score(a), a.id)).max_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, id)| id)
    }

    pub(crate) fn think(&mut self, dt_ms: f32) {
        if self.asleep {
            return;
        }
        let mut minds = std::mem::take(&mut self.minds);
        for (id, mind) in &mut minds {
            self.think_one(*id, mind, dt_ms);
        }
        // Those who arrived in the meantime have their own already.
        minds.append(&mut self.minds);
        self.minds = minds;
    }

    fn think_one(&mut self, id: Id, mind: &mut Mind, dt_ms: f32) {
        // Things on no side, such as the Nen Master's flowers, do not think, nor do summoned fixtures that see nothing,
        // such as her doppelgangers: their programs move them if anything does.
        let tame = |a: &Actor| a.team == CHARACTERS && a.master.is_some();
        let blind = |a: &Actor| a.body.stats.sight <= 0.0;
        let fixture = |a: &Actor| a.body.categories.iter().any(|c| c == "fixture");
        let still = |a: &Actor| a.idle || a.team == NO_SIDE || tame(a) && blind(a) && fixture(a);
        let Some(me) = self.actors.get(&id).filter(|a| a.alive() && !a.gone && !still(a)) else { return };
        let body = me.body.clone();
        let Some(habits) = &body.habits else { return };
        for timer in [
            &mut mind.think_ms,
            &mut mind.move_ms,
            &mut mind.obey_ms,
            &mut mind.wander_ms,
            &mut mind.range_ms,
        ] {
            *timer -= dt_ms;
        }
        // The rest comes after the attack: some last longer than their `[attack delay]`, the Exodus Golem's for one.
        if !matches!(me.state, State::Attack(_)) {
            mind.attack_ms -= dt_ms;
        }
        let lost = me.target.is_none_or(|t| self.actors.get(&t).is_none_or(|t| !t.alive()));
        let thinks = mind.think_ms <= 0.0;
        if lost || thinks {
            let target = self.choose_target(me, habits);
            let me = self.actors.get_mut(&id).expect("looked up above");
            me.target = target;
            if target.is_some() && !std::mem::replace(&mut mind.noticed, true) {
                let show = me.body.alarm.clone().map(Show::Sound);
                self.events.extend(show.map(|show| Event::Show { by: id, show }));
            }
        }
        if let Some(role) = &body.role {
            return self.play_one(id, mind, role, thinks, dt_ms);
        }
        let me = &self.actors[&id];
        if !me.can_act() {
            return;
        }
        let v = View { me, target: me.target.and_then(|t| self.actors.get(&t)), all: &self.actors };
        if thinks {
            mind.think_ms = habits.think_ms.max(16.0);
            let attack = match &habits.minds {
                Some(minds) => mind.answer(&minds.action.nodes, &v, Moment::Thinking, &mut self.rng),
                None => mind.pick(&v, habits, &mut self.rng).map(f32::from),
            };
            let attack = attack.filter(|n| *n >= 0.0 && me.age_ms > SHY_MS).map(|n| n as u8);
            if let Some(n) = attack.filter(|_| self.rng.percent(me.stats.warlike)) {
                return self.strike(id, mind, n);
            }
            if mind.obey_ms <= 0.0 {
                mind.obey_ms = habits.obedience_ms;
                // Running away, or roaming around the target or where it is.
                let astray = !self.rng.percent(habits.obedience);
                mind.strays = astray.then(|| self.rng.below(3) as u8 + 2);
            }
            match (&habits.minds, mind.strays) {
                // Whoever is confused finds nobody any more. How the original does it is not known.
                _ if me.has(Status::Confuse) => mind.choose_plan(4, habits, &mut self.rng),
                (Some(_), Some(plan)) => mind.choose_plan(plan, habits, &mut self.rng),
                (Some(minds), None) => {
                    let how = mind.answer(&minds.movement.nodes, &v, Moment::Thinking, &mut self.rng);
                    mind.run = how == Some(1.0);
                    let plan = mind.answer(&minds.destination.nodes, &v, Moment::Thinking, &mut self.rng);
                    if let Some(plan) = plan.filter(|p| (0.0..14.0).contains(p)) {
                        mind.choose_plan(plan as u8, habits, &mut self.rng);
                    }
                }
                // Older ones either go for someone or roam about.
                (None, _) => {
                    let keen = v.target.is_some() && self.rng.percent(me.stats.warlike);
                    if keen || mind.plan != 0 || self.rng.percent(30.0) {
                        let plan = if keen { 0 } else { 4 };
                        mind.choose_plan(plan, habits, &mut self.rng);
                    }
                }
            }
        }
        if mind.move_ms <= 0.0 {
            mind.move_ms = habits.move_think_ms.max(16.0);
            if let Some(goal) = mind.goal(&v, habits, &self.ground, &mut self.rng) {
                mind.path = self.way_for(me, goal);
            }
        }
        let mut control = mind.walk(me);
        let turns = habits.turns_to_target && (control.x != 0 || control.y != 0);
        let target_left = v.target.map(|t| t.pos[0] < me.pos[0]);
        let left = match (habits.looks, target_left) {
            (Looks::Target, Some(left)) if turns => Some(left),
            (Looks::Away, Some(left)) if turns => Some(!left),
            _ => None,
        };
        control.backwards = left.is_some();
        let me = self.actors.get_mut(&id).expect("looked up above");
        me.left = left.unwrap_or(me.left);
        me.control = control;
    }

    /// Use an attack unless it is still cooling down.
    fn strike(&mut self, id: Id, mind: &mut Mind, n: u8) {
        let Some(me) = self.actors.get_mut(&id) else { return };
        let body = me.body.clone();
        let known = body.clips.contains_key(&Motion::Attack(n));
        if !known || me.cooldowns.iter().any(|(s, _)| *s == u16::from(n)) {
            return;
        }
        if let Some(habits) = &body.habits {
            if let Some(ms) = habits.cooldowns.get(usize::from(n)).filter(|ms| **ms > 0.0) {
                me.cooldowns.push((u16::from(n), *ms));
            }
            mind.attack_ms = self.rng.between(0.5, 1.5) * habits.attack_delay_ms;
        }
        mind.last_attack = n.into();
        mind.path.clear();
        me.control = Control::default();
        me.begin_attack(n);
    }

    /// Ask the tree for events. True if it answered, which takes the place of flinching.
    fn react(&mut self, id: Id, moment: Moment, with: Option<u16>) -> bool {
        let Some(mut mind) = self.minds.remove(&id) else { return false };
        let mut answered = false;
        if self.actors.get(&id).is_some_and(|a| a.body.role.is_some()) {
            // Fighters reel like players.
            self.answer_by_keys(id, &mut mind, moment, with);
        } else if let Some(me) = self.actors.get(&id).filter(|a| a.alive()) {
            let body = me.body.clone();
            if let Some(minds) = body.habits.as_ref().and_then(|h| h.minds.as_ref()) {
                let v = View { me, target: me.target.and_then(|t| self.actors.get(&t)), all: &self.actors };
                let answer = mind.answer(&minds.event.nodes, &v, moment, &mut self.rng).filter(|n| *n >= 0.0);
                let busy = moment == Moment::Hit && !me.can_act();
                let again = answer.is_some_and(|n| me.state == State::Attack(n as u8));
                answered = answer.is_some() && !again;
                if let Some(n) = answer.filter(|_| !busy && !again && self.rng.percent(me.stats.warlike)) {
                    self.strike(id, &mut mind, n as u8);
                }
            }
        }
        self.minds.insert(id, mind);
        answered
    }

    pub(crate) fn react_to_hit(&mut self, id: Id) -> bool {
        self.react(id, Moment::Hit, None)
    }

    /// `by` may be a thing that `owner` made.
    pub(crate) fn react_to_striking(&mut self, by: Id, owner: Id) {
        let skill = |a: &Actor| match a.state {
            State::Skill(skill, _) => Some(skill),
            _ => a.cast.as_ref().and_then(|c| c.learned.as_ref()).map(|l| l.skill),
        };
        let with = self.actors.get(&by).and_then(skill);
        self.react(owner_or(by, owner, &self.minds), Moment::Struck, with);
    }
}

/// A thing with a mind of its own answers for itself.
fn owner_or(by: Id, owner: Id, minds: &BTreeMap<Id, Mind>) -> Id {
    if minds.contains_key(&by) { by } else { owner }
}

impl Mind {
    /// An older monster's attack, if one can reach.
    fn pick(&mut self, v: &View, habits: &Habits, rng: &mut Rng) -> Option<u8> {
        let target = v.target.filter(|t| !matches!(t.state, State::Lying | State::GetUp))?;
        if self.attack_ms > 0.0 {
            return None;
        }
        let reaches = |area: &Option<[f32; 8]>, n: u8| match area.filter(|a| a.iter().any(|v| *v != 0.0)) {
            Some(area) => around(v.me, target, area),
            None => boxes_reach(v.me, Motion::Attack(n), target),
        };
        let open: Vec<_> = habits.attacks.iter().filter(|c| reaches(&c.area, c.attack)).collect();
        let total: f32 = open.iter().map(|c| c.weight.max(0.0)).sum();
        let mut pick = rng.between(0.0, total);
        let found = open.iter().find(|c| {
            pick -= c.weight.max(0.0);
            pick <= 0.0
        });
        found.map(|c| c.attack)
    }
}

/// How far from its target an older monster stands: against it, unless whatever it does by itself reaches over whoever is
/// that close, as the axe of the Tau Captain does, or not even that far, as the bite of ghosts.
fn stand_off(me: &Actor, target: &Actor, habits: &Habits) -> f32 {
    let close = target.reach[0];
    if habits.minds.is_some() {
        return close;
    }
    let areas = habits.attacks.iter().filter(|c| c.weight > 0.0).map(|c| c.area.map_or(0.0, |a| a[0]));
    // Without an area its boxes decide.
    let far = areas.map(|far| if far > 0.0 { far } else { f32::MAX }).fold(0.0, f32::max);
    if far > 0.0 && far < close + THERE {
        return (far - 2.0 * THERE).max(0.0);
    }
    let mine = habits.attacks.iter().filter(|c| c.weight > 0.0).filter_map(|c| me.body.clips.get(&Motion::Attack(c.attack)));
    // What begins higher than that goes over their head.
    let (body, chest) = (15.0, 60.0);
    let low = mine.flat_map(|clip| &clip.frames).flat_map(|f| &f.hits).filter(|b| b.pos[2] < chest);
    let nearest = low.map(|b| b.pos[0]).reduce(f32::min);
    nearest.filter(|near| *near > close + body).map_or(close, |near| near + body)
}

/// Whether any box of the attack would touch someone standing there.
fn boxes_reach(me: &Actor, motion: Motion, target: &Actor) -> bool {
    let Some(clip) = me.body.clips.get(&motion) else { return false };
    let [gap, depth] = offset(me, target);
    clip.frames.iter().flat_map(|f| &f.hits).any(|b| {
        let (near, far) = (b.pos[0] - 15.0, b.pos[0] + b.size[0] + 10.0);
        gap >= near && gap <= far && depth >= b.pos[1] - 4.0 && depth <= b.pos[1] + b.size[1] + 4.0
    })
}
