//! Player characters that the computer plays, which the original calls APCs (`aicharacter/`): who they are (`.aic`)
//! and the keys they press (`.key`). What they decide is in `.ai` trees like a monster's.

use crate::{
    Content, List, Node, TARGETING, Tree,
    cursor::{Cursor, Value},
    monster::{MindFiles, Minds},
    name, resolve,
};
use anyhow::{Context, Result, ensure};
use dfo_formats::{Script, Token, normalize_path};
use std::collections::BTreeMap;

/// `[additional character status]`, by the names equipment uses. The last ones are chances against status effects.
const MORE: [&str; 37] = [
    "hp max",
    "mp max",
    "physical attack",
    "physical defense",
    "magical attack",
    "magical defense",
    "inventory limit",
    "hp regen speed",
    "mp regen speed",
    "move speed",
    "attack speed",
    "cast speed",
    "hit recovery",
    "jump power",
    "weight",
    "stamina",
    "fire resistance",
    "water resistance",
    "dark resistance",
    "light resistance",
    "slow resistance",
    "freeze resistance",
    "poison resistance",
    "stun resistance",
    "curse resistance",
    "blind resistance",
    "lightning resistance",
    "stone resistance",
    "sleep resistance",
    "burn resistance",
    "weapon break resistance",
    "bleeding resistance",
    "piercing resistance",
    "stuck resistance",
    "confuse resistance",
    "hold resistance",
    "armor break resistance",
];

/// `[character status rate]`, which multiplies what the level gives.
const RATES: [&str; 16] = [
    "hp max",
    "mp max",
    "physical attack",
    "physical defense",
    "magical attack",
    "magical defense",
    "equipment physical attack",
    "equipment physical defense",
    "equipment magical attack",
    "equipment magical defense",
    "inventory limit",
    "hp regen speed",
    "mp regen speed",
    "move speed",
    "attack speed",
    "cast speed",
];

/// States of a target that `[targeting bonus]` can favor, by the numbers `.ai` scripts use.
const STATES: [&str; 15] = [
    "stand",
    "sit",
    "sit forever",
    "damage",
    "down",
    "die",
    "jump",
    "jump attack",
    "attack",
    "hold",
    "throw",
    "dash",
    "dash attack",
    "get item",
    "buff",
];

/// When a fighter may say something.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cue {
    Appear,
    Disappear,
    Stand,
    /// When it is struck.
    Hurt,
    Die,
    /// When it strikes someone while playing this key script, or any.
    Strike(Option<u8>),
    /// When it begins this key script.
    Keys(Option<u8>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub cue: Cue,
    pub text: String,
    /// In percent.
    pub chance: f32,
}

/// A script of keys and how it is called.
#[derive(Debug, Clone)]
pub struct Keys {
    pub name: String,
    pub steps: Vec<KeyStep>,
    /// How long it has to rest, if `[key cooltime]` says so.
    pub rest_ms: f32,
}

