//! What skills and objects do, as small programs.
//!
//! The original's `.skl` file holds a skill's numbers. What the fighter does with
//! them was code, and is now a Rhai script with the same path: `skill/mage/x.skl`
//! is performed by `remake/skill/mage/x.rhai`, and objects likewise. The functions
//! a script may have, and everything it can ask for, are in `docs/SKILLS.md`.

use crate::{
    actor::{Actor, Id, Press, State},
    body::{Library, Sort},
    gear::Blow,
    room::{Event, Room, Show},
};
use anyhow::{Context, Result, anyhow};
use dfo_data::{Content, DamageType, List, Moment, Powers, Skill, SkillChange, SkillPart};
use rhai::{AST, Array, CallFnOptions, Dynamic, Engine, Map, Scope};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    fmt,
    sync::{Arc, Mutex},
};

/// Functions that all programs can call.
const COMMON: &str = "remake/skill/common.rhai";

pub struct Program {
    pub name: String,
    /// Where its pictures are: `character/<class>/effect/animation/`.
    home: Arc<str>,
    ast: AST,
    functions: HashSet<String>,
    /// When it may begin besides standing, walking and running.
    uses: HashSet<String>,
}

impl fmt::Debug for Program {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.name)
    }
}

impl Program {
    pub fn has(&self, function: &str) -> bool {
        self.functions.contains(function)
    }

    pub fn used(&self, when: &str) -> bool {
        self.uses.contains(when)
    }

    /// The skill that costs no mana for whoever knows this one.
    fn freed(&self) -> Option<String> {
        self.uses.iter().find_map(|u| u.strip_prefix("free ")).map(str::to_owned)
    }

    /// Those that cost less mana by the share in this one's first column.
    fn cheapened(&self) -> impl Iterator<Item = &str> {
        self.uses.iter().filter_map(|u| u.strip_prefix("cheaper "))
    }
}

/// All programs, each read when it is first needed.
pub struct Programs {
    engine: Engine,
    known: Mutex<HashMap<String, Option<Arc<Program>>>>,
}

impl Default for Programs {
    fn default() -> Self {
        let mut engine = Engine::new();
        // A script that never ends must not stop the server.
        engine.set_max_operations(1_000_000).set_max_call_levels(32).set_max_expr_depths(128, 128);
        crate::words::teach(&mut engine);
        Self { engine, known: Mutex::default() }
    }
}

/// Functions run without what stands outside them, so each `global::NAME` becomes what `const NAME = ...;` at the
/// beginning of a line of the same file says.
fn fill_in(text: &str) -> String {
    let constant = |line: &str| -> Option<(String, String)> {
        let (name, value) = line.strip_prefix("const ")?.split_once(" = ")?;
        Some((format!("global::{name}"), value.split_once(';')?.0.to_owned()))
    };
    let mut constants: Vec<_> = text.lines().filter_map(constant).collect();
    // The longest first, since one name can begin another.
    constants.sort_by_key(|(name, _)| std::cmp::Reverse(name.len()));
    constants.iter().fold(text.to_owned(), |text, (name, value)| text.replace(name, value))
}

impl Programs {
    /// The program in a file, if there is such a file. Mistakes in it are told once.
    pub fn get(&self, content: &Content, file: &str) -> Option<Arc<Program>> {
        let mut known = self.known.lock().expect("loading never panics");
        if let Some(found) = known.get(file) {
            return found.clone();
        }
        let program = content.exists(file).then(|| self.compile(content, file));
        let program = program.and_then(|p| p.inspect_err(|e| eprintln!("{file}: {e:#}")).ok()).map(Arc::new);
        known.insert(file.to_owned(), program.clone());
        program
    }

    pub fn compile(&self, content: &Content, file: &str) -> Result<Program> {
        let read = |file: &str| self.engine.compile(fill_in(&content.text(file)?)).map_err(|e| anyhow!("{e}"));
        let ast = read(file)?;
        let words = |v: Dynamic| -> Vec<String> {
            let list = if v.is_array() { v.cast::<Array>() } else { vec![v] };
            list.into_iter().filter_map(|d| d.into_string().ok()).collect()
        };
        let uses = ast.iter_literal_variables(true, false).filter(|(name, ..)| *name == "USE");
        // A skill's pictures are with its class's effects, an object's are beside it.
        let (folder, _) = file.trim_start_matches("remake/").rsplit_once('/').unwrap_or_default();
        let home = match folder.strip_prefix("skill/") {
            Some(class) => {
                format!("character/{}/effect/animation/", if class == "atgunner" { "gunner" } else { class })
            }
            None => format!("{folder}/animation/"),
        };
        Ok(Program {
            name: file.to_owned(),
            home: home.into(),
            functions: ast.iter_functions().map(|f| f.name.to_owned()).collect(),
            uses: uses.flat_map(|(_, _, value)| words(value)).collect(),
            // What several of them need: of all classes, then of this one.
            ast: {
                let class = folder.rsplit('/').next().unwrap_or_default();
                let mut shared = vec![COMMON.to_owned(), format!("remake/skill/{class}/common.rhai")];
                // Many monsters fight alike, and so does what they throw and what is thrown out of the bag.
                if folder.starts_with("monster/") {
                    shared.push("remake/monster/common.rhai".to_owned());
                } else if ["passiveobject/monster/", "passiveobject/throwitem", "passiveobject/common"]
                    .iter()
                    .any(|f| folder.starts_with(f))
                {
                    shared.push("remake/passiveobject/common.rhai".to_owned());
                } else if folder.starts_with("passiveobject/mapobject") {
                    shared.push("remake/passiveobject/common.rhai".to_owned());
                    shared.push("remake/passiveobject/mapobject/common.rhai".to_owned());
                }
                let mut whole = AST::empty();
                for file in shared.iter().filter(|f| content.exists(f)) {
                    whole.combine(read(file)?);
                }
                whole.combine(ast);
                whole
            },
        })
    }
}

