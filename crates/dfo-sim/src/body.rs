//! Everything about a kind of fighter that never changes during play:
//! its animations with their boxes, its attacks and its stats.

use crate::{
    code::{Program, Programs},
    fighters::{Role, Wardrobe},
    guns::GunKit,
    rules::Stats,
    status::Status,
};
use anyhow::{Context, Result};
use dfo_data::{
    Action, Ani, AttackInfo, Box3, Character, Clause, Command, Content, DamageType, Deed, Difficulty, Element, EquipLayer,
    Equipment, Form, Happening, Leap, List, Looks, Minds, Monster, Object, Particle, Powers, Skill, TARGETING, Tables, Throw, Voices,
    WeaponHit, normalize_job,
};
use dfo_formats::{Script, Token};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashMap},
    hash::Hash,
    sync::{Arc, Mutex, OnceLock},
};

/// Which animation plays. The client and server agree on these, and a skill
/// names one, so nothing needs to know file paths during play.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Motion {
    Waiting,
    Move,
    Sit,
    Damage(u8),
    Down,
    Overturn,
    Jump,
    JumpAttack,
    Dash,
    DashAttack,
    GetItem,
    Rest,
    SimpleRest,
    SimpleMove,
    Attack(u8),
    Etc(u8),
    /// Getting ready to throw and then throwing, in four ways.
    Throw(u8),
    /// A script that takes the place of another one during play.
    Extra(u8),
    /// What an object does last.
    Last,
    /// Gathering strength for a buff.
    Buff,
}

impl From<Deed> for Motion {
    /// What a fighter plays for something a script names.
    fn from(deed: Deed) -> Self {
        match deed {
            Deed::Move => Self::Move,
            Deed::Damage(n) => Self::Damage(n.saturating_sub(1)),
            Deed::Down | Deed::Hold => Self::Down,
            Deed::Sit => Self::Sit,
            Deed::Overturn => Self::Overturn,
            Deed::Die => Self::Last,
            Deed::Attack(n) => Self::Attack(n),
            Deed::Custom(n) => Self::Etc(n),
            Deed::Stand | Deed::Guard | Deed::Default => Self::Waiting,
        }
    }
}

const NAMED: [(Motion, &str); 15] = [
    (Motion::Waiting, "waiting"),
    (Motion::Move, "move"),
    (Motion::Sit, "sit"),
    (Motion::Damage(0), "damage 1"),
    (Motion::Damage(1), "damage 2"),
    (Motion::Down, "down"),
    (Motion::Overturn, "overturn"),
    (Motion::Jump, "jump"),
    (Motion::JumpAttack, "jumpattack"),
    (Motion::Dash, "dash"),
    (Motion::DashAttack, "dashattack"),
    (Motion::GetItem, "getitem"),
    (Motion::Buff, "buff"),
    (Motion::SimpleRest, "simple rest"),
    (Motion::SimpleMove, "simple move"),
];

/// A motion by the name that forms call it: one of the named, or `attack 0`, `etc 9` and so on.
pub fn motion_named(name: &str) -> Option<Motion> {
    if let Some((motion, _)) = NAMED.iter().chain(&THROWS).chain(&[(Motion::Rest, "rest")]).find(|(_, n)| *n == name) {
        return Some(*motion);
    }
    let (kind, n) = name.rsplit_once(' ')?;
    let n = n.parse().ok()?;
    match kind {
        "attack" => Some(Motion::Attack(n)),
        "etc" => Some(Motion::Etc(n)),
        _ => None,
    }
}

const THROWS: [(Motion, &str); 8] = [
    (Motion::Throw(0), "throw 1-1"),
    (Motion::Throw(1), "throw 1-2"),
    (Motion::Throw(2), "throw 2-1"),
    (Motion::Throw(3), "throw 2-2"),
    (Motion::Throw(4), "throw 3-1"),
    (Motion::Throw(5), "throw 3-2"),
    (Motion::Throw(6), "throw 4-1"),
    (Motion::Throw(7), "throw 4-2"),
];

/// Pick a motion's file out of a character, monster or equipment layer.
pub fn motion_files<'a>(
    motions: &'a std::collections::BTreeMap<String, String>,
    attacks: &'a [Option<String>],
    etc: &'a [Option<String>],
) -> impl Iterator<Item = (Motion, &'a str)> {
    let list = |files: &'a [Option<String>], make: fn(u8) -> Motion| {
        files.iter().enumerate().filter_map(move |(i, f)| Some((make(u8::try_from(i).ok()?), f.as_deref()?)))
    };
    NAMED
        .iter()
        .chain(std::iter::once(&(Motion::Rest, "rest")))
        .chain(&THROWS)
        .filter_map(|(m, name)| Some((*m, motions.get(*name)?.as_str())))
        .chain(list(attacks, Motion::Attack))
        .chain(list(etc, Motion::Etc))
}

/// The scripts behind a monster's or object's motions.
pub type Scripts = BTreeMap<Motion, Arc<Action>>;

fn numbered(list: &[Option<Arc<Action>>], make: fn(u8) -> Motion) -> impl Iterator<Item = (Motion, Arc<Action>)> {
    list.iter().enumerate().filter_map(move |(i, a)| Some((make(u8::try_from(i).ok()?), a.clone()?)))
}

