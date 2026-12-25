//! The node that is the game: it talks to the server and draws the world.
//! Menus and windows are GDScript scenes that use its methods and signals.

mod arena;
mod quests;
mod things;

use crate::{
    assets::{Assets, BODY_ORDER, Costume, Ink},
    effects::{Effects, FACE_MS, FACE_WAITS_MS, FLOOR_SPEECH_MS, Host, Mood, SPEECH_MS, Shot, Tie, WAITS_MS, Whose, paint_statuses, status_loop, status_particles, status_sound},
    paint::{Band, Painter, Spot, material},
    pet::Pet,
    stage::{Stage, VIEW, band},
};
use dfo_data::{
    Ani, Character, Effect, Element, Emoticon, Equipment, Goods, GraphicEffect, Powers, SkillPart, Speaker, Stackable,
    Tab,
};
use dfo_protocol::{
    ActorCard, ActorFrame, Down, Drop, Ending, Forging, FriendInfo, Guild, Item, Letter, Look, Loot, NX_SAFE_UPGRADE, NX_SKILL_RESET,
    NX_TOKEN_10, NX_TOKEN_30, NxPurchase, OnlinePlayer, PORT, PartyInfo, PartySummary, Place, PlaceKind, Prize,
    QuestBook, Repair, SAFE_LOAD, SAFES, STORAGE, Score, Sheet, ToClient, ToServer, WATCHES, connect, nx_item_price,
    nx_virtual_price, receive, send,
};
use dfo_sim::{Control, Event, Id, Motion, Press, Show, Spark, State, Status, Strokes, TYPED, Trigger};
use godot::{
    classes::{AudioStreamPlayer, INode2D, Node2D, canvas_item::TextureFilter},
    prelude::*,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::ErrorKind,
    net::{Shutdown, TcpStream},
    path::PathBuf,
    rc::Rc,
    sync::mpsc::{Receiver, TryRecvError, channel},
    time::Duration,
};

/// Milliseconds between the server's snapshots, over which movement is smoothed.
const SNAPSHOT_MS: f64 = 1000.0 / 60.0;
const VOICES: usize = 24;
/// How far apart the pictures in a trail are, in ms. A guess.
const STEP_MS: f64 = 33.0;
/// The sight of Neil the Sniper's rifle, the skill it belongs to, and how long that takes at most. Who uses it looks
/// through its glass and sees nothing around it.
const SIGHT: (i32, u16, f64) = (22245, 78, 40_000.0);
/// How long until the same person greets one again.
const GREET_AGAIN_MS: f64 = 60_000.0;
/// How long a dungeon's name shows on entering it.
const TITLE_MS: f64 = 2800.0;

struct Fighter {
    card: ActorCard,
    costume: Option<Rc<Costume>>,
    /// Other forms it has taken, the last one on top.
    forms: Vec<String>,
    was: [f32; 3],
    now: Option<ActorFrame>,
    /// Effects of the skill in use that wait for its first striking frame.
    /// When it appeared and when its present frame began.
    appeared: f64,
    since: f64,
    /// It has said what its kind says after a while.
    talked: bool,
    /// Its running attack has hit someone.
    dash_landed: bool,
    /// How it was struck last.
    struck: Spark,
    mood: Mood,
    pet: Option<Pet>,
    /// Where it was lately, for the trail that some gear leaves.
    steps: Vec<(f64, ActorFrame)>,
}

/// A sound that a skill or a thing keeps up.
struct Hum {
    by: Id,
    tag: String,
    since: f64,
    /// What its maker was doing, once that is known.
    during: Option<State>,
}

impl Hum {
    /// Until its maker does something else; things hum for as long as they are there.
    fn goes_on(&mut self, by: Option<&Fighter>, clock: f64) -> bool {
        /// The server tells of the sound a little before what its maker does.
        const AHEAD: f64 = 100.0;
        let young = clock - self.since < AHEAD;
        let Some(f) = by else { return young };
        let Some(now) = f.now else { return young };
        if matches!(f.card.look, Look::Object { .. }) {
            return true;
        }
        if young {
            self.during = Some(now.state);
            return true;
        }
        match (self.during.unwrap_or(now.state), now.state) {
            (State::Skill(was, _), State::Skill(is, _)) => was == is,
            (was, is) => was == is,
        }
    }
}

impl Fighter {
    fn new(card: ActorCard, costume: Option<Rc<Costume>>, clock: f64) -> Self {
        Self {
            card,
            costume,
            forms: Vec::new(),
            was: [0.0; 3],
            now: None,
            appeared: clock,
            since: clock,
            talked: false,
            dash_landed: false,
            struck: Spark::default(),
            mood: Mood::default(),
            pet: None,
            steps: Vec::new(),
        }
    }

    fn is_player(&self) -> bool {
        matches!(self.card.look, Look::Player { .. } | Look::Npc { .. })
    }

    fn is_monster(&self) -> bool {
        matches!(self.card.look, Look::Monster { .. })
    }

    /// A player character on whichever side, whoever plays it.
    fn is_character(&self) -> bool {
        matches!(self.card.look, Look::Player { .. } | Look::Fighter { .. })
    }

    /// The rank of an enemy.
    fn rank(&self) -> Option<u8> {
        match self.card.look {
            Look::Monster { rank, .. } | Look::Fighter { rank, enemy: true, .. } => Some(rank),
            _ => None,
        }
    }

    fn voice(&self, when: &str) -> Option<String> {
        self.costume.as_ref()?.voices.get(when).map(str::to_owned)
    }

    /// Its death is a scene of its own rather than just falling apart.
    fn dies_slowly(&self, assets: &Assets) -> bool {
        self.costume.as_ref().is_some_and(|c| c.body(assets, Motion::Last).is_some())
    }
}

#[derive(GodotClass)]
#[class(base = Node2D)]
pub struct DfoGame {
    base: Base<Node2D>,
    /// Damage numbers.
    #[var]
    show_damage: bool,
    /// Character and NPC ground shadows.
    #[var]
    show_shadows: bool,
    /// NPC currently under the mouse cursor (-1 when none).
    #[var]
    hovered_npc: i32,
    assets: Option<Rc<Assets>>,
    stream: Option<TcpStream>,
    inbox: Option<Receiver<ToClient>>,
    clock: f64,
    heard: f64,
    place: Option<Place>,
    /// Until when one may get up again.
    down: Option<(f64, Down)>,
    stage: Option<Stage>,
    /// The world position of the screen's corner.
    camera: Vector2,
    fighters: BTreeMap<Id, Fighter>,
    drops: BTreeMap<Id, (Drop, f64)>,
    effects: Effects,
    /// Sounds that go on until nothing asks for them any more.
    loops: BTreeMap<String, Gd<AudioStreamPlayer>>,
    hums: Vec<Hum>,
    /// What is written across the screen, since when, and how far down.
    title: Option<(Rc<Ani>, f64, f32)>,
    /// Whose awakening skill slides in: class and skill, whether they look to the left, and since when.
    cut_in: Option<((i32, u16), bool, f64)>,
    /// When one was last told that something is missing for a skill.
    warned: f64,
    target: Option<Id>,
    /// Blows one landed and the damage they did, in all.
    dealt: (i64, f64),
    /// How much health one pixel of an enemy's bar stands for.
    health_scale: f32,
    sheet: Sheet,
    letters: Vec<Letter>,
    party: Option<PartyInfo>,
    guild: Option<Guild>,
    friends_list: Vec<FriendInfo>,
    blocked_list: Vec<String>,
    quests: QuestBook,
    /// Offered before, so nothing new.
    quests_seen: BTreeSet<i32>,
    /// Skill and when it can be used again.
    cooldowns: BTreeMap<u16, (f64, f64)>,
    /// When the sheet came, which says how long the creature still rests.
    sheet_came: f64,
    held: Vec<Press>,
    /// The command whose last key is still down.
    typed: Option<Press>,
    strokes: Strokes,
    /// When the directions were looked at last.
    stroked: f64,
    /// The same for items, by [`cooling`].
    cooling: BTreeMap<(bool, i32), (f64, f64)>,
    control: Control,
    voices: Vec<Gd<AudioStreamPlayer>>,
    /// Whoever one talks to. Only one of them speaks at a time.
    greeter: Option<Gd<AudioStreamPlayer>>,
    /// What was said last, and when it may be said again.
    greeted: (String, f64),
    /// Fighters whose animation went on: the frame before, if it is the same one, and the new one.
    reached: Vec<(Id, Option<u16>, u16)>,
    next_voice: usize,
    music: Option<Gd<AudioStreamPlayer>>,
    playing: String,
    sfx_volume: f32,
    bgm_volume: f32,
    env_volume: f32,
}

#[godot_api]
impl INode2D for DfoGame {
    fn init(base: Base<Node2D>) -> Self {
        Self {
            base,
            show_damage: true,
            show_shadows: true,
            hovered_npc: -1,
            assets: None,
            stream: None,
            inbox: None,
            clock: 0.0,
            heard: 0.0,
            place: None,
            down: None,
            stage: None,
            camera: Vector2::ZERO,
            fighters: BTreeMap::new(),
            drops: BTreeMap::new(),
            effects: Effects::default(),
            loops: BTreeMap::new(),
            hums: Vec::new(),
            title: None,
            cut_in: None,
            warned: 0.0,
            target: None,
            health_scale: 1.0,
            dealt: (0, 0.0),
            sheet: Sheet::default(),
            letters: Vec::new(),
            party: None,
            guild: None,
            friends_list: Vec::new(),
            blocked_list: Vec::new(),
            quests: QuestBook::default(),
            quests_seen: BTreeSet::new(),
            cooldowns: BTreeMap::new(),
            sheet_came: 0.0,
            held: Vec::new(),
            typed: None,
            strokes: Strokes::default(),
            stroked: 0.0,
            cooling: BTreeMap::new(),
            control: Control::default(),
            voices: Vec::new(),
            greeter: None,
            greeted: (String::new(), 0.0),
            reached: Vec::new(),
            next_voice: 0,
            music: None,
            playing: String::new(),
            sfx_volume: 1.0,
            bgm_volume: 0.7,
            env_volume: 0.65,
        }
    }

    fn ready(&mut self) {
        self.base_mut().set_material(&material());
        self.base_mut().set_texture_filter(TextureFilter::NEAREST);
        for i in 0..=VOICES + 1 {
            let player = AudioStreamPlayer::new_alloc();
            self.base_mut().add_child(&player);
            match i {
                VOICES => self.music = Some(player),
                i if i > VOICES => self.greeter = Some(player),
                _ => self.voices.push(player),
            }
        }
    }

    fn process(&mut self, delta: f64) {
        self.clock += delta * 1000.0;
        for _ in 0..500 {
            let Some(inbox) = &self.inbox else { break };
            match inbox.try_recv() {
                Ok(message) => self.hear(message),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    self.close();
                    self.signals().disconnected().emit();
                }
            }
        }
        if let Some((stage, me)) = self.stage.as_ref().zip(self.me().filter(|f| f.now.is_some())) {
            let [x, y, _] = self.position(me);
            self.camera = stage.follow(self.camera, [x, y]);
        }
        self.lead_pets(delta as f32);
        let hosts = self.hosts();
        if let Some(assets) = self.assets.clone() {
            // What shows somebody's sub-class goes on for as long as that one is there to be seen.
            for (id, f) in self.fighters.iter().filter(|(_, f)| f.now.is_some_and(|n| !n.hidden && n.state != State::Dead)) {
                for (file, at) in f.costume.iter().flat_map(|c| &c.pours) {
                    self.effects.pour_from(&assets, file, *id, *at, self.clock);
                }
            }
        }
        let sounds = self.effects.step(delta as f32, self.clock, |id| hosts.get(&id).copied());
        sounds.iter().for_each(|s| self.play_sound(s.into()));
        self.let_monsters_talk();
        self.keep_loops();
        self.base_mut().queue_redraw();
    }

    fn draw(&mut self) {
        let (Some(assets), Some(stage)) = (self.assets.clone(), &self.stage) else { return };
        let camera = self.camera + self.effects.quake(self.clock);
        let mut painter = Painter::default();
        stage.paint(&assets, &mut painter, camera, self.clock, self.which_safe(), self.show_shadows, self.hovered_npc);
        self.paint_fighters(&assets, &mut painter, camera);
        self.paint_drops(&assets, &mut painter, camera);
        let hosts = self.hosts();
        let host = |id| hosts.get(&id).copied();
        self.effects.paint(&assets, &mut painter, camera, self.clock, host, self.show_damage);
        if let Some((ani, since, y)) = self.title.as_ref().filter(|(_, since, _)| self.clock >= *since) {
            let ms = self.clock - since;
            let spot = Spot::new(Band::Over, 1.0, Vector2::new(VIEW.x / 2.0, *y));
            if !ani.looped || ms < TITLE_MS {
                painter.play(&assets, ani, ms as f32, ani.looped, &[], spot);
            }
        }
        if let Some((which, left, since)) = self.cut_in {
            let ms = (self.clock - since) as f32;
            let one = assets.cut_ins.get(&which).and_then(|c| Some((c.at(ms)?, assets.ani(&c.ani)?)));
            if let Some(([x, y], ani)) = one {
                let x = if left { VIEW.x - x } else { x };
                painter.play(&assets, &ani, ms, true, &[], Spot { left, ..Spot::new(Band::Over, 2.0, Vector2::new(x, y)) });
            }
        }
        painter.finish(&mut self.base_mut());
    }

    fn exit_tree(&mut self) {
        self.close();
    }
}

/// What has to cool down together with an item: whether it is a group, and the number of it.
fn cooling(index: i32, goods: &Goods) -> (bool, i32) {
    match goods {
        Goods::Stackable(s) if s.cooldown_group > 0 => (true, s.cooldown_group),
        _ => (false, index),
    }
}

fn shops_of(npc: &dfo_data::Npc) -> PackedInt32Array {
    npc.roles.iter().filter(|(role, _)| role.replace(' ', "") == "itemshop").map(|(_, shop)| *shop).collect()
}

/// What else somebody does for one; without spaces.
fn roles_of(npc: &dfo_data::Npc) -> PackedStringArray {
    npc.roles.iter().map(|(role, _)| GString::from(&role.replace(' ', ""))).collect()
}

fn class_name(class: &Character) -> GString {
    GString::from(class.growth_names.first().filter(|n| !n.is_empty()).unwrap_or(&class.job))
}

/// Format DFO skill command tokens (`(UP)`, `&`, `(SKILL)`, `(SPACE)`, etc.) into readable glyphs.
fn format_command(tokens: &[String]) -> String {
    let mut parts = Vec::new();
    for tok in tokens {
        let s = match tok.as_str() {
            "(UP)" => "↑",
            "(DOWN)" => "↓",
            "(LEFT)" => "←",
            "(RIGHT)" => "→",
            "(SKILL)" | "(Z)" => "Z",
            "(SPACE)" => "Space",
            "(ATTACK)" | "(X)" => "X",
            "(JUMP)" | "(C)" => "C",
            "&" => "+",
            "," => " ",
            other => other,
        };
        parts.push(s);
    }
    parts.join(" ").replace(" + ", " + ").trim().to_owned()
}

/// What using an item does, in the original's words (its texts 0x1555 to 0x1567).
fn title(s: &str) -> String {
    let words = s.split(' ').filter(|w| !w.is_empty()).map(|w| w[..1].to_uppercase() + &w[1..]);
    words.collect::<Vec<_>>().join(" ")
}

/// What a thing does for skills and for everyone near. What it does now and then is told by its own words.
fn power_lines(assets: &Assets, powers: &Powers) -> PackedStringArray {
    let named = |job: &str, skill: u16| {
        let short = |name: &str| name.replace(' ', "");
        let job = assets.jobs().find(|j| assets.class(*j).is_some_and(|c| short(&c.job) == short(job)))?;
        Some(assets.skill(job, skill)?.name.clone())
    };
    let levels = powers.levels.iter().filter_map(|(job, skill, n)| Some(format!("{} Lv {n:+}", named(job, *skill)?)));
    let changes = powers.skills.iter().filter_map(|c| {
        let what = match c.part {
            SkillPart::Cooldown => "Cooldown",
            SkillPart::Mana => "MP Consumption",
            _ => return None,
        };
        let unit = if c.percent { "%" } else { "" };
        Some(format!("{} {what} {:+}{unit}", named(&c.job, c.skill)?, c.amount))
    });
    let auras = powers.auras.iter().map(|(stat, percent, n, _)| {
        format!("Party within range: {} {n:+}{}", title(stat), if *percent { "%" } else { "" })
    });
    levels.chain(changes).chain(auras).map(|line| GString::from(&line)).collect()
}