/// A skill someone has, with everything looked up for its level.
#[derive(Debug, Clone)]
pub struct Learned {
    pub skill: u16,
    pub level: u8,
    /// The file's name without folders and ending, which is how scripts call it.
    pub name: String,
    pub info: Arc<Skill>,
    pub program: Option<Arc<Program>>,
    /// The skill that this one lets break into attacks.
    opens: Option<u16>,
    /// What worn things change about its numbers.
    changes: Vec<SkillChange>,
}

impl Learned {
    /// A column of `[level info]`.
    pub fn column(&self, i: usize) -> f32 {
        let levels = &self.info.dungeon.levels;
        let row = levels.get(usize::from(self.level.max(1)) - 1).or(levels.last());
        self.changed(SkillPart::Column(i), row.and_then(|r| r.get(i)).copied().unwrap_or(0.0))
    }

    fn changed(&self, part: SkillPart, number: f32) -> f32 {
        let mine = self.changes.iter().filter(|c| c.part == part);
        mine.fold(number, |n, c| if c.percent { n * (1.0 + c.amount / 100.0) } else { n + c.amount })
    }

    /// An entry of `[static data]`.
    pub fn fixed(&self, i: usize) -> f32 {
        self.changed(SkillPart::Fixed(i), self.info.dungeon.static_data.get(i).copied().unwrap_or(0.0))
    }

    /// Between the values for the first and the last level.
    fn at_level(&self, [first, last]: [f32; 2]) -> f32 {
        let steps = self.info.max_level.saturating_sub(1).max(1) as f32;
        first + (last - first) * (f32::from(self.level.max(1) - 1) / steps).min(1.0)
    }

    pub fn mp(&self) -> f32 {
        self.changed(SkillPart::Mana, self.at_level(self.info.dungeon.mp)).max(0.0)
    }

    pub fn cooldown_ms(&self) -> f32 {
        self.changed(SkillPart::Cooldown, self.at_level(self.info.dungeon.cooldown_ms)).max(0.0)
    }

    pub fn casting_ms(&self) -> f32 {
        self.at_level(self.info.dungeon.casting_ms)
    }

    /// What each use takes out of the bag.
    pub fn costs(&self) -> Option<(i32, u32)> {
        let (item, first, last) = self.info.dungeon.item?;
        Some((item, self.at_level([first as f32, last as f32]).round() as u32))
    }
}

/// Skills by number.
pub type Skills = BTreeMap<u16, Arc<Learned>>;

impl Library {
    /// All of a class's skills by index. `job` is the name in its `.chr`.
    pub fn skill_list(&self, job: &str) -> Result<List> {
        self.content.list(&format!("skill/{}skill.lst", job.replace(' ', "")))
    }

    fn learned(&self, list: &List, skill: u16, level: u8) -> Result<Learned> {
        let file = list.get(&i32::from(skill)).context("the class has no such skill")?;
        let info = self.skill(file)?;
        let stem = file.trim_end_matches(".skl");
        let name = stem.rsplit('/').next().unwrap_or(stem).to_owned();
        // Skills that all classes have are written once.
        let own = self.programs.get(&self.content, &format!("remake/{stem}.rhai"));
        // The female Gunner runs the Gunner's code (there is one class, CNGunner, that asks which she is), so her
        // skills fall back on his programs.
        let his = || {
            let his = stem.strip_prefix("skill/atgunner/")?;
            self.programs.get(&self.content, &format!("remake/skill/gunner/{his}.rhai"))
        };
        let own = own.or_else(his);
        let program = own.or_else(|| self.programs.get(&self.content, &format!("remake/skill/common/{name}.rhai")));
        let first = info.required_skills.first().map(|r| r.0 as u16);
        let opens = first.filter(|_| name.starts_with("cancel"));
        Ok(Learned { skill, level, opens, name, info, program, changes: vec![] })
    }