pub fn monster_scripts(m: &Monster) -> Scripts {
    let named = NAMED.iter().filter_map(|(motion, name)| Some((*motion, m.actions.get(*name)?.clone())));
    let attacks = numbered(&m.attack_actions, Motion::Attack);
    let last = m.actions.get("die").map(|a| (Motion::Last, a.clone()));
    named.chain(attacks).chain(numbered(&m.etc_actions, Motion::Etc)).chain(last).collect()
}

pub fn object_scripts(o: &Object) -> Scripts {
    let first = o.action.clone().map(|a| (Motion::Waiting, a));
    let last = o.last_action.clone().map(|a| (Motion::Last, a));
    first.into_iter().chain(numbered(&o.etc_actions, Motion::Etc)).chain(last).collect()
}

/// Scripts that others switch to, in the order they are first named. The client
/// and server both count them this way, so `Motion::Extra` means the same to both.
pub fn extra_scripts(content: &Content, scripts: &Scripts) -> Vec<(String, Arc<Action>)> {
    let mut found: Vec<(String, Arc<Action>)> = Vec::new();
    let mut open: Vec<Arc<Action>> = scripts.values().cloned().collect();
    while let Some(action) = open.pop() {
        for command in action.behaviors.iter().flatten() {
            let Command::ChangeAction { file, .. } = command else { continue };
            if found.iter().any(|(f, _)| f == file) || !content.exists(file) || found.len() > 250 {
                continue;
            }
            if let Ok(next) = Action::load(content, file).map(Arc::new) {
                found.push((file.clone(), next.clone()));
                open.push(next);
            }
        }
    }
    found
}

/// How far a fist reaches beyond the box one can be hit in, and to each side; and how near to its furthest it strikes.
const FIST: f32 = 10.0;
const FIST_DEPTH: f32 = 12.0;
const NEARLY: f32 = 4.0;

/// Frames this long are "hold until something happens".
const HOLD_MS: u32 = 10_000;

#[derive(Debug, Clone)]
pub struct ClipFrame {
    pub ms: f32,
    pub hits: Vec<Box3>,
    pub body: Vec<Box3>,
    pub armor: DamageType,
}

#[derive(Debug, Clone, Default)]
pub struct Clip {
    pub frames: Vec<ClipFrame>,
    pub looped: bool,
}

impl Clip {
    fn new(ani: &Ani) -> Self {
        let frames = ani.frames.iter().map(|f| ClipFrame {
            ms: f.delay as f32,
            hits: f.attack_boxes.clone(),
            body: f.damage_boxes.clone(),
            armor: f.damage_type,
        });
        Self { frames: frames.collect(), looped: ani.looped }
    }

    /// The boxes of a blow are in the weapon's animation for some classes. Without one, whatever of the body reaches
    /// furthest ahead strikes: the fist, or the foot. Ours: the original has no boxes for that.
    fn strike_with_bare_hands(&mut self) {
        let reach = |b: &Box3| b.pos[0] + b.size[0];
        let ahead = |f: &ClipFrame| f.body.iter().map(reach).fold(0.0, f32::max);
        let furthest = self.frames.iter().map(ahead).fold(0.0, f32::max);
        if furthest <= 0.0 || self.frames.iter().any(|f| !f.hits.is_empty()) {
            return;
        }
        for frame in &mut self.frames {
            let Some(limb) = frame.body.iter().max_by(|a, b| reach(a).total_cmp(&reach(b))) else { continue };
            if reach(limb) >= furthest - NEARLY {
                let hit = Box3 {
                    pos: [0.0, -FIST_DEPTH, limb.pos[2]],
                    size: [reach(limb) + FIST, 2.0 * FIST_DEPTH, limb.size[2]],
                };
                frame.hits.push(hit);
            }
        }
    }

    pub fn duration_ms(&self) -> f32 {
        self.frames.iter().map(|f| f.ms).sum()
    }