#[derive(Debug, Clone, Default)]
pub struct Fighter {
    pub name: String,
    pub job: i32,
    pub grow_type: usize,
    pub second_growth: u32,
    pub level: u32,
    pub rarity: String,
    /// What it has beyond its level and gear.
    pub more: Vec<(&'static str, f64)>,
    pub rates: Vec<(&'static str, f64)>,
    /// How much of a player's damage it does.
    pub damage: f32,
    /// Skill and level on the keys a, s, d, f, g and h; 0 for an empty one.
    pub quick: Vec<(u16, u8)>,
    pub skills: Vec<(u16, u8)>,
    /// Item and how many on the keys 1 to 6.
    pub items: Vec<(i32, u32)>,
    /// Item and reinforcement.
    pub worn: Vec<(i32, u8)>,
    pub think_ms: f32,
    pub move_ms: f32,
    pub keep_distance: f32,
    pub keep_range: [f32; 4],
    pub sight: f32,
    pub targeting: [f32; TARGETING.len()],
    /// More for a target in one of these states (as `.ai` scripts number them), and for each of these status effects.
    pub favored_states: (f32, Vec<u8>),
    pub favored_statuses: (f32, Vec<String>),
    /// One for all, or one for each difficulty.
    minds: Vec<MindFiles>,
    pub keys: Vec<Keys>,
    pub lines: Vec<Line>,
    /// How much of a skill's own cooldown there is.
    pub cooldowns: Vec<(u16, f32)>,
    /// Which level some skills have while it is itself between two levels: skill, its level, from, to.
    pub levels: Vec<[u32; 4]>,
    /// Objects that its skills do not leave behind.
    pub withholds: Vec<i32>,
    /// Others it always counts as its party, by their number there.
    pub party: Vec<(i32, i32)>,
    /// What it leaves in a tower: item, and its chance out of 10000.
    pub drops: Vec<(i32, u32)>,
    /// Percent of the shots at it that it does something about.
    pub wary: f32,
    /// Its gear is as good as if it had been made for its level.
    pub gear_grows: bool,
    /// How much it counts for when a tower's floor is filled at random; 0 for those who never are.
    pub points: u32,
}

/// One of the keys, or a direction.
#[derive(Debug, Clone, PartialEq)]
pub enum Key {
    Nothing,
    Attack,
    Jump,
    Skill,
    Buff,
    /// a, s, d, f, g or h.
    Quick(u8),
    /// 1 to 6.
    Item(u8),
    Up,
    Down,
    Left,
    Right,
    /// The way it faces.
    Forward,
    Backward,
    /// Towards the target or away from it, sideways and in depth.
    Target { away: bool, x: bool, y: bool },
    /// Ordinary attacks, one after the other.
    Combo(u8),
    /// A skill by its number, which no key has to stand for.
    Direct(u16),
}

/// What has to happen before the next key.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Until {
    Time(f32),
    Now,
    /// So many in so many; else the script ends.
    Chance(f32, f32),
    /// The target is this far away or farther.
    Far(f32),
    Near(f32),
    /// It is this high or higher.
    High(f32),
    Frame(u32),
}

#[derive(Debug, Clone, PartialEq)]
pub enum KeyStep {
    /// Hold a key down for so long. `checks`: only if nobody has interrupted it.
    Press { key: Key, ms: f32, until: Until, checks: bool },
    /// Something, or a monster, turns up.
    Make { monster: bool, index: i32, level: i32, pos: [Value; 3], from_me: bool, turned: bool, particle: Option<String> },
    /// One of these, by weight.
    Choose(Vec<(f32, Vec<KeyStep>)>),
    Repeat(u32, Vec<KeyStep>),
    Exit,
}

fn key(name: &str, n: f32) -> Option<Key> {
    let name = name.trim().to_lowercase();
    if let Some(skill) = name.strip_prefix("skill:") {
        return skill.trim().parse().ok().map(Key::Direct);
    }
    let quick = |c| "asdfgh".find(c).map(|i| Key::Quick(i as u8));
    Some(match name.as_str() {
        "" => Key::Nothing,
        "x" => Key::Attack,
        "c" => Key::Jump,
        "z" => Key::Skill,
        "space" => Key::Buff,
        "up" => Key::Up,
        "down" => Key::Down,
        "left" => Key::Left,
        "right" => Key::Right,
        "current direction" | "current direction x" => Key::Forward,
        "opposite direction" | "opposite direction x" => Key::Backward,
        "combo attack" => Key::Combo(n.clamp(1.0, 20.0) as u8),
        "1" | "2" | "3" | "4" | "5" | "6" => Key::Item(name.as_bytes()[0] - b'1'),
        _ if name.len() == 1 => return quick(name.chars().next()?),
        _ => {
            let (way, axis) = match name.strip_suffix(" x").or(name.strip_suffix(" y")) {
                Some(way) => (way, name.as_bytes().last().copied()),
                None => (name.as_str(), None),
            };
            let away = match way {
                "target current direction" => false,
                "target opposite direction" => true,
                _ => return None,
            };
            Key::Target { away, x: axis != Some(b'y'), y: axis != Some(b'x') }
        }
    })
}

fn until(c: &mut Cursor) -> Until {
    let Some(how) = c.take_str() else { return Until::Now };
    let n = c.take_number().unwrap_or(0.0);
    match how.trim() {
        "time" => Until::Time(n),
        "random" => Until::Chance(n, c.take_number().unwrap_or(100.0)),
        "enemy distance" if n < 0.0 => Until::Near(-n),
        "enemy distance" => Until::Far(n),
        "my zheight" => Until::High(n),
        "animation frame" => Until::Frame(n.max(0.0) as u32),
        _ => Until::Now,
    }
}

/// Everything until the end of the block, each unknown key added to `unknown`.
fn steps(c: &mut Cursor, content: &Content, file: &str, depth: usize, unknown: &mut Vec<String>) -> Result<Vec<KeyStep>> {
    ensure!(depth < 12, "{file} imports itself");
    let mut out = Vec::new();
    while let Some(token) = c.next() {
        let Token::Tag(tag) = token else { continue };
        match tag.as_str() {
            "input" => {
                let checks = c.take_tag("state check");
                let Some(name) = c.take_str() else { continue };
                let n = c.take_number().unwrap_or(0.0);
                let key = key(name, n).unwrap_or_else(|| {
                    unknown.push(name.to_owned());
                    Key::Nothing
                });
                // How long a combo is held says how many blows it has.
                let ms = if matches!(key, Key::Combo(_)) { 0.0 } else { n };
                out.push(KeyStep::Press { key, ms, until: until(c), checks });
            }
            "loop start" => {
                let times = c.int().clamp(0, 1000) as u32;
                let end = c.rest.iter().position(|t| matches!(t, Token::Tag(t) if t == "loop end"));
                let (body, rest) = c.rest.split_at(end.unwrap_or(c.rest.len()));
                c.rest = rest;
                out.push(KeyStep::Repeat(times, steps(&mut Cursor::new(body), content, file, depth, unknown)?));
            }
            "switch" => {
                let body = c.block("switch");
                let is_head = |t: &Token| matches!(t, Token::Tag(t) if t == "percent");
                let heads: Vec<usize> = (0..body.rest.len()).filter(|&i| is_head(&body.rest[i])).collect();
                let mut ways = Vec::new();
                for (i, &head) in heads.iter().enumerate() {
                    let end = heads.get(i + 1).copied().unwrap_or(body.rest.len());
                    let mut part = Cursor::new(&body.rest[head + 1..end]);
                    let weight = part.take_number().unwrap_or(0.0);
                    ways.push((weight, steps(&mut part, content, file, depth, unknown)?));
                }
                out.push(KeyStep::Choose(ways));
            }
            "exit" => out.push(KeyStep::Exit),
            "import key" => {
                let wanted = c.take_str().unwrap_or_default();
                match find(content, wanted, file, "") {
                    Some(other) => out.extend(read_keys(content, &other, depth + 1, unknown)?),
                    None => unknown.push(format!("missing {wanted}")),
                }
            }
            "create passiveobject" | "summon monster" => {
                let body = Script::of(c.block(tag).rest);
                let has = |tag: &str| body.get(tag).is_some();
                let pos = body.tokens.iter().position(|t| matches!(t, Token::Tag(t) if t == "pos"));
                let pos = pos.map_or_else(Default::default, |at| Cursor::new(&body.tokens[at + 1..]).values());
                out.push(KeyStep::Make {
                    monster: tag == "summon monster",
                    index: body.i64("index").unwrap_or(0) as i32,
                    level: body.i64("level").unwrap_or(0) as i32,
                    pos,
                    from_me: has("use my basepos"),
                    turned: has("use my direction"),
                    particle: body.str("particle filename").and_then(|f| {
                        // Next to the `.aic`, whose folder is above that of the keys.
                        let above = resolve(file, "../");
                        [resolve(&format!("{above}/x"), f), resolve(file, f)].into_iter().find(|f| content.exists(f))
                    }),
                });
            }
            _ => {}
        }
    }
    Ok(out)
}

fn read_keys(content: &Content, file: &str, depth: usize, unknown: &mut Vec<String>) -> Result<Vec<KeyStep>> {
    let script = content.script(file)?;
    steps(&mut Cursor::new(&script.tokens), content, file, depth, unknown)
}

/// A file that is named with its whole path, or just by its name in a folder next to the script.
fn find(content: &Content, wanted: &str, from: &str, folder: &str) -> Option<String> {
    let whole = normalize_path(wanted.trim());
    let near = |folder: &str| resolve(from, &format!("{folder}{wanted}"));
    [near(folder), whole, near("")].into_iter().find(|f| f.contains('.') && content.exists(f))
}

/// Names without the `.key` are what the scripts call them by; else it is the file's own.
fn key_files(tokens: &[Token]) -> Vec<(String, String)> {
    let mut named: Option<&str> = None;
    let mut files = Vec::new();
    for text in tokens.iter().filter_map(Token::as_str) {
        if !text.trim().to_lowercase().ends_with(".key") {
            named = Some(text);
            continue;
        }
        let file = text.trim().replace('\\', "/");
        let stem = file.rsplit('/').next().unwrap_or(&file);
        let name = named.take().filter(|n| !n.trim().is_empty()).unwrap_or(&stem[..stem.len() - 4]);
        files.push((name.trim().to_lowercase(), text.to_owned()));
    }
    files
}

fn minds(content: &Content, s: &Script, file: &str) -> Vec<MindFiles> {
    let four = |tokens: &[Token]| {
        let mut files = tokens.iter().filter_map(Token::as_str).map(|f| find(content, f, file, "ai/"));
        let mut next = || files.next().flatten();
        MindFiles { event: next(), destination: next(), action: next(), movement: next() }
    };
    let Some(all) = s.block("ai pattern") else { return Vec::new() };
    let all = Script::of(all);
    let by_difficulty = ["normal", "expert", "master", "king"].map(|d| all.block(d).map(four));
    match by_difficulty {
        [Some(a), Some(b), Some(c), Some(d)] => vec![a, b, c, d],
        _ => vec![four(&all.tokens)],
    }
}

/// The part after a number: `` 0 `[stand]` `[dash]` 0 ``.
fn favored(c: &mut Cursor) -> (f32, Vec<String>) {
    let bonus = c.take_number().unwrap_or(0.0);
    let mut names = Vec::new();
    while let Some(token) = c.rest.first().filter(|t| t.as_str().is_some()) {
        names.extend(name(token));
        c.next();
    }
    c.take_number();
    (bonus, names)
}

impl Fighter {
    pub fn load(content: &Content, file: &str) -> Result<Self> {
        let s = content.script(file)?;
        let whole = |tag: &str| s.block(tag).or_else(|| s.get(tag)).unwrap_or_default();
        let numbers = |tag: &str| whole(tag).iter().filter_map(Token::as_f64).collect::<Vec<_>>();
        let pairs = |tag: &str| numbers(tag).chunks_exact(2).map(|p| (p[0], p[1])).collect::<Vec<_>>();
        let info = whole("minimum info");
        let about = |i: usize| info.get(i).and_then(Token::as_i64);
        let named = |names: &[&'static str], tag: &str, nothing: f64| {
            let pairs = names.iter().copied().zip(numbers(tag));
            pairs.filter(|(_, n)| *n != nothing).collect::<Vec<_>>()
        };
        let skills = |tag: &str| {
            let level = |n: f64| n.clamp(0.0, 255.0) as u8;
            pairs(tag).into_iter().map(|(skill, n)| (skill.max(0.0) as u16, level(n))).collect::<Vec<_>>()
        };

        let mut bonus = Cursor::new(whole("targeting bonus"));
        let mut targeting = [0.0; TARGETING.len()];
        targeting[..20].iter_mut().for_each(|t| *t = bonus.take_number().unwrap_or(0.0));
        let (states, statuses) = (favored(&mut bonus), favored(&mut bonus));
        let state = |n: &String| STATES.iter().position(|s| s == n).map(|i| i as u8);

        let rests = whole("key cooltime");
        let rests: BTreeMap<String, f32> = rests
            .chunks_exact(2)
            .filter_map(|p| Some((p[0].as_str()?.trim().to_lowercase(), p[1].as_f64()? as f32)))
            .collect();
        let mut unknown = Vec::new();
        let mut keys = Vec::new();
        for (name, wanted) in key_files(whole("key stream")) {
            // A script that was never shipped still has its number.
            let steps = match find(content, &wanted, file, "key/") {
                Some(file) => read_keys(content, &file, 0, &mut unknown)?,
                None => Vec::new(),
            };
            let rest_ms = rests.get(&name).copied().unwrap_or(0.0);
            keys.push(Keys { name, steps, rest_ms });
        }
        if !unknown.is_empty() {
            eprintln!("{file}: {unknown:?}");
        }

        let range = s.numbers("keep range distance with target").unwrap_or_default();
        Ok(Self {
            name: info.first().and_then(|t| content.display(t)).unwrap_or_default(),
            job: about(1).with_context(|| format!("{file} has no class"))? as i32,
            grow_type: about(2).unwrap_or(0).max(0) as usize,
            second_growth: about(3).unwrap_or(0).max(0) as u32,
            level: about(5).unwrap_or(1).max(1) as u32,
            rarity: s.str("rarity").unwrap_or_default().to_owned(),
            more: named(&MORE, "additional character status", 0.0),
            rates: named(&RATES, "character status rate", 1.0),
            damage: s.f64("attack damage rate").unwrap_or(1.0) as f32,
            quick: skills("quick skill"),
            skills: skills("skill"),
            items: pairs("quick item").into_iter().map(|(item, n)| (item as i32, n.max(0.0) as u32)).collect(),
            worn: numbers("equipment").chunks_exact(3).map(|e| (e[0] as i32, e[2].clamp(0.0, 31.0) as u8)).collect(),
            think_ms: s.f64("think term").unwrap_or(500.0) as f32,
            move_ms: s.f64("destination change term").unwrap_or(500.0) as f32,
            keep_distance: s.f64("keep distance with target").unwrap_or(100.0) as f32,
            keep_range: std::array::from_fn(|i| range.get(i).copied().unwrap_or(0.0) as f32),
            sight: s.f64("vision").unwrap_or(1000.0) as f32,
            targeting,
            favored_states: (states.0, states.1.iter().filter_map(state).collect()),
            favored_statuses: statuses,
            minds: minds(content, &s, file),
            keys,
            lines: lines(content, &s),
            cooldowns: pairs("skill correction").into_iter().map(|(skill, n)| (skill as u16, n as f32)).collect(),
            levels: numbers("custom skill level").chunks_exact(4).map(|n| [0, 1, 2, 3].map(|i| n[i].max(0.0) as u32)).collect(),
            withholds: numbers("limit passiveobject").into_iter().map(|n| n as i32).collect(),
            party: pairs("party member").into_iter().map(|(n, who)| (n as i32, who as i32)).collect(),
            wary: s.f64("far attack reaction rate").unwrap_or(0.0) as f32,
            gear_grows: s.i64("add equipment status from level") == Some(1),
            points: s.i64("appearance point").unwrap_or(0).max(0) as u32,
            drops: pairs("death tower item").into_iter().map(|(item, n)| (item as i32, n.max(0.0) as u32)).collect(),
        })
    }