    /// Look up what someone has learned. Skills that cannot be read are left out.
    pub fn learn<'a>(&self, job: &str, skills: impl IntoIterator<Item = (&'a u16, &'a u8)>) -> Result<Skills> {
        self.learn_with(job, skills, &Powers::default())
    }

    /// The same for someone whose things make skills better.
    pub fn learn_with<'a>(
        &self,
        job: &str,
        skills: impl IntoIterator<Item = (&'a u16, &'a u8)>,
        gear: &Powers,
    ) -> Result<Skills> {
        let list = self.skill_list(job)?;
        let short = job.replace(' ', "");
        let ours = |name: &str| name.replace(' ', "") == short;
        let known = skills.into_iter().filter(|(_, level)| **level > 0).filter_map(|(&skill, &level)| {
            let learned = self.learned(&list, skill, level);
            learned.inspect_err(|e| eprintln!("skill {skill} of {job}: {e:#}")).ok()
        });
        let mut known: Vec<Learned> = known.collect();
        // Some skills raise others, which their `[static data]` names.
        let raising = |l: &Learned| l.program.as_ref().is_some_and(|p| p.used("raises others"));
        let raised: Vec<u16> =
            known.iter().filter(|l| raising(l)).flat_map(|l| &l.info.dungeon.static_data).map(|n| *n as u16).collect();
        for l in &mut known {
            let by_gear =
                gear.levels.iter().filter(|(job, skill, _)| *skill == l.skill && (job == "common" || ours(job)));
            let more = by_gear.map(|g| g.2).sum::<i32>() + raised.iter().filter(|s| **s == l.skill).count() as i32;
            l.level = (i32::from(l.level) + more).clamp(1, 255) as u8;
            l.changes = gear.skills.iter().filter(|c| c.skill == l.skill && ours(&c.job)).cloned().collect();
        }
        // Some let another, which their script names, go without mana.
        let free = known.iter().filter_map(|l| l.program.as_ref()?.freed()).collect::<Vec<_>>();
        for l in known.iter_mut().filter(|l| free.contains(&l.name)) {
            let none = SkillChange {
                job: job.to_owned(),
                skill: l.skill,
                part: SkillPart::Mana,
                percent: true,
                amount: -100.0,
            };
            l.changes.push(none);
        }
        // Some make those their `[static data]` names cheaper by the share in their first column.
        let cheaper = known.iter().filter(|l| l.program.as_ref().is_some_and(|p| p.used("lowers mana")));
        let cheaper: Vec<(u16, f32)> = cheaper
            .flat_map(|l| l.info.dungeon.static_data.iter().map(|n| (*n as u16, l.column(0))).collect::<Vec<_>>())
            .collect();
        for l in &mut known {
            for (_, share) in cheaper.iter().filter(|(s, _)| *s == l.skill) {
                let part = SkillPart::Mana;
                l.changes.push(SkillChange { job: job.to_owned(), skill: l.skill, part, percent: true, amount: -share });
            }
        }
        // Others name those themselves.
        let named = known.iter().flat_map(|l| {
            let names = l.program.iter().flat_map(|p| p.cheapened()).map(str::to_owned);
            names.map(|name| (name, l.column(0))).collect::<Vec<_>>()
        });
        for (name, share) in named.collect::<Vec<_>>() {
            for l in known.iter_mut().filter(|l| l.name == name) {
                let part = SkillPart::Mana;
                l.changes.push(SkillChange { job: job.to_owned(), skill: l.skill, part, percent: true, amount: -share });
            }
        }
        // What one lacks can matter too: those who never learned to wear plate are slow in it.
        let lacks = list.keys().map(|s| *s as u16).filter(|s| known.iter().all(|l| l.skill != *s));
        let lacking = lacks.collect::<Vec<_>>().into_iter().filter_map(|s| self.learned(&list, s, 0).ok());
        known.extend(lacking.filter(|l| l.program.as_ref().is_some_and(|p| p.used("even unlearned"))));
        Ok(known.into_iter().map(|l| (l.skill, Arc::new(l))).collect())
    }
}

/// How fast a skill's animation plays and its fighter moves.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Pace {
    #[default]
    Attack,
    Cast,
    Move,
    Fixed,
}

/// A program at work: a skill being performed, what it leaves behind, or an object.
#[derive(Debug, Clone)]
pub struct Cast {
    pub program: Arc<Program>,
    /// The skill it belongs to. Objects carry that of their maker.
    pub learned: Option<Arc<Learned>>,
    pub stage: u8,
    /// What the script keeps for itself (`this`).
    pub data: Dynamic,
    /// Since the stage began, and how long it lasts if that is limited.
    pub age_ms: f32,
    pub left_ms: Option<f32>,
    /// How long of the stage is spent on getting the spell ready.
    pub casting_ms: f32,
    pub pace: Pace,
    /// Times the pace.
    pub haste: f32,
    /// Shares of physical and magical blows from the front that it keeps off.
    pub ward: Option<[f32; 2]>,
    pub armor: DamageType,
    /// Speeds across and in depth while the player steers.
    pub steer: Option<[f32; 2]>,
    /// The animation stands still.
    pub paused: bool,
    pub(crate) begun: bool,
    /// Frames reached and people struck since the last look.
    pub(crate) reached: Vec<usize>,
    pub(crate) struck: Vec<(Id, bool)>,
    pub(crate) hurt_by: Vec<(Id, f32)>,
    pub(crate) landed: bool,
    /// Whom it keeps where, from its own place.
    pub(crate) holds: Vec<(Id, [f32; 3])>,
    /// What the fighter was doing before, and how fast it went forward.
    pub(crate) came: Option<(State, f32)>,
}