fn effect_lines(item: &Stackable) -> Vec<String> {
    let mut lines = Vec::new();
    for (effect, _) in &item.effects {
        lines.push(match effect {
            Effect::Recover { mana, percent, amount, .. } => {
                let what = if *mana { "MP" } else { "HP" };
                if *percent { format!("Restore {amount}% of {what}.") } else { format!("Restore {what} {amount}.") }
            }
            Effect::Cure { status: None, .. } => "Cancel all abnormal status effects.".into(),
            Effect::Cure { status: Some(s), level: ..=0 } => format!("Cancel the {} effect.", title(s)),
            Effect::Cure { status: Some(s), level } => {
                format!("Cancels {} abnormal status effects up to level {level}.", title(s))
            }
            Effect::Afflict { status, numbers } => {
                let chance = numbers.first().copied().unwrap_or(100.0);
                format!("Add a {chance}% chance of casting the {} effect on you.", title(status))
            }
            Effect::Change { changes, ms, most } => {
                let one = |(stat, percent, n): &(String, bool, f32)| {
                    format!("{} {n:+}{}", title(stat), if *percent { "%" } else { "" })
                };
                let changes: Vec<String> = changes.iter().map(one).collect();
                let time = if *ms >= 120_000.0 {
                    format!("{} minutes", ms / 60_000.0)
                } else {
                    format!("{} seconds", ms / 1000.0)
                };
                let more = if *most > 1 { format!(" Works up to {most} times at once.") } else { String::new() };
                format!("{} for {time}.{more}", changes.join(", "))
            }
            // Their own descriptions say it all.
            Effect::Gamble { .. } | Effect::Enchant { .. } | Effect::Blast { .. } => continue,
            Effect::SuperArmor { ms } => format!("Cast the Super Armor effect on you for {} seconds.", ms / 1000.0),
            Effect::Unbreakable { ms } => format!("Cast the Invincibility effect on you for {} seconds.", ms / 1000.0),
            Effect::Hide { ms } => format!("Cast the Invisibility effect on you for {} seconds.", ms / 1000.0),
            Effect::Summon { .. } | Effect::Companion { .. } | Effect::Throw { .. } => continue,
        });
    }
    if !lines.is_empty() && item.effects.iter().all(|(_, party)| *party) {
        lines.push("This item's effect applies to your entire Party.".into());
    }
    lines
}

fn pet_info(pet: &dfo_protocol::Pet) -> VarDictionary {
    let rest = |r: Option<f32>| r.unwrap_or(-1.0);
    vdict! {
        "name" => &GString::from(&pet.name), "level" => pet.level, "exp_from" => pet.exp[0], "exp" => pet.exp[1],
        "exp_to" => pet.exp[2], "food" => pet.food, "rest" => rest(pet.rest[0]), "over_rest" => rest(pet.rest[1]),
    }
}

/// Parts of the bag in the order of their tabs.
fn tab_number(tab: Tab) -> i32 {
    match tab {
        Tab::Equipment => 0,
        Tab::Use => 1,
        Tab::Material => 2,
        Tab::Quest => 3,
        Tab::Avatar => 4,
        Tab::Creature => 5,
    }
}

fn on_screen(pos: [f32; 3], camera: Vector2) -> Vector2 {
    Vector2::new(pos[0], pos[1] - pos[2]) - camera
}

// ---- drawing ----

impl DfoGame {
    /// Every step of the set a thing belongs to: how many pieces it takes, how many are worn, what it gives.
    fn set_info(&self, assets: &Assets, e: &Equipment) -> VarArray {
        let mut out = VarArray::new();
        let worn: Vec<_> = self.sheet.worn.iter().filter_map(|(_, i)| assets.item(i.index)).collect();
        let worn = || worn.iter().filter_map(|g| if let Goods::Equipment(e) = &**g { Some(e) } else { None });
        let mut add = |need: usize, have: usize, powers: &Powers, explain: &str| {
            let mut stats = VarDictionary::new();
            powers.stats.0.iter().for_each(|(stat, n)| stats.set(&GString::from(stat), *n));
            out.push(&vdict! {
                "need" => need as i64, "have" => have as i64, "stats" => &stats,
                "gives" => &power_lines(assets, powers), "explain" => &GString::from(explain),
            });
        };
        if e.part_set > 0 {
            let have = worn().filter(|w| w.part_set == e.part_set && w.pieces == e.pieces).count();
            e.pieces.iter().for_each(|(need, powers)| add(*need as usize, have, powers, ""));
        }
        // Of the older sets only one item knows about the others.
        let main = e.set_of.and_then(|i| assets.item(i));
        let main = main.as_deref().and_then(|g| if let Goods::Equipment(e) = g { Some(&**e) } else { None }).unwrap_or(e);
        if let Some((parts, powers)) = &main.set {
            let have = worn().filter(|w| w.set == main.set || w.set_of.is_some_and(|i| parts.contains(&i))).count();
            add(parts.len(), have, powers, &main.set_explain);
        }
        out
    }

    /// Which of the original's safes one's own looks like.
    fn which_safe(&self) -> u8 {
        SAFES.iter().rposition(|s| s.0 <= self.sheet.safe).unwrap_or(0) as u8
    }

    /// Which class one plays, even while looking like somebody else; -1 outside the game.
    fn my_job(&self) -> i32 {
        if self.me().is_some() { self.sheet.job } else { -1 }
    }

    fn depth_of(&self, f: &Fighter) -> f32 {
        self.position(f)[1]
    }

    fn on_screen_of(&self, f: &Fighter) -> Vector2 {
        on_screen(self.position(f), self.camera)
    }

    fn me(&self) -> Option<&Fighter> {
        self.fighters.get(&self.place.as_ref()?.you)
    }

    /// Where a fighter is now, between the last two snapshots.
    fn position(&self, f: &Fighter) -> [f32; 3] {
        let Some(now) = f.now else { return f.was };
        let part = ((self.clock - self.heard) / SNAPSHOT_MS).clamp(0.0, 1.0) as f32;
        [0, 1, 2].map(|i| f.was[i] + (now.pos[i] - f.was[i]) * part)
    }

    /// Where everyone is, for effects that stay with them.
    fn hosts(&self) -> BTreeMap<Id, Host> {
        let host = |f: &Fighter| {
            let now = f.now?;
            let body = f.costume.as_ref().zip(self.assets.as_ref()).and_then(|(c, a)| c.body(a, now.motion));
            let gone = body.iter().flat_map(|b| b.frames.iter().take(usize::from(now.frame)));
            let waited = gone.enumerate().filter(|(_, f)| f.delay >= WAITS_MS).map(|(i, _)| i + 1).last();
            let (pos, waited) = (self.position(f), waited.unwrap_or(0));
            Some(Host { pos, left: now.left, statuses: now.statuses, scale: now.scale, waited })
        };
        self.fighters.iter().filter_map(|(id, f)| Some((*id, host(f)?))).collect()
    }

    fn lead_pets(&mut self, delta: f32) {
        let clock = self.clock;
        let part = ((clock - self.heard) / SNAPSHOT_MS).clamp(0.0, 1.0) as f32;
        let performs = |f: &&Fighter| matches!(f.card.look, Look::Object { index } if index >= dfo_data::PERFORMERS);
        let stands: BTreeMap<Id, ([f32; 2], bool)> = self
            .fighters
            .values()
            .filter(performs)
            .filter_map(|f| Some((f.card.id, ([f.now?.pos[0], f.now?.pos[1]], f.now?.left))))
            .collect();
        for f in self.fighters.values_mut() {
            let Some((creature, now)) = f.costume.as_ref().and_then(|c| c.creature.clone()).zip(f.now) else {
                f.pet = None;
                continue;
            };
            let owner = [0, 1, 2].map(|i| f.was[i] + (now.pos[i] - f.was[i]) * part);
            let pet = f.pet.get_or_insert_with(|| Pet::beside(owner, now.left, clock));
            if !pet.follow_performer(|by| stands.get(&by).copied()) {
                pet.step(&creature, owner, now.left, delta, clock);
            }
        }
    }

    fn paint_fighters(&self, assets: &Assets, painter: &mut Painter, camera: Vector2) {
        for f in self.fighters.values() {
            let (Some(costume), Some(mut now)) = (&f.costume, f.now) else { continue };
            // Monsters fall apart when they die; players stay down until they get up or leave.
            let gone = now.state == State::Dead && now.motion != Motion::Last && f.is_monster();
            if now.hidden || gone {
                continue;
            }
            if let (Some(pet), Some(creature)) = (f.pet.as_ref().filter(|p| !p.is_away()), &costume.creature) {
                pet.paint(assets, painter, creature, camera, self.clock, self.show_shadows);
            }
            let pos = self.position(f);
            let (tint, size) = f.mood.look(self.clock);
            let mut spot = Spot::new(costume.layer.map_or(Band::Stand, band), pos[1], on_screen(pos, camera));
            (spot.left, spot.tint, spot.scale) = (now.left, tint, Vector2::ONE * size * now.scale);
            spot.turn = now.tilt.to_radians();
            let ground = Vector2::new(pos[0], pos[1]) - camera;
            if matches!(f.card.look, Look::Object { index } if index == SIGHT.0) {
                (now.left, spot.left, spot.band) = (false, false, Band::Over);
                let since = self.cooldowns.get(&SIGHT.1).map_or(f64::MAX, |(end, ms)| self.clock - (end - ms));
                if since < SIGHT.2 {
                    around_glass(painter, spot);
                } else {
                    // Others see where it points.
                    now.motion = Motion::Etc(0);
                }
            }

            // How far into its present frame it is, and into the whole animation.
            let body = costume.body(assets, now.motion);
            let frame = usize::from(now.frame);
            let (mut part, mut ms, mut frames) = (0.0, 0.0, 0);
            if let Some(body) = &body {
                let delay = body.frames.get(frame).map_or(0.0, |f| f.delay as f32);
                part = ((self.clock - f.since) as f32 / delay.max(1.0)).min(0.999);
                ms = body.frames.iter().take(frame).map(|f| f.delay as f32).sum::<f32>() + delay * part;
                frames = body.frames.len();
                if self.show_shadows && body.shadow {
                    let numbers = costume.numbers();
                    let flat = Spot { band: Band::Shadow, at: ground, turn: 0.0, ..spot };
                    painter.shadow(assets, body, frame, numbers, flat);
                }
            }
            let parts = costume.parts(assets, now.motion);
            let mut draw = |spot: Spot, weapon: bool| {
                for (i, p) in parts.iter().enumerate().filter(|(_, p)| p.weapon || !weapon) {
                    let glows = |f: &dfo_data::AniFrame| matches!(f.effect, GraphicEffect::LinearDodge | GraphicEffect::Dodge);
                    if spot.ink == Some(Ink::Shape) && p.ani.frames.get(frame).is_some_and(glows) {
                        continue;
                    }
                    let aside = if spot.left { -p.offset[0] } else { p.offset[0] };
                    let at = spot.at + Vector2::new(aside, p.offset[1]);
                    let spot = Spot { at, depth: spot.depth + i as f32 * 0.001, ..spot };
                    // Whatever has as many frames as the body keeps in step with it.
                    if p.ani.frames.len() == frames {
                        painter.blend(assets, &p.ani, frame, part, p.numbers, spot);
                    } else {
                        painter.play(assets, &p.ani, ms, p.ani.looped, p.numbers, spot);
                    }
                }
            };
            if let Some(tint) = f.mood.edge(now.statuses, self.clock) {
                for (x, y) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                    let at = spot.at + Vector2::new(x, y);
                    draw(Spot { at, tint, ink: Some(Ink::Shape), depth: spot.depth - 0.05, ..spot }, false);
                }
            }
            // The light around the weapon comes and goes. How it spreads is ours: softly to all sides, and as bright
            // over the weapon as the original's table says, so that one still sees what it is.
            let shine = costume.shine.as_ref().filter(|s| s.ms > 0.0 && now.state != State::Dead);
            for aura in shine.iter().flat_map(|s| &s.auras) {
                let ms = shine.map_or(1.0, |s| f64::from(s.ms));
                let wave = 0.5 - 0.5 * (self.clock / ms * std::f64::consts::TAU).cos() as f32;
                let bright = (aura.glow[1] + (aura.glow[0] - aura.glow[1]) * wave) * 0.01;
                // Their alpha is 0 throughout, so how bright it is must stand for it.
                let [r, g, b, _] = aura.color.map(|c| c / 255.0);
                let depth = spot.depth + if aura.over { 0.0005 } else { -0.0005 };
                const AROUND: [(f32, f32); 8] =
                    [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0), (-0.7, -0.7), (0.7, -0.7), (-0.7, 0.7), (0.7, 0.7)];
                let each = 1.0 - (1.0 - bright).powf(if aura.over { 1.0 / 8.0 } else { 1.0 / 3.0 });
                for (x, y) in AROUND {
                    let at = spot.at + Vector2::new(x, y) * aura.size;
                    let spot = Spot { at, tint: Color::from_rgba(r, g, b, each), ink: Some(Ink::Shape), depth, ..spot };
                    draw(spot, true);
                }
            }
            draw(spot, false);
            self.paint_trail(assets, painter, f, spot, camera);
            if let Some((folder, [ahead, before, up])) = costume.spirit.as_ref().filter(|_| now.state != State::Dead) {
                let how = if matches!(now.motion, Motion::Move | Motion::SimpleMove | Motion::Dash) { "move" } else { "stay" };
                let at = spot.at + Vector2::new(if now.left { -ahead } else { *ahead }, -up);
                for ani in (1..=2).filter_map(|n| assets.ani(&format!("{folder}{how}{n}.ani"))) {
                    painter.play(assets, &ani, self.clock as f32, true, &[0], Spot { at, depth: spot.depth + before, ..spot });
                }
            }
            for (file, order) in &costume.always {
                let Some(ani) = assets.ani(file) else { continue };
                let order = (*order - if *order >= BODY_ORDER { BODY_ORDER } else { 0 }) as f32;
                let spot = Spot { depth: spot.depth + order.clamp(-100.0, 100.0) * 0.0005, ..spot };
                painter.play_on(assets, &ani, (self.clock - f.appeared) as f32, &[0], spot);
            }
            let lying = matches!(now.state, State::Lying | State::Bound);
            paint_statuses(assets, painter, costume, (now.statuses, lying), spot, ground, self.clock);
            self.paint_casting(assets, painter, f, spot, costume.height(assets));
            self.paint_face(assets, painter, f, spot.at - Vector2::new(0.0, costume.height(assets)));
        }
    }

    /// The coloured trail behind a piece of gear: how it looked at the last few steps, fading.
    fn paint_trail(&self, assets: &Assets, painter: &mut Painter, f: &Fighter, spot: Spot, camera: Vector2) {
        let Some(costume) = &f.costume else { return };
        for n in 1..=costume.shadows.map_or(0, |s| s.0) {
            let then = self.clock - f64::from(n as f32 * costume.shadows.map_or(0.0, |s| s.1));
            let Some((_, step)) = f.steps.iter().rev().find(|(when, _)| *when <= then) else { continue };
            let (at, depth) = (on_screen(step.pos, camera), step.pos[1] - 0.1 * n as f32);
            let tint = Color::from_rgba(0.05, 0.05, 0.2, 0.55);
            for part in costume.parts(assets, step.motion) {
                let spot = Spot { at, tint, left: step.left, ink: Some(Ink::Shape), depth, ..spot };
                painter.ani(assets, &part.ani, usize::from(step.frame), part.numbers, spot);
            }
        }
        for (when, step) in &f.steps {
            let at = on_screen(step.pos, camera);
            let age = (self.clock - when) as f32;
            for part in costume.parts(assets, step.motion) {
                let Some(trail) = part.trail.filter(|t| age < t.ms) else { continue };
                let [r, g, b, a] = trail.color;
                // Several of them lie over each other.
                let tint = Color::from_rgba(r, g, b, a * (1.0 - age / trail.ms) * 0.35);
                let depth = spot.depth - 0.06 - age * 0.00001;
                let spot = Spot { at, tint, left: step.left, ink: Some(Ink::Shape), depth, ..spot };
                painter.ani(assets, &part.ani, usize::from(step.frame), part.numbers, spot);
            }
        }
    }

    /// The face that a line of theirs asked for, in its balloon beside the name.
    fn paint_face(&self, assets: &Assets, painter: &mut Painter, f: &Fighter, head: Vector2) {
        let Some((face, since)) = &f.mood.face else { return };
        let ms = self.clock - since;
        let balloon = assets.ani("common/emoticon/emoballoons.ani");
        let (0.0..FACE_MS, Some(balloon), Some(face)) = (ms, balloon, assets.ani(face)) else { return };
        // Beside the names, half of whose width can only be estimated here.
        let guild = f.card.badge.as_ref().map_or(0, |b| b.guild.chars().count() + 3);
        let half = guild.max(f.card.name.chars().count()) as f32 * 3.0;
        let spot = Spot::new(Band::Over, 2.0, head + Vector2::new(half.max(16.0), -6.0));
        painter.play_on(assets, &balloon, ms as f32, &[], spot);
        if ms > FACE_WAITS_MS {
            painter.play(assets, &face, (ms - FACE_WAITS_MS) as f32, true, &[], Spot { depth: 3.0, ..spot });
        }
    }

    /// The bar over the head of someone who is casting.
    fn paint_casting(&self, assets: &Assets, painter: &mut Painter, f: &Fighter, spot: Spot, height: f32) {
        const GAUGE: &str = "common/etc/castinggage.img";
        let Some((since, length)) = f.mood.casting else { return };
        let part = (self.clock - since) as f32 / length.max(1.0);
        let pictures = (assets.picture(GAUGE, 0, Ink::Plain), assets.picture(GAUGE, 1, Ink::Plain));
        let ((0.0..1.0), (Some(frame), Some(fill))) = (part, pictures) else { return };
        let corner = spot.at - Vector2::new((frame.size.x / 2.0).round(), height + 12.0);
        painter.picture_at(&frame, Vector2::ZERO, Spot::new(Band::Over, 0.0, corner));
        let mut bar = Spot::new(Band::Over, 1.0, corner + (frame.size - fill.size) / 2.0);
        bar.scale.x = part;
        painter.picture_at(&fill, Vector2::ZERO, bar);
    }

    fn paint_drops(&self, assets: &Assets, painter: &mut Painter, camera: Vector2) {
        for (drop, since) in self.drops.values() {
            // A short hop on landing.
            let t = ((self.clock - since) / 350.0).clamp(0.0, 1.0) as f32;
            let hop = 40.0 * 4.0 * t * (1.0 - t);
            let at = on_screen([drop.pos[0], drop.pos[1], hop], camera).round();
            let image = match drop.what {
                Loot::Gold(_) => Some(("item/fieldimage.img".to_owned(), 0)),
                Loot::Item(item) => assets.item(item).and_then(|e| e.field_image().or(e.icon()).cloned()),
            };
            let Some(picture) = image.and_then(|(name, frame)| assets.picture(&name, frame, Ink::Plain)) else { continue };
            let middle = at - Vector2::new(picture.offset.x + picture.size.x / 2.0, picture.offset.y + picture.size.y);
            painter.picture(&picture, Spot::new(Band::Stand, drop.pos[1] - 1.0, middle));
        }
    }

    /// Some monsters say something five seconds after one first sees them.
    fn let_monsters_talk(&mut self) {
        let clock = self.clock;
        let due = |f: &&mut Fighter| !f.talked && clock - f.appeared > 5000.0 && f.now.is_some_and(|n| n.hp > 0.0);
        let talking = self.fighters.values_mut().filter(due).filter_map(|f| {
            f.talked = true;
            f.voice("talk")
        });
        let voices: Vec<String> = talking.collect();
        voices.iter().for_each(|v| self.play_sound(v.into()));
    }

    /// Footsteps, what skills keep up, and what goes on while someone is poisoned or bleeds.
    fn keep_loops(&mut self) {
        let mut hums = std::mem::take(&mut self.hums);
        hums.retain_mut(|h| h.goes_on(self.fighters.get(&h.by), self.clock));
        self.hums = hums;
        let hums: BTreeSet<String> = self.hums.iter().map(|h| h.tag.clone()).collect();
        let mut wanted: BTreeSet<&str> = hums.iter().map(String::as_str).collect();
        for (bits, _) in Status::ALL.iter().filter_map(|(s, _)| Some((s.bit(), status_loop(*s)?))).map(|p| (p, ())) {
            if self.fighters.values().any(|f| f.now.is_some_and(|n| n.statuses & bits.0 != 0)) {
                wanted.insert(bits.1);
            }
        }
        if self.me().and_then(|f| f.now).is_some_and(|n| matches!(n.state, State::Walk | State::Run)) {
            let town = matches!(self.place.as_ref().map(|p| &p.kind), Some(PlaceKind::Town { .. }));
            wanted.insert(if town { "G_WALK_FLOOR_LOOP" } else { "WALK_SOIL_LOOP" });
        }
        if self.stage.as_ref().is_some_and(Stage::has_fire) {
            wanted.insert("CAMPFIRE_LOOP");
        }
        for tag in &wanted {
            let db = if hums.contains(*tag) { Self::linear_to_db(self.sfx_volume, 0.0) } else { self.loop_db(tag) };
            if let Some(player) = self.loops.get_mut(*tag) {
                player.set_volume_db(db);
                if player.is_playing() {
                    continue;
                }
            }
            if db <= -79.0 {
                continue;
            }
            let Some((stream, _)) = self.assets.as_ref().and_then(|a| a.stream(tag, 0.0)) else { continue };
            let mut player = match self.loops.get(*tag) {
                Some(player) => player.clone(),
                None => {
                    let player = AudioStreamPlayer::new_alloc();
                    self.base_mut().add_child(&player);
                    self.loops.insert((*tag).to_owned(), player.clone());
                    player
                }
            };
            player.set_stream(&stream);
            player.set_volume_db(db);
            player.play();
        }
        let env_vol = self.env_volume;
        for (tag, player) in &mut self.loops {
            let db = Self::loop_db_for(env_vol, tag);
            let silent = db <= -79.0 && !hums.contains(tag);
            if player.is_playing() && (!wanted.contains(tag.as_str()) || silent) {
                player.stop();
            }
        }
    }

    fn linear_to_db(vol: f32, base_db: f32) -> f32 {
        if vol <= 0.001 {
            -80.0
        } else {
            (base_db + 20.0 * vol.clamp(0.001, 1.5).log10()).clamp(-80.0, 6.0)
        }
    }

    fn loop_db_for(env_volume: f32, tag: &str) -> f32 {
        let base = match tag {
            "G_WALK_FLOOR_LOOP" => -18.0,
            "WALK_SOIL_LOOP" => -14.0,
            "CAMPFIRE_LOOP" => -12.0,
            _ => -6.0,
        };
        Self::linear_to_db(env_volume, base)
    }

    fn loop_db(&self, tag: &str) -> f32 {
        Self::loop_db_for(self.env_volume, tag)
    }
}

