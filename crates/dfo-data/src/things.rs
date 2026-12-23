//! What stands around on maps: people and objects.

use crate::{Action, Content, Layer, name, path, paths, resolve};
use anyhow::Result;
use dfo_formats::{Script, Token, normalize_path};
use std::sync::Arc;

type Picture = Option<(String, u32)>;

#[derive(Debug, Clone)]
pub struct Npc {
    pub name: String,
    pub field_name: String,
    /// Drawn on the map.
    pub ani: Option<String>,
    pub small_face: Picture,
    /// Only 18 pixels wide.
    pub tiny_face: Picture,
    pub big_face: Picture,
    /// Sounds for opening and closing a conversation.
    pub voice: Vec<String>,
    /// Such as `item shop`, with the shop's index.
    pub roles: Vec<(String, i32)>,
    pub speeches: Vec<Speech>,
    /// What they greet one with.
    pub greeting: String,
    pub dialogs: Vec<Dialog>,
}

/// Something one can ask about.
#[derive(Debug, Clone)]
pub struct Speech {
    pub index: i32,
    pub levels: (i32, i32),
    pub title: String,
    pub text: String,
}

/// Something that comes up when talking to somebody.
#[derive(Debug, Clone)]
pub struct Dialog {
    pub levels: (i32, i32),
    /// Only with those who have no fatigue points left.
    pub tired: bool,
    /// Only with those who have done these quests.
    pub quests: Vec<i32>,
    /// Who says what.
    pub lines: Vec<(Speaker, String)>,
}

/// Whoever says something, by their number in the lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Speaker {
    /// The player.
    You,
    Npc(i32),
    /// Someone who fights like a player.
    Fighter(i32),
    Monster(i32),
}

impl Speaker {
    /// What stands between the brackets of `<npc::2>`; person 0 is the player.
    fn read(tag: &str) -> Option<Self> {
        let (kind, number) = tag.split_once(':')?;
        let number = number.trim_start_matches(':').trim().parse().ok()?;
        match kind.trim() {
            "npc" if number == 0 => Some(Self::You),
            "npc" => Some(Self::Npc(number)),
            "apc" => Some(Self::Fighter(number)),
            "monster" => Some(Self::Monster(number)),
            _ => None,
        }
    }
}

/// `<npc::2>`, `<apc::410>` or `<monster::3000>` stands before whatever they say, and `own` says the rest.
pub fn who_says(words: &str, own: Speaker) -> Vec<(Speaker, String)> {
    let mut lines = Vec::new();
    let mut say = |who: Speaker, said: &str| {
        if !said.trim().is_empty() {
            lines.push((who, said.trim().to_owned()));
        }
    };
    let (mut who, mut from, mut at) = (own, 0, 0);
    while let Some(open) = words[at..].find('<').map(|i| at + i) {
        at = open + 1;
        let Some(close) = words[at..].find('>').map(|i| at + i) else { break };
        let Some(next) = Speaker::read(&words[at..close]) else { continue };
        say(who, &words[from..open]);
        (who, from, at) = (next, close + 1, close + 1);
    }
    say(who, &words[from..]);
    lines
}

impl Dialog {
    fn read(tokens: &[Token], own: Speaker, text: &dyn Fn(Option<&Token>) -> String) -> Option<Self> {
        let number = |i: usize| tokens.get(i).and_then(Token::as_i64).map(|v| v as i32);
        let at = tokens.iter().position(|t| t.as_i64().is_none())?;
        let words = text(tokens.get(at));
        let lines = who_says(&words, own);
        // A few have no words.
        (!lines.is_empty()).then_some(())?;
        Some(Self {
            levels: (number(1)?, number(2)?),
            tired: at >= 2 && number(at - 2) == Some(1),
            quests: tokens[at + 1..].iter().map_while(Token::as_i64).map(|n| n as i32).collect(),
            lines,
        })
    }
}