impl Cast {
    pub fn new(program: Arc<Program>, learned: Option<Arc<Learned>>) -> Self {
        Self {
            program,
            learned,
            stage: 0,
            data: Dynamic::from(Map::new()),
            age_ms: 0.0,
            left_ms: None,
            casting_ms: 0.0,
            pace: Pace::default(),
            haste: 1.0,
            ward: None,
            armor: DamageType::Normal,
            steer: None,
            paused: false,
            begun: false,
            reached: Vec::new(),
            struck: Vec::new(),
            hurt_by: Vec::new(),
            landed: false,
            holds: Vec::new(),
            came: None,
        }
    }

    fn skill(&self) -> Option<u16> {
        self.learned.as_ref().map(|l| l.skill)
    }
}

/// Which of a fighter's programs is meant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Slot {
    /// What it is doing now, or for an object what it is.
    Now,
    /// What a skill left behind, or a skill that always works.
    Buff(u16),
    /// What is over, while its program hears of that.
    Parting,
    /// Nothing that keeps data.
    Passing,
}

/// The fighter or object a script deals with.
#[derive(Clone)]
pub struct Me {
    pub(crate) room: Arc<Mutex<Option<Room>>>,
    pub(crate) id: Id,
    pub(crate) slot: Slot,
    pub(crate) learned: Option<Arc<Learned>>,
    pub(crate) home: Arc<str>,
}

impl Actor {
    pub(crate) fn slot(&mut self, slot: Slot) -> Option<&mut Cast> {
        match slot {
            Slot::Now => self.cast.as_mut(),
            Slot::Buff(skill) => self.buffs.get_mut(&skill),
            Slot::Parting => self.parting.as_mut(),
            Slot::Passing => None,
        }
    }

    /// Start performing a skill. Its program begins at the end of the tick.
    pub(crate) fn begin_cast(&mut self, learned: Arc<Learned>) {
        let Some(program) = learned.program.clone() else { return };
        let came = Some((self.state, self.vel[0] * self.forward()));
        if matches!(self.state, State::Skill(..)) && !program.used("skill") {
            self.notes.entry("muscle shift".to_owned()).and_modify(|n| *n -= 1.0);
        }
        self.left_casts.extend(self.cast.take());
        self.state = State::Skill(learned.skill, 0);
        self.swing = None;
        if self.pos[2] <= 0.0 {
            self.vel = [0.0; 3];
        }
        self.halt();
        self.cast = Some(Cast { came, ..Cast::new(program, Some(learned)) });
    }

    /// Some skills change the ordinary attacks while they linger. They start with a stage of their own.
    pub(crate) fn begin_instead(&mut self, of: &str, stage: u8) -> bool {
        let replaces = |(skill, _): &(&u16, &Cast)| {
            let learned = self.skills.get(skill);
            learned.and_then(|l| l.program.as_ref()).is_some_and(|p| p.used(of))
        };
        let Some(learned) = self.buffs.iter().find(replaces).and_then(|(s, _)| self.skills.get(s)).cloned() else {
            return false;
        };
        self.state = State::Skill(learned.skill, stage);
        self.begin_cast(learned);
        self.state = match self.state {
            State::Skill(skill, _) => State::Skill(skill, stage),
            other => other,
        };
        self.cast.iter_mut().for_each(|c| c.stage = stage);
        true
    }

    /// Pay for a skill and start it.
    pub(crate) fn pay_and_begin(&mut self, learned: Arc<Learned>) {
        self.take_press(|p| p == Press::Skill(learned.skill));
        self.turn();
        if !self.uses_again(&learned) {
            self.mp -= learned.mp();
            self.spent.extend(learned.costs());
            if learned.info.cools_itself {
                self.cool(learned.skill, learned.cooldown_ms());
            }
            self.used.push(learned.skill);
        }
        // Some take effect without a pause in what the fighter does; only their `buff_...` functions run.
        match learned.program.clone().filter(|p| p.used("apart")) {
            Some(program) => {
                let cast = Cast { left_ms: Some(0.0), ..Cast::new(program, Some(learned.clone())) };
                self.left_buffs.extend(self.buffs.insert(learned.skill, cast));
            }
            None => self.begin_cast(learned),
        }
    }