// ---- what the server says ----

impl DfoGame {
    fn hear(&mut self, message: ToClient) {
        match message {
            ToClient::Hello { .. } => {}
            ToClient::Welcome => self.signals().welcomed().emit(),
            ToClient::Refused { reason } => self.signals().refused().emit(&GString::from(&reason)),
            ToClient::Characters(cards) => {
                self.leave_place();
                self.party = None;
                self.friends_list.clear();
                self.blocked_list.clear();
                self.quests_seen.clear();
                let list: Array<VarDictionary> = cards
                    .iter()
                    .map(|c| {
                        let worn: PackedInt32Array = c.worn.iter().copied().collect();
                        vdict! {
                            "id" => c.id, "name" => &GString::from(&c.name), "job" => c.job,
                            "grow_type" => c.grow_type, "level" => c.level, "worn" => &worn,
                        }
                    })
                    .collect();
                self.signals().characters().emit(&list);
            }
            ToClient::Place(place) => self.arrive(place),
            ToClient::Appear(card) => {
                let forms = self.fighters.get(&card.id).map(|f| f.forms.clone()).unwrap_or_default();
                let costume = self.assets.as_ref().and_then(|a| a.costume_in(&card.look, &forms));
                match self.fighters.get_mut(&card.id) {
                    Some(f) => (f.card, f.costume) = (card, costume),
                    None => {
                        self.fighters.insert(card.id, Fighter::new(card, costume, self.clock));
                    }
                }
            }
            ToClient::Vanish { id } => {
                let Some(f) = self.fighters.remove(&id) else { return };
                let Some(assets) = self.assets.clone() else { return };
                if f.is_monster() && f.now.is_some_and(|n| n.state == State::Dead) && f.dies_slowly(&assets) {
                    self.fall_apart(&assets, &f);
                }
            }
            ToClient::Snapshot { actors, .. } => self.snapshot(actors),
            ToClient::Events(events) => events.into_iter().for_each(|e| self.event(e)),
            ToClient::Sheet(sheet) => {
                self.sheet = sheet;
                self.sheet_came = self.clock;
                self.miss_people();
                let info = self.sheet();
                self.signals().sheet_changed().emit(&info);
            }
            ToClient::Used { item, ms } => {
                let Some(goods) = self.assets.as_ref().and_then(|a| a.item(item)) else { return };
                let ms = f64::from(ms);
                self.cooling.insert(cooling(item, &goods), (self.clock + ms, ms));
                if let Goods::Stackable(s) = &*goods
                    && let Some(sound) = &s.use_wav
                {
                    self.play_sound(sound.into());
                }
            }
            ToClient::Forged(f) => {
                let parts = f.parts.iter().map(|(item, count)| vdict! { "index" => *item, "count" => *count });
                let how = match f.how {
                    Forging::Raised => "raised",
                    Forging::Kept => "kept",
                    Forging::Fell => "fell",
                    Forging::Broke => "broke",
                    Forging::Dismantled => "dismantled",
                    Forging::Enchanted => "enchanted",
                    Forging::CardLost => "card lost",
                };
                let info = vdict! {
                    "index" => f.item, "upgrade" => f.upgrade, "how" => how,
                    "parts" => &parts.collect::<Array<VarDictionary>>(),
                };
                self.signals().forged().emit(&info);
            }
            ToClient::Gate(choices) => {
                let list: Array<VarDictionary> = choices
                    .iter()
                    .map(|c| {
                        vdict! {
                            "index" => c.index, "name" => &GString::from(&c.name), "level" => c.min_level,
                            "difficulty" => c.difficulty.map_or(-1, i32::from),
                            "cleared" => c.cleared.map_or(-1, i32::from),
                            "hell" => c.hell.map_or(-1, i32::from),
                        }
                    })
                    .collect();
                self.signals().gate().emit(&list);
            }
            ToClient::DoorsOpen => {
                if let Some(stage) = &mut self.stage {
                    stage.open_since = Some(self.clock);
                }
                self.signals().doors_opened().emit();
            }
            ToClient::BossDoorOpens => {
                if let Some(stage) = &mut self.stage {
                    stage.boss_since = Some(self.clock);
                }
            }
            ToClient::QuestSays { quest, said } => {
                let quest = self.assets.as_ref().and_then(|a| a.quest(quest));
                let Some(said) = quest.as_ref().and_then(|q| q.said.get(usize::from(said))) else { return };
                let lines: Array<VarDictionary> = said.lines.iter().map(|l| self.line(l)).collect();
                self.signals().overheard().emit(&lines);
            }
            ToClient::Quests(book) => {
                // Only what comes up while playing is new.
                if self.quests_seen.is_empty() {
                    self.quests_seen.extend(&book.offered);
                }
                self.quests = book;
                self.signals().quests_changed().emit();
            }
            ToClient::Drop(drop) => {
                let you = self.place.as_ref().map(|p| p.you);
                if drop.owner.is_none() || drop.owner == you {
                    drop_in(&mut self.drops, drop, self.clock);
                }
            }
            ToClient::DropTaken { id, by } => {
                if self.drops.remove(&id).is_some() && self.place.as_ref().is_some_and(|p| p.you == by) {
                    self.play_sound("GET_ITEM".into());
                }
            }
            ToClient::Score(score) => self.signals().scored().emit(&score_info(&score)),
            ToClient::DungeonCleared(ending) => self.signals().cleared().emit(&ending_info(&ending)),
            ToClient::CardTurned { paid, place, by, prize } => {
                let info = self.card_info(paid, place, by, prize);
                self.signals().card_turned().emit(&info);
            }
            ToClient::Said { from, text } => {
                let clock = self.clock;
                let face = self.face_in(&text);
                for f in self.fighters.values_mut().filter(|f| f.is_player() && f.card.name == from) {
                    // A face alone needs no words.
                    let words = face.is_none() || text.contains(' ');
                    f.mood.says = words.then(|| (text.clone(), clock));
                    f.mood.face = face.clone().map(|face| (face, clock));
                }
                self.signals().said().emit(&GString::from(&from), &GString::from(&text));
            }
            ToClient::Opened { item, got } => {
                let got = got.iter().map(things::item_info).collect::<Array<VarDictionary>>();
                self.signals().opened().emit(item, &got);
            }
            ToClient::Shouted { from, text } => {
                self.signals().shouted().emit(&GString::from(&from), &GString::from(&text));
            }
            ToClient::SafeHere => self.signals().safe_here().emit(),
            ToClient::Whispered { from, to, text } => {
                self.signals().whispered().emit(&GString::from(&from), &GString::from(&to), &GString::from(&text));
            }
            ToClient::Trade(trade) => self.signals().trading().emit(&things::trade_info(trade.as_ref())),
            ToClient::Challenged { from } => self.signals().challenged().emit(&GString::from(&from)),
            ToClient::DuelOver(end) => {
                let you = self.place.as_ref().map(|p| p.you);
                let (mine, victor) = match self.place.as_ref().map(|p| &p.kind) {
                    Some(PlaceKind::Duel { sides, .. }) => (
                        sides.iter().find(|(id, _)| Some(*id) == you).map(|(_, s)| *s),
                        sides.iter().find(|(_, side)| Some(*side) == end.winner).map(|(id, _)| *id),
                    ),
                    _ => (None, None),
                };
                let info = vdict! {
                    "draw" => end.winner.is_none(), "won" => end.winner.is_some() && end.winner == mine,
                    // Those who only watched have no side.
                    "watched" => mine.is_none_or(|side| side == WATCHES), "side" => end.winner.map_or(-1, i32::from),
                    "victor" => victor.map_or(0, i64::from),
                    "points" => end.points, "medals" => end.medals,
                    "before" => end.ranks[0], "rank" => end.ranks[1],
                };
                self.signals().duel_over().emit(&info);
            }
            ToClient::DuelGoes(state) => self.signals().duel_goes().emit(&arena::state_info(&state)),
            ToClient::Arenas { rooms, cup } => {
                let rooms: Array<VarDictionary> = rooms.iter().map(arena::room_card).collect();
                self.signals().arenas().emit(&rooms, &arena::cup_info(&cup));
            }
            ToClient::Room(room) => self.signals().room_changed().emit(&arena::room_info(room.as_ref())),
            ToClient::RoomSaid { from, text } => {
                self.show_face(&from, &text);
                self.signals().room_said().emit(&GString::from(&from), &GString::from(&text));
            }
            ToClient::RoomInvite { from, room, name } => {
                self.signals().room_invite().emit(&GString::from(&from), room, &GString::from(&name));
            }
            ToClient::WarDeclared { from, guild } => {
                self.signals().war_declared().emit(&GString::from(&from), &GString::from(&guild));
            }
            ToClient::TradeAsked { from } => self.signals().trade_asked().emit(&GString::from(&from)),
            ToClient::Mail(letters) => {
                self.letters = letters;
                self.signals().mail_changed().emit();
            }
            ToClient::CreatureSays { id, text, cries } => {
                let clock = self.clock;
                let Some(f) = self.fighters.get_mut(&id) else { return };
                let sound = f.costume.as_ref().and_then(|c| c.creature.as_ref()?.response_sound.clone());
                let Some(pet) = f.pet.as_mut() else { return };
                if !text.is_empty() {
                    pet.says = Some((text, clock));
                }
                if cries {
                    pet.cry(clock);
                    sound.iter().for_each(|s| self.play_sound(s.into()));
                }
            }
            ToClient::CreatureActs { id, by } => {
                if let Some(pet) = self.fighters.get_mut(&id).and_then(|f| f.pet.as_mut()) {
                    pet.act(by);
                }
            }
            ToClient::CreatureGoes { id, to } => {
                if let Some(pet) = self.fighters.get_mut(&id).and_then(|f| f.pet.as_mut()) {
                    pet.go(to);
                }
            }
            ToClient::Down(down) => self.down = Some((self.clock + f64::from(down.ms), down)),
            ToClient::Fireworks { pos, ani, sound } => self.fireworks(pos, &ani, &sound),
            ToClient::FloorSays { by, text } => {
                let line = Some((text, self.clock));
                if let Some(f) = by.and_then(|by| self.fighters.get_mut(&by)) {
                    f.mood.says = line;
                } else if let Some(p) = self.stage.as_mut().and_then(|s| s.people.first_mut()) {
                    p.says = line;
                }
            }
            ToClient::Guild(guild) => {
                self.guild = guild;
                self.signals().guild_changed().emit();
            }
            ToClient::GuildInvite { from, guild } => {
                self.signals().guild_invited().emit(&GString::from(&from), &GString::from(&guild));
            }
            ToClient::GuildSaid { from, text } => {
                self.show_face(&from, &text);
                self.signals().guild_said().emit(&GString::from(&from), &GString::from(&text));
            }
            ToClient::PartySaid { from, text } => {
                self.show_face(&from, &text);
                self.signals().party_said().emit(&GString::from(&from), &GString::from(&text));
            }
            ToClient::OnlinePlayers { players, parties } => {
                let info = online_info(&players, &parties);
                self.signals().online_players().emit(&info);
            }
            ToClient::PartyState(party) => {
                self.party = party;
                let info = self.party();
                self.signals().party_changed().emit(&info);
            }
            ToClient::PartyInvite { party, from, title } => {
                let info = vdict! {
                    "party" => party,
                    "from" => &GString::from(&from),
                    "title" => &GString::from(&title),
                };
                self.signals().party_invite().emit(&info);
            }
            ToClient::Friends { friends, blocked } => {
                self.friends_list = friends;
                self.blocked_list = blocked;
                let info = self.friends();
                self.signals().friends_changed().emit(&info);
            }
            ToClient::Notice { text } => self.signals().notice().emit(&GString::from(&text)),
        }
    }

