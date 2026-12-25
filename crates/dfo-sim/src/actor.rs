//! One fighter's state machine: what it is doing, its animation and its movement.

use crate::commands::Trigger;
use crate::{
    body::{Body, Clip, ClipFrame, Motion, Shape, Sort},
    code::{Cast, Learned, Me, Pace, Skills},
    guns::{GunStep, Shooting},
    items::Mending,
    room::Show,
    rules::{Boost, GRAVITY, Stats, launch_speed},
    script::{Flight, Held, NO_SIDE, Rule, Run},
    status::{Ailment, Status},
};
use dfo_data::{AttackInfo, Box3, Climber, DamageType, Element, Equality, Evening, HitKind, WeaponHit, Wear};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashMap, VecDeque},
    sync::Arc,
};

pub type Id = u32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Press {
    Attack,
    Jump,
    Skill(u16),
    /// A key after directions that several skills have in common, the likeliest first and 0 for none. Whichever can be
    /// used now is; if none can, the key is just the key.
    Typed {
        skills: [u16; TYPED],
        key: Trigger,
    },
}

impl Press {
    /// Whether it is this skill, or can be.
    pub fn means(self, skill: u16) -> bool {
        match self {
            Self::Skill(s) => s == skill,
            Self::Typed { skills, .. } => skills.contains(&skill),
            _ => false,
        }
    }
}

/// The most skills that share a command.
pub const TYPED: usize = 4;

/// A press that nothing has come of yet.
#[derive(Debug, Clone, Copy)]
struct Waiting {
    press: Press,
    left_ms: f32,
    /// Only one of those with the same number counts; 0 is for the others.
    group: u32,
}

/// What a player holds down this tick, plus new presses.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Control {
    /// -1 left or up, 1 right or down.
    pub x: i8,
    pub y: i8,
    pub run: bool,
    pub presses: Vec<Press>,
    /// Keys that are down, for skills that are charged.
    pub held: Vec<Press>,
    /// Keep facing the same way while walking, as monsters do around a target.
    pub backwards: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum State {
    Stand,
    Walk,
    Run,
    /// Crouching before take-off, then in the air.
    JumpReady,
    Jump,
    JumpAttack,
    Land,
    Attack(u8),
    /// What those with guns do instead of attacking.
    Shoot(GunStep),
    DashAttack,
    /// Using a skill; the number is the step of its act.
    Skill(u16, u8),
    /// One of a monster's or object's other scripts.
    Custom(u8),
    Flinch,
    /// Thrown through the air, then lying.
    Thrown,
    Lying,
    GetUp,
    /// Frozen, stunned, asleep or held.
    Bound,
    Dead,
}

impl State {
    pub fn is_free(self) -> bool {
        matches!(self, Self::Stand | Self::Walk | Self::Run)
    }
}

/// The attack a fighter is carrying out and whom it has already touched.
#[derive(Debug, Clone)]
pub struct Swing {
    pub info: Arc<AttackInfo>,
    pub boost: Boost,
    pub lift: f32,
    pub push: f32,
    /// Nobody further ahead than this is struck.
    pub reach: Option<f32>,
    /// Kinds of monster that take so many times the harm.
    pub against: Vec<(String, f32)>,
    /// The boxes of this animation strike instead of those of the motion.
    pub boxes: Option<Arc<Clip>>,
    pub done: Vec<Id>,
}

/// Those whom holy blows harm more.
pub(crate) const UNHOLY: [&str; 3] = ["undead", "devil", "spirit"];

impl Swing {
    /// From now on these kinds of monster take so many times the harm.
    pub(crate) fn harder(&mut self, kinds: &[impl AsRef<str>], times: f32) {
        for kind in kinds {
            self.against.retain(|(k, _)| k != kind.as_ref());
            self.against.push((kind.as_ref().to_owned(), times));
        }
    }

    /// How many times the harm somebody of these kinds takes: the best that fits.
    pub(crate) fn hardness(&self, kinds: &[String]) -> f32 {
        let fits = self.against.iter().filter(|(k, _)| kinds.contains(k)).map(|(_, n)| *n);
        fits.reduce(f32::max).unwrap_or(1.0)
    }

    pub fn new(info: Arc<AttackInfo>) -> Self {
        Self {
            lift: info.lift_up,
            push: info.push_aside,
            boost: Boost::default(),
            reach: None,
            against: Vec::new(),
            boxes: None,
            done: Vec::new(),
            info,
        }
    }
}

/// One part of something a fighter does without a program, such as throwing an item.
#[derive(Debug, Clone)]
pub struct ActStep {
    pub motion: Motion,
    /// An object that is thrown as it begins, and the particle file that says how.
    pub launch: Option<(i32, String)>,
}

#[derive(Debug, Clone)]
pub struct Act {
    pub skill: u16,
    pub steps: Vec<ActStep>,
}