    /// The skill cannot be used again for so long.
    pub(crate) fn cool(&mut self, skill: u16, ms: f32) {
        let less = self.body.role.as_ref().and_then(|r| r.who.cooldowns.iter().find(|(s, _)| *s == skill));
        let ms = ms * less.map_or(1.0, |(_, share)| *share);
        self.cooldowns.retain(|(s, _)| *s != skill);
        self.cooldowns.push((skill, ms));
        self.cooled.push((skill, ms));
    }

    /// How many more times one skill may follow another just now.
    fn shifts_left(&self) -> f32 {
        if self.named.contains_key("muscle shift") { self.notes.get("muscle shift").copied().unwrap_or(0.0) } else { 0.0 }
    }

    /// May this skill start from what the fighter is doing?
    pub(crate) fn opens(&self, learned: &Learned) -> bool {
        let Some(program) = learned.program.as_ref().filter(|p| p.has("start") || p.used("apart")) else {
            return false;
        };
        // What some skills do instead of an ordinary attack can be broken off like one.
        let attacks = self.cast.as_ref().is_some_and(|c| c.stage >= 10 && c.program.used("instead of attack"));
        let state = if attacks && matches!(self.state, State::Skill(..)) { State::Attack(0) } else { self.state };
        match state {
            State::Stand | State::Walk | State::Run => !program.used("not standing"),
            State::Jump | State::JumpAttack => program.used("air"),
            State::Attack(_) | State::DashAttack | State::Shoot(_) => {
                program.used("attack") || self.skills.values().any(|l| l.opens == Some(learned.skill))
            }
            // Muscle Shift lets any skill follow another a few times.
            State::Skill(now, _) => now != learned.skill && (program.used("skill") || self.shifts_left() >= 1.0),
            State::Lying | State::GetUp => program.used("lying") || program.used("hurt"),
            State::Flinch | State::Thrown => program.used("hurt"),
            _ => false,
        }
    }

    /// Some skills that linger do something else, or end, when used once more. That is free.
    fn uses_again(&self, learned: &Learned) -> bool {
        self.buffs.contains_key(&learned.skill) && learned.program.as_ref().is_some_and(|p| p.used("again"))
    }

    /// Enough mana and things in the bag, and not cooling down.
    pub(crate) fn can_pay(&self, learned: &Learned) -> bool {
        if self.uses_again(learned) {
            return true;
        }
        let ready = !self.cooldowns.iter().any(|(s, _)| *s == learned.skill);
        let has = learned.costs().is_none_or(|(item, n)| self.pockets.get(&item).is_some_and(|have| *have >= n));
        ready && has && learned.mp() <= self.mp
    }

    /// Nobody is performing this any more, though its program may still have to hear of it.
    fn cast_is_over(&self) -> bool {
        let Some(cast) = &self.cast else { return false };
        self.sort() != Sort::Object && !matches!(self.state, State::Skill(s, _) if Some(s) == cast.skill())
    }
}

/// Something to tell a program.
#[derive(Debug, Clone)]
enum Call {
    Start,
    Frame(usize),
    /// Struck someone; whether its own body did, and not a thing of its.
    Hit(Id, bool),
    Hurt(Id, f32),
    /// Is about to be struck, and can still do something about it.
    Threat(Id),
    Land,
    Tick,
    Over,
    Leave,
}

impl Call {
    fn name(&self, buff: bool) -> &'static str {
        match (self, buff) {
            (Self::Start, false) => "start",
            (Self::Start, true) => "buff_start",
            (Self::Frame(_), _) => "frame",
            (Self::Hit(..), false) => "hit",
            (Self::Hit(..), true) => "buff_hit",
            (Self::Hurt(..), false) => "hurt",
            (Self::Hurt(..), true) => "buff_hurt",
            (Self::Threat(_), _) => "buff_threat",
            (Self::Land, _) => "land",
            (Self::Tick, false) => "tick",
            (Self::Tick, true) => "buff_tick",
            (Self::Over, _) => "over",
            (Self::Leave, false) => "leave",
            (Self::Leave, true) => "buff_end",
        }
    }
}

/// The place of a monster's own program among what lingers on it.
pub(crate) const NATURE: u16 = u16::MAX;

/// What of a skill works all the time once it is learned.
const ALWAYS: [&str; 5] = ["buff_start", "buff_tick", "buff_hit", "buff_hurt", "buff_threat"];

impl Room {
    /// Run a function of a program with `me` and whatever else it takes. Nothing happens if it has none.
    #[allow(clippy::too_many_arguments)]
    fn run(
        &mut self,
        program: &Program,
        learned: Option<Arc<Learned>>,
        id: Id,
        slot: Slot,
        function: &str,
        data: &mut Dynamic,
        more: impl Fn(&Me) -> Vec<Dynamic>,
    ) -> Dynamic {
        let Some(library) = self.library.clone().filter(|_| program.has(function)) else { return Dynamic::UNIT };
        // Scripts may touch anything in the room, so they get all of it for the moment.
        let room = self.door.clone();
        *room.lock().expect("scripts do not panic") = Some(std::mem::replace(self, Self::nowhere()));
        let me = Me { room: room.clone(), id, slot, learned, home: program.home.clone() };
        let mut args = more(&me);
        args.insert(0, Dynamic::from(me));
        let options = CallFnOptions::new().eval_ast(false).bind_this_ptr(data);
        let engine = &library.programs.engine;
        let result = engine.call_fn_with_options::<Dynamic>(options, &mut Scope::new(), &program.ast, function, args);
        *self = room.lock().expect("scripts do not panic").take().expect("only taken here");
        result.unwrap_or_else(|e| {
            if self.told.insert(format!("{} {function}", program.name)) {
                eprintln!("{} {function}: {e}", program.name);
            }
            Dynamic::UNIT
        })
    }