    fn leave_place(&mut self) {
        (self.place, self.stage, self.target) = (None, None, None);
        self.fighters.clear();
        self.drops.clear();
        self.effects.clear();
    }

    fn arrive(&mut self, place: Place) {
        let Some(assets) = self.assets.clone() else { return };
        self.leave_place();
        let stage = Stage::load(&assets, &place.map, &place.kind);
        let stage = stage.inspect_err(|e| godot_error!("{}: {e:#}", place.map)).ok();
        let mut info = vdict! {
            "map" => &GString::from(&place.map),
            "name" => &GString::from(stage.as_ref().map_or("", |s| s.map.name.as_str())),
        };
        match place.kind {
            PlaceKind::Town { town, area } => {
                info.set("name", &GString::from(&assets.town_name(town)));
                info.set("town", town);
                info.set("area", area);
            }
            PlaceKind::Duel { mode, ref sides, wait_ms, ms } => {
                let sides: VarDictionary = sides.iter().map(|(id, side)| (id.to_variant(), side.to_variant())).collect();
                info.set("duel", &sides);
                info.set("mode", arena::mode_number(mode));
                let arena = assets.duels.arenas.iter().find(|a| a.map == place.map);
                info.set("arena", arena.map_or(0, |a| a.number));
                info.set("wait", wait_ms);
                info.set("time", ms);
            }
            PlaceKind::Dungeon { dungeon, difficulty, maze, cell, doors, boss, hell, .. } => {
                // An ordinary monster's bar is 160 pixels long, and others' in proportion.
                let usual = assets.dungeon(dungeon).and_then(|d| assets.usual_health(d.basis_level));
                self.health_scale = usual.map_or(1.0, |hp| hp as f32 / 160.0);
                info.set("dungeon", dungeon);
                info.set("difficulty", difficulty);
                info.set("maze", maze);
                info.set("hell", hell);
                info.set("cell", Vector2i::new(cell[0].into(), cell[1].into()));
                info.set("doors", doors);
                info.set("boss", Vector2i::new(boss[0].into(), boss[1].into()));
                if assets.dungeon(dungeon).is_some_and(|d| d.tower.is_some()) {
                    info.set("floor", i32::from(cell[0]) + 1);
                    if let Some(story) = stage.as_ref().and_then(|s| s.map.story.as_ref()) {
                        info.set("story", &GString::from(story));
                    }
                }
            }
        }
        for tag in stage.iter().flat_map(|s| &s.map.sounds) {
            self.set_music(tag);
        }
        self.camera = stage.as_ref().map_or(Vector2::ZERO, Stage::corner);
        (self.stage, self.place) = (stage, Some(place));
        self.miss_people();
        self.signals().placed().emit(&info);
    }

    fn face_in(&self, text: &str) -> Option<String> {
        let all = &self.assets.as_ref()?.emoticons;
        Emoticon::in_text(all, text).map(|e| e.ani.clone())
    }

    /// What somebody says elsewhere shows only as a face, if at all.
    fn show_face(&mut self, from: &str, text: &str) {
        let Some(face) = self.face_in(text) else { return };
        let clock = self.clock;
        for f in self.fighters.values_mut().filter(|f| f.is_player() && f.card.name == from) {
            f.mood.face = Some((face.clone(), clock));
        }
    }

    /// Those on the other side of a duel.
    fn rivals(&self) -> BTreeSet<u32> {
        let Some(Place { you, kind: PlaceKind::Duel { sides, .. }, .. }) = &self.place else { return BTreeSet::new() };
        let mine = sides.iter().find(|(id, _)| id == you).map(|(_, side)| *side);
        sides.iter().filter(|(_, side)| Some(*side) != mine).map(|(id, _)| *id).collect()
    }

    fn snapshot(&mut self, actors: Vec<ActorFrame>) {
        let Some(assets) = self.assets.clone() else { return };
        let (mut started, mut afflicted) = (Vec::new(), Vec::new());
        for frame in actors {
            let Some(f) = self.fighters.get_mut(&frame.id) else { continue };
            let before = f.now;
            if before.is_none_or(|b| (b.motion, b.frame) != (frame.motion, frame.frame)) {
                f.since = self.clock;
                self.reached.push((frame.id, before.filter(|b| b.motion == frame.motion).map(|b| b.frame), frame.frame));
            }
            let new = frame.statuses & !before.map_or(0, |b| b.statuses);
            if new != 0 {
                afflicted.push((frame.id, new));
            }
            f.was = before.map_or(frame.pos, |b| b.pos);
            // Moving between places is a jump, not a glide.
            if (0..2).any(|i| (f.was[i] - frame.pos[i]).abs() > 120.0) {
                f.was = frame.pos;
            }
            f.now = Some(frame);
            let trail = f.costume.as_ref().map_or(0.0, |c| c.trail_ms());
            if trail > 0.0 {
                f.steps.retain(|(when, _)| self.clock - when < trail);
                // Every frame of its motions, and in between often enough.
                let new = before.is_none_or(|b| (b.motion, b.frame) != (frame.motion, frame.frame));
                if new || f.steps.last().is_none_or(|(when, _)| self.clock - when >= STEP_MS) {
                    f.steps.push((self.clock, frame));
                }
            }
            if before.is_none_or(|b| b.state != frame.state || (b.motion == frame.motion && b.frame > frame.frame)) {
                started.push((frame.id, before.map(|b| b.state), frame.state));
            }
        }
        self.heard = self.clock;
        for (id, before, state) in started {
            if before != Some(state) {
                self.begin(id, before, state);
            }
        }
        for (id, new) in afflicted {
            for (status, _) in Status::ALL.iter().filter(|(s, _)| new & s.bit() != 0) {
                for file in status_particles(*status) {
                    self.effects.attach(&assets, file, id, *status, self.clock);
                }
                status_sound(*status).into_iter().for_each(|s| self.play_sound(s.into()));
            }
        }
        self.hear_animations(&assets);
    }

    /// Sounds that stand in the animations themselves, at the frames just reached.
    fn hear_animations(&mut self, assets: &Assets) {
        let mut sounds = Vec::new();
        for (id, before, frame) in std::mem::take(&mut self.reached) {
            let Some(f) = self.fighters.get(&id) else { continue };
            let found = f.costume.as_ref().zip(f.now).and_then(|(c, now)| c.body(assets, now.motion));
            let first = before.filter(|b| *b < frame).map_or(if before.is_some() { 0 } else { frame }, |b| b + 1);
            let passed = found.iter().flat_map(|a| a.frames.iter().take(usize::from(frame) + 1).skip(first.into()));
            sounds.extend(passed.filter_map(|f| f.sound.clone()));
        }
        sounds.iter().for_each(|s| self.play_sound(s.into()));
    }

    /// Sounds and effects for a fighter that has just started doing something.
    fn begin(&mut self, id: Id, before: Option<State>, state: State) {
        let Some(f) = self.fighters.get_mut(&id) else { return };
        f.dash_landed = false;
        let mut sounds: Vec<String> = Vec::new();
        match (state, &f.card.look) {
            (State::Attack(_) | State::DashAttack | State::JumpAttack, Look::Player { .. } | Look::Fighter { .. }) => {
                sounds.extend(f.costume.as_ref().and_then(|c| c.weapon_sounds.first().cloned()));
                sounds.extend(f.voice(match state {
                    State::DashAttack => "dash attack",
                    State::JumpAttack => "jump attack",
                    _ => "attack",
                }));
            }
            (State::Attack(_), Look::Monster { .. }) => sounds.extend(f.voice("attack")),
            (State::Jump, _) if before == Some(State::JumpReady) => {
                sounds.push("JUMP_START".into());
                sounds.extend(f.voice("jump"));
            }
            (State::Land, _) => sounds.push("JUMP_END".into()),
            (State::Custom(_), Look::Player { .. } | Look::Fighter { .. }) if before == Some(State::DashAttack) => {
                sounds.extend(f.voice("dash attack missed"));
            }
            (State::Lying, _) if before == Some(State::Thrown) => {
                let weight = f.costume.as_ref().map_or(0.0, |c| c.weight);
                sounds.push(if weight < 60_001.0 {
                    "DOWN_LIGHT".into()
                } else if weight < 100_001.0 {
                    "DOWN_MIDDLE".into()
                } else {
                    "DOWN_HEAVY".into()
                });
            }
            _ => {}
        }
        sounds.iter().for_each(|s| self.play_sound(s.into()));
    }

    fn event(&mut self, event: Event) {
        let Some(assets) = self.assets.clone() else { return };
        match event {
            Event::Hit { by, thrown, to, amount, critical, at, sound, spark, feats } => {
                let you = self.place.as_ref().map(|p| p.you);
                if Some(to) == you {
                    self.signals().suffered().emit();
                } else if Some(by) == you && amount > 0.0 && self.fighters.get(&to).is_some_and(Fighter::is_monster) {
                    self.signals().landed().emit(&vdict! {
                        "aerial" => feats.aerial, "counter" => feats.counter, "behind" => feats.behind,
                        "overkill" => feats.overkill,
                    });
                }
                let rivals = self.rivals();
                let mut sounds = Vec::new();
                if let Some(f) = self.fighters.get_mut(&to) {
                    f.struck = spark;
                    if Some(by) == you && (f.rank().is_some() || rivals.contains(&to)) {
                        self.target = Some(to);
                        self.dealt = (self.dealt.0 + 1, self.dealt.1 + f64::from(amount));
                    }
                    sounds.extend(f.voice("hurt"));
                }
                if let Some(f) = self.fighters.get_mut(&by).filter(|_| !thrown)
                    && f.now.is_some_and(|n| n.state == State::DashAttack)
                    && !std::mem::replace(&mut f.dash_landed, true)
                {
                    sounds.extend(f.voice("dash attack landed"));
                }
                let attacker = self.fighters.get(&by).filter(|_| !thrown).and_then(|f| f.costume.as_ref());
                // "#3" stands for the fourth of the weapon's own sounds.
                let own = sound.as_ref().and_then(|s| s.strip_prefix('#')?.parse().ok());
                let blow = attacker.and_then(|c| c.weapon_sounds.get(own.unwrap_or(2)).cloned());
                sounds.extend(sound.filter(|_| own.is_none()).or(blow));
                self.effects.spark(&assets, spark, at, self.clock);
                let whose = self.whose(by, to);
                let pos = self.fighters.get(&to).and_then(|f| f.now).map_or(at, |n| [at[0], at[1], n.pos[2] + 40.0]);
                // Barrels and the like only crack.
                let thing = self.fighters.get(&to).is_some_and(|f| matches!(f.card.look, Look::Object { index } if assets.object(index).is_some_and(|o| o.wear.is_some())));
                if !thing {
                    self.effects.number(amount, whose, critical, false, pos, self.clock);
                }
                sounds.iter().for_each(|s| self.play_sound(s.into()));
            }
            Event::Hurt { to, amount } => {
                let Some(f) = self.fighters.get(&to) else { return };
                let pos = self.position(f);
                let above = f.costume.as_ref().map_or(100.0, |c| c.height(&assets)) + 15.0;
                let whose = self.whose(to, to);
                self.effects.number(amount, whose, false, true, [pos[0], pos[1], pos[2] + above], self.clock);
            }
            Event::Recovered { id, mana, amount } => {
                let Some(f) = self.fighters.get(&id) else { return };
                let pos = self.position(f);
                let above = f.costume.as_ref().map_or(100.0, |c| c.height(&assets)) + 15.0;
                let (colour, sound) = if mana { (Whose::Mana, "MP_RECOVERED") } else { (Whose::Health, "HP_RECOVERED") };
                self.effects.number(amount, colour, false, true, [pos[0], pos[1], pos[2] + above], self.clock);
                self.play_sound(sound.into());
            }
            Event::Died { id, .. } => {
                let Some(f) = self.fighters.remove(&id) else { return };
                f.voice("die").iter().for_each(|s| self.play_sound(s.into()));
                if f.is_monster() && !f.dies_slowly(&assets) {
                    self.fall_apart(&assets, &f);
                }
                if f.is_monster() {
                    self.effects.strip(id);
                }
                self.fighters.insert(id, f);
            }
            Event::Show { by, show } => self.show(&assets, by, show),
            // Snapshots say who has what, and cards who comes and goes.
            Event::Status { .. } | Event::Arrived { .. } | Event::Opened { .. } | Event::Gone { .. } | Event::Spent { .. }
            | Event::Broken { .. } => {}
            Event::Cooling { id, skill, ms } => {
                let user = self.fighters.get(&id).and_then(|f| match f.card.look {
                    Look::Player { job, .. } | Look::Fighter { job, .. } => Some((job, f.now.is_some_and(|n| n.left))),
                    _ => None,
                });
                if let (Some((job, left)), Some(assets)) = (user, &self.assets)
                    && let Some(one) = assets.cut_ins.get(&(job, skill))
                {
                    self.cut_in = Some(((job, skill), left && one.turns, self.clock));
                }
                if self.place.as_ref().is_some_and(|p| p.you == id) {
                    let ms = f64::from(ms);
                    self.cooldowns.insert(skill, (self.clock + ms, ms));
                }
            }
        }
    }

    fn card_info(&self, paid: bool, place: u8, by: Id, prize: Prize) -> VarDictionary {
        let who = self.fighters.get(&by).map(|f| &f.card);
        let job = who.map_or(0, |c| if let Look::Player { job, .. } = c.look { job } else { 0 });
        let (item, count) = prize.item.unwrap_or((0, 0));
        vdict! {
            "paid" => paid, "place" => place, "mine" => self.place.as_ref().is_some_and(|p| p.you == by),
            "name" => &GString::from(who.map_or("", |c| c.name.as_str())), "job" => job,
            "item" => item, "count" => count, "gold" => prize.gold,
        }
    }

    /// The colour of a number depends on who did it to whom.
    fn whose(&self, by: Id, to: Id) -> Whose {
        match self.place.as_ref().map(|p| p.you) {
            you if you == Some(to) => Whose::AgainstMe,
            you if you == Some(by) => Whose::Mine,
            _ => Whose::Other,
        }
    }

    fn fall_apart(&mut self, assets: &Assets, f: &Fighter) {
        if let Some(corpse) = f.costume.as_ref().and_then(|c| c.corpse) {
            self.effects.fall_apart(assets, corpse, f.struck, self.position(f), self.clock);
        }
    }