#[derive(Debug, Clone)]
pub struct Actor {
    pub id: Id,
    pub body: Arc<Body>,
    /// Its body apart from the forms it has taken, and those, the last one on top.
    plain: Arc<Body>,
    forms: Vec<Arc<Shape>>,
    /// What it wears until it is taken off, for those who come in later and for the next room.
    pub wears: Vec<Show>,
    /// Actors of one team do not hurt each other.
    pub team: u8,
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    pub left: bool,
    pub state: State,
    pub motion: Motion,
    pub frame: usize,
    pub hp: f32,
    pub mp: f32,
    /// Hit stop: nothing about this actor moves until it runs out.
    pub freeze_ms: f32,
    pub control: Control,
    pub skills: Arc<Skills>,
    /// Milliseconds left per skill.
    pub cooldowns: Vec<(u16, f32)>,
    /// Percent more of each of the ten values in a monster's table of strength thanks to whoever summoned it.
    pub(crate) raised: [f32; 10],
    /// What a tower makes of one's numbers.
    pub(crate) evening: Option<Evening>,
    /// How many it has of the items that skills use up.
    pub pockets: HashMap<i32, u32>,
    /// How much larger it is than its pictures.
    pub scale: f32,
    /// 0 ordinary, 1 champion, 2 named, 3 boss.
    pub rank: u8,
    /// The program in control, and those that go on beside it.
    pub(crate) cast: Option<Cast>,
    pub(crate) buffs: BTreeMap<u16, Cast>,
    /// Those that still have to hear that they are over.
    pub(crate) left_casts: Vec<Cast>,
    pub(crate) left_buffs: Vec<Cast>,
    /// The one being told that it is over.
    pub(crate) parting: Option<Cast>,
    /// A skill that wants to see first whether it can be used.
    pub(crate) asks: Option<u16>,
    /// Skills just used, for the programs of passive skills to hear of.
    pub(crate) used: Vec<u16>,
    /// What the room has to tell others.
    pub(crate) cooled: Vec<(u16, f32)>,
    pub(crate) spent: Vec<(i32, u32)>,
    /// The blow its programs hear of just now was struck by its own body.
    pub(crate) by_hand: bool,
    /// Pictures it wears for so many ms more, unless somebody goes on giving them.
    pub(crate) glows: Vec<(String, f32)>,
    /// What skills always give: stat, whether in percent, and how much.
    pub(crate) gifts: Vec<(String, bool, f32)>,
    /// Changes that scripts make and take back by name, with the time left.
    pub(crate) named: HashMap<String, (f32, Vec<(String, bool, f32)>)>,
    /// What its maker told it.
    /// Numbers that scripts leave for each other.
    pub(crate) notes: HashMap<String, f32>,
    pub(crate) given: Option<(Option<Arc<Learned>>, rhai::Dynamic)>,
    /// The body's stats with everything that changes them for a while.
    pub stats: Stats,
    /// Milliseconds left, then stat, whether the number is a percentage, and the number.
    pub boosts: Vec<(f32, Vec<(String, bool, f32)>)>,
    /// Who made or summoned this one.
    pub master: Option<Id>,
    pub target: Option<Id>,
    pub last_attacker: Option<Id>,
    pub last_struck: Option<Id>,
    /// It disappears after this many milliseconds.
    pub life_ms: Option<f32>,
    pub age_ms: f32,
    pub hidden_ms: f32,
    pub(crate) last_critical: bool,
    /// Sideways speed of a jump that goes backwards whatever keys are held.
    pub(crate) leaps_back: Option<f32>,
    /// How long each thing it wears has to rest before it can do something again.
    pub(crate) gear_rest: Vec<f32>,
    pub invincible_ms: f32,
    pub grabable: bool,
    /// Degrees that whoever holds it leans it forward.
    pub lean: f32,
    /// Hits take the weapon's feel from here: the body's own, or the maker's.
    pub weapon_hit: Option<WeaponHit>,
    /// Chance in a thousand that a thrown object goes on through whom it hits.
    pub piercing: f32,
    /// A wall round it, as wide as the first number and as strong as the second, that takes the blows its side would
    /// get from outside.
    pub barrier: Option<[f32; 2]>,
    /// What a duel gives to those who keep losing (`dfo_data::Duels::comfort`).
    pub(crate) comfort: Option<[f32; 5]>,
    /// Hits in a row so far, and how long the next may take to count as one more.
    pub(crate) combo: (u32, f32),
    /// Mana Shield: the share of a blow that mana takes instead of life, and how much mana each point of it costs.
    pub mana_shield: Option<[f32; 2]>,
    /// What it sounds like when a bullet hits.
    pub(crate) hit_sound: Option<String>,
    pub(crate) shooting: Shooting,
    /// To be taken out of the room.
    pub gone: bool,
    /// The computer does nothing with it, as with a sparring partner that only stands there.
    pub idle: bool,
    /// Could not go where it was heading this tick.
    pub blocked: bool,
    /// What fellow fighters told it to do, and for how long that counts.
    pub(crate) orders: Vec<(i32, f32)>,
    /// Damage taken lately: how long ago in ms, and how much.
    pub(crate) wounds: Vec<(f32, f32)>,
    /// How much each attacker has done to it.
    pub(crate) grudges: HashMap<Id, f32>,
    /// Kind and element of the last hit taken.
    pub(crate) last_hit: Option<(HitKind, Element)>,
    pub(crate) hit_by_thing: bool,
    pub(crate) ailments: Vec<Ailment>,
    pub(crate) mending: Vec<Mending>,
    /// Protection that does not depend on what it is doing, and for how long.
    pub(crate) shields: Vec<(DamageType, f32)>,
    pub(crate) launch: Option<(i32, String)>,
    /// Pulled along at this speed for some ms.
    pub(crate) drift: ([f32; 2], f32),
    /// Which way a homing object goes, in radians.
    pub(crate) heading: Option<f32>,
    /// A leap ends where it comes down.
    pub(crate) lands_still: bool,
    /// One that hovers has let itself down to the ground.
    pub(crate) grounded: bool,
    pub(crate) flight: Option<Flight>,
    pub(crate) held: Option<Held>,
    pub(crate) run: Run,
    /// Scripts that took the place of others.
    pub(crate) swaps: HashMap<Motion, Motion>,
    pub(crate) rules: HashMap<Motion, Vec<Rule>>,
    pub(crate) variables: HashMap<(Motion, String), f32>,
    pub(crate) saved: HashMap<i32, Vec<Id>>,
    /// The attack boxes are switched off.
    pub(crate) harmless: bool,
    /// Its program says how much it withstands.
    pub(crate) tough: bool,
    pub(crate) fall_speed: Option<f32>,
    pub(crate) turns_to_target: Option<bool>,
    pub(crate) reach: [f32; 2],
    /// It belongs to the map and stays when its picture has played.
    pub(crate) placed: bool,
    /// How far a thing of the map is worn down, and the blows it took.
    pub(crate) worn: u32,
    pub(crate) blows: u32,
    /// Still there, but no longer in the way.
    pub(crate) let_by: bool,
    /// Its last wound was a bloody one.
    pub(crate) bled: bool,
    pub(crate) swing: Option<Swing>,
    frame_ms: f32,
    /// Counts down in states that last a set time.
    pub(crate) timer_ms: f32,
    pub(crate) brake: f32,
    air_speed: [f32; 2],
    pub(crate) bounced: bool,
    pub(crate) finished: bool,
    queue: VecDeque<Waiting>,
    groups: u32,
    act: Option<Arc<Act>>,
}

/// A press still counts this long after it was made.
const PRESS_MS: f32 = 250.0;
/// How fast something that hovers rises again after a fall. A guess.
const HOVER_SPEED: f32 = 200.0;
const WALK: [f32; 4] = [143.0, 119.0, 114.0, 95.0];
const RUN: [f32; 4] = [286.0, 238.0, 136.0, 114.0];
/// The flinch push starts at this speed and lasts at most this long.
const FLINCH_SPEED: f32 = 400.0;
const FLINCH_PUSH_MS: f32 = 150.0;
/// How long the fall of a beaten fighter takes from a standing position. Ours.
const COLLAPSE_MS: f32 = 160.0;

static NO_CLIP: Clip = Clip { frames: Vec::new(), looped: false };