    /// `false` if the program has no such function.
    fn tell(&mut self, id: Id, slot: Slot, cast: &mut Cast, call: &Call, buff: bool) -> bool {
        let name = call.name(buff);
        let (program, learned) = (cast.program.clone(), cast.learned.clone());
        if let (Call::Hit(_, by_hand), Some(a)) = (call, self.actors.get_mut(&id)) {
            a.by_hand = *by_hand;
        }
        _ = self.run(&program, learned, id, slot, name, &mut cast.data, |me| match call {
            Call::Frame(n) => vec![Dynamic::from(*n as i64)],
            Call::Hit(foe, _) | Call::Threat(foe) => vec![Dynamic::from(me.other(*foe))],
            Call::Hurt(foe, amount) => vec![Dynamic::from(me.other(*foe)), Dynamic::from(f64::from(*amount))],
            _ => vec![],
        });
        program.has(name)
    }

    /// Tell a program that is at work, so that the script can change how it goes on.
    fn tell_now(&mut self, id: Id, slot: Slot, call: Call) -> bool {
        let Some(cast) = self.actors.get_mut(&id).and_then(|a| a.slot(slot)) else { return false };
        let skill = cast.skill();
        let mut copy =
            Cast { data: std::mem::take(&mut cast.data), ..Cast::new(cast.program.clone(), cast.learned.clone()) };
        let told = self.tell(id, slot, &mut copy, &call, matches!(slot, Slot::Buff(_)));
        if let Some(cast) = self.actors.get_mut(&id).and_then(|a| a.slot(slot)).filter(|c| c.skill() == skill) {
            cast.data = copy.data;
        }
        told
    }

    /// Let what lingers on someone answer a blow before it lands.
    pub(crate) fn foresee(&mut self, id: Id, by: Id) {
        let Some(a) = self.actors.get(&id).filter(|a| !a.buffs.is_empty()) else { return };
        let ready = a.buffs.iter().filter(|(_, c)| c.program.has("buff_threat")).map(|(s, _)| *s);
        for skill in ready.collect::<Vec<_>>() {
            self.tell_now(id, Slot::Buff(skill), Call::Threat(by));
        }
        // What it does now begins at once.
        if self.actors.get(&id).and_then(|a| a.cast.as_ref()).is_some_and(|c| !c.begun) {
            self.run_cast(id, 0.0);
        }
    }

    /// Everything programs have to be told this tick.
    pub(crate) fn run_programs(&mut self, dt_ms: f32) {
        self.answer_asks();
        let busy = |a: &&Actor| a.cast.is_some() || a.buffs.len() + a.left_casts.len() + a.left_buffs.len() > 0;
        let ids: Vec<Id> = self.actors.values().filter(busy).map(|a| a.id).collect();
        for id in ids {
            self.end_casts(id);
            self.run_buffs(id, dt_ms);
            self.run_cast(id, dt_ms);
            self.tell_used(id);
            self.end_casts(id);
        }
        self.keep_holds();
        for a in self.actors.values_mut() {
            let (id, cooled, spent) = (a.id, std::mem::take(&mut a.cooled), std::mem::take(&mut a.spent));
            while let Some(i) = a.glows.iter().position(|(_, left)| *left <= 0.0) {
                let show = Show::Detach(a.glows.swap_remove(i).0);
                a.note_show(&show);
                self.events.push(Event::Show { by: id, show });
            }
            self.events.extend(cooled.into_iter().map(|(skill, ms)| Event::Cooling { id, skill, ms }));
            self.events.extend(spent.into_iter().map(|(item, count)| Event::Spent { id, item, count }));
        }
    }

    /// Tell programs that were interrupted or replaced that they are over.
    fn end_casts(&mut self, id: Id) {
        let Some(a) = self.actors.get_mut(&id) else { return };
        if a.cast_is_over() {
            a.left_casts.extend(a.cast.take());
        }
        let buffs = std::mem::take(&mut a.left_buffs);
        for mut cast in std::mem::take(&mut a.left_casts) {
            if cast.begun {
                self.let_go(id, &cast);
                self.events.push(Event::Show { by: id, show: Show::Detach(String::new()) });
                self.part(id, &mut cast, false);
            }
        }
        for mut cast in buffs {
            self.let_go(id, &cast);
            self.part(id, &mut cast, true);
        }
    }