    /// Its decisions on a difficulty from 0 to 3.
    pub fn minds(&self, content: &Content, difficulty: usize) -> Result<Minds> {
        let files = self.minds.get(difficulty).or(self.minds.last());
        let mut minds = files.map_or_else(|| Ok(Minds::default()), |files| files.load(content))?;
        // From here on every script has its number.
        self.number(&mut minds.event.nodes);
        self.number(&mut minds.action.nodes);
        Ok(minds)
    }

    fn number(&self, nodes: &mut [Node]) {
        for node in nodes {
            match node {
                Node::Keys(name) => *node = Node::Answer(self.keys_named(name).map_or(-1.0, |n| n as f32)),
                Node::Ask { yes, no, after, .. } => [yes, no, after].into_iter().for_each(|n| self.number(n)),
                Node::Answer(_) => {}
            }
        }
    }

    /// The key script a tree's answer stands for.
    pub fn keys_named(&self, name: &str) -> Option<usize> {
        let name = name.trim().to_lowercase();
        self.keys.iter().position(|k| k.name == name).or_else(|| name.parse().ok().filter(|n| *n < self.keys.len()))
    }
}

fn lines(content: &Content, s: &Script) -> Vec<Line> {
    let Some(all) = s.block("speech on situation") else { return Vec::new() };
    let all = Script::of(all);
    let mut lines = Vec::new();
    let is_head = |t: &Token| matches!(t, Token::Tag(_));
    for at in (0..all.tokens.len()).filter(|&i| is_head(&all.tokens[i])) {
        let (Token::Tag(tag), rest) = (&all.tokens[at], &all.tokens[at + 1..]) else { continue };
        let values = &rest[..rest.iter().position(is_head).unwrap_or(rest.len())];
        let Some(text) = values.first().and_then(|t| content.display(t)).filter(|t| !t.trim().is_empty()) else {
            continue;
        };
        let n = |i: usize| values.get(i).and_then(Token::as_f64);
        let script = n(2).map(|n| n.clamp(0.0, 255.0) as u8);
        let cue = match tag.as_str() {
            "on appear" => Cue::Appear,
            "on disappear" => Cue::Disappear,
            "on stand" => Cue::Stand,
            "on damage" => Cue::Hurt,
            "on die" => Cue::Die,
            "on attack" => Cue::Strike(script),
            "on key" => Cue::Keys(script),
            _ => continue,
        };
        lines.push(Line { cue, text, chance: n(1).unwrap_or(100.0) as f32 });
    }
    lines
}

/// All of them by number.
pub fn fighter_list(content: &Content) -> Result<List> {
    content.list("aicharacter/aicharacter.usa.lst")
}

/// Questions of its trees that nobody here can answer, for tests.
pub fn unanswered(minds: &Minds) -> Vec<String> {
    let all: [&Tree; 4] = [&minds.event, &minds.destination, &minds.action, &minds.movement];
    all.into_iter().flat_map(|t| t.unknown.iter().cloned()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_have_the_names_of_the_original() {
        assert_eq!(key("skill:88", 80.0), Some(Key::Direct(88)));
        assert_eq!(key("g", 30.0), Some(Key::Quick(4)));
        assert_eq!(key("3", 30.0), Some(Key::Item(2)));
        assert_eq!(key("combo attack", 4.0), Some(Key::Combo(4)));
        assert_eq!(key("target opposite direction x", 4.0), Some(Key::Target { away: true, x: true, y: false }));
        assert_eq!(key("current direction", 4.0), Some(Key::Forward));
        assert_eq!(key("what is this", 4.0), None);
    }

    #[test]
    fn key_scripts_are_named_by_file_unless_told_otherwise() {
        let s = Script::parse("`` `a.key` `lowkick` `f.key` `AICharacter/x/key/h.key`");
        let names: Vec<_> = key_files(&s.tokens).into_iter().map(|(name, _)| name).collect();
        assert_eq!(names, ["a", "lowkick", "h"]);
    }
}