impl Actor {
    pub fn new(id: Id, team: u8, body: Arc<Body>, pos: [f32; 3]) -> Self {
        Self {
            id,
            team,
            plain: body.clone(),
            forms: Vec::new(),
            wears: Vec::new(),
            pos: [pos[0], pos[1], pos[2].max(body.floats)],
            hp: body.stats.hp_max,
            mp: body.stats.mp_max,
            vel: [0.0; 3],
            left: false,
            state: State::Stand,
            motion: Motion::Waiting,
            frame: 0,
            freeze_ms: 0.0,
            control: Control::default(),
            skills: body.role.as_ref().map(|r| r.skills.clone()).unwrap_or_default(),
            cooldowns: Vec::new(),
            raised: [0.0; 10],
            evening: None,
            pockets: body.role.as_ref().map(|r| r.pockets()).unwrap_or_default(),
            scale: 1.0,
            rank: 0,
            cast: None,
            buffs: BTreeMap::new(),
            left_casts: Vec::new(),
            left_buffs: Vec::new(),
            parting: None,
            asks: None,
            used: Vec::new(),
            cooled: Vec::new(),
            glows: Vec::new(),
            by_hand: true,
            spent: Vec::new(),
            gifts: Vec::new(),
            named: HashMap::new(),
            given: None,
            notes: HashMap::new(),
            swing: None,
            stats: body.stats.clone(),
            boosts: Vec::new(),
            master: None,
            target: None,
            last_attacker: None,
            last_struck: None,
            life_ms: None,
            age_ms: 0.0,
            hidden_ms: 0.0,
            gear_rest: Vec::new(),
            last_critical: false,
            leaps_back: None,
            invincible_ms: 0.0,
            grabable: true,
            lean: 0.0,
            weapon_hit: body.weapon_hit.clone(),
            piercing: body.object.as_ref().map_or(0.0, |o| o.piercing),
            barrier: None,
            mana_shield: None,
            comfort: None,
            combo: (0, 0.0),
            hit_sound: None,
            shooting: Shooting::default(),
            gone: false,
            idle: false,
            blocked: false,
            orders: Vec::new(),
            wounds: Vec::new(),
            grudges: HashMap::new(),
            last_hit: None,
            hit_by_thing: false,
            ailments: Vec::new(),
            mending: Vec::new(),
            shields: Vec::new(),
            launch: None,
            drift: ([0.0; 2], 0.0),
            heading: None,
            lands_still: false,
            grounded: false,
            flight: None,
            held: None,
            run: Run::default(),
            swaps: HashMap::new(),
            rules: Rule::all(&body.scripts),
            variables: HashMap::new(),
            saved: HashMap::new(),
            harmless: false,
            tough: false,
            fall_speed: None,
            turns_to_target: None,
            reach: body.reach,
            frame_ms: 0.0,
            timer_ms: 0.0,
            brake: 0.0,
            air_speed: [0.0; 2],
            placed: false,
            worn: 0,
            blows: 0,
            let_by: false,
            bled: false,
            bounced: false,
            finished: false,
            queue: VecDeque::new(),
            groups: 0,
            act: None,
            body,
        }
    }

    /// Degrees its picture is turned by, for objects that point where they fly and those someone holds.
    pub fn tilt(&self) -> f32 {
        if self.held.is_some() {
            return self.lean;
        }
        let turns = self.body.object.as_ref().and_then(|o| o.homing).is_some_and(|h| h.turns_picture);
        self.heading.filter(|_| turns).map_or(0.0, |h| {
            let turned = h.to_degrees();
            // It is mirrored when it faces left, so only turn what is left over.
            if self.left { 180.0 - turned } else { turned }
        })
    }

    pub fn alive(&self) -> bool {
        self.state != State::Dead
    }

    /// A monster, or a fighter that the computer plays.
    pub fn by_computer(&self) -> bool {
        self.sort() == Sort::Monster || self.body.role.is_some()
    }

    pub fn sort(&self) -> Sort {
        self.body.sort
    }

    pub fn airborne(&self) -> bool {
        self.pos[2] > self.floor() || matches!(self.state, State::Jump | State::JumpAttack | State::Thrown)
    }

    /// Free to decide what to do next.
    pub(crate) fn can_act(&self) -> bool {
        self.alive() && self.state.is_free() && self.held.is_none() && self.freeze_ms <= 0.0
    }

    /// Kind and element of the last hit, as scripts name them.
    pub(crate) fn last_hit_kinds(&self) -> [&'static str; 2] {
        let Some((kind, element)) = self.last_hit else { return [""; 2] };
        let kind = match kind {
            HitKind::Physical => "physical",
            HitKind::Magical => "magic",
            HitKind::IgnoreDefense => "ignore defense",
        };
        let element = match element {
            Element::None => "no element",
            Element::Fire => "fire",
            Element::Water => "water",
            Element::Dark => "dark",
            Element::Light => "light",
        };
        [kind, element]
    }

    /// Nothing can touch it.
    pub fn untouchable(&self) -> bool {
        let lasts = |w: &Wear| w.crumbles || self.worn < w.stages[1];
        let solid = self.body.object.as_ref().is_none_or(|o| o.hp_max.is_some() || o.wear.as_ref().is_some_and(lasts));
        !(solid || self.tough) || self.invincible_ms > 0.0 || self.armor() == DamageType::Unbreakable
    }

    pub(crate) fn clip(&self) -> &Clip {
        self.body.clips.get(&self.motion).unwrap_or(&NO_CLIP)
    }

    /// How long its motion still takes, in ms.
    pub(crate) fn clip_left(&self) -> f32 {
        let left: f32 = self.clip().frames.iter().skip(self.frame).map(|f| f.ms).sum();
        ((left - self.frame_ms) / self.rate().max(0.01)).max(0.0)
    }

    pub fn clip_frame(&self) -> Option<&ClipFrame> {
        self.clip().frames.get(self.frame)
    }

    /// Armor of some kind for so long, whatever is being done.
    pub fn shield_for(&mut self, armor: DamageType, ms: f32) {
        self.shields.push((armor, ms));
    }

    pub fn armor(&self) -> DamageType {
        let by_skill = match (self.state, &self.cast) {
            (State::Skill(..), Some(cast)) if cast.armor == DamageType::Unbreakable => {
                return DamageType::Unbreakable;
            }
            (State::Skill(..), Some(cast)) => cast.armor == DamageType::SuperArmor,
            (State::Attack(_), _) => self.body.habits.as_ref().is_some_and(|h| h.superarmor_on_attack),
            _ => false,
        };
        let frame = self.clip_frame().map_or(DamageType::Normal, |f| f.armor);
        let shield = self.shield();
        if shield == DamageType::Unbreakable {
            shield
        } else if (by_skill || shield == DamageType::SuperArmor) && frame == DamageType::Normal {
            DamageType::SuperArmor
        } else {
            frame
        }
    }

    pub(crate) fn forward(&self) -> f32 {
        if self.left { -1.0 } else { 1.0 }
    }

    /// How fast the current animation plays and the fighter moves, as a multiple.
    pub(crate) fn rate(&self) -> f32 {
        let s = &self.stats;
        let rate = match self.state {
            State::Shoot(_) | State::JumpAttack if self.body.gun.is_some() => {
                let kit = self.body.gun.as_ref().expect("checked above");
                self.shooting.rate(self.state, &kit.gun, s)
            }
            State::Walk | State::Run => s.move_speed * 0.001,
            State::Attack(_) | State::DashAttack | State::JumpAttack => s.attack_speed * 0.001,
            State::Skill(..) => {
                let (pace, haste) = self.cast.as_ref().map_or((Pace::Attack, 1.0), |c| (c.pace, c.haste));
                let speed = match pace {
                    Pace::Attack => s.attack_speed,
                    Pace::Cast => s.cast_speed,
                    Pace::Move => s.move_speed,
                    Pace::Fixed => 1000.0,
                };
                speed * 0.001 * haste
            }
            _ => 1.0,
        };
        rate.clamp(0.0, 10.0)
    }