impl Npc {
    /// The person with this number in the list.
    pub fn load(content: &Content, index: i32, file: &str) -> Result<Self> {
        let s = content.script(file)?;
        let picture = |tag: &str| -> Picture {
            let v = s.get(tag)?;
            Some((normalize_path(v.first()?.as_str()?), v.get(1)?.as_i64()? as u32))
        };
        let text = |t: Option<&Token>| t.and_then(|t| content.display(t)).unwrap_or_default();
        let speech = |tokens: &[Token]| {
            let number = |i: usize| tokens.get(i).and_then(Token::as_i64).map(|v| v as i32);
            let (title, words) = (text(tokens.get(3)), text(tokens.get(4)));
            // A few old ones are for one class and have no words.
            (!words.is_empty()).then_some(())?;
            Some(Speech { index: number(0)?, levels: (number(1)?, number(2)?), title, text: words })
        };
        let roles = s.block("role").unwrap_or_default();
        Ok(Self {
            name: content.tag_text(&s, "name"),
            field_name: content.tag_text(&s, "field name"),
            ani: path(&s, file, "field animation"),
            small_face: picture("small face"),
            tiny_face: picture("popup face"),
            big_face: picture("big face"),
            voice: s.get("popup wav").unwrap_or_default().iter().filter_map(|t| Some(t.as_str()?.to_owned())).collect(),
            roles: roles.windows(2).filter_map(|w| Some((name(&w[0])?, w[1].as_i64()? as i32))).collect(),
            speeches: s.blocks("speech").filter_map(speech).collect(),
            greeting: content.tag_text(&s, "quest speech"),
            dialogs: s.blocks("dialog").filter_map(|t| Dialog::read(t, Speaker::Npc(index), &text)).collect(),
        })
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Pass {
    /// Everyone walks through it.
    #[default]
    All,
    Fliers,
    /// It is in the way.
    Nobody,
    /// Only players on team 0 or 1 of a duel walk through it.
    Team(u8),
}

/// A `passive object`: scenery with behaviour, such as doors and barrels, and
/// everything that attacks throw or leave behind.
#[derive(Debug, Clone)]
pub struct Object {
    pub name: String,
    pub width: [f32; 2],
    pub floating_height: f32,
    pub layer: Layer,
    pub pass: Pass,
    /// Out of 1000: the chance to go on after touching someone.
    pub piercing: f32,
    pub ani: Option<String>,
    pub etc_anis: Vec<Option<String>>,
    pub action: Option<Arc<Action>>,
    pub etc_actions: Vec<Option<Arc<Action>>>,
    /// Runs when it is destroyed.
    pub last_action: Option<Arc<Action>>,
    /// Pictures added to the main one: file and layer.
    pub effects: Vec<(String, i32)>,
    pub attack: Option<String>,
    pub etc_attacks: Vec<Option<String>>,
    /// Whose side it is on if nobody made it.
    pub team: Option<i32>,
    /// Objects without health cannot be hit.
    pub hp_max: Option<f32>,
    pub breakable: bool,
    pub ends: Vec<End>,
    /// Objects that take its place when it ends.
    pub becomes: Vec<i32>,
    pub homing: Option<Homing>,
    pub falls: bool,
    pub destroy_particle: Option<String>,
    /// When, such as `on attack`, and what is heard.
    pub sounds: Vec<(String, String)>,
    /// Files named in `[string data]`, which only code gives a meaning.
    pub files: Vec<Option<String>>,
    pub numbers: Vec<i32>,
    pub wear: Option<Wear>,
    /// A trap or the like, which the original has code for.
    pub coded: bool,
}

/// How a thing that stands on a map wears down as it is struck, such as a barrel or a stone pillar.
/// The files explain these numbers themselves.
#[derive(Debug, Clone, PartialEq)]
pub struct Wear {
    /// What is inside comes out at the first of these stages; the second is the last.
    pub stages: [u32; 2],
    /// Nothing is left of it after the last stage.
    pub crumbles: bool,
    /// What is left after the last stage is no longer in the way.
    pub clears: bool,
    /// Where its particles come from.
    pub from: [f32; 3],
    /// The health of one stage.
    pub hp: f32,
    /// After how many blows each stage begins, for the few that count them instead.
    pub blows: Vec<u32>,
    /// When it is struck, and when it is gone.
    pub particles: [Option<String>; 2],
    pub sounds: [Option<String>; 2],
    /// Plays where it was.
    pub remains: Option<String>,
}

/// When struck, and when it breaks.
fn sounds(s: &Script) -> [Option<String>; 2] {
    let words: Vec<&str> = s.block("string data").unwrap_or_default().iter().filter_map(Token::as_str).collect();
    [4, 5].map(|i| words.get(i).map(|w| w.trim()).filter(|w| !w.is_empty()).map(str::to_owned))
}

impl Wear {
    fn read(s: &Script, file: &str) -> Option<Self> {
        let file_name = file.to_lowercase();
        let trap = file_name.contains("mapobject/trap/");
        // The numbers of these mean something else.
        const OTHERS: [&str; 6] = ["rollingstone", "cryplant", "vehemoswen", "vehemosdigestive", "bellforzealots", "/swamp/"];
        if trap && OTHERS.iter().any(|o| file_name.contains(o)) {
            return None;
        }
        if !trap && !file_name.contains("mapobject/breakableobject/") {
            return None;
        }
        let numbers: Vec<f32> = s.numbers("int data")?.iter().map(|&n| n as f32).collect();
        let plain = Self {
            stages: [1, 1],
            crumbles: true,
            clears: false,
            from: [0.0; 3],
            hp: 1.0,
            blows: Vec::new(),
            particles: [None, path(s, file, "destroy particle")],
            sounds: [None, None],
            remains: None,
        };
        if file_name.contains("starfishegg") {
            // Its health is all it says; the second of its other motions is how it bursts.
            let remains = paths(s, file, "etc motion").into_iter().nth(1).flatten();
            return Some(Self { hp: numbers.first()?.max(1.0), remains, ..plain });
        }
        if let (true, Some(&hp)) = (file_name.contains("goblinbunker"), numbers.get(7)) {
            // It is damaged first and then gone. How strong it is between the least and the most, its program says.
            return Some(Self { stages: [2, 2], hp, sounds: sounds(s), ..plain });
        }
        let &[first, last, crumbles, x, y, z, hp, ..] = numbers.as_slice() else { return None };
        if let (true, &[hp, broken, ..]) = (file_name.contains("dragonhead"), &numbers[7.min(numbers.len())..]) {
            // It starts with some health and is broken once it has only so much left.
            let hp = (hp - broken).max(1.0);
            return Some(Self { crumbles: false, clears: true, from: [x, y, z], hp, sounds: sounds(s), ..plain });
        }
        // A fire bowl never gets to a first stage.
        if last < 1.0 {
            return None;
        }
        if trap {
            // What of a pile of skeletons cannot be destroyed is a skull that rolls away.
            let hp = if hp > 0.0 { hp } else { numbers.get(7).copied().unwrap_or(1.0) };
            let words = paths(s, file, "string data");
            let destroyed = words.get(2).cloned().flatten();
            let particles = [words.get(1).cloned().flatten(), plain.particles[1].clone().or(destroyed.clone())];
            let crumbles = crumbles == 1.0 || destroyed.is_some();
            let stages = [(first as u32).max(1), last as u32];
            return Some(Self { stages, crumbles, from: [x, y, z], hp: hp.max(1.0), particles, sounds: sounds(s), ..plain });
        }
        let words: Vec<&str> = s.block("string data")?.iter().filter_map(Token::as_str).collect();
        let word = |i: usize| words.get(i).copied().map(str::trim).filter(|w| !w.is_empty());
        let picture = |i: usize| word(i).map(|w| resolve(file, w));
        // Only the fountain has two more: the blows until it is cracked and until it is in ruins.
        let blows: Vec<u32> = if numbers.len() == 9 { numbers[7..].iter().map(|&n| n as u32).collect() } else { vec![] };
        let last = if blows.is_empty() { last as u32 } else { blows.len() as u32 };
        Some(Self {
            stages: [(first as u32).max(1), last],
            crumbles: crumbles == 1.0,
            clears: false,
            from: [x, y, z],
            hp: hp.max(1.0),
            blows,
            particles: [picture(1), picture(2)],
            sounds: sounds(s),
            remains: picture(6),
        })
    }
}

/// Why an object stops existing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum End {
    AnimationOver,
    After(f32),
    Landed,
    Blocked,
    Struck,
    Hit,
}

/// An object that steers towards its target.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Homing {
    /// Comes back to whoever made it rather than seeking an enemy.
    pub to_me: bool,
    pub speed: f32,
    pub acceleration: f32,
    /// How often it looks for its target again, in milliseconds.
    pub check_ms: f32,
    /// Degrees a second it can turn; 0 is at once.
    pub turn: f32,
    /// Degrees to either side in which it notices its target.
    pub sight: f32,
    /// Degrees it starts off at.
    pub start: f32,
    /// Its picture turns with it.
    pub turns_picture: bool,
}