    /// What scripts want to be seen and heard.
    fn show(&mut self, assets: &Assets, by: Id, show: Show) {
        let clock = self.clock;
        match show {
            Show::Shake { power, ms } => return self.effects.shake(power, ms, clock),
            Show::Flash(flash) => return self.effects.flash(flash, clock),
            Show::Particle { file, pos, left } => return self.effects.burst(assets, &file, pos, left, clock),
            Show::Animation { file, pos, left } => {
                let ani = assets.ani(&file);
                return ani.into_iter().for_each(|ani| self.effects.shot(Shot::new(ani, pos, left, clock)));
            }
            Show::Sound(tag) => {
                // Such as "back step", which sounds different for each class.
                let own = self.fighters.get(&by).and_then(|f| f.voice(&tag));
                if tag.ends_with("_LOOP") {
                    self.hums.retain(|h| (h.by, &h.tag) != (by, &tag));
                    return self.hums.push(Hum { by, tag, since: clock, during: None });
                }
                return self.play_sound((&own.unwrap_or(tag)).into());
            }
            Show::Warning { at, size, ms } => return self.effects.warn(at, size, ms, clock),
            _ => {}
        }
        let Some(f) = self.fighters.get_mut(&by) else { return };
        match show {
            Show::Say(line) => f.mood.says = Some((line, clock)),
            Show::Tint { colour, size, change_ms, life_ms } => f.mood.change(colour, size, change_ms, life_ms, clock),
            Show::Outline(colour) => f.mood.edge_with(colour),
            Show::Casting(ms) => f.mood.casting = Some((clock, ms)),
            Show::Swing(n) => {
                let sound = f.costume.as_ref().and_then(|c| c.weapon_sounds.get(usize::from(n)).cloned());
                sound.into_iter().for_each(|s| self.play_sound((&s).into()));
            }
            Show::Attach { file, layer, at, rate, stay, size } => {
                let Some(ani) = assets.ani(&file) else { return };
                let tie = Tie { file, stay, rate };
                let ahead = f32::from(layer) * 0.01;
                let shot = Shot::with(ani, by, f.now.is_some_and(|n| n.left), clock);
                self.effects.tie(Shot { pos: at, scale: size, ahead, tie: Some(tie), ..shot });
            }
            Show::Detach(file) => self.effects.let_go(by, &file, clock),
            Show::Dart { file, tail, from, up, ms, bow } => {
                self.effects.dart(assets, [&file, &tail], by, (from, [up, ms, bow]), clock);
            }
            Show::Orbit { file, part, radius, up, ms } => {
                self.effects.orbit(assets, file, by, [part, radius, up, ms], clock);
            }
            Show::Dark(percent) => self.effects.darken(by, percent, clock),
            Show::Trail { file, gap } => self.effects.follow(assets, file, by, gap, clock),
            Show::Pour { file, at, on: true } => self.effects.pour_from(assets, &file, by, at, clock),
            Show::Pour { file, .. } => self.effects.stem(&file, by),
            Show::Form { name, on } => {
                f.forms.retain(|n| *n != name);
                f.forms.extend(on.then_some(name));
                f.costume = assets.costume_in(&f.card.look, &f.forms);
            }
            _ => {}
        }
    }

    fn set_music(&mut self, tag: &str) {
        // The same tune carries on from room to room.
        if self.playing == tag {
            return;
        }
        let Some((stream, true)) = self.assets.as_ref().and_then(|a| a.stream(tag, godot::global::randf() as f32))
        else {
            return;
        };
        self.playing = tag.to_owned();
        let db = Self::linear_to_db(self.bgm_volume, -8.0);
        if let Some(player) = &mut self.music {
            player.set_stream(&stream);
            player.set_volume_db(db);
            if db > -79.0 {
                player.play();
            } else {
                player.stop();
            }
        }
    }
}

fn score_info(score: &Score) -> VarDictionary {
    vdict! {
        "style" => score.style, "technique" => score.technique, "loss" => score.loss, "total" => score.total,
        "rank" => score.rank as i32,
    }
}

fn ending_info(ending: &Ending) -> VarDictionary {
    let mut info = score_info(&ending.score);
    info.set("seconds", ending.seconds);
    info.set("records", &ending.records.iter().map(|&r| Variant::from(r)).collect::<VarArray>());
    info.set("exp", ending.exp);
    info.set("bonuses", &ending.bonuses.iter().copied().collect::<PackedInt64Array>());
    info.set("found", &ending.found.iter().copied().collect::<PackedInt32Array>());
    info.set("price", ending.card_price);
    info
}

fn drop_in(drops: &mut BTreeMap<Id, (Drop, f64)>, drop: Drop, clock: f64) {
    drops.insert(drop.id, (drop, clock));
}

fn online_info(players: &[OnlinePlayer], parties: &[PartySummary]) -> VarDictionary {
    let player_list: Array<VarDictionary> = players
        .iter()
        .map(|p| {
            vdict! {
                "id" => p.id, "name" => &GString::from(&p.name), "job" => p.job, "grow_type" => p.grow_type,
                "level" => p.level, "party" => p.party.map_or(0i64, i64::from), "place" => &GString::from(&p.place),
                "in_dungeon" => p.in_dungeon,
            }
        })
        .collect();
    let party_list: Array<VarDictionary> = parties
        .iter()
        .map(|p| {
            vdict! {
                "id" => p.id, "title" => &GString::from(&p.title), "leader" => &GString::from(&p.leader),
                "members" => p.members, "max_members" => p.max_members, "in_dungeon" => p.in_dungeon,
            }
        })
        .collect();
    vdict! { "players" => &player_list, "parties" => &party_list }
}

// ---- for GDScript ----

#[godot_api]
impl DfoGame {
    #[signal]
    fn welcomed();
    #[signal]
    fn refused(reason: GString);
    #[signal]
    fn characters(list: Array<VarDictionary>);
    #[signal]
    fn placed(info: VarDictionary);
    #[signal]
    fn sheet_changed(sheet: VarDictionary);
    #[signal]
    fn quests_changed();
    #[signal]
    fn gate(dungeons: Array<VarDictionary>);
    #[signal]
    fn doors_opened();
    /// Something said to the player in a dungeon, line by line.
    #[signal]
    fn overheard(lines: Array<VarDictionary>);
    /// One's own blow landed on a monster.
    #[signal]
    fn landed(feats: VarDictionary);
    /// A blow hit oneself.
    #[signal]
    fn suffered();
    #[signal]
    fn scored(score: VarDictionary);
    #[signal]
    fn cleared(ending: VarDictionary);
    #[signal]
    fn card_turned(card: VarDictionary);
    #[signal]
    fn said(from: GString, text: GString);
    /// What came out of a pot, box or recipe.
    #[signal]
    fn opened(item: i32, got: Array<VarDictionary>);
    #[signal]
    fn shouted(from: GString, text: GString);
    #[signal]
    fn safe_here();
    #[signal]
    fn whispered(from: GString, to: GString, text: GString);
    /// Both sides of the table, or nothing once the trade is over.
    #[signal]
    fn trading(trade: VarDictionary);
    #[signal]
    fn trade_asked(from: GString);
    #[signal]
    fn challenged(from: GString);
    #[signal]
    fn duel_over(end: VarDictionary);
    #[signal]
    fn duel_goes(state: VarDictionary);
    #[signal]
    fn arenas(rooms: Array<VarDictionary>, cup: VarDictionary);
    /// The duel room one is in, or nothing once one has left it.
    #[signal]
    fn room_changed(room: VarDictionary);
    #[signal]
    fn room_said(from: GString, text: GString);
    #[signal]
    fn room_invite(from: GString, room: u32, name: GString);
    #[signal]
    fn war_declared(from: GString, guild: GString);
    #[signal]
    fn mail_changed();
    #[signal]
    fn party_said(from: GString, text: GString);
    #[signal]
    fn guild_said(from: GString, text: GString);
    #[signal]
    fn guild_invited(from: GString, guild: GString);
    #[signal]
    fn guild_changed();
    #[signal]
    fn online_players(info: VarDictionary);
    #[signal]
    fn party_changed(info: VarDictionary);
    #[signal]
    fn party_invite(info: VarDictionary);
    #[signal]
    fn friends_changed(info: VarDictionary);
    #[signal]
    fn notice(text: GString);
    #[signal]
    fn forged(what: VarDictionary);
    #[signal]
    fn disconnected();

    /// Read the original client's data. Returns what went wrong, or nothing.
    #[func]
    fn open(&mut self, client: GString, mods: PackedStringArray) -> GString {
        let mods = mods.as_slice().iter().map(|m| PathBuf::from(m.to_string())).collect();
        match Assets::open(PathBuf::from(client.to_string()), mods) {
            Ok(assets) => {
                self.assets = Some(Rc::new(assets));
                GString::new()
            }
            Err(e) => (&format!("{e:#}")).into(),
        }
    }

    /// `address` may leave out the port.
    #[func]
    fn join(&mut self, address: GString) -> GString {
        self.close();
        let mut address = address.to_string().trim().to_owned();
        if !address.contains(':') {
            address = format!("{address}:{PORT}");
        }
        let stream = match connect(&address).and_then(|s| Ok((s.try_clone()?, s))) {
            Ok((reading, writing)) => {
                let (out, inbox) = channel();
                let mut reading = reading;
                std::thread::spawn(move || {
                    while let Ok(message) = receive::<ToClient>(&mut reading) {
                        if out.send(message).is_err() {
                            break;
                        }
                    }
                });
                self.inbox = Some(inbox);
                writing
            }
            Err(e) => {
                let why = match e.kind() {
                    ErrorKind::ConnectionRefused | ErrorKind::TimedOut => "nothing answers there".to_owned(),
                    _ => e.to_string(),
                };
                return (&format!("Cannot reach {address}: {why}")).into();
            }
        };
        let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
        self.stream = Some(stream);
        GString::new()
    }

    #[func]
    fn close(&mut self) {
        if let Some(stream) = self.stream.take() {
            let _ = stream.shutdown(Shutdown::Both);
        }
        self.inbox = None;
        self.party = None;
        self.leave_place();
    }

    fn tell(&mut self, message: &ToServer) {
        if let Some(stream) = &mut self.stream {
            // A broken connection also ends the reading side, which reports it.
            let _ = send(stream, message);
        }
    }

    #[func]
    fn register(&mut self, name: GString, password: GString) {
        self.tell(&ToServer::Register { name: name.to_string(), password: password.to_string() });
    }

    #[func]
    fn login(&mut self, name: GString, password: GString) {
        self.tell(&ToServer::Login { name: name.to_string(), password: password.to_string() });
    }

    #[func]
    fn create_character(&mut self, name: GString, job: i32) {
        self.tell(&ToServer::CreateCharacter { name: name.to_string(), job });
    }

    #[func]
    fn delete_character(&mut self, id: i64) {
        self.tell(&ToServer::DeleteCharacter { id });
    }

    #[func]
    fn play(&mut self, id: i64) {
        self.tell(&ToServer::Play { id });
    }

    /// Which of the other keys are down; `typing` has those that end commands: attack, jump, skill and buff.
    /// `steer` passes it on.
    #[func]
    fn hold(&mut self, typing: PackedByteArray, skills: PackedInt32Array) {
        let down = |key: Trigger| typing.get(key as usize).is_some_and(|n| n != 0);
        self.held = skills.as_slice().iter().map(|s| Press::Skill(*s as u16)).collect();
        self.held.extend(down(Trigger::Attack).then_some(Press::Attack));
        self.held.extend(down(Trigger::Jump).then_some(Press::Jump));
        self.typed = self.typed.filter(|p| matches!(p, Press::Typed { key, .. } if down(*key)));
        self.held.extend(self.typed);
    }

    /// What is held down: -1, 0 or 1 each way.
    #[func]
    fn steer(&mut self, x: i32, y: i32, run: bool) {
        let left = self.me().and_then(|f| f.now).is_some_and(|n| n.left);
        self.strokes.pass((self.clock - self.stroked) as f32);
        self.stroked = self.clock;
        self.strokes.hold(x.signum() as i8, y.signum() as i8, left);
        let held = self.held.clone();
        let control = Control { x: x.signum() as i8, y: y.signum() as i8, run, held, ..Control::default() };
        if control != self.control {
            self.control = control.clone();
            self.tell(&ToServer::Control(control));
        }
    }

    fn press(&mut self, press: Press) {
        let control = Control { presses: vec![press], ..self.control.clone() };
        self.tell(&ToServer::Control(control));
    }

    /// The skill that the directions before this key ask for, if they do.
    fn type_command(&mut self, key: Trigger) -> bool {
        let fighting = self.place.as_ref().is_some_and(|p| !matches!(p.kind, PlaceKind::Town { .. }));
        let Some(assets) = self.assets.clone().filter(|_| fighting) else { return false };
        let left = self.me().and_then(|f| f.now).is_some_and(|n| n.left);
        let known = self.sheet.skills.iter().filter(|(_, level)| *level > 0);
        let known: Vec<_> = known.filter_map(|(s, _)| assets.skill(self.sheet.job, *s).filter(|i| i.active).map(|i| (*s, i))).collect();
        let commands = known.iter().map(|(s, info)| (*s, info.command.as_slice()));
        let skills = match self.strokes.skills(commands, key, left) {
            Some(skills) => skills,
            // What the key does alone, if anything, the server knows.
            None if key == Trigger::Skill => [0; TYPED],
            None => return false,
        };
        self.strokes.clear();
        self.complain(skills[0]);
        let press = Press::Typed { skills, key };
        self.typed = Some(press);
        self.press(press);
        true
    }

    #[func]
    fn attack(&mut self) {
        if !self.type_command(Trigger::Attack) {
            self.press(Press::Attack);
        }
    }

    #[func]
    fn jump(&mut self) {
        if !self.type_command(Trigger::Jump) {
            self.press(Press::Jump);
        }
    }

    /// The key for skills, or the one for buffs, that ends a command.
    #[func]
    fn command(&mut self, buff: bool) {
        self.type_command(if buff { Trigger::Buff } else { Trigger::Skill });
    }

    #[func]
    fn use_skill(&mut self, skill: u16) {
        self.complain(skill);
        self.press(Press::Skill(skill));
    }

    /// Say so if a skill cannot be used yet.
    fn complain(&mut self, skill: u16) {
        if let Some(f) = self.me()
            && let (Some(assets), job, Some(now)) = (&self.assets, &self.sheet.job, f.now)
            && let Some(info) = assets.skill(*job, skill)
        {
            let voice = if self.cooldown(skill) > 0.0 {
                f.voice("cooling down")
            } else if now.mp < info.dungeon.mp[0] {
                f.voice("no mana")
            } else {
                None
            };
            let missing = info.dungeon.item.filter(|_| self.cooldown(skill) <= 0.0).and_then(|(item, first, _)| {
                let have: u32 = self.sheet.bag.iter().filter(|(_, i)| i.index == item).map(|(_, i)| i.count).sum();
                (have < first).then(|| (first, assets.item(item).map(|i| i.name().to_string())))
            });
            voice.iter().for_each(|v| self.play_sound(v.into()));
            if let Some((count, Some(name))) = missing
                && self.clock > self.warned + 2000.0
            {
                self.warned = self.clock;
                self.signals().notice().emit(&GString::from(&format!("This skill needs {count} {name}.")));
            }
        }
    }

    #[func]
    fn enter_dungeon(&mut self, dungeon: i32, difficulty: u8, hell: bool) {
        self.tell(&ToServer::EnterDungeon { dungeon, difficulty, hell });
    }

    #[func]
    fn leave_dungeon(&mut self) {
        self.tell(&ToServer::LeaveDungeon);
    }

    /// Turn over a card at the end of a dungeon.
    #[func]
    fn pick_card(&mut self, paid: bool, place: u8) {
        self.tell(&ToServer::PickCard { paid, place });
    }

    /// Into the same dungeon again, or to the gate for another one.
    #[func]
    fn go_on(&mut self, again: bool) {
        self.tell(&ToServer::GoOn { again });
    }

    /// Light the camp fire that ends a dungeon.
    #[func]
    fn camp(&mut self) {
        let Some(assets) = self.assets.clone() else { return };
        let Some((pos, left)) = self.me().and_then(|f| Some((self.position(f), f.now?.left))) else { return };
        if let Some(stage) = &mut self.stage {
            stage.camp(&assets, [pos[0], pos[1]], left, self.clock);
        }
    }

    /// Where one's own head is on the screen.
    #[func]
    fn head(&self) -> Vector2 {
        let (Some(assets), Some(me)) = (&self.assets, self.me()) else { return Vector2::ZERO };
        let height = me.costume.as_ref().map_or(100.0, |c| c.height(assets));
        on_screen(self.position(me), self.camera) - Vector2::new(0.0, height)
    }

    /// How many seconds are left to get up again, and how many Tokens were used and may be; `most` is 0 where they are
    /// not counted.
    #[func]
    fn countdown(&self) -> VarDictionary {
        let Some((until, down)) = self.down else { return VarDictionary::new() };
        vdict! { "left" => (until - self.clock) / 1000.0, "used" => down.used, "most" => down.most.unwrap_or(0) }
    }