    /// The motion that now takes this one's place.
    pub(crate) fn actual(&self, motion: Motion) -> Motion {
        self.swaps.get(&motion).copied().unwrap_or(motion)
    }

    pub(crate) fn play(&mut self, motion: Motion) {
        self.motion = self.actual(motion);
        (self.frame, self.frame_ms, self.finished) = (0, 0.0, false);
        self.run.begin();
        (self.harmless, self.fall_speed, self.turns_to_target) = (false, None, None);
        for rule in self.rules.get_mut(&self.motion).into_iter().flatten() {
            rule.fired = false;
        }
    }

    pub(crate) fn set(&mut self, state: State, motion: Motion) {
        self.state = state;
        (self.brake, self.timer_ms) = (0.0, 0.0);
        self.play(motion);
        // Fighters only strike when told to; whatever a script or object shows can hurt.
        let armed = self.sort() == Sort::Object || self.body.scripts.contains_key(&self.motion);
        self.swing = self.attack_of(motion).filter(|_| armed).map(Swing::new);
    }

    fn attack_of(&self, motion: Motion) -> Option<Arc<AttackInfo>> {
        let attacks = &self.body.attacks;
        attacks.get(&self.actual(motion)).or_else(|| attacks.get(&motion)).cloned()
    }

    /// Go back to the start of the current motion without starting it anew.
    pub(crate) fn set_frame(&mut self, frame: usize) {
        (self.frame, self.frame_ms, self.finished) =
            (frame.min(self.clip().frames.len().saturating_sub(1)), 0.0, false);
        self.run.passed.push((self.frame, true));
    }

    /// Objects begin with the script that stands for them.
    pub(crate) fn start_script(&mut self) {
        self.set(self.state, Motion::Waiting);
    }

    pub fn stand(&mut self) {
        self.set(State::Stand, Motion::Waiting);
        self.vel = [0.0; 3];
    }

    fn animate(&mut self, dt_ms: f32) {
        if self.cast.as_ref().is_some_and(|c| c.paused) {
            return;
        }
        let first = self.run.passed.len();
        self.frame_ms += dt_ms * self.rate();
        let body = self.body.clone();
        let clip = body.clips.get(&self.motion).unwrap_or(&NO_CLIP);
        while let Some(frame) = clip.frames.get(self.frame).filter(|f| self.frame_ms >= f.ms && !self.finished) {
            self.frame_ms -= frame.ms;
            if self.frame + 1 < clip.frames.len() {
                self.frame += 1;
                self.run.passed.push((self.frame, false));
            } else if clip.looped && clip.duration_ms() > 0.0 {
                self.frame = 0;
                self.run.passed.push((0, true));
            } else {
                self.finished = true;
            }
        }
        self.finished |= clip.frames.is_empty();
        if let Some(cast) = &mut self.cast {
            cast.reached.extend(self.run.passed[first..].iter().map(|(frame, _)| *frame));
        }
    }

    pub(crate) fn take_press(&mut self, want: impl Fn(Press) -> bool) -> Option<Press> {
        let at = self.queue.iter().position(|w| want(w.press))?;
        let taken = self.queue.remove(at)?;
        self.queue.retain(|w| w.group == 0 || w.group != taken.group);
        Some(taken.press)
    }

    fn await_presses(&mut self) {
        for press in std::mem::take(&mut self.control.presses) {
            let Press::Typed { skills, key } = press else {
                self.queue.push_back(Waiting { press, left_ms: PRESS_MS, group: 0 });
                continue;
            };
            self.groups += 1;
            let plain = match key {
                Trigger::Attack => Some(Press::Attack),
                Trigger::Jump => Some(Press::Jump),
                // Programs may ask for the key alone.
                Trigger::Skill => Some(Press::Skill(0)),
                Trigger::Buff => None,
            };
            let each = skills.into_iter().filter(|s| *s != 0).map(Press::Skill).chain(plain);
            self.queue.extend(each.map(|press| Waiting { press, left_ms: PRESS_MS, group: self.groups }));
        }
    }

    /// Somebody has got hold of them.
    pub fn is_held(&self) -> bool {
        self.held.is_some()
    }

    /// Names of what changes them for a while.
    pub fn changes(&self) -> impl Iterator<Item = &str> {
        self.named.keys().map(String::as_str)
    }

    /// True if attack was just pressed or is being held down by a player (authentic DFO hold-X combo).
    pub(crate) fn wants_attack(&mut self) -> bool {
        if self.take_press(|p| p == Press::Attack).is_some() {
            return true;
        }
        self.sort() == Sort::Player && self.control.held.contains(&Press::Attack)
    }

    /// Advance one tick, apart from hitting others and blocking terrain.
    pub fn step(&mut self, dt: f32) {
        let dt_ms = dt * 1000.0;
        for (_, left) in &mut self.cooldowns {
            *left -= dt_ms;
        }
        self.cooldowns.retain(|(_, left)| *left > 0.0);
        self.queue.iter_mut().for_each(|w| w.left_ms -= dt_ms);
        self.queue.retain(|w| w.left_ms > 0.0);
        self.await_presses();
        self.age_ms += dt_ms;
        self.hidden_ms = (self.hidden_ms - dt_ms).max(0.0);
        self.invincible_ms = (self.invincible_ms - dt_ms).max(0.0);
        self.orders.iter_mut().for_each(|(_, left)| *left -= dt_ms);
        self.orders.retain(|(_, left)| *left > 0.0);
        self.wounds.iter_mut().for_each(|(ago, _)| *ago += dt_ms);
        self.wounds.retain(|(ago, _)| *ago < 2000.0);
        if !self.boosts.is_empty() {
            self.boosts.iter_mut().for_each(|(left, _)| *left -= dt_ms);
            let before = self.boosts.len();
            self.boosts.retain(|(left, _)| *left > 0.0);
            if self.boosts.len() != before {
                self.refresh_stats();
            }
        }
        self.glows.iter_mut().for_each(|(_, left)| *left -= dt_ms);
        self.combo.1 -= dt_ms;
        if self.combo.1 <= 0.0 {
            self.combo.0 = 0;
        }
        if !self.named.is_empty() {
            let before = self.named.len();
            self.named.values_mut().for_each(|(left, _)| *left -= dt_ms);
            self.named.retain(|_, (left, _)| *left > 0.0);
            if self.named.len() != before {
                self.refresh_stats();
            }
        }
        if self.alive() {
            self.mend(dt_ms);
        }
        if self.freeze_ms > 0.0 {
            self.freeze_ms -= dt_ms;
            return;
        }
        if self.state == State::Dead {
            // Only the script of its death goes on.
            if self.motion == Motion::Last || self.sort() == Sort::Object {
                self.animate(dt_ms);
            } else if self.motion == Motion::Down {
                self.collapse(dt, dt_ms);
            }
            return;
        }
        self.hp = (self.hp + self.stats.hp_regen * dt / 60.0).min(self.stats.hp_max.max(self.hp));
        self.mp = (self.mp + self.stats.mp_regen * dt / 60.0).min(self.stats.mp_max.max(self.mp));
        self.animate(dt_ms);
        self.timer_ms -= dt_ms;
        self.think_state();
        self.steer();
        self.slow_down(dt);
        match self.flight.take() {
            Some(flight) => self.fly(flight, dt),
            None => self.fall(dt),
        }
    }