impl Object {
    /// Nothing about it ever changes, so whoever draws the map can draw it too.
    pub fn is_scenery(&self) -> bool {
        let acts = self.action.is_some() || self.last_action.is_some() || self.etc_actions.iter().any(Option::is_some);
        let touches = self.attack.is_some() || self.hp_max.is_some() || self.wear.is_some() || self.pass != Pass::All;
        !self.coded && !acts && !touches && self.ends.is_empty() && self.homing.is_none()
    }

    pub fn load(content: &Content, file: &str) -> Result<Self> {
        // Those that play what a creature does are made from its own file: see `add_performers`.
        let (file, s) = match file.split_once('#') {
            Some((file, skill)) => (file, crate::creature::performer(content, file, skill)?),
            None => (file, content.script(file)?),
        };
        let act = |f: String| content.exists(&f).then(|| Action::load(content, &f).ok().map(Arc::new)).flatten();
        let one = |tag: &str| path(&s, file, tag).and_then(act);
        let number = |tag: &str| s.f64(tag).map(|v| v as f32);
        let action = one("basic action");
        let ani = action.as_ref().and_then(|a| a.ani.clone());
        let width = s.numbers("width").unwrap_or_default();
        let effects = s.block("add object effect").unwrap_or_default();
        let effects = effects.windows(2).filter_map(|w| Some((resolve(file, w[0].as_str()?), w[1].as_i64()? as i32)));
        let sounds = s.block("sound category").unwrap_or_default();
        let sounds = sounds.windows(2).filter_map(|w| {
            let when = w[0].as_str()?.strip_prefix('[')?.strip_suffix(']')?;
            Some((when.to_owned(), w[1].as_str().filter(|t| !t.is_empty())?.to_owned()))
        });
        // Rocks of eight sizes are only in the texts of their file, by their whole paths.
        let (mut motions, files) = (paths(&s, file, "etc motion"), paths(&s, file, "string data"));
        let sizes = motions.is_empty() && files.iter().all(|f| f.as_ref().is_some_and(|f| f.ends_with(".ani")));
        if let (true, Some(words)) = (sizes, s.block("string data")) {
            motions = words.iter().filter_map(Token::as_str).map(|w| Some(crate::normalize_path(w.trim()))).collect();
        }
        let numbers: Vec<i32> = s.numbers("int data").unwrap_or_default().iter().map(|&n| n as i32).collect();
        let place = file.to_lowercase();
        let coded = place.contains("mapobject/") && !numbers.is_empty() && {
            let flower = place.ends_with("/darkflower.obj") || place.ends_with("/seagrass.obj");
            place.contains("/trap/") || flower
        };
        let (ends, becomes) = endings(s.block("object destroy condition").unwrap_or_default());
        Ok(Self {
            name: content.tag_text(&s, "name"),
            width: [0, 1].map(|i| width.get(i).copied().unwrap_or(0.0) as f32),
            floating_height: number("floating height").unwrap_or(0.0),
            layer: s.get("layer").and_then(|t| Layer::parse(t.first()?)).unwrap_or(Layer::Normal),
            pass: match s.get("pass type").and_then(|t| name(t.first()?)).as_deref() {
                Some("pass only float type") => Pass::Fliers,
                Some("do not pass" | "do no pass") => Pass::Nobody,
                Some("pass only red team") => Pass::Team(0),
                Some("pass only blue team") => Pass::Team(1),
                _ => Pass::All,
            },
            // Written in percent, unlike a gun's (code 004e9030).
            piercing: number("piercing power").unwrap_or(0.0) * 10.0,
            ani: ani.or_else(|| path(&s, file, "basic motion")),
            etc_anis: motions,
            action,
            etc_actions: paths(&s, file, "etc action").into_iter().map(|f| act(f?)).collect(),
            last_action: one("last action"),
            effects: effects.collect(),
            attack: path(&s, file, "attack info"),
            etc_attacks: paths(&s, file, "etc attack info"),
            team: match s.get("team").and_then(|t| t.first()) {
                Some(Token::Str(side)) if side.contains("enemy") => Some(100),
                Some(t) => t.as_i64().map(|t| t as i32),
                None => None,
            },
            hp_max: number("hp max").filter(|hp| *hp > 0.0),
            breakable: number("hp destroy") == Some(1.0),
            ends,
            becomes,
            homing: s.block("homing").and_then(homing),
            falls: number("under gravity") == Some(1.0),
            destroy_particle: path(&s, file, "destroy particle"),
            sounds: sounds.collect(),
            files,
            numbers,
            wear: Wear::read(&s, file),
            coded,
        })
    }
}