    fn after_holds(&self) -> impl Iterator<Item = usize> {
        let last = self.frames.len().saturating_sub(1);
        self.frames.iter().enumerate().filter(|(_, f)| f.ms >= HOLD_MS as f32).map(move |(i, _)| (i + 1).min(last))
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Sort {
    #[default]
    Player,
    Monster,
    Object,
}

/// What becomes of a running attack that needs to land: on `frame` it goes on at
/// `then` if it did, and else ends in one of the fighter's own motions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DashMiss {
    pub frame: usize,
    pub then: usize,
    pub motion: u8,
    pub speed: f32,
    pub brake: f32,
}

impl DashMiss {
    fn read(n: &[f64]) -> Option<Self> {
        let &[frame, then, motion, speed, brake] = n else { return None };
        Some(Self {
            frame: frame as usize,
            then: then as usize,
            motion: motion as u8,
            speed: speed as f32,
            brake: brake as f32,
        })
    }
}

#[derive(Debug, Clone, Default)]
pub struct Body {
    pub name: String,
    pub sort: Sort,
    /// Its number in the list of monsters or objects, or a player's job.
    pub index: i32,
    pub categories: Vec<String>,
    pub scripts: Scripts,
    /// Which motion each replacing script is.
    pub extras: HashMap<String, Motion>,
    /// Attack infos that scripts switch to, by file.
    pub other_attacks: HashMap<String, Arc<AttackInfo>>,
    pub object: Option<Arc<Object>>,
    /// How far it blocks to each side and in depth.
    pub reach: [f32; 2],
    /// How high above the ground it hovers.
    pub floats: f32,
    /// What it shouts when it first notices someone.
    pub alarm: Option<String>,
    pub clips: HashMap<Motion, Clip>,
    pub attacks: HashMap<Motion, Arc<AttackInfo>>,
    /// Attacks that programs switch to.
    pub etc_attacks: Vec<Option<Arc<AttackInfo>>>,
    /// A monster's or object's `[int data]`, for its program, and the levels its kind can have.
    pub numbers: Vec<i32>,
    /// Percent more of each of a monster's values (as in the tables of strength) per level of the skill that calls it.
    pub skill_rise: [f32; 10],
    pub levels: [u32; 2],
    /// The files of a monster's or object's `[etc motion]`, which programs also put upon somebody.
    pub pictures: Vec<Option<String>>,
    /// The kind of weapon in hand, as its class counts them.
    pub weapon: Option<u32>,
    /// Its file.
    pub weapon_file: Option<String>,
    /// What an object does, if that was code.
    pub program: Option<Arc<Program>>,
    pub weapon_hit: Option<WeaponHit>,
    /// What worn things do when something happens, and how they change skills.
    pub gear: Arc<Powers>,
    /// Of its weapon.
    pub element: Element,
    /// Kind, share and grade of each piece of armor, for the masteries.
    pub armor: Vec<(&'static str, f32, u32)>,
    /// For those who shoot instead of striking.
    pub gun: Option<Arc<GunKit>>,
    pub combo_frames: Vec<usize>,
    /// Speed and slowdown of an attack's step, then the same with forward held.
    pub attack_step: [f32; 4],
    /// A running attack comes to a halt over this many frames.
    pub dash_brake: usize,
    pub dash_miss: Option<DashMiss>,
    /// Frames of `jump`: take off, start falling, land.
    pub jump_frames: [usize; 3],
    /// Frames of `down`: falling, on the ground.
    pub down_frames: [usize; 2],
    pub stats: Stats,
    /// Those that think for themselves.
    pub habits: Option<Habits>,
    /// Who it is, for player characters the computer plays.
    pub role: Option<Arc<Role>>,
    /// What a monster says, in the order of its file. Its program says when.
    pub lines: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct Habits {
    pub attack_delay_ms: f32,
    /// Attacks that can actually hit, for monsters that choose by weight.
    pub attacks: Vec<Choice>,
    pub superarmor_on_attack: bool,
    /// Decision trees, for monsters that have them.
    pub minds: Option<Arc<Minds>>,
    pub think_ms: f32,
    pub move_think_ms: f32,
    pub cooldowns: Vec<f32>,
    pub keep_distance: f32,
    pub turns_to_target: bool,
    pub keep_range: [f32; 4],
    pub looks: Looks,
    /// Percent chance to follow the movement plan, and how often that is rolled.
    pub obedience: f32,
    pub obedience_ms: f32,
    /// How much each thing about a target counts, in the order of `TARGETING`.
    pub targeting: [f32; TARGETING.len()],
    pub throws: Vec<Throw>,
    pub leaps: Vec<Leap>,
}

/// An attack of an older monster and when to use it.
#[derive(Debug, Clone, PartialEq)]
pub struct Choice {
    pub attack: u8,
    pub weight: f32,
    /// Far and near to the front, back, above and below, if the script says so.
    pub area: Option<[f32; 8]>,
}

pub(crate) type Cache<K, V> = Mutex<HashMap<K, Arc<V>>>;

/// Keep what was loaded. Two threads may load the same thing once each; that is harmless.
pub(crate) fn cached<K: Eq + Hash, V>(cache: &Cache<K, V>, key: K, load: impl FnOnce() -> Result<V>) -> Result<Arc<V>> {
    if let Some(found) = cache.lock().expect("loading never panics").get(&key) {
        return Ok(found.clone());
    }
    let loaded = Arc::new(load()?);
    cache.lock().expect("loading never panics").insert(key, loaded.clone());
    Ok(loaded)
}

/// The numbers in `data/skill/*.sd`: a name, then its value.
fn tuned(content: &Content) -> HashMap<String, f32> {
    let files = ["swordman", "fighter", "gunner", "mage", "priest"];
    let scripts = files.iter().filter_map(|f| content.script(&format!("data/skill/{f}.sd")).ok());
    let pairs = |s: &Script| -> Vec<(String, f32)> {
        let pair = |t: &[Token]| Some((t[0].as_str()?.to_owned(), t[1].as_f64()? as f32));
        s.tokens.windows(2).filter_map(pair).collect()
    };
    scripts.flat_map(|s| pairs(&s)).collect()
}

/// Loads bodies and remembers the files they share.
pub struct Library {
    pub content: Arc<Content>,
    pub tables: Tables,
    pub monsters: List,
    pub objects: List,
    pub characters: List,
    /// Those the computer plays.
    pub fighters: List,
    pub(crate) wardrobe: OnceLock<Wardrobe>,
    voices: HashMap<i32, Voices>,
    pub(crate) bodies: Cache<(Sort, i32, u32, usize), Body>,
    minds: Cache<(i32, usize), Minds>,
    particles: Cache<String, Particle>,
    skills: Cache<String, Skill>,
    shapes: Cache<String, Shape>,
    strikes: Cache<String, AttackInfo>,
    clips: Cache<String, Clip>,
    pub programs: Programs,
    /// Numbers that the skills' code looks up by name.
    pub tuned: HashMap<String, f32>,
}

/// A form a fighter can take, with the files it needs.
#[derive(Debug, Default)]
pub struct Shape {
    pub name: String,
    pub form: Form,
    clips: HashMap<Motion, Clip>,
}

impl Shape {
    /// What becomes of a body in this form.
    pub(crate) fn put_on(&self, body: &Body) -> Body {
        let mut clips = body.clips.clone();
        if self.form.whole
            && let Some(still) = self.clips.get(&Motion::Waiting)
        {
            clips.values_mut().for_each(|c| c.clone_from(still));
        }
        clips.extend(self.clips.iter().map(|(m, c)| (*m, c.clone())));
        for (motion, own) in &self.form.motions {
            let (Some(motion), Some(own)) = (motion_named(motion), motion_named(own)) else { continue };
            let Some(mut clip) = body.clips.get(&own).cloned() else { continue };
            if body.weapon.is_none() {
                clip.strike_with_bare_hands();
            }
            clips.insert(motion, clip);
        }
        let shaped = Body::with_clips(clips);
        let mut attacks = body.attacks.clone();
        for (motion, n) in &self.form.attacks {
            let info = body.etc_attacks.get(*n).cloned().flatten();
            attacks.extend(motion_named(motion).zip(info));
        }
        let chain = &self.form.combo_frames;
        Body {
            clips: shaped.clips,
            jump_frames: shaped.jump_frames,
            down_frames: shaped.down_frames,
            attacks,
            dash_miss: body.dash_miss.filter(|_| !self.form.sure_footed),
            combo_frames: if chain.is_empty() { body.combo_frames.clone() } else { chain.clone() },
            ..body.clone()
        }
    }

    /// Whether this skill can be used in it. Buffs always can.
    pub(crate) fn allows(&self, skill: &str, command: &[String]) -> bool {
        let list = &self.form.skills;
        list.is_empty() || list.iter().any(|s| s == skill) || command.iter().any(|c| c.contains("BUFF"))
    }
}

impl Library {
    pub fn new(content: Arc<Content>) -> Result<Self> {
        Ok(Self {
            tables: Tables::load(&content)?,
            monsters: content.list("monster/monster.usa.lst")?,
            objects: {
                let mut objects = content.list("passiveobject/passiveobject.usa.lst")?;
                dfo_data::add_performers(&content, &mut objects);
                objects
            },
            characters: content.list("character/character.usa.lst")?,
            fighters: dfo_data::fighter_list(&content).unwrap_or_default(),
            wardrobe: OnceLock::new(),
            voices: Voices::of_monsters(&content),
            bodies: Cache::default(),
            minds: Cache::default(),
            particles: Cache::default(),
            skills: Cache::default(),
            shapes: Cache::default(),
            strikes: Cache::default(),
            clips: Cache::default(),
            programs: Programs::default(),
            tuned: tuned(&content),
            content,
        })
    }

    fn clips<'a>(
        &self,
        files: impl Iterator<Item = (Motion, &'a str)>,
        worn: &[(EquipLayer, bool)],
    ) -> Result<HashMap<Motion, Clip>> {
        let mut clips = HashMap::new();
        for (motion, file) in files {
            // A few shipped scripts name animations that were never shipped.
            if self.content.exists(file) {
                clips.insert(motion, Clip::new(&Ani::load(&self.content, file)?));
            }
        }
        // The arms carry the attack boxes; take them from one layer
        // only, since front and back layers repeat the same box.
        for (layer, _) in worn.iter().filter(|(_, arms)| *arms) {
            for (motion, file) in motion_files(&layer.motions, &layer.attack_motions, &layer.etc_motions) {
                let Some(clip) = clips.get_mut(&motion).filter(|_| self.content.exists(file)) else { continue };
                let swing = Ani::load(&self.content, file)?;
                for (frame, extra) in clip.frames.iter_mut().zip(&swing.frames) {
                    if frame.hits.is_empty() {
                        frame.hits.clone_from(&extra.attack_boxes);
                    }
                }
            }
        }
        Ok(clips)
    }

    pub fn particle(&self, file: &str) -> Result<Arc<Particle>> {
        cached(&self.particles, file.to_owned(), || Particle::load(&self.content, file))
    }

    pub fn shape(&self, name: &str) -> Result<Arc<Shape>> {
        cached(&self.shapes, name.to_owned(), || {
            let form = Form::load(&self.content, name)?;
            let files = form.motions.iter().filter(|(_, file)| motion_named(file).is_none());
            let files = files.filter_map(|(motion, file)| Some((motion_named(motion)?, file.as_str())));
            Ok(Shape { name: name.to_owned(), clips: self.clips(files, &[])?, form })
        })
    }

    pub fn skill(&self, file: &str) -> Result<Arc<Skill>> {
        cached(&self.skills, file.to_owned(), || Skill::load(&self.content, file))
    }

    pub fn attack_info(&self, file: &str) -> Option<Arc<AttackInfo>> {
        cached(&self.strikes, file.to_lowercase(), || AttackInfo::load(&self.content, &file.to_lowercase())).ok()
    }

    /// An animation on its own, for its boxes. `file` goes without its ending.
    pub(crate) fn clip(&self, file: &str) -> Option<Arc<Clip>> {
        let file = format!("{}.ani", file.to_lowercase());
        cached(&self.clips, file.clone(), || Ok(Clip::new(&Ani::load(&self.content, &file)?))).ok()
    }

    /// Add the scripts, and what they can switch to.
    fn script(&self, body: &mut Body, scripts: Scripts) -> Result<()> {
        let extras = extra_scripts(&self.content, &scripts);
        let names = extras.iter().enumerate().map(|(i, (file, _))| (file.clone(), Motion::Extra(i as u8)));
        body.extras = names.collect();
        let extra = extras.into_iter().enumerate().map(|(i, (_, action))| (Motion::Extra(i as u8), action));
        body.scripts = scripts.into_iter().chain(extra).collect();
        let files = body.scripts.iter().filter(|(m, _)| !body.clips.contains_key(m));
        let files: Vec<_> = files.filter_map(|(m, a)| Some((*m, a.ani.clone()?))).collect();
        body.clips.extend(self.clips(files.iter().map(|(m, f)| (*m, f.as_str())), &[])?);
        // Some actions have no animation and only start something else.
        if let Some(still) = body.clips.get(&Motion::Waiting).cloned() {
            for motion in body.scripts.keys() {
                body.clips.entry(*motion).or_insert_with(|| still.clone());
            }
        }
        for (motion, action) in &body.scripts {
            body.attacks.extend(self.attack(&action.attack).map(|a| (*motion, a)));
            for command in action.behaviors.iter().flatten() {
                if let Command::ChangeAttack(Some(file)) = command {
                    let attack = self.attack(&Some(file.clone()));
                    body.other_attacks.extend(attack.map(|a| (file.clone(), a)));
                }
            }
            // An attack that names no blow, but waits for whom it touches (the Invader's leap), touches without harm.
            let waits = action.triggers.iter().flat_map(|t| &t.clauses).any(|c| matches!(c, Clause::On(Happening::Struck)));
            if waits && matches!(motion, Motion::Attack(_)) {
                body.attacks.entry(*motion).or_insert_with(|| Arc::new(AttackInfo::parse(&Default::default())));
            }
        }
        Ok(())
    }

    fn attack(&self, file: &Option<String>) -> Option<Arc<AttackInfo>> {
        let file = file.as_ref().filter(|f| self.content.exists(f))?;
        AttackInfo::load(&self.content, file).ok().map(Arc::new)
    }

    pub fn player(&self, job: i32, grow_type: usize, level: u32, worn: &[Equipment]) -> Result<Body> {
        self.character(job, grow_type, level, worn, &|_| {})
    }

    /// `change` gets at what the level gives, before gear adds to it.
    pub(crate) fn character(
        &self,
        job: i32,
        grow_type: usize,
        level: u32,
        worn: &[Equipment],
        change: &dyn Fn(&mut dfo_data::Stats),
    ) -> Result<Body> {
        let file = self.characters.get(&job).with_context(|| format!("no character class {job}"))?;
        let c = Character::load(&self.content, file)?;
        let layers: Vec<_> =
            worn.iter().flat_map(|e| e.layers_for(&c.job).map(|l| (l.clone(), e.slot == "weapon"))).collect();
        let mut clips = self.clips(motion_files(&c.motions, &c.attack_motions, &c.etc_motions), &layers)?;
        if !worn.iter().any(|e| e.slot == "weapon") {
            let blows = clips.iter_mut().filter(|(m, _)| matches!(m, Motion::Attack(_) | Motion::DashAttack | Motion::JumpAttack));
            blows.for_each(|(_, clip)| clip.strike_with_bare_hands());
        }

        let mut attacks = HashMap::new();
        let mut add = |motion, file: &Option<String>| attacks.extend(self.attack(file).map(|a| (motion, a)));
        add(Motion::JumpAttack, &c.jump_attack);
        add(Motion::DashAttack, &c.dash_attack);
        c.attacks.iter().enumerate().for_each(|(i, f)| add(Motion::Attack(i as u8), f));

        let mut s = c.stats_at(level, grow_type);
        change(&mut s);
        worn.iter().for_each(|e| s.add_scaled(&e.stats, 1.0));
        let powers = Powers::of(worn);
        s.add_scaled(&powers.stats, 1.0);
        let get = |stat: &str| s.get(stat) as f32;
        let weapon = worn.iter().find(|e| e.slot == "weapon");
        let [counts, slows] = self.tables.burden;
        let burden = (worn.iter().map(|e| e.weight).sum::<f64>() / 1000.0 * counts * slows) as f32;
        let swing = |stat: &str| {
            weapon.and_then(|w| w.ranges.get(stat)).map_or((0.0, 0.0), |&(low, high)| (low as f32, high as f32))
        };
        let all = get("all elemental resistance");
        let stats = Stats {
            level,
            hp_max: get("hp max"),
            mp_max: get("mp max"),
            hp_regen: get("hp regen speed"),
            mp_regen: get("mp regen speed"),
            strength: get("physical attack"),
            vitality: get("physical defense"),
            intelligence: get("magical attack"),
            spirit: get("magical defense"),
            physical_attack: swing("equipment physical attack"),
            magical_attack: swing("equipment magical attack"),
            physical_defense: get("equipment physical defense"),
            magical_defense: get("equipment magical defense"),
            hit_rate: -10.0 * get("stuck"),
            evasion: get("stuck resistance"),
            physical_cut: get("physical damage cut"),
            magical_cut: get("magical damage cut"),
            physical_critical: get("physical critical hit"),
            magical_critical: get("magical critical hit"),
            weapon_level: weapon.map_or(0, |w| w.grade),
            resistance: ["fire", "water", "dark", "light"].map(|e| get(&format!("{e} resistance")) + all),
            tolerance: Status::ALL
                .map(|(_, name)| get(&format!("{name} resistance")) + get("all activestatus resistance")),
            move_speed: get("move speed") - burden,
            attack_speed: get("attack speed"),
            cast_speed: get("cast speed"),
            hit_recovery: get("hit recovery"),
            jump_power: get("jump power"),
            weight: get("weight"),
            carries: get("inventory limit"),
            ..Stats::default()
        };
        // Anything the original keeps in code lives in our own class files.
        let class = format!("remake/class/{}.cls", normalize_job(&c.job));
        let class = self.content.script(&class).unwrap_or_default();
        let step = class.numbers("attack step").unwrap_or_default();
        let gun = weapon.map(|w| GunKit::load(&self.content, &class, w)).transpose()?.flatten();
        let hit = c.weapon_hits.get(weapon.map_or(0, |w| w.sub_type as usize)).cloned();
        Ok(Body {
            etc_attacks: c.etc_attacks.iter().map(|f| self.attack(f)).collect(),
            weapon: weapon.map(|w| w.sub_type),
            weapon_file: weapon.map(|w| w.file.clone()),
            gear: Arc::new(powers),
            element: weapon.map(|w| w.element).unwrap_or_default(),
            armor: worn.iter().filter_map(armor_of).collect(),
            name: c.job,
            reach: c.width.map(|w| w / 2.0),
            attacks,
            weapon_hit: hit,
            gun,
            combo_frames: class.numbers("combo frames").unwrap_or_default().iter().map(|&f| f as usize).collect(),
            attack_step: std::array::from_fn(|i| step.get(i).copied().unwrap_or(0.0) as f32),
            dash_brake: class.numbers("dash attack brake").and_then(|n| n.first().copied()).unwrap_or(0.0) as usize,
            dash_miss: class.numbers("dash attack miss").and_then(|n| DashMiss::read(&n)),
            stats,
            ..Body::with_clips(clips)
        })
    }

    /// `difficulty` is 0 (normal) to 3 (king).
    pub fn monster(&self, index: i32, level: u32, difficulty: usize) -> Result<Arc<Body>> {
        let key = (Sort::Monster, index, level, difficulty);
        cached(&self.bodies, key, || self.load_monster(index, level, difficulty))
    }

    /// Something thrown or left behind. It hits as hard as whoever made it, so
    /// its own stats only matter if nobody did.
    pub fn object(&self, index: i32, level: u32) -> Result<Arc<Body>> {
        cached(&self.bodies, (Sort::Object, index, level, 0), || self.load_object(index, level))
    }

    fn load_object(&self, index: i32, level: u32) -> Result<Body> {
        let file = self.objects.get(&index).with_context(|| format!("no object {index}"))?;
        let o = Object::load(&self.content, file)?;
        let waiting = o.ani.as_deref().map(|f| (Motion::Waiting, f));
        let etc = o.etc_anis.iter().enumerate().filter_map(|(i, f)| Some((Motion::Etc(i as u8), f.as_deref()?)));
        let clips = self.clips(waiting.into_iter().chain(etc), &[])?;
        let mut attacks: HashMap<_, _> = self.attack(&o.attack).map(|a| (Motion::Waiting, a)).into_iter().collect();
        for (i, file) in o.etc_attacks.iter().enumerate() {
            attacks.extend(self.attack(file).map(|a| (Motion::Etc(i as u8), a)));
        }
        let base = self.tables.monster(level);
        let stats = Stats {
            level,
            hp_max: o.hp_max.or(o.wear.as_ref().map(|w| w.hp)).unwrap_or(1.0),
            strength: base.strength as f32,
            intelligence: base.intelligence as f32,
            physical_attack: (base.physical_attack as f32, base.physical_attack as f32),
            magical_attack: (base.magical_attack as f32, base.magical_attack as f32),
            weapon_level: level,
            move_speed: 1000.0,
            attack_speed: 1000.0,
            cast_speed: 1000.0,
            weight: 60_000.0,
            physical_cut: 0.0,
            magical_cut: 0.0,
            carries: 0.0,
            ..Stats::default()
        };
        // `icewave1` to `icewave6` can share `icewave`.
        let stem = file.trim_end_matches(".obj");
        // What creatures do is in one folder: `faras.rhai` and `faras_over.rhai`.
        let performed = stem.split_once(".cre#").map(|(file, skill)| {
            let name = file.rsplit('/').next().unwrap_or(file);
            format!("creature/{name}{}", if skill == "overskill" { "_over" } else { "" })
        });
        let stem = performed.as_deref().unwrap_or(stem);
        // Things of the map come in sizes and look several ways: `swamplarge`, `dragonheadsideleft`.
        let mut names = vec![stem, stem.trim_end_matches(|c: char| c.is_ascii_digit())];
        if stem.starts_with("passiveobject/mapobject/") {
            const KINDS: [&str; 9] = ["small", "medium", "large", "left", "right", "rolling", "side", "front", "_"];
            while let Some(shorter) = names.last().and_then(|n| KINDS.iter().find_map(|k| n.strip_suffix(k))) {
                names.push(shorter);
            }
        }
        let program = names
            .iter()
            .find_map(|s| self.programs.get(&self.content, &format!("remake/{s}.rhai")));
        let mut body = Body {
            etc_attacks: o.etc_attacks.iter().map(|f| self.attack(f)).collect(),
            numbers: o.numbers.clone(),
            pictures: o.etc_anis.clone(),
            program,
            name: o.name.clone(),
            sort: Sort::Object,
            index,
            reach: o.width.map(|w| w / 2.0),
            attacks,
            stats,
            ..Body::with_clips(clips)
        };
        self.script(&mut body, object_scripts(&o))?;
        body.object = Some(Arc::new(o));
        Ok(body)
    }

    fn load_monster(&self, index: i32, level: u32, difficulty: usize) -> Result<Body> {
        let file = self.monsters.get(&index).with_context(|| format!("no monster {index}"))?;
        let m = Monster::load(&self.content, file)?;
        let mut layers = Vec::new();
        for (item, _) in &m.equipment {
            let path = format!("equipment/{item}");
            if self.content.exists(&path) {
                let item = Equipment::load(&self.content, &path)?;
                layers.extend(item.layers.into_iter().map(|l| (l, item.slot == "weapon")));
            }
        }
        // Some strike with an arm that isn't called a weapon.
        layers.sort_by_key(|(_, weapon)| !weapon);
        layers.iter_mut().for_each(|(_, arms)| *arms = true);
        let clips = self.clips(motion_files(&m.motions, &m.attack_motions, &m.etc_motions), &layers)?;
        let attacks: HashMap<_, _> = m
            .attacks
            .iter()
            .enumerate()
            .filter_map(|(i, f)| Some((Motion::Attack(i as u8), self.attack(f)?)))
            .collect();
        let hard: &Difficulty = &self.tables.difficulty[difficulty.min(3)];
        let scripts = monster_scripts(&m);
        let program = self.programs.get(&self.content, &format!("remake/{}.rhai", file.trim_end_matches(".mob")));
        let attacks_by_script = |i: usize| scripts.contains_key(&Motion::Attack(i as u8));
        let usable = (0..m.attack_motions.len()).filter_map(|i| {
            let motion = Motion::Attack(i as u8);
            let can_hit = clips.get(&motion)?.frames.iter().any(|f| !f.hits.is_empty());
            let row = m.attack_kinds.get(i);
            // The program does these when it sees fit.
            if program.is_some() && row.and_then(|row| row.get(3)) == Some(&0.0) {
                return None;
            }
            let weight = row.and_then(|row| row.first()).copied().unwrap_or(1.0) as f32;
            let area = row.and_then(|row| row.get(4..12)).map(|r| std::array::from_fn(|i| r[i] as f32));
            let throws = m.throws.iter().any(|t| t.attack == i);
            let works = program.is_some() || attacks_by_script(i) || throws || (can_hit && attacks.contains_key(&motion));
            works.then_some(Choice { attack: i as u8, weight, area })
        });
        let files = m.minds.get(difficulty.min(m.minds.len().saturating_sub(1)));
        let minds =
            files.map(|files| cached(&self.minds, (index, difficulty), || files.load(&self.content))).transpose()?;
        let habits = Habits {
            attack_delay_ms: m.attack_delay as f32,
            attacks: usable.collect(),
            superarmor_on_attack: m.superarmor_on_attack,
            minds,
            think_ms: m.think_ms,
            move_think_ms: m.move_think_ms,
            cooldowns: m.cooldowns.clone(),
            keep_distance: m.keep_distance,
            turns_to_target: m.turns_to_target,
            keep_range: m.keep_range,
            looks: m.looks,
            obedience: m.intelligence.map_or(100.0, |i| i[1]),
            obedience_ms: m.intelligence.map_or(1000.0, |i| i[2]),
            targeting: m.targeting,
            throws: m.throws.clone(),
            leaps: m.leaps.clone(),
        };
        let mut body = Body {
            name: m.name.clone(),
            sort: Sort::Monster,
            index,
            categories: m.categories.clone(),
            reach: m.width.map(|w| w / 2.0),
            floats: m.floating_height,
            alarm: self.voices.get(&index).and_then(|v| v.get("find")).map(str::to_owned),
            attacks,
            etc_attacks: m.etc_attacks.iter().map(|f| self.attack(f)).collect(),
            numbers: m.numbers.clone(),
            skill_rise: m.skill_rise,
            pictures: m.etc_motions.clone(),
            levels: m.level,
            stats: self.monster_stats(&m, level, hard),
            habits: Some(habits),
            lines: m.lines.iter().map(|(_, line, _)| line.clone()).collect(),
            program,
            ..Body::with_clips(clips)
        };
        if let Some([_, falling, _, _, lying]) = m.lie_frames {
            // Some name a frame that the motion does not have.
            let last = body.clips.get(&Motion::Down).map_or(0, |c| c.frames.len().saturating_sub(1));
            body.down_frames = [falling, lying].map(|n| n.min(last));
        }
        self.script(&mut body, scripts)?;
        Ok(body)
    }

    fn monster_stats(&self, m: &Monster, level: u32, hard: &Difficulty) -> Stats {
        let base = self.tables.strength(m.ability_table, level);
        // `[ability category]` lists percentages of, or additions to, the level's own value.
        let ability = |stat: &str, value: f64| -> f32 {
            m.abilities.iter().filter(|(name, ..)| name == stat).fold(value, |v, (_, op, n)| match op {
                '*' => v * n / 100.0,
                _ => v + n,
            }) as f32
        };
        let own = |stat: &str, default: f64| m.stat(stat, level).unwrap_or(default);
        let flat = |v: f32| (v, v);
        let (attack, defense) = (hard.rate_attack, hard.rate_defense);
        Stats {
            level,
            hp_max: ability("hp max", base.hp * hard.rate_hp).floor(),
            mp_max: ability("mp max", base.mp),
            hp_regen: own("hp regen speed", 0.0) as f32,
            mp_regen: own("mp regen speed", 0.0) as f32,
            strength: ability("physical attack", base.strength),
            vitality: ability("physical defense", base.vitality),
            intelligence: ability("magical attack", base.intelligence),
            spirit: ability("magical defense", base.spirit),
            physical_attack: flat(ability("equipment physical attack", base.physical_attack * attack)),
            magical_attack: flat(ability("equipment magical attack", base.magical_attack * attack)),
            physical_defense: ability("equipment physical defense", base.physical_defense * defense),
            magical_defense: ability("equipment magical defense", base.magical_defense * defense),
            weapon_level: level,
            resistance: ["fire", "water", "dark", "light"].map(|e| own(&format!("{e} resistance"), 0.0) as f32),
            tolerance: Status::ALL
                .map(|(_, name)| (own(&format!("{name} resistance"), 0.0) + hard.add_status_resistance) as f32),
            move_speed: (own("move speed", 1000.0) + hard.add_move_speed) as f32,
            attack_speed: (own("attack speed", 1000.0) * hard.rate_attack_speed) as f32,
            cast_speed: own("cast speed", 1000.0) as f32,
            hit_recovery: (own("hit recovery", 0.0) + hard.add_hit_recovery) as f32,
            sight: (m.sight + hard.add_sight) as f32,
            warlike: (m.intelligence.map_or(m.warlike, |i| i[0].into()) + hard.add_warlike) as f32,
            jump_power: own("jump power", 0.0) as f32,
            weight: own("weight", 60_000.0) as f32,
            hit_rate: own("stuck", 0.0) as f32 * -10.0,
            evasion: own("stuck resistance", 0.0) as f32,
            ..Stats::default()
        }
    }
}

impl Body {
    fn with_clips(clips: HashMap<Motion, Clip>) -> Self {
        let holds = |motion| clips.get(&motion).map(|c| c.after_holds().collect::<Vec<_>>()).unwrap_or_default();
        let at = |frames: &[usize], i: usize| frames.get(i).or(frames.last()).copied().unwrap_or(0);
        let (jump, down) = (holds(Motion::Jump), holds(Motion::Down));
        Self {
            jump_frames: [1, at(&jump, 0), at(&jump, 1)],
            down_frames: [at(&down, 0), at(&down, 1)],
            clips,
            ..Self::default()
        }
    }
}

/// What a piece of armor is made of, by the folder names of the original.
const ARMOR: [&str; 5] = ["cloth", "leather", "light", "heavy", "plate"];

/// How much each piece counts for the armor masteries of the original.
const PIECES: [(&str, f32); 5] = [("coat", 0.3), ("shoulder", 0.2), ("pants", 0.25), ("shoes", 0.15), ("waist", 0.1)];

/// Kind, share and grade of a piece of armor. Other things have none.
fn armor_of(e: &Equipment) -> Option<(&'static str, f32, u32)> {
    let (_, share) = PIECES.iter().find(|(slot, _)| *slot == e.slot)?;
    Some((ARMOR.get(e.sub_type as usize)?, *share, e.grade))
}

impl Body {
    /// How much of its armor is of this kind, from 0 to 1, and the same times a tenth of the grades.
    pub(crate) fn armor_share(&self, kind: &str) -> [f32; 2] {
        let mine = self.armor.iter().filter(|(k, ..)| *k == kind);
        mine.fold([0.0; 2], |[all, graded], (_, share, grade)| [all + share, graded + share * *grade as f32 / 10.0])
    }
}