    fn fly(&mut self, mut flight: Flight, dt: f32) {
        self.vel = flight.speed(dt);
        self.pos[2] += self.vel[2] * dt;
        if flight.lands(self) {
            return;
        }
        self.flight = Some(flight);
    }

    /// Work the stats out again after something about them changed.
    pub(crate) fn refresh_stats(&mut self) {
        self.stats = self.body.stats.clone();
        let for_a_while = self.boosts.iter().flat_map(|(_, changes)| changes);
        let by_name = self.named.values().flat_map(|(_, changes)| changes);
        for (stat, percent, amount) in self.gifts.iter().chain(for_a_while).chain(by_name) {
            self.stats.change(stat, *percent, *amount);
        }
        let mut stats = std::mem::take(&mut self.stats);
        let more = self.raised.map(|percent| 1.0 + percent * 0.01);
        stats.strength *= more[0];
        stats.vitality *= more[1];
        stats.intelligence *= more[2];
        stats.spirit *= more[3];
        stats.hp_max *= more[4];
        stats.mp_max *= more[5];
        for (attack, more) in [(&mut stats.physical_attack, more[6]), (&mut stats.magical_attack, more[8])] {
            *attack = (attack.0 * more, attack.1 * more);
        }
        stats.physical_defense *= more[7];
        stats.magical_defense *= more[9];
        if let Some([critical, spared, misses, ..]) = self.comfort {
            stats.physical_critical += critical;
            stats.magical_critical += critical;
            // These count in tenths of a percent.
            stats.evasion += spared * 10.0;
            stats.hit_rate -= misses * 10.0;
        }
        self.change_by_ailments(&mut stats);
        if let Some(table) = &self.evening {
            stats.even_out(table);
        }
        self.stats = stats;
        self.hp = self.hp.min(self.stats.hp_max);
        self.mp = self.mp.min(self.stats.mp_max);
    }

    fn think_state(&mut self) {
        // Some skills can break into other things; `free` sees to the rest.
        if !self.state.is_free() && self.try_skill() {
            return;
        }
        match self.state {
            State::Stand | State::Walk | State::Run if self.sort() == Sort::Object => {}
            State::Stand | State::Walk | State::Run => self.free(),
            State::JumpReady => {
                if self.frame >= self.body.jump_frames[0] {
                    self.state = State::Jump;
                    self.vel[2] = launch_speed(self.stats.jump_power, self.stats.weight);
                }
            }
            State::Jump => {
                self.steer_in_air();
                if self.take_press(|p| p == Press::Attack).is_some() {
                    if self.begin_instead("instead of jump attack", 11) {
                    } else if self.body.gun.is_some() {
                        self.begin_air_shooting();
                    } else if let Some(info) = self.body.attacks.get(&Motion::JumpAttack).cloned() {
                        self.state = State::JumpAttack;
                        self.play(Motion::JumpAttack);
                        self.swing = Some(Swing::new(info));
                    }
                }
            }
            State::JumpAttack => {
                self.steer_in_air();
                let over = if self.body.gun.is_some() { self.think_air_gun() } else { self.finished };
                if over {
                    self.back_to_jump();
                }
            }
            State::Shoot(step) => self.think_gun(step),
            State::Land | State::DashAttack if self.finished => self.stand(),
            State::DashAttack => self.think_dash_attack(),
            State::Attack(n) => {
                let chain = self.body.combo_frames.get(n as usize).is_some_and(|&f| self.frame >= f);
                let next = Motion::Attack(n + 1);
                if chain && self.body.clips.contains_key(&next) && self.wants_attack() {
                    self.turn();
                    self.begin_attack(n + 1);
                } else if self.finished && self.run.then.is_none() {
                    self.stand();
                }
            }
            // Programs decide for themselves what comes next.
            State::Skill(..) if self.cast.is_some() => {}
            State::Skill(_, step)
                if self.finished || (self.clip().looped && self.act.is_some() && self.timer_ms <= 0.0) =>
            {
                let act = self.act.clone();
                match act.filter(|a| a.steps.len() > step as usize + 1) {
                    Some(act) => self.begin_step(act, step + 1),
                    None => self.stand(),
                }
            }
            // What comes next may already have been decided by a script.
            State::Custom(_) if self.finished && self.run.then.is_none() && self.sort() != Sort::Object => self.stand(),
            State::Flinch if self.timer_ms <= 0.0 => self.stand(),
            State::Lying => {
                if !self.rebounds() && self.finished {
                    self.set(State::GetUp, Motion::Sit);
                }
            }
            // The crouch may be a held or looping frame, so it is timed as well.
            State::GetUp if self.finished || self.timer_ms < -300.0 => self.stand(),
            _ => {}
        }
    }

    /// A press of the jump key on the ground can be a skill of its own.
    fn rebounds(&mut self) -> bool {
        let quick = |l: &&Arc<Learned>| l.program.as_ref().is_some_and(|p| p.used("jump when down"));
        let Some(learned) = self.skills.values().find(quick).filter(|l| self.can_pay(l)).cloned() else { return false };
        let pressed = self.take_press(|p| p == Press::Jump).is_some();
        if pressed {
            self.pay_and_begin(learned);
        }
        pressed
    }

    pub(crate) fn turn(&mut self) {
        if self.control.x != 0 {
            self.left = self.control.x < 0;
        }
    }