    #[func]
    fn revive(&mut self) {
        self.tell(&ToServer::Revive);
    }

    #[func]
    fn learn_skill(&mut self, skill: u16) {
        self.tell(&ToServer::LearnSkill { skill });
    }

    #[func]
    fn reset_skills(&mut self) {
        self.tell(&ToServer::ResetSkills);
    }

    #[func]
    fn buy_nx(&mut self, orders: Array<VarDictionary>) {
        let mut items = Vec::new();
        for entry in orders.iter_shared() {
            let item = entry.get("item").and_then(|v| v.try_to::<i32>().ok()).unwrap_or(0);
            let count = entry.get("count").and_then(|v| v.try_to::<u32>().ok()).unwrap_or(1);
            if item != 0 && count > 0 {
                let one = |key: &str| entry.get(key).and_then(|v| v.try_to::<u8>().ok()).unwrap_or(0);
                items.push(NxPurchase { item, count, plan: one("plan"), option: one("option") });
            }
        }
        if !items.is_empty() {
            self.tell(&ToServer::BuyNx { items });
        }
    }

    #[func]
    fn list_friends(&mut self) {
        self.tell(&ToServer::ListFriends);
    }

    #[func]
    fn add_friend(&mut self, name: GString) {
        self.tell(&ToServer::AddFriend { name: name.to_string() });
    }

    #[func]
    fn remove_friend(&mut self, name: GString) {
        self.tell(&ToServer::RemoveFriend { name: name.to_string() });
    }

    #[func]
    fn block_player(&mut self, name: GString) {
        self.tell(&ToServer::BlockPlayer { name: name.to_string() });
    }

    #[func]
    fn unblock_player(&mut self, name: GString) {
        self.tell(&ToServer::UnblockPlayer { name: name.to_string() });
    }

    #[func]
    fn friends(&self) -> VarDictionary {
        let list: Array<VarDictionary> = self
            .friends_list
            .iter()
            .map(|f| {
                vdict! {
                    "name" => &GString::from(&f.name), "online" => f.online, "job" => f.job,
                    "grow_type" => f.grow_type, "level" => f.level,
                    "place" => &GString::from(&f.place), "in_dungeon" => f.in_dungeon,
                }
            })
            .collect();
        let blocked: PackedStringArray = self.blocked_list.iter().map(GString::from).collect();
        vdict! { "friends" => &list, "blocked" => &blocked }
    }

    /// Put on what lies in this place of the bag.
    #[func]
    fn equip(&mut self, place: u16) {
        self.tell(&ToServer::Equip { place });
    }

    #[func]
    fn use_item(&mut self, place: u16) {
        self.tell(&ToServer::Use { place });
    }

    #[func]
    fn move_item(&mut self, from: u16, to: u16, count: u32) {
        self.tell(&ToServer::Move { from, to, count });
    }

    /// Sorts the part of the bag that begins here.
    #[func]
    fn sort_bag(&mut self, first: u16) {
        self.tell(&ToServer::Sort { first });
    }

    #[func]
    fn discard(&mut self, place: u16, count: u32) {
        self.tell(&ToServer::Discard { place, count });
    }

    #[func]
    fn buy(&mut self, shop: i32, shelf: u16, count: u32) {
        self.tell(&ToServer::Buy { shop, shelf, count });
    }

    #[func]
    fn sell(&mut self, place: u16, count: u32) {
        self.tell(&ToServer::Sell { place, count });
    }

    /// `what` is a place in the bag, the name of a slot worn, or nothing for everything worn.
    #[func]
    fn repair(&mut self, what: Variant) {
        let what = match (what.try_to::<u16>(), what.try_to::<GString>()) {
            (Ok(place), _) => Repair::Bag(place),
            (_, Ok(slot)) => Repair::Worn(slot.to_string()),
            _ => Repair::All,
        };
        self.tell(&ToServer::Repair(what));
    }

    #[func]
    fn reinforce(&mut self, place: u16) {
        self.tell(&ToServer::Reinforce { place });
    }

    #[func]
    fn dismantle(&mut self, place: u16) {
        self.tell(&ToServer::Dismantle { place });
    }

    /// From the bag into the safe or back.
    #[func]
    fn stow(&mut self, place: u16) {
        self.tell(&ToServer::Stow { place });
    }

    #[func]
    fn grow_safe(&mut self) {
        self.tell(&ToServer::GrowSafe);
    }

    /// The places of the safe one has, and what the next one has and costs.
    #[func]
    fn safe(&self) -> VarDictionary {
        // Kits also make sizes in between.
        let size = self.sheet.safe.max(SAFES[0].0);
        let next = SAFES.iter().position(|s| s.0 > size);
        let which = next.map_or(SAFES.len(), |n| n) - 1;
        let price = SAFES[which].1;
        let next = next.map_or(0, |n| SAFES[n].0);
        let stored = self.sheet.bag.iter().filter(|(place, _)| STORAGE.contains(place));
        let weigh = |i: &Item| Some(self.assets.as_ref()?.item(i.index)?.weight() * f64::from(i.count));
        vdict! {
            "which" => which as i32, "places" => size, "next" => next, "price" => price,
            // Adding nothing up gives minus zero.
            "first" => STORAGE.start, "weight" => stored.filter_map(|(_, i)| weigh(i)).sum::<f64>() + 0.0,
            "most" => if which == 0 { SAFE_LOAD } else { 0.0 },
        }
    }

    #[func]
    fn unequip(&mut self, slot: GString) {
        self.tell(&ToServer::Unequip { slot: slot.to_string() });
    }

    #[func]
    fn say(&mut self, text: GString) {
        self.tell(&ToServer::Say { text: text.to_string() });
    }

    #[func]
    fn say_party(&mut self, text: GString) {
        self.tell(&ToServer::SayParty { text: text.to_string() });
    }

    #[func]
    fn list_players(&mut self) {
        self.tell(&ToServer::ListPlayers);
    }

    #[func]
    fn create_party(&mut self, title: GString) {
        self.tell(&ToServer::CreateParty { title: title.to_string() });
    }

    #[func]
    fn join_party(&mut self, party: u32) {
        self.tell(&ToServer::JoinParty { party });
    }

    #[func]
    fn invite_party(&mut self, target: GString) {
        self.tell(&ToServer::InviteParty { target: target.to_string() });
    }

    #[func]
    fn respond_invite(&mut self, party: u32, accept: bool) {
        self.tell(&ToServer::RespondInvite { party, accept });
    }

    #[func]
    fn leave_party(&mut self) {
        self.tell(&ToServer::LeaveParty);
    }

    #[func]
    fn kick_party(&mut self, member: u32) {
        self.tell(&ToServer::KickParty { member });
    }

    #[func]
    fn party(&self) -> VarDictionary {
        let Some(p) = &self.party else { return VarDictionary::new() };
        let you = self.place.as_ref().map_or(0, |pl| pl.you);
        let members: Array<VarDictionary> = p
            .members
            .iter()
            .map(|m| {
                vdict! {
                    "id" => m.id, "name" => &GString::from(&m.name), "job" => m.job, "grow_type" => m.grow_type,
                    "level" => m.level, "hp" => m.hp, "hp_max" => m.hp_max, "mp" => m.mp, "mp_max" => m.mp_max,
                    "dead" => m.dead, "leader" => m.id == p.leader, "mine" => m.id == you,
                }
            })
            .collect();
        vdict! {
            "id" => p.id, "title" => &GString::from(&p.title), "leader" => p.leader,
            "is_leader" => p.leader == you, "you" => you, "members" => &members,
        }
    }

    #[func]
    fn leave(&mut self) {
        self.tell(&ToServer::Leave);
    }

    // ---- looking things up ----

    #[func]
    fn sheet(&self) -> VarDictionary {
        let s = &self.sheet;
        let one = things::item_info;
        let (mut bag, mut worn, mut skills) = (VarDictionary::new(), VarDictionary::new(), VarDictionary::new());
        s.bag.iter().for_each(|(place, item)| bag.set(i64::from(*place), &one(item)));
        s.worn.iter().for_each(|(slot, item)| worn.set(&GString::from(slot), &one(item)));
        let outfit: PackedInt32Array = s.worn.iter().map(|(_, i)| i.index).collect();
        s.skills.iter().for_each(|(skill, level)| skills.set(*skill, *level));
        let job = self.my_job();
        let of_craft = |a: &Rc<Assets>| (a.enchanting.level(s.craft.1), a.enchanting.span(s.craft.1));
        let (craft, craft_span) = self.assets.as_ref().filter(|_| s.craft.0 > 0).map(of_craft).unwrap_or_default();
        let st = &s.stats;
        let stats = vdict! {
            "strength" => st.strength, "intelligence" => st.intelligence,
            "vitality" => st.vitality, "spirit" => st.spirit,
            "physical_attack" => Vector2::new(st.physical_attack[0], st.physical_attack[1]),
            "magical_attack" => Vector2::new(st.magical_attack[0], st.magical_attack[1]),
            "physical_defense" => st.physical_defense, "magical_defense" => st.magical_defense,
            "physical_critical" => st.physical_critical, "magical_critical" => st.magical_critical,
            "attack_speed" => st.attack_speed, "move_speed" => st.move_speed, "cast_speed" => st.cast_speed,
            "hit_rate" => st.hit_rate, "evasion" => st.evasion,
            "hit_recovery" => st.hit_recovery, "jump_power" => st.jump_power,
            "fire_res" => st.resistance[0], "water_res" => st.resistance[1],
            "dark_res" => st.resistance[2], "light_res" => st.resistance[3],
        };
        vdict! {
            "job" => job, "grow_type" => s.grow_type, "level" => s.level, "exp" => s.exp,
            "exp_from" => s.exp_from, "exp_to" => s.exp_to, "gold" => s.gold,
            "hp_max" => s.hp_max, "mp_max" => s.mp_max, "stats" => &stats,
            "bag" => &bag, "worn" => &worn, "outfit" => &outfit, "skills" => &skills,
            "skill_points" => s.skill_points, "waiting" => s.waiting, "tokens" => s.tokens, "nx" => s.nx, "medals" => s.medals,
            "rank" => s.standing.rank, "duel_points" => s.standing.points, "duel_from" => s.standing.span[0],
            "duel_to" => s.standing.span[1], "duels_won" => s.standing.won, "duels_lost" => s.standing.lost,
            "weight" => Vector2::new(s.weight[0] as f32, s.weight[1] as f32),
            "weak" => s.weak.0, "cure" => s.weak.1, "creature" => &s.creature.as_ref().map(pet_info).unwrap_or_default(),
            "craft" => s.craft.0, "craft_level" => craft, "craft_exp" => s.craft.1,
            "craft_from" => craft_span[0], "craft_to" => craft_span[1],
            "fatigue" => s.fatigue.map_or(Vector2i::new(-1, 0), |[left, most]| Vector2i::new(left as i32, most as i32)),
        }
    }

    /// Own health and mana, whether down, and position; empty outside the game.
    #[func]
    fn vitals(&self) -> VarDictionary {
        let Some((f, now)) = self.me().and_then(|f| Some((f, f.now?))) else { return VarDictionary::new() };
        vdict! {
            "hp" => now.hp.max(0.0), "hp_max" => f.card.hp_max, "mp" => now.mp, "mp_max" => self.sheet.mp_max,
            "hits" => self.dealt.0, "damage" => self.dealt.1,
            "dead" => now.state == State::Dead, "x" => now.pos[0], "y" => now.pos[1],
        }
    }

    /// Whether one stands, walks or runs: 0 to 2.
    #[func]
    fn pace(&self) -> i32 {
        match self.me().and_then(|f| f.now).map(|n| n.state) {
            Some(State::Walk) => 1,
            Some(State::Run) => 2,
            _ => 0,
        }
    }

    /// The enemy last hit, for its health bar; empty when there is none.
    /// `long` and `now` are its whole and present health in pixels.
    #[func]
    fn target(&self) -> VarDictionary {
        let Some(f) = self.target.and_then(|id| self.fighters.get(&id)) else { return VarDictionary::new() };
        let rival = self.rivals().contains(&f.card.id);
        let Some(rank) = f.rank().or(rival.then_some(1)) else { return VarDictionary::new() };
        // The bar of another player is as long as it gets.
        let scale = if rival { f.card.hp_max / 475.0 } else { self.health_scale };
        let kinds = f.costume.iter().flat_map(|c| &c.kinds).map(|k| i64::from(*k)).collect::<PackedInt64Array>();
        let hp = f.now.map_or(0.0, |n| n.hp.max(0.0));
        // Players show the face of their class.
        let own = match &f.card.look {
            Look::Player { job, .. } | Look::Fighter { job, .. } => {
                u32::try_from(*job).ok().map(|job| ("character/defaultfaces.img".to_string(), job))
            }
            _ => None,
        };
        vdict! {
            "id" => f.card.id, "name" => &GString::from(&f.card.name), "level" => f.card.level,
            "hp_max" => f.card.hp_max, "hp" => hp, "rank" => rank, "kinds" => &kinds,
            "long" => (f.card.hp_max / scale).round(), "now" => (hp / scale).ceil(),
            "face" => &self.icon(f.costume.as_ref().and_then(|c| c.face.as_ref()).or(own.as_ref())),
        }
    }

    /// Everyone's place, for tests and the minimap: id, name, x, y, hp and whether an enemy.
    #[func]
    fn fighters(&self) -> Array<VarDictionary> {
        let rivals = self.rivals();
        let one = |f: &Fighter| {
            let now = f.now?;
            Some(vdict! {
                "id" => f.card.id, "name" => &GString::from(&f.card.name), "x" => now.pos[0], "y" => now.pos[1],
                "hp" => now.hp, "enemy" => f.rank().is_some() || rivals.contains(&f.card.id),
                "alive" => now.state != State::Dead,
            })
        };
        let people = self.fighters.values().filter(|f| !matches!(f.card.look, Look::Object { .. }));
        people.filter_map(one).collect()
    }

    /// What stands over people's heads: a text, the place on screen of the middle of its
    /// lower edge, and whether it is a player's name, someone else's, or something said.
    #[func]
    fn captions(&self) -> Array<VarDictionary> {
        let mut out = Array::new();
        let (Some(assets), Some(stage)) = (&self.assets, &self.stage) else { return out };
        let camera = self.camera;
        let mut add = |text: &str, at: Vector2, kind: &str, id: Id| {
            out.push(&vdict! { "text" => &GString::from(text), "at" => at, "kind" => &GString::from(kind), "id" => id });
        };
        let mut guilds = Vec::new();
        let rivals = self.rivals();
        for f in self.fighters.values() {
            let Some(costume) = f.costume.as_ref().filter(|_| f.now.is_some_and(|n| !n.hidden)) else { continue };
            let mut at = on_screen(self.position(f), camera) - Vector2::new(0.0, costume.height(assets) + 4.0);
            if f.is_player() || f.is_character() {
                let enemy = f.rank().is_some() || rivals.contains(&f.card.id);
                add(&f.card.name, at, if enemy { "enemy" } else { "player" }, f.card.id);
                at.y -= 14.0;
            }
            if let Some(badge) = f.card.badge.as_ref().filter(|_| f.is_player()) {
                guilds.push((badge.clone(), at));
                at.y -= 14.0;
            }
            if let Some((line, _)) = f.mood.says.as_ref().filter(|(_, since)| self.clock - since < SPEECH_MS) {
                add(line, at, "speech", 0);
            }
            if let (Some(pet), Some(creature)) = (&f.pet, &costume.creature)
                && let Some((line, _)) = pet.says.as_ref().filter(|(_, since)| self.clock - since < SPEECH_MS)
            {
                add(line, pet.above(assets, creature) - camera, "speech", 0);
            }
        }
        for p in &stage.people {
            let at = Vector2::new(p.pos[0], p.pos[1]) - camera - Vector2::new(0.0, p.height(assets) + 4.0);
            add(p.label(), at, "person", 0);
            if let Some((line, _)) = p.says.as_ref().filter(|(_, since)| self.clock - since < FLOOR_SPEECH_MS) {
                add(line, at - Vector2::new(0.0, 14.0), "speech", 0);
            }
        }
        for (badge, at) in guilds {
            let (text, kind) = (GString::from(&badge.guild), GString::from("guild"));
            out.push(&vdict! { "text" => &text, "at" => at, "kind" => &kind, "mark" => badge.mark });
        }
        out
    }

    /// Where loot lies.
    #[func]
    fn drops(&self) -> PackedVector2Array {
        self.drops.values().map(|(d, _)| Vector2::new(d.pos[0], d.pos[1])).collect()
    }