    /// Tell a program that it is over. It can still ask how far it came.
    fn part(&mut self, id: Id, cast: &mut Cast, buff: bool) {
        let copy = Cast { stage: cast.stage, age_ms: cast.age_ms, ..Cast::new(cast.program.clone(), cast.learned.clone()) };
        if let Some(a) = self.actors.get_mut(&id) {
            a.parting = Some(copy);
        }
        self.tell(id, Slot::Parting, cast, &Call::Leave, buff);
        if let Some(a) = self.actors.get_mut(&id) {
            a.parting = None;
        }
    }

    /// An object goes: its program still hears of what it struck last.
    pub(crate) fn last_words(&mut self, id: Id) {
        let struck = self.actors.get_mut(&id).and_then(|a| a.cast.as_mut()).map(|c| std::mem::take(&mut c.struck));
        for (foe, by_hand) in struck.unwrap_or_default() {
            self.tell_now(id, Slot::Now, Call::Hit(foe, by_hand));
        }
        if let Some(mut cast) = self.actors.get_mut(&id).and_then(|a| a.cast.take()) {
            self.let_go(id, &cast);
            self.part(id, &mut cast, false);
        }
    }

    fn run_cast(&mut self, id: Id, dt_ms: f32) {
        // A stage that begins may lead to the next at once.
        for _ in 0..4 {
            let Some(a) = self.actors.get_mut(&id).filter(|a| !a.gone) else { return };
            let stuck = a.freeze_ms > 0.0;
            let Some(cast) = &mut a.cast else { return };
            if !std::mem::replace(&mut cast.begun, true) {
                cast.age_ms = 0.0;
                (cast.reached, cast.landed) = (Vec::new(), false);
                if let Some(learned) = cast.learned.clone().filter(|_| cast.stage == 0 && a.body.sort == Sort::Player) {
                    let blow = Blow { skill: Some(learned.skill), ..Blow::default() };
                    self.gear_answers(id, Moment::Cast, None, &blow);
                }
                self.tell_now(id, Slot::Now, Call::Start);
                if self.actors.get(&id).and_then(|a| a.cast.as_ref()).is_some_and(|c| !c.begun) {
                    continue;
                }
                return;
            }
            let stage = cast.stage;
            let (struck, hurt) = (std::mem::take(&mut cast.struck), std::mem::take(&mut cast.hurt_by));
            let mut calls: Vec<Call> = struck.into_iter().map(|(foe, by_hand)| Call::Hit(foe, by_hand)).collect();
            calls.extend(hurt.into_iter().map(|(foe, amount)| Call::Hurt(foe, amount)));
            if !stuck {
                cast.age_ms += dt_ms;
                calls.extend(std::mem::take(&mut cast.reached).into_iter().map(Call::Frame));
                calls.extend(std::mem::take(&mut cast.landed).then_some(Call::Land));
                calls.push(Call::Tick);
            }
            for call in calls {
                self.tell_now(id, Slot::Now, call);
                if !self.goes_on(id, stage) {
                    break;
                }
            }
            if self.goes_on(id, stage) {
                let Some(a) = self.actors.get(&id).filter(|_| !stuck) else { return };
                // It lasts as long as the script says, or else as long as its motion.
                let time = a.cast.as_ref().and_then(|c| Some(c.age_ms >= c.left_ms?));
                if time.unwrap_or(a.finished) && !self.tell_now(id, Slot::Now, Call::Over) {
                    self.finish_cast(id);
                }
            }
            // Go round again only for a new stage.
            let Some(a) = self.actors.get(&id).filter(|a| !a.cast_is_over()) else { return };
            if a.cast.as_ref().is_none_or(|c| c.begun) {
                return;
            }
        }
    }

    /// Whether a stage of someone's program is still the one that is running.
    fn goes_on(&self, id: Id, stage: u8) -> bool {
        let Some(a) = self.actors.get(&id).filter(|a| !a.gone && !a.cast_is_over()) else { return false };
        a.cast.as_ref().is_some_and(|c| c.begun && c.stage == stage)
    }

    /// What happens at the end if the script does not say.
    pub(crate) fn finish_cast(&mut self, id: Id) {
        let Some(a) = self.actors.get_mut(&id) else { return };
        if a.sort() == Sort::Object {
            let late = a.cast.as_ref().is_some_and(|c| c.left_ms.is_some());
            // What the map has put there stays.
            a.gone |= late || !(a.clip().looped || a.placed);
        } else if a.pos[2] > 0.0 {
            a.back_to_jump();
        } else {
            a.stand();
        }
    }