    fn free(&mut self) {
        if self.try_skill() {
            return;
        }
        if self.wants_attack() {
            if self.state == State::Run && self.begin_instead("instead of dash attack", 12) {
                return;
            }
            if self.state == State::Run && self.body.attacks.contains_key(&Motion::DashAttack) {
                return self.begin_dash_attack();
            }
            self.turn();
            if self.begin_instead("instead of attack", 10) {
                return;
            }
            return if self.body.gun.is_some() { self.begin_shooting() } else { self.begin_attack(0) };
        }
        if self.take_press(|p| p == Press::Jump).is_some() && self.body.clips.contains_key(&Motion::Jump) {
            let speed = if self.state == State::Run { RUN } else { WALK };
            self.air_speed = [speed[0], speed[2]].map(|v| v * self.stats.move_speed * 0.001);
            self.set(State::JumpReady, Motion::Jump);
            self.leaps_back = None;
            self.vel = [0.0; 3];
            self.shooting.jump();
            return;
        }
        let Control { mut x, mut y, run, .. } = self.control;
        // Confused players go the other way; monsters do so in their own way.
        if self.sort() == Sort::Player && self.has(Status::Confuse) {
            (x, y) = (-x, -y);
        }
        // Those that cannot walk, such as flowers and seal stones, have no picture for it, and without one nothing hits.
        let rooted = !self.body.clips.contains_key(&Motion::Move);
        if x == 0 && y == 0 || rooted {
            if rooted && !self.control.backwards {
                self.turn();
            }
            if self.state != State::Stand {
                self.stand();
            }
            return;
        }
        // Running needs a sideways direction; turning around ends it.
        let turned = x != 0 && self.left != (x < 0);
        let facing = self.left;
        let run = run && x != 0 && !(self.state == State::Run && turned) && self.body.clips.contains_key(&Motion::Dash);
        let (state, motion, speed) =
            if run { (State::Run, Motion::Dash, RUN) } else { (State::Walk, Motion::Move, WALK) };
        self.turn();
        if self.control.backwards {
            self.left = facing;
        }
        if self.state != state {
            self.set(state, motion);
        }
        let diagonal = usize::from(x != 0 && y != 0);
        let rate = self.rate();
        self.vel = [f32::from(x) * speed[diagonal] * rate, f32::from(y) * speed[2 + diagonal] * rate, 0.0];
    }

    /// Attack motion `n` with its own attack. Also how monsters strike.
    pub fn begin_attack(&mut self, n: u8) {
        let motion = Motion::Attack(n);
        self.set(State::Attack(n), motion);
        self.swing = self.attack_of(motion).map(Swing::new);
        self.vel = [0.0; 3];
        self.slide(self.body.attack_step);
    }

    /// Play another of its scripts.
    pub(crate) fn begin_custom(&mut self, n: u8) {
        self.set(State::Custom(n), Motion::Etc(n));
        if self.sort() != Sort::Object {
            self.vel = [0.0; 3];
        }
    }

    fn begin_dash_attack(&mut self) {
        let speed = self.vel[0];
        self.set(State::DashAttack, Motion::DashAttack);
        self.swing = self.body.attacks.get(&Motion::DashAttack).cloned().map(Swing::new);
        let until = |n: &usize| self.clip().frames.iter().take(*n).map(|f| f.ms).sum::<f32>();
        let halt = Some(self.body.dash_brake).filter(|n| *n > 0).as_ref().map_or(self.clip().duration_ms(), until);
        let seconds = halt / 1000.0 / self.rate().max(0.01);
        self.vel = [speed, 0.0, 0.0];
        self.brake = speed.abs() / seconds.max(0.1);
    }

    fn think_dash_attack(&mut self) {
        let Some(miss) = self.body.dash_miss.filter(|m| m.frame == self.frame) else { return };
        if self.swing.as_ref().is_some_and(|s| !s.done.is_empty()) {
            return self.set_frame(miss.then);
        }
        self.begin_custom(miss.motion);
        self.vel = [miss.speed * self.forward(), 0.0, 0.0];
        self.brake = miss.brake;
    }

    fn slide(&mut self, [speed, brake, forward_speed, forward_brake]: [f32; 4]) {
        let forward = self.control.x != 0 && (self.control.x < 0) == self.left;
        let (speed, brake) = if forward { (forward_speed, forward_brake) } else { (speed, brake) };
        self.vel = [speed * self.forward() * self.rate(), 0.0, 0.0];
        self.brake = brake.abs();
    }

    fn try_skill(&mut self) -> bool {
        let wanted =
            self.queue.iter().filter_map(|w| if let Press::Skill(s) = w.press { self.skills.get(&s) } else { None });
        // Passive skills work by themselves; nobody uses them.
        let fits = |l: &Learned| self.forms.iter().all(|f| f.allows(&l.name, &l.info.command));
        let usable = |l: &&Arc<Learned>| l.info.active && fits(l) && self.opens(l) && self.can_pay(l);
        let Some(learned) = wanted.filter(usable).next().cloned() else { return false };
        if learned.program.as_ref().is_some_and(|p| p.has("ready")) {
            self.asks = Some(learned.skill);
            return false;
        }
        self.pay_and_begin(learned);
        true
    }

    /// Forget how the last motion was slowed down, and by which rules it fell.
    pub(crate) fn halt(&mut self) {
        (self.brake, self.harmless, self.fall_speed, self.turns_to_target) = (0.0, false, None, None);
    }

    /// Skills during which one can walk about.
    fn steer(&mut self) {
        let Some([across, deep]) = self.cast.as_ref().and_then(|c| c.steer) else { return };
        if matches!(self.state, State::Skill(..)) {
            let Control { x, y, .. } = self.control;
            (self.vel[0], self.vel[1]) = (f32::from(x) * across, f32::from(y) * deep);
        }
    }

    /// Go on jumping after having done something else in the air.
    pub(crate) fn back_to_jump(&mut self) {
        self.state = State::Jump;
        self.swing = None;
        self.halt();
        self.play(Motion::Jump);
        let [_, fall, _] = self.body.jump_frames;
        self.frame = if self.vel[2] > 0.0 { fall.saturating_sub(1) } else { fall };
    }

    /// How high its body reaches in the frame it shows.
    pub(crate) fn height(&self) -> f32 {
        let frame = self.clip().frames.get(self.frame);
        frame.into_iter().flat_map(|f| &f.body).map(|b| b.pos[2] + b.size[2]).fold(0.0, f32::max)
    }

    /// Whether someone can take hold of it.
    pub(crate) fn holdable(&self) -> bool {
        // Source: client 004adce0. What cannot reel or fall cannot be lifted either.
        let moves = [Motion::Damage(0), Motion::Down].iter().all(|m| self.body.clips.contains_key(m));
        let free = !self.untouchable() && self.held.is_none() && !self.has(Status::Freeze) && !self.has(Status::Stone);
        self.alive() && self.sort() != Sort::Object && self.grabable && moves && free
    }

    /// Take over what its maker told it: its blow, and how it sets off.
    pub(crate) fn be_given(&mut self, given: &rhai::Dynamic) {
        let Some(given) = given.read_lock::<rhai::Map>() else { return };
        let number = |key: &str| given.get(key).and_then(|d| d.as_float().ok().or(d.as_int().ok().map(|i| i as f64)));
        if let Some(swing) = &mut self.swing {
            if let Some(n) = number("power") {
                Arc::make_mut(&mut swing.info).damage = n as f32;
            }
            number("percent").into_iter().for_each(|n| swing.boost.rate = n as f32 * 0.01);
            number("plus").into_iter().for_each(|n| swing.boost.add = n as f32);
            number("unholy").into_iter().for_each(|n| swing.harder(&UNHOLY, n as f32 * 0.01));
            number("push").into_iter().for_each(|n| swing.push = n as f32);
            number("raise").into_iter().for_each(|n| swing.lift = n as f32);
            let spared = given.get("spare").and_then(|d| Some(d.read_lock::<Me>()?.id));
            swing.done.extend(spared);
        }
        number("size").into_iter().for_each(|n| self.scale = n as f32 * 0.01);
        let forward = self.forward();
        number("speed").into_iter().for_each(|n| self.vel[0] = n as f32 * forward);
    }