/// `[object destroy condition]` is written with tags in backticks.
fn endings(tokens: &[Token]) -> (Vec<End>, Vec<i32>) {
    let (mut ends, mut becomes) = (Vec::new(), Vec::new());
    for (i, token) in tokens.iter().enumerate() {
        let after = |n: usize| tokens.get(i + n).and_then(Token::as_f64);
        match name(token).or(if let Token::Tag(t) = token { Some(t.clone()) } else { None }).as_deref() {
            Some("on end of animation") => ends.push(End::AnimationOver),
            Some("time limite") => ends.push(End::After(after(1).unwrap_or(0.0) as f32)),
            Some("z pos equal zero") => ends.push(End::Landed),
            Some("vanish on move collision") => ends.push(End::Blocked),
            Some("on attack") => ends.push(End::Struck),
            Some("on damage") => ends.push(End::Hit),
            // How many, then which.
            Some("add object index" | "add object index on attack") => {
                becomes.extend(tokens[i + 1..].iter().skip(1).map_while(Token::as_i64).map(|n| n as i32));
            }
            _ => {}
        }
    }
    (ends, becomes)
}

fn homing(tokens: &[Token]) -> Option<Homing> {
    let s = Script { tokens: tokens.to_vec() };
    let number = |tag: &str| s.f64(tag).map(|v| v as f32);
    let speed = s.numbers("homing velocity").unwrap_or_default();
    (number("homing use") == Some(1.0)).then(|| Homing {
        to_me: s.get("homing follow").and_then(|t| name(t.first()?)).as_deref() == Some("me"),
        speed: speed.first().copied().unwrap_or(0.0) as f32,
        acceleration: speed.get(1).copied().unwrap_or(0.0) as f32,
        check_ms: number("homing check gap").unwrap_or(0.0),
        turn: number("max rotation").unwrap_or(0.0),
        sight: number("diff rotation").unwrap_or(180.0),
        start: number("init rotation").unwrap_or(0.0),
        turns_picture: number("sync animation rotation") == Some(1.0),
    })
}