    /// Screen-space labels for all dropped items & gold on the ground.
    #[func]
    fn drop_labels(&self) -> Array<VarDictionary> {
        let mut out = Array::new();
        let Some(assets) = &self.assets else { return out };
        for (drop, since) in self.drops.values() {
            let t = ((self.clock - since) / 350.0).clamp(0.0, 1.0) as f32;
            let hop = 40.0 * 4.0 * t * (1.0 - t);
            let at = on_screen([drop.pos[0], drop.pos[1], hop], self.camera).round() - Vector2::new(0.0, 24.0);
            match drop.what {
                Loot::Gold(amount) => {
                    out.push(&vdict! {
                        "id" => drop.id,
                        "text" => &GString::from(&format!("{amount} Gold")),
                        "at" => at,
                        "rarity" => 0i32,
                        "gold" => true,
                    });
                }
                Loot::Item(index) => {
                    if let Some(goods) = assets.item(index) {
                        out.push(&vdict! {
                            "id" => drop.id,
                            "text" => &GString::from(goods.name()),
                            "at" => at,
                            "rarity" => goods.rarity() as i32,
                            "gold" => false,
                        });
                    }
                }
            }
        }
        out
    }

    /// Left, right, up, down doors of this room; unused sides included.
    #[func]
    fn gates(&self) -> PackedVector2Array {
        let gates = self.stage.as_ref().and_then(|s| s.map.gates).unwrap_or_default();
        gates.iter().map(|g| Vector2::new(g[0], g[1])).collect()
    }

    /// Ways out of a part of town: the middle of each, and where it leads or `gate` to the dungeons.
    #[func]
    fn exits(&self) -> Array<VarDictionary> {
        let areas = self.stage.iter().flat_map(|s| &s.map.move_areas);
        let one = |a: &dfo_data::MoveArea| {
            let [x, y, w, h] = a.rect;
            let (town, area) = a.to.unwrap_or((-1, -1));
            let at = Vector2::new(x + w / 2.0, y + h / 2.0);
            vdict! { "at" => at, "gate" => a.to.is_none(), "town" => town, "area" => area }
        };
        areas.map(one).collect()
    }

    #[func]
    fn doors_are_open(&self) -> bool {
        self.stage.as_ref().is_some_and(|s| s.open_since.is_some())
    }

    /// Logical world bounds (width, depth) of the current map for the Town Minimap.
    #[func]
    fn stage_size(&self) -> Vector2 {
        self.stage.as_ref().map_or(VIEW, |s| s.size)
    }

    /// 1 just after use, falling to 0 when ready.
    #[func]
    fn cooldown(&self, skill: u16) -> f32 {
        self.cooldowns.get(&skill).map_or(0.0, |(end, all)| ((end - self.clock) / all.max(1.0)).clamp(0.0, 1.0) as f32)
    }

    #[func]
    fn item_cooldown(&self, index: i32) -> f32 {
        let key = self.assets.as_ref().and_then(|a| Some(cooling(index, &*a.item(index)?)));
        let found = key.and_then(|key| self.cooling.get(&key));
        found.map_or(0.0, |(end, all)| ((end - self.clock) / all.max(1.0)).clamp(0.0, 1.0) as f32)
    }

    /// Everyone who stands about here: where, and the shops they keep.
    #[func]
    fn people(&self) -> Array<VarDictionary> {
        let people = self.stage.iter().flat_map(|s| &s.people);
        let one = |p: &crate::stage::Person| {
            let shops = shops_of(&p.npc);
            vdict! {
                "index" => p.index, "name" => &GString::from(&p.npc.name), "at" => Vector2::new(p.pos[0], p.pos[1]),
                "shops" => &shops, "roles" => &roles_of(&p.npc),
            }
        };
        people.map(one).collect()
    }

    /// The file and frame of somebody's large portrait, or nothing. Whoever fights like a player
    /// and has none of their own looks like any other of their class.
    fn portrait(&self, who: Speaker) -> VarArray {
        const YOU: [u32; 6] = [38, 40, 42, 39, 41, 49];
        let Some(assets) = &self.assets else { return VarArray::new() };
        let job = match self.me().map(|f| &f.card.look) {
            Some(Look::Player { job, .. }) => usize::try_from(*job).ok(),
            _ => None,
        };
        let of_class = |job: Option<usize>| {
            let file = assets.portraits.iter().find(|(who, _)| matches!(who, Speaker::Npc(_)))?.1.0.clone();
            Some((file, *YOU.get(job?)?))
        };
        let found = assets.portraits.get(&who).cloned().or_else(|| match who {
            Speaker::You => of_class(job),
            Speaker::Fighter(n) => of_class(assets.fighter_job(n).and_then(|j| usize::try_from(j).ok())),
            _ => None,
        });
        found.map_or_else(VarArray::new, |(file, frame)| varray![&GString::from(&file), frame])
    }

    /// The map of the region that a town lies in: its pictures, and where everything is on it.
    #[func]
    fn region(&self, town: i32) -> VarDictionary {
        let mut regions = self.assets.iter().flat_map(|a| &a.regions);
        let Some(region) = regions.find(|r| r.parts.iter().any(|p| p.town == town)) else {
            return VarDictionary::new();
        };
        let rect = |[left, top, right, bottom]: [f32; 4]| {
            Rect2::new(Vector2::new(left, top), Vector2::new(right - left, bottom - top))
        };
        let part = |p: &dfo_data::MapPart| {
            let one = |(who, at): &(i32, [f32; 2])| varray![*who, Vector2::new(at[0], at[1])].to_variant();
            let people: VarArray = p.people.iter().map(one).collect();
            vdict! {
                "town" => p.town, "area" => p.area, "kind" => p.kind,
                "real" => rect(p.real), "drawn" => rect(p.drawn), "people" => &people,
            }
        };
        let world = |w: &dfo_data::MapWorld| {
            let levels = Vector2i::new(w.levels.0, w.levels.1);
            vdict! { "index" => w.index, "levels" => levels, "at" => Vector2::new(w.at[0], w.at[1]) }
        };
        let picture = |(file, frame): &(String, u32)| varray![&GString::from(file), *frame];
        vdict! {
            "map" => &picture(&region.map), "back" => &picture(&region.back),
            "parts" => &region.parts.iter().map(part).collect::<Array<VarDictionary>>(),
            "worlds" => &region.worlds.iter().map(world).collect::<Array<VarDictionary>>(),
        }
    }

    /// The name of anybody in the original's list of people.
    #[func]
    fn person_name(&self, index: i32) -> GString {
        self.assets.as_ref().and_then(|a| a.npc(index)).map_or_else(GString::new, |n| GString::from(&n.name))
    }

    /// The class whose skills this person teaches, or -1.
    #[func]
    fn teaches(&self, person: i32) -> i32 {
        let mut regions = self.assets.iter().flat_map(|a| &a.regions);
        regions.find_map(|r| r.teachers.get(&person).copied()).unwrap_or(-1)
    }

    fn name_of(&self, who: Speaker) -> String {
        let Some(assets) = &self.assets else { return String::new() };
        match who {
            Speaker::You => self.me().map(|f| f.card.name.clone()).unwrap_or_default(),
            Speaker::Npc(n) => assets.npc(n).map(|n| n.name.clone()).unwrap_or_default(),
            Speaker::Fighter(n) => assets.fighter_name(n),
            Speaker::Monster(n) => assets.monster_name(n),
        }
    }

    /// What somebody says, with their name and pictures.
    fn line(&self, said: &(Speaker, String)) -> VarDictionary {
        let (who, text) = said;
        let npc = self.assets.as_ref().and_then(|a| if let Speaker::Npc(n) = who { a.npc(*n) } else { None });
        let face = self.icon(npc.as_ref().and_then(|n| n.big_face.as_ref()));
        let portrait = self.portrait(*who);
        vdict! {
            "name" => &GString::from(&self.name_of(*who)), "face" => &face, "text" => &GString::from(text), "portrait" => &portrait,
        }
    }

    /// One step of the tutorial or a piece of advice: title, whether it stands low, and what is said.
    #[func]
    fn lesson(&self, step: i32) -> VarDictionary {
        let Some(lesson) = self.assets.as_ref().and_then(|a| a.lessons.steps.get(&step)) else { return VarDictionary::new() };
        let lines: Array<VarDictionary> = lesson.lines(self.sheet.job.max(0) as usize).iter().map(|l| self.line(l)).collect();
        vdict! { "title" => &GString::from(&lesson.title), "low" => lesson.low, "lines" => &lines }
    }

    /// The book for beginners: titles and explanations.
    #[func]
    fn guide_book(&self) -> Array<VarDictionary> {
        let pages = self.assets.iter().flat_map(|a| &a.lessons.book);
        pages.map(|(title, text)| vdict! { "title" => &GString::from(title), "text" => &GString::from(text) }).collect()
    }

    /// What may be told while a dungeon loads.
    #[func]
    fn loading_tips(&self) -> PackedStringArray {
        let all = self.assets.iter().flat_map(|a| &a.lessons.loading).filter(|(level, ..)| *level <= self.sheet.level.max(1));
        all.map(|(_, title, text)| GString::from(&format!("[{}] {text}", title.trim_end_matches(':')))).collect()
    }

    /// A tip for this dungeon and how many milliseconds it stays, or nothing: only beginners get some, now and then.
    #[func]
    fn dungeon_tip(&self, dice: u32) -> VarDictionary {
        let Some(lessons) = self.assets.as_ref().map(|a| &a.lessons) else { return VarDictionary::new() };
        let which = dice / lessons.rate.max(1);
        let wanted = self.sheet.level <= lessons.most_level && dice.is_multiple_of(lessons.rate.max(1));
        match lessons.tips.get(which as usize % lessons.tips.len().max(1)).filter(|_| wanted) {
            Some(tip) => vdict! { "text" => &GString::from(tip), "ms" => lessons.ms },
            None => VarDictionary::new(),
        }
    }

    /// Learn to fight in the clearing where goblins have caught Seria.
    #[func]
    fn tutorial(&mut self) {
        self.tell(&ToServer::Tutorial);
    }

    /// The goblins there wake up.
    #[func]
    fn wake(&mut self) {
        self.tell(&ToServer::Wake);
    }

    fn person_dict(&self, p: &crate::stage::Person) -> VarDictionary {
        let level = self.sheet.level as i32;
        let speeches: Array<VarDictionary> = p
            .npc
            .speeches
            .iter()
            .filter(|s| s.levels == (0, 0) || (s.levels.0..=s.levels.1).contains(&level))
            .map(|s| vdict! { "title" => &GString::from(&s.title), "text" => &GString::from(&s.text) })
            .collect();
        let shops = shops_of(&p.npc);
        let face = self.icon(p.npc.big_face.as_ref());
        let fits = |d: &&dfo_data::Dialog| {
            !d.tired && (d.levels.0..=d.levels.1).contains(&level) && d.quests.iter().all(|q| self.quests.done.contains(q))
        };
        let line = |said: &(Speaker, String)| self.line(said);
        let dialogs: VarArray = p
            .npc
            .dialogs
            .iter()
            .filter(fits)
            .map(|d| d.lines.iter().map(line).collect::<Array<VarDictionary>>().to_variant())
            .collect();
        let role = |wanted: &'static str| p.npc.roles.iter().filter(move |(r, _)| r.replace(' ', "") == wanted).map(|r| r.1);
        let makes: PackedInt32Array = role("productitem").collect();
        let town = role("movetown").next().unwrap_or(-1);
        let town_name = self.assets.as_ref().filter(|_| town >= 0).map(|a| a.town_name(town)).unwrap_or_default();
        let screen_at = Vector2::new(p.pos[0], p.pos[1]) - self.camera;
        let height = self.assets.as_ref().map_or(100.0, |a| p.height(a));
        vdict! {
            "index" => p.index, "name" => &GString::from(&p.npc.name), "label" => &GString::from(p.label()),
            "speeches" => &speeches, "shops" => &shops, "roles" => &roles_of(&p.npc),
            "small_face" => &self.icon(p.npc.small_face.as_ref()), "face" => &face,
            "tiny_face" => &self.icon(p.npc.tiny_face.as_ref()),
            "portrait" => &self.portrait(Speaker::Npc(p.index)),
            "greeting" => &GString::from(&p.npc.greeting), "dialogs" => &dialogs,
            "voice" => &GString::from(p.npc.voice.first().map_or("", |v| v.as_str())),
            "screen_at" => screen_at, "height" => height,
            "makes" => &makes, "town" => town, "town_name" => &GString::from(&town_name),
        }
    }

    /// The person standing close by, if any.
    #[func]
    fn person_nearby(&self) -> VarDictionary {
        let (Some(stage), Some(now)) = (&self.stage, self.me().and_then(|f| f.now)) else { return VarDictionary::new() };
        let far = |p: &[f32; 2]| (p[0] - now.pos[0]).hypot(p[1] - now.pos[1]);
        let near = stage.people.iter().filter(|p| far(&p.pos) < 90.0).min_by(|a, b| far(&a.pos).total_cmp(&far(&b.pos)));
        near.map_or_else(VarDictionary::new, |p| self.person_dict(p))
    }

    /// Hit-test an NPC or Storage chest at a 640x480 logical screen coordinate.
    #[func]
    fn person_at(&self, screen_pos: Vector2) -> VarDictionary {
        let (Some(assets), Some(stage)) = (&self.assets, &self.stage) else { return VarDictionary::new() };
        let mut candidates: Vec<&crate::stage::Person> = stage.people.iter().collect();
        // Foreground (higher Y) first.
        candidates.sort_by(|a, b| b.pos[1].total_cmp(&a.pos[1]));
        for p in candidates {
            let feet = Vector2::new(p.pos[0], p.pos[1]) - self.camera;
            let h = p.height(assets).clamp(56.0, 150.0);
            if screen_pos.x >= feet.x - 32.0
                && screen_pos.x <= feet.x + 32.0
                && screen_pos.y >= feet.y - h - 12.0
                && screen_pos.y <= feet.y + 12.0
            {
                return self.person_dict(p);
            }
        }
        VarDictionary::new()
    }

    /// Look up a standing NPC in the current room by index.
    #[func]
    fn person_by_index(&self, npc_id: i32) -> VarDictionary {
        let Some(stage) = &self.stage else { return VarDictionary::new() };
        stage.people.iter().find(|p| p.index == npc_id).map_or_else(VarDictionary::new, |p| self.person_dict(p))
    }

    /// Catalog entries for the NX Item Shop (`"avatar"`, `"item"`, `"creature"`).
    #[func]
    fn nx_catalog(&self, job: i32, category: GString, slot_filter: GString) -> Array<VarDictionary> {
        let mut out = Array::new();
        let Some(assets) = &self.assets else { return out };
        let cat = category.to_string();
        if cat == "item" {
            let services = [
                (NX_TOKEN_10, "Life Token x10", "Revives you 10 times in dungeons.", "item/iconstackable.img", 5, 0),
                (NX_TOKEN_30, "Life Token x30", "Revives you 30 times in dungeons.", "item/iconstackable.img", 5, 0),
                (NX_SKILL_RESET, "Lethe's River Water", "Forgets all skills and gives back all SP.", "item/stackable/cash.img", 0, 3),
                (NX_SAFE_UPGRADE, "Safe Upgrade Kit", "Makes your safe one size larger.", "item/stackable/cash.img", 1, 2),
            ];
            for (id, name, explain, img, frame, rarity) in services {
                out.push(&vdict! {
                    "index" => id, "name" => &GString::from(name), "price" => nx_virtual_price(id).unwrap_or(100),
                    "slot" => "virtual", "rarity" => rarity, "icon" => &self.texture(img.into(), frame),
                    "explain" => &GString::from(explain), "count" => 1u32, "virtual" => true,
                });
            }
            for dfo_data::Sale { item: id, count, price } in assets.cash.sales.iter().copied() {
                let Some(goods) = assets.item(id) else { continue };
                let name = if count > 1 { format!("{} x{count}", goods.name()) } else { goods.name().to_owned() };
                out.push(&vdict! {
                    "index" => id, "name" => &GString::from(&name), "price" => price, "slot" => "use",
                    "rarity" => goods.rarity() as i32, "icon" => &self.icon(goods.icon()),
                    "explain" => &GString::from(goods.explain()), "count" => count, "virtual" => false,
                });
            }
            return out;
        }
        let ids = if cat == "creature" {
            assets.nx_creatures()
        } else {
            assets.nx_avatars(job, &slot_filter.to_string())
        };
        for id in ids {
            let Some(goods) = assets.item(id) else { continue };
            let slot = match &*goods {
                Goods::Equipment(e) => e.slot.as_str(),
                Goods::Stackable(_) => "use",
            };
            let price = nx_item_price(goods.tab(), goods.rarity());
            out.push(&vdict! {
                "index" => id, "name" => &GString::from(goods.name()), "price" => price,
                "slot" => &GString::from(slot), "rarity" => goods.rarity() as i32,
                "icon" => &self.icon(goods.icon()), "explain" => &GString::from(goods.explain()),
                "count" => 1u32, "virtual" => false,
            });
        }
        out
    }