    pub(crate) fn begin_step(&mut self, act: Arc<Act>, n: u8) {
        let Some(step) = act.steps.get(n as usize).cloned() else { return self.stand() };
        self.act = Some(act.clone());
        self.set(State::Skill(act.skill, n), step.motion);
        // Fighters throw bombs with a picture that goes round and round. That once around is enough is a guess.
        self.timer_ms = self.clip().frames.iter().map(|f| f.ms).sum::<f32>() / self.rate().max(0.1);
        self.swing = None;
        self.launch = step.launch;
    }

    /// In the middle of a leap backwards.
    pub(crate) fn leaping_back(&self) -> bool {
        self.leaps_back.is_some() && matches!(self.state, State::Jump | State::JumpAttack)
    }

    fn steer_in_air(&mut self) {
        if let Some(speed) = self.leaps_back {
            (self.vel[0], self.vel[1]) = (speed, 0.0);
            return;
        }
        let Control { x, y, .. } = self.control;
        let pushed = self.shooting.recoil().filter(|_| self.state == State::JumpAttack);
        self.vel[0] = pushed.unwrap_or(f32::from(x) * self.air_speed[0]);
        self.vel[1] = f32::from(y) * self.air_speed[1];
        if self.state == State::Jump {
            self.turn();
        }
    }

    fn slow_down(&mut self, dt: f32) {
        if self.brake > 0.0 {
            let speed = (self.vel[0].abs() - self.brake * dt).max(0.0);
            self.vel[0] = speed * self.vel[0].signum();
        }
    }

    /// The height it stands at: some hover unless they were knocked down.
    fn floor(&self) -> f32 {
        let down = matches!(self.state, State::Thrown | State::Lying | State::GetUp | State::Dead);
        if down || self.grounded { 0.0 } else { self.body.floats }
    }

    fn fall(&mut self, dt: f32) {
        let floor = self.floor();
        let flying = matches!(self.state, State::Jump | State::JumpAttack | State::Thrown);
        // Scripts send fighters up and down too; only some objects fall by themselves.
        let scripted = !flying && (self.pos[2] > floor || self.vel[2] > 0.0);
        if !flying && !scripted {
            // Back up after a fall.
            self.pos[2] = (self.pos[2] + HOVER_SPEED * dt).min(floor).max(self.pos[2]);
            return;
        }
        let gravity = self.fall_speed.unwrap_or(match self.body.object.as_ref() {
            Some(o) if !o.falls => 0.0,
            _ => GRAVITY * (1.0 - self.stats.lightness * 0.01).max(0.1),
        });
        self.pos[2] += self.vel[2] * dt - 0.5 * gravity * dt * dt;
        self.vel[2] -= gravity * dt;
        if scripted {
            if self.pos[2] <= floor {
                (self.pos[2], self.vel[2]) = (floor, 0.0);
                if std::mem::take(&mut self.lands_still) {
                    self.vel = [0.0; 3];
                }
                self.cast.iter_mut().for_each(|c| c.landed = true);
            }
            return;
        }
        if self.pos[2] > 0.0 {
            return self.air_frame();
        }
        self.pos[2] = 0.0;
        let hit_ground_at = -self.vel[2];
        self.vel = [self.vel[0], self.vel[1], 0.0];
        if self.state != State::Thrown {
            self.set(State::Land, Motion::Jump);
            self.leaps_back = None;
            self.frame = self.body.jump_frames[2];
            self.vel = [0.0; 3];
        } else if !self.bounced && hit_ground_at > 100.0 {
            // Half the push; a quarter of the height is half the speed.
            self.bounced = true;
            self.vel = [self.vel[0] * 0.5, 0.0, hit_ground_at * 0.5];
        } else {
            self.vel = [0.0; 3];
            let frame = self.body.down_frames[1];
            self.set(if self.hp > 0.0 { State::Lying } else { State::Dead }, Motion::Down);
            self.frame = frame;
        }
    }

    /// Rising and falling have their own frames; the animation's holds wait for them.
    fn air_frame(&mut self) {
        let (last_rise, fall, last_fall) = match self.state {
            State::Jump => {
                let [_, fall, land] = self.body.jump_frames;
                (fall.saturating_sub(1), fall, land.saturating_sub(1))
            }
            State::Thrown => {
                let [fall, ground] = self.body.down_frames;
                (fall.saturating_sub(1), fall, ground.saturating_sub(1))
            }
            _ => return,
        };
        if self.vel[2] > 0.0 {
            self.frame = self.frame.min(last_rise);
        } else if self.frame < fall {
            (self.frame, self.frame_ms) = (fall, 0.0);
        } else {
            self.frame = self.frame.min(last_fall);
        }
    }

    pub fn flinch(&mut self, stun_ms: f32, push: f32, variant: u8) {
        if stun_ms <= 0.0 {
            return;
        }
        let motion = Motion::Damage(variant);
        self.set(State::Flinch, if self.body.clips.contains_key(&motion) { motion } else { Motion::Damage(0) });
        self.timer_ms = stun_ms;
        self.vel = [FLINCH_SPEED * push.signum(), 0.0, 0.0];
        self.brake = FLINCH_SPEED * 1000.0 / stun_ms.min(FLINCH_PUSH_MS);
    }

    /// Falls where it is and lies on the ground at once, without bouncing.
    pub fn lie_down(&mut self) {
        if self.alive() {
            self.throw(0.0, 0.0);
            self.bounced = true;
        }
    }

    /// `push` is signed by direction.
    pub fn throw(&mut self, push: f32, lift: f32) {
        let weight = self.stats.weight;
        self.set(State::Thrown, Motion::Down);
        self.bounced = false;
        self.vel = [launch_speed(push, weight), 0.0, launch_speed(lift, weight)];
        self.pos[2] = self.pos[2].max(0.1);
    }

    pub fn die(&mut self) {
        self.hp = 0.0;
        self.held = None;
        (self.mending, self.shields) = (Vec::new(), Vec::new());
        if self.body.scripts.contains_key(&self.actual(Motion::Last)) {
            self.set(State::Dead, Motion::Last);
        } else if self.sort() == Sort::Player || self.body.role.is_some() {
            // A fighter falls and stays there.
            let down = matches!(self.state, State::Lying | State::GetUp);
            self.set(State::Dead, Motion::Down);
            self.frame = self.body.down_frames[usize::from(down)];
            self.timer_ms = COLLAPSE_MS;
        } else {
            self.state = State::Dead;
            self.swing = None;
        }
        self.vel = [0.0; 3];
    }