    fn run_buffs(&mut self, id: Id, dt_ms: f32) {
        let Some(a) = self.actors.get_mut(&id) else { return };
        let alive = a.alive();
        let skills: Vec<u16> = a.buffs.keys().copied().collect();
        for skill in skills {
            let Some(cast) = self.actors.get_mut(&id).and_then(|a| a.buffs.get_mut(&skill)) else { continue };
            let mut calls = Vec::new();
            if !std::mem::replace(&mut cast.begun, true) {
                calls.push(Call::Start);
            }
            cast.age_ms += dt_ms;
            calls.extend(std::mem::take(&mut cast.struck).into_iter().map(|(foe, by_hand)| Call::Hit(foe, by_hand)));
            calls.extend(std::mem::take(&mut cast.hurt_by).into_iter().map(|(foe, amount)| Call::Hurt(foe, amount)));
            calls.push(Call::Tick);
            for call in calls {
                self.tell_now(id, Slot::Buff(skill), call);
            }
            let Some(a) = self.actors.get_mut(&id) else { return };
            let over = |c: &Cast| c.left_ms.is_some_and(|ms| c.age_ms >= ms || !alive);
            if a.buffs.get(&skill).is_some_and(over) {
                a.left_buffs.extend(a.buffs.remove(&skill));
            }
        }
    }

    /// Let go of those a program held.
    fn let_go(&mut self, id: Id, cast: &Cast) {
        for (foe, _) in &cast.holds {
            let Some(foe) = self.actors.get_mut(foe) else { continue };
            if foe.held.as_ref().is_some_and(|h| h.by == id) {
                foe.held = None;
                if foe.alive() && foe.state == State::Bound {
                    foe.throw(0.0, 50.0);
                }
            }
        }
    }

    /// Someone struck another: programs on both sides hear of it.
    pub(crate) fn tell_of_hit(&mut self, by: Id, owner: Id, to: Id, amount: f32) {
        if let Some(a) = self.actors.get_mut(&by) {
            a.cast.iter_mut().for_each(|c| c.struck.push((to, true)));
        }
        if let Some(a) = self.actors.get_mut(&owner) {
            a.buffs.values_mut().for_each(|c| c.struck.push((to, by == owner)));
        }
        if let Some(a) = self.actors.get_mut(&to) {
            a.cast.iter_mut().chain(a.buffs.values_mut()).for_each(|c| c.hurt_by.push((owner, amount)));
        }
    }

    /// Set up what a fighter's skills do all the time. Needed whenever skills or gear change.
    pub fn apply_passives(&mut self, id: Id) {
        let Some(a) = self.actors.get_mut(&id) else { return };
        a.even_out(self.equality.as_deref());
        if a.skills.is_empty() && a.gifts.is_empty() {
            return;
        }
        a.gifts.clear();
        let skills = a.skills.clone();
        a.buffs.retain(|s, c| c.left_ms.is_some() || skills.contains_key(s));
        for learned in skills.values() {
            let Some(program) = &learned.program else { continue };
            let data = &mut Dynamic::from(Map::new());
            _ = self.run(program, Some(learned.clone()), id, Slot::Passing, "passive", data, |_| vec![]);
            let always = !learned.info.active && ALWAYS.iter().any(|f| program.has(f));
            if let Some(a) = self.actors.get_mut(&id).filter(|a| always && !a.buffs.contains_key(&learned.skill)) {
                a.buffs.insert(learned.skill, Cast::new(program.clone(), Some(learned.clone())));
            }
        }
        if let Some(a) = self.actors.get_mut(&id) {
            a.refresh_stats();
        }
    }

    /// Learned skills whose programs have `used(me, skill)` hear of each skill used, once it has begun, as the
    /// Fighter's own "use skill" does for Overstrain (code 00693960).
    fn tell_used(&mut self, id: Id) {
        let Some(a) = self.actors.get_mut(&id).filter(|a| !a.used.is_empty()) else { return };
        let (used, skills) = (std::mem::take(&mut a.used), a.skills.clone());
        for skill in used {
            let Some(name) = skills.get(&skill).map(|l| l.name.clone()) else { continue };
            for learned in skills.values() {
                let Some(program) = learned.program.as_ref().filter(|p| p.has("used")) else { continue };
                let data = &mut Dynamic::from(Map::new());
                let name = name.clone();
                _ = self.run(program, Some(learned.clone()), id, Slot::Passing, "used", data, move |_| {
                    vec![Dynamic::from(name.clone())]
                });
            }
        }
    }

    /// Skills whose script first wants to see whether they can be used.
    fn answer_asks(&mut self) {
        let asks: Vec<(Id, u16)> = self.actors.values_mut().filter_map(|a| Some((a.id, a.asks.take()?))).collect();
        for (id, skill) in asks {
            let Some(learned) = self.actors.get(&id).and_then(|a| a.skills.get(&skill)).cloned() else { continue };
            let Some(program) = learned.program.clone() else { continue };
            let data = &mut Dynamic::from(Map::new());
            let yes = self.run(&program, Some(learned.clone()), id, Slot::Passing, "ready", data, |_| vec![]);
            let Some(a) = self.actors.get_mut(&id) else { continue };
            if yes.as_bool().unwrap_or(false) && a.opens(&learned) {
                a.pay_and_begin(learned);
            }
        }
    }
}