    /// A picture from the original's files for use in the interface.
    #[func]
    fn texture(&self, name: GString, frame: u32) -> Variant {
        let found = self.assets.as_ref().and_then(|a| a.plain_texture(&name.to_string(), frame));
        found.map_or(Variant::nil(), |(texture, _)| texture.to_variant())
    }

    /// Where the original places that picture on its 640x480 screen or window.
    #[func]
    fn texture_offset(&self, name: GString, frame: u32) -> Vector2 {
        self.assets.as_ref().and_then(|a| a.plain_texture(&name.to_string(), frame)).map_or(Vector2::ZERO, |(_, at)| at)
    }

    /// The size of that picture with the empty space around it.
    #[func]
    fn texture_canvas(&self, name: GString, frame: u32) -> Vector2 {
        self.assets.as_ref().and_then(|a| a.canvas(&name.to_string(), frame)).unwrap_or_default()
    }

    fn icon(&self, icon: Option<&(String, u32)>) -> Variant {
        icon.map_or(Variant::nil(), |(name, frame)| self.texture(name.into(), *frame))
    }

    /// Everything about an item that its tooltip and the windows need.
    #[func]
    fn item(&self, index: i32) -> VarDictionary {
        let Some(assets) = &self.assets else { return VarDictionary::new() };
        let Some(goods) = assets.item(index) else { return VarDictionary::new() };
        let mut needs = VarDictionary::new();
        goods.needs().iter().for_each(|(item, count)| needs.set(*item, *count));
        let class = assets.class(self.my_job());
        let mut jobs = PackedStringArray::new();
        for class in assets.jobs().filter_map(|job| assets.class(job)).filter(|c| goods.suits(&c.job)) {
            jobs.push(&class_name(&class));
        }
        let mut info = vdict! {
            "name" => &GString::from(goods.name()), "rarity" => goods.rarity(), "grade" => goods.grade(),
            "level" => goods.min_level(), "price" => goods.price(), "value" => goods.value(), "medals" => goods.medals(),
            "weight" => goods.weight(), "needs" => &needs, "attach" => &GString::from(goods.attach()), "jobs" => &jobs,
            "suits" => class.is_none_or(|c| goods.suits(&c.job)), "all" => jobs.len() == assets.jobs().count(),
            "class" => &GString::from(goods.jobs().first().map_or("", |j| j.as_str())), "stack" => goods.stack_limit(),
            "explain" => &GString::from(goods.explain()), "flavor" => &GString::from(goods.flavor()),
            "icon" => &self.icon(goods.icon()), "tab" => tab_number(goods.tab()),
            "sound" => &GString::from(goods.move_wav().unwrap_or_default()),
        };
        match &*goods {
            Goods::Equipment(e) => {
                let mut stats = VarDictionary::new();
                for (stat, value) in &e.stats.0 {
                    match e.ranges.get(stat) {
                        Some((low, high)) => stats.set(&GString::from(stat), Vector2::new(*low as f32, *high as f32)),
                        None => stats.set(&GString::from(stat), *value),
                    }
                }
                info.set("slot", &GString::from(&e.slot));
                info.set("sub_type", e.sub_type);
                info.set("durability", e.durability);
                info.set("stats", &stats);
                let element = match e.element {
                    Element::None => "",
                    Element::Fire => "Fire",
                    Element::Water => "Water",
                    Element::Dark => "Shadow",
                    Element::Light => "Light",
                };
                info.set("element", element);
                info.set("gives", &power_lines(assets, &e.powers));
                if let Some(creature) = assets.creature(index) {
                    info.set("egg", e.sub_type == 1);
                    info.set("species", e.species.unwrap_or(0));
                    info.set("artifacts", &creature.artifacts.iter().copied().collect::<Array<bool>>());
                }
                info.set("set_name", &GString::from(&e.set_name));
                info.set("sets", &self.set_info(assets, e));
            }
            Goods::Stackable(s) => {
                info.set("kind", &GString::from(&s.kind));
                info.set("cooldown", s.cooldown_ms / 1000.0);
                info.set("usable", !s.effects.is_empty() || s.service.is_some());
                info.set("days", s.days);
                let does: PackedStringArray = effect_lines(s).iter().map(GString::from).collect();
                info.set("does", &does);
            }
        }
        info
    }

    /// What a shop has on its shelves, seven places wide, 0 being a gap.
    #[func]
    fn shop(&self, index: i32) -> VarDictionary {
        let Some(shop) = self.assets.as_ref().and_then(|a| a.shop(index)) else { return VarDictionary::new() };
        let shelf: PackedInt32Array = shop.shelf.iter().map(|i| i.unwrap_or(0)).collect();
        vdict! { "shelf" => &shelf, "repairs" => shop.kind == "weapon shop" }
    }

    /// What a shop pays for one of these.
    #[func]
    fn offer(&self, index: i32, wear: u32) -> i64 {
        let dungeon = self.place.as_ref().is_some_and(|p| matches!(p.kind, PlaceKind::Dungeon { .. }));
        let Some((assets, goods)) = self.assets.as_ref().and_then(|a| Some((a, a.item(index)?))) else { return 0 };
        assets.prices.offer(&goods, wear, dungeon)
    }

    /// What it costs to repair it.
    #[func]
    fn repair_cost(&self, index: i32, wear: u32, upgrade: u8) -> i64 {
        let Some((assets, goods)) = self.assets.as_ref().and_then(|a| Some((a, a.item(index)?))) else { return 0 };
        assets.prices.mend(&goods, wear, upgrade)
    }

    /// What it takes to bring it one level up, or nothing if that cannot be done.
    #[func]
    fn attempt(&self, index: i32, upgrade: u8, amplified: bool) -> VarDictionary {
        let found = self.gear(index).and_then(|(assets, e)| {
            if amplified { assets.amplify.next(&e, upgrade) } else { assets.upgrades.next(&e, upgrade) }
        });
        let Some(next) = found else { return VarDictionary::new() };
        vdict! { "gold" => next.gold, "material" => next.material, "count" => next.count }
    }

    /// What so many levels add to it, by stat.
    #[func]
    fn raise(&self, index: i32, upgrade: u8, amplified: bool) -> VarDictionary {
        let mut out = VarDictionary::new();
        let Some((assets, e)) = self.gear(index) else { return out };
        let table = if amplified { &assets.amplify.upgrades } else { &assets.upgrades };
        let r = table.raise(&e, upgrade);
        for (stat, more) in [
            ("equipment physical attack", r.physical_attack),
            ("equipment magical attack", r.magical_attack),
            ("equipment physical defense", r.physical_defense),
            ("equipment magical defense", r.magical_defense),
        ] {
            if more != 0 {
                out.set(stat, more);
            }
        }
        out
    }

    #[func]
    fn skills_of(&self, job: i32) -> PackedInt32Array {
        let Some(assets) = &self.assets else { return PackedInt32Array::new() };
        assets.skill_indexes(job).into_iter().map(i32::from).collect()
    }

    #[func]
    fn skill(&self, job: i32, index: u16) -> VarDictionary {
        let Some(assets) = &self.assets else { return VarDictionary::new() };
        let Some(s) = assets.skill(job, index) else { return VarDictionary::new() };
        let jobs: PackedInt32Array = s.jobs.iter().map(|&j| j as i32).collect();
        let max_by_job: PackedInt32Array = s.max_level_by_job.iter().map(|&m| m as i32).collect();
        let mut req_skills = VarDictionary::new();
        for &(req_id, req_lvl) in &s.required_skills {
            req_skills.set(req_id, req_lvl);
        }
        let command = format_command(&s.command);
        let (item_id, item_count) = s.dungeon.item.map_or((0, 0), |(id, first, _)| (id, first));
        vdict! {
            "name" => &GString::from(&s.name), "text" => &GString::from(&s.explain), "active" => s.active,
            "max_level" => s.max_level, "max_by_job" => &max_by_job, "level" => s.required_level,
            "level_step" => s.required_level_step, "cost" => s.cost, "jobs" => &jobs,
            "required_skills" => &req_skills, "icon" => &self.icon(s.icons.first()),
            "icon_off" => &self.icon(s.icons.get(1)), "works" => !s.active || assets.performs(job, index),
            "mp" => s.dungeon.mp[0], "cooldown" => s.dungeon.cooldown_ms[0] / 1000.0,
            "casting" => s.dungeon.casting_ms[0] / 1000.0, "command" => &GString::from(&command),
            "item_id" => item_id, "item_count" => item_count, "skill_class" => s.class,
        }
    }

    /// The original's introduction to a class.
    #[func]
    fn job_text(&self, job: i32) -> GString {
        let text = self.assets.as_ref().and_then(|a| {
            let script = a.script("etc/jobexplanation.etc")?;
            let wanted = script.blocks("job info").find(|b| b.first().and_then(|t| t.as_i64()) == Some(job.into()))?;
            a.content.display(wanted.get(1)?)
        });
        GString::from(text.as_deref().unwrap_or_default())
    }

    #[func]
    fn play_music(&mut self, tag: GString) {
        self.set_music(&tag.to_string());
    }

    /// Display name for a class and subclass (0 = base class, 1..4 = subclass).
    #[func]
    fn job_name(&self, job: i32, grow_type: i32) -> GString {
        let Some(class) = self.assets.as_ref().and_then(|a| a.class(job)) else { return GString::new() };
        GString::from(class.grow_name(grow_type.max(0) as usize))
    }

    /// Classes one can play: their index and name.
    #[func]
    fn jobs(&self) -> VarDictionary {
        let mut out = VarDictionary::new();
        let Some(assets) = &self.assets else { return out };
        for job in assets.jobs() {
            if let Some(class) = assets.class(job) {
                out.set(job, &class_name(&class));
            }
        }
        out
    }

    /// What choosing and loading a dungeon looks like: its world map, sign and cutscene.
    #[func]
    fn dungeon(&self, index: i32) -> VarDictionary {
        let Some(assets) = &self.assets else { return VarDictionary::new() };
        let Some(d) = assets.dungeon(index) else { return VarDictionary::new() };
        let map = assets.world_map(index);
        let (sign, corner) = d.sign.unwrap_or_default();
        vdict! {
            "name" => &GString::from(&d.name), "text" => &GString::from(&d.explain), "level" => d.min_level,
            "cutscene" => &self.icon(d.cutscene.as_ref()), "sign" => &GString::from(&sign),
            "corner" => Vector2::new(corner[0] as f32, corner[1] as f32),
            "region" => &GString::from(map.as_ref().map_or("", |m| m.name.as_str())),
            "map" => &self.icon(map.as_ref().and_then(|m| m.image.as_ref())), "tower" => d.tower.is_some(),
        }
    }

    /// Show a dungeon's name in `delay` milliseconds.
    #[func]
    fn show_title(&mut self, index: i32, delay: f64) {
        let Some(assets) = self.assets.clone() else { return };
        let ani = assets.dungeon(index).and_then(|d| d.title).and_then(|t| assets.ani(&t));
        // They go on until their time is up.
        let ani = ani.map(|ani| Rc::new(Ani { looped: true, ..Ani::clone(&ani) }));
        self.title = ani.map(|ani| (ani, self.clock + delay, 170.0));
    }

    /// The numbers before a duel.
    #[func]
    fn show_countdown(&mut self, delay: f64) {
        let ani = self.assets.as_ref().and_then(|a| a.ani("common/etc/animation/pvpstartcount.ani"));
        self.title = ani.map(|ani| (ani, self.clock + delay, 200.0));
    }

    /// The dungeon's rooms for its map: size, and door masks row by row.
    #[func]
    fn maze(&self, dungeon: i32, maze: i32) -> VarDictionary {
        let found = self.assets.as_ref().and_then(|a| a.dungeon(dungeon));
        let Some(d) = found else { return VarDictionary::new() };
        let Some(m) = d.mazes.get(maze.max(0) as usize) else { return VarDictionary::new() };
        let doors: PackedInt32Array = m.doors.iter().map(|&d| d.into()).collect();
        vdict! {
            "name" => &GString::from(&d.name), "size" => Vector2i::new(m.size[0] as i32, m.size[1] as i32),
            "doors" => &doors,
            "tiles" => &GString::from(d.minimap.as_deref().unwrap_or_default()),
        }
    }

    /// Adjust Sound Effects, Background Music, and Environmental/Footstep audio volumes (0.0 to 1.0).
    #[func]
    fn set_volumes(&mut self, sfx: f32, bgm: f32, env: f32) {
        self.sfx_volume = sfx.clamp(0.0, 1.0);
        self.bgm_volume = bgm.clamp(0.0, 1.0);
        self.env_volume = env.clamp(0.0, 1.0);
        let bgm_db = Self::linear_to_db(self.bgm_volume, -8.0);
        if let Some(player) = &mut self.music {
            player.set_volume_db(bgm_db);
            if bgm_db <= -79.0 {
                player.stop();
            } else if !player.is_playing() && !self.playing.is_empty() {
                player.play();
            }
        }
        let sfx_db = Self::linear_to_db(self.sfx_volume, 0.0);
        for voice in self.voices.iter_mut().chain(&mut self.greeter) {
            voice.set_volume_db(sfx_db);
        }
        let loop_dbs: Vec<(String, f32)> = self.loops.keys().map(|k| (k.clone(), self.loop_db(k))).collect();
        for (tag, db) in loop_dbs {
            if let Some(player) = self.loops.get_mut(&tag) {
                player.set_volume_db(db);
                if db <= -79.0 {
                    player.stop();
                }
            }
        }
    }

    /// What somebody says as their menu opens. Nobody repeats themselves while one goes through their menus,
    /// and who comes next cuts the last one short.
    #[func]
    fn greet(&mut self, tag: GString) {
        let tag = tag.to_string();
        if tag.is_empty() || (self.greeted.0 == tag && self.clock < self.greeted.1) {
            return;
        }
        let db = Self::linear_to_db(self.sfx_volume, 0.0);
        let Some(assets) = self.assets.clone().filter(|_| db > -79.0) else { return };
        let Some((stream, false)) = assets.stream(&tag, godot::global::randf() as f32) else { return };
        self.greeted = (tag, self.clock + GREET_AGAIN_MS);
        if let Some(player) = &mut self.greeter {
            player.set_stream(&stream);
            player.set_volume_db(db);
            player.play();
        }
    }

    /// Play one of the original's sound tags.
    #[func]
    fn play_sound(&mut self, tag: GString) {
        let db = Self::linear_to_db(self.sfx_volume, 0.0);
        if db <= -79.0 {
            return;
        }
        let Some(assets) = &self.assets else { return };
        let Some((stream, false)) = assets.stream(&tag.to_string(), godot::global::randf() as f32) else { return };
        let count = self.voices.len().max(1);
        self.next_voice = (self.next_voice + 1) % count;
        if let Some(voice) = self.voices.get_mut(self.next_voice) {
            voice.set_stream(&stream);
            voice.set_volume_db(db);
            voice.play();
        }
    }

    pub fn assets(&self) -> Option<Rc<Assets>> {
        self.assets.clone()
    }
}

/// Black all around the glass of a sight, whose picture is 405 wide and high.
fn around_glass(painter: &mut Painter, spot: Spot) {
    const HALF: f32 = 201.0;
    const FAR: f32 = 1600.0;
    // Each by its upper left corner: the two sides, and what is left above and below.
    for (x, y, size) in [
        (-HALF - FAR, -FAR, Vector2::new(FAR, FAR * 2.0)),
        (HALF, -FAR, Vector2::new(FAR, FAR * 2.0)),
        (-HALF, -HALF - FAR, Vector2::new(HALF * 2.0, FAR)),
        (-HALF, HALF, Vector2::new(HALF * 2.0, FAR)),
    ] {
        let at = spot.at + Vector2::new(x, y);
        painter.fill(size, Spot { at, tint: Color::from_rgba(0.0, 0.0, 0.0, 1.0), scale: Vector2::ONE, turn: 0.0, ..spot });
    }
}