    /// The last fall of a beaten fighter.
    fn collapse(&mut self, dt: f32, dt_ms: f32) {
        self.timer_ms -= dt_ms;
        if self.pos[2] > self.floor() {
            self.vel[2] -= GRAVITY * dt;
            self.pos[2] = (self.pos[2] + self.vel[2] * dt).max(self.floor());
        } else if self.timer_ms <= 0.0 {
            self.frame = self.body.down_frames[1];
        }
    }

    pub fn set_comfort(&mut self, comfort: Option<[f32; 5]>) {
        self.comfort = comfort;
        self.refresh_stats();
    }

    /// On a floor of a tower and in a duel all are equals, and elsewhere what they are.
    pub(crate) fn even_out(&mut self, equality: Option<&Equality>) {
        let who = match self.sort() {
            Sort::Object => return,
            Sort::Monster => Climber::Monster,
            Sort::Player if self.body.role.is_some() => Climber::Fighter,
            Sort::Player => Climber::Player,
        };
        let evening = equality.and_then(|t| t.evening(who, self.body.stats.level)).copied();
        if evening == self.evening {
            return;
        }
        let share = self.hp / self.stats.hp_max.max(1.0);
        self.evening = evening;
        self.refresh_stats();
        self.hp = self.stats.hp_max * share;
    }

    /// On the way to the next floor of a tower one gets some health and mana back, in percent. Skills that take cubes
    /// out of the bag, and those of the Awakening, have to wait for a share of their cooldown.
    pub fn climb(&mut self, recovery: f32, waits: [Option<f32>; 2], awakening: &[u16]) {
        if self.alive() {
            self.hp = (self.hp + self.stats.hp_max * recovery * 0.01).min(self.stats.hp_max);
            self.mp = (self.mp + self.stats.mp_max * recovery * 0.01).min(self.stats.mp_max);
        }
        let waiting = self.skills.iter().filter(|(_, l)| l.info.active).filter_map(|(skill, learned)| {
            let share = if awakening.contains(skill) { waits[1] } else { learned.info.dungeon.item.and(waits[0]) };
            Some((*skill, learned.cooldown_ms() * share?))
        });
        for (skill, ms) in waiting.collect::<Vec<_>>() {
            self.cooldowns.retain(|(s, _)| *s != skill);
            if ms > 0.0 {
                self.cool(skill, ms);
            }
        }
    }

    pub fn revive(&mut self, share: f32) {
        self.hp = (self.stats.hp_max * share).max(1.0);
        self.mp = self.mp.max(self.stats.mp_max * share);
        self.pos[2] = 0.0;
        self.stand();
    }

    /// Up again in another place, as if nothing had happened.
    pub fn begin_anew(&mut self, at: [f32; 2], left: bool) {
        self.cure(|_| true, -1);
        self.grudges.clear();
        (self.held, self.life_ms, self.control) = (None, None, Control::default());
        (self.hidden_ms, self.invincible_ms, self.freeze_ms) = (0.0, 0.0, 0.0);
        self.pos = [at[0], at[1], 0.0];
        self.left = left;
        self.revive(1.0);
    }

    /// From now on it only watches: nobody sees it, and nothing touches it.
    pub fn step_aside(&mut self) {
        self.team = NO_SIDE;
        (self.hidden_ms, self.swing) = (f32::INFINITY, None);
    }

    /// Swap to a body with new stats, such as after a level up or a new weapon.
    pub fn set_body(&mut self, body: Arc<Body>) {
        self.weapon_hit.clone_from(&body.weapon_hit);
        self.body = self.forms.iter().fold(body.clone(), |b, form| Arc::new(form.put_on(&b)));
        self.plain = body;
        self.frame = self.frame.min(self.clip().frames.len().saturating_sub(1));
        self.refresh_stats();
    }

    /// Take a form, on top of those it has.
    pub(crate) fn take_form(&mut self, form: Arc<Shape>) {
        self.forms.retain(|f| f.name != form.name);
        self.forms.push(form);
        self.set_body(self.plain.clone());
    }

    /// `false` if it did not have that form.
    pub(crate) fn leave_form(&mut self, name: &str) -> bool {
        let had = self.forms.len();
        self.forms.retain(|f| f.name != name);
        if self.forms.len() == had {
            return false;
        }
        self.set_body(self.plain.clone());
        true
    }

    /// Remember what stays with it to be seen.
    pub(crate) fn note_show(&mut self, show: &Show) {
        match show {
            Show::Attach { file, stay: true, .. } => {
                self.wears.retain(|s| !matches!(s, Show::Attach { file: f, .. } if f == file));
                self.wears.push(show.clone());
            }
            Show::Detach(file) => {
                self.wears.retain(|s| !matches!(s, Show::Attach { file: f, .. } | Show::Orbit { file: f, .. } if f == file));
            }
            Show::Orbit { file, .. } => {
                self.wears.retain(|s| !matches!(s, Show::Orbit { file: f, .. } if f == file));
                self.wears.push(show.clone());
            }
            Show::Dark(percent) => {
                self.wears.retain(|s| !matches!(s, Show::Dark(_)));
                if *percent > 0.0 {
                    self.wears.push(show.clone());
                }
            }
            Show::Trail { file, .. } => {
                self.wears.retain(|s| !matches!(s, Show::Trail { file: f, .. } if f == file));
                self.wears.push(show.clone());
            }
            Show::Pour { file, on, .. } => {
                self.wears.retain(|s| !matches!(s, Show::Pour { file: f, .. } if f == file));
                if *on {
                    self.wears.push(show.clone());
                }
            }
            Show::Form { name, on } => {
                self.wears.retain(|s| !matches!(s, Show::Form { name: n, .. } if n == name));
                if *on {
                    self.wears.push(show.clone());
                }
            }
            Show::Outline(colour) => {
                self.wears.retain(|s| !matches!(s, Show::Outline(_)));
                if colour.is_some() {
                    self.wears.push(show.clone());
                }
            }
            _ => {}
        }
    }

    /// A box of the current frame in room coordinates: low and high corners.
    pub fn place(&self, b: &Box3) -> [[f32; 2]; 3] {
        let (pos, size) = (b.pos.map(|p| p * self.scale), b.size.map(|s| s * self.scale));
        let x = if self.left { -pos[0] - size[0] } else { pos[0] };
        [(self.pos[0] + x, size[0]), (self.pos[1] + pos[1], size[1]), (self.pos[2] + pos[2], size[2])]
            .map(|(low, size)| [low, low + size])
    }
}

pub fn overlap(a: &[[f32; 2]; 3], b: &[[f32; 2]; 3]) -> bool {
    a.iter().zip(b).all(|(a, b)| a[0] < b[1] && b[0] < a[1])
}
