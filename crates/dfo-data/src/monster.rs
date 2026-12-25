use crate::{Action, Content, Tree, character::motion_name, path, paths};
use anyhow::Result;
use dfo_formats::{Script, Token, normalize_path};
use std::{collections::BTreeMap, sync::Arc};

/// A value at the monster's lowest and highest level.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Range(pub f64, pub f64);

/// What a monster can look for in a target. `[targeting bonus]` lists a number
/// for each up to `height`; older files have tags such as `[targeting nearest]`.
pub const TARGETING: [&str; 22] = [
    "nearest",
    "attacker",
    "most damage",
    "melee attacker",
    "ranged attacker",
    "low physical attack",
    "high physical attack",
    "low physical defense",
    "high physical defense",
    "low magical attack",
    "high magical attack",
    "low magical defense",
    "high magical defense",
    "low hp",
    "high hp",
    "near x",
    "near y",
    "grabable",
    "superarmor",
    "height",
    "low level",
    "high level",
];

/// Whether a moving monster looks at its target, where it goes, or away.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Looks {
    #[default]
    Target,
    Ahead,
    Away,
}

#[derive(Debug, Clone)]
pub struct Monster {
    pub name: String,
    pub width: [f32; 2],
    pub floating_height: f32,
    /// How it falls apart: 0 to show it at all, which pieces (0 for none), and
    /// what is left out: 1 pieces, 2 blood, 4 smoke, 8 the flash.
    pub die_effect: [i32; 3],
    /// Its portrait: picture file and frame.
    pub face: Option<(String, u32)>,
    pub level: [u32; 2],
    pub categories: Vec<String>,
    /// `[ability table]`: which table of strength by level it follows, 1 for the summoned.
    pub ability_table: usize,
    /// `[summon skill status up rate]`: percent more of each of the ten values of that table per level of the skill.
    pub skill_rise: [f32; 10],
    /// `[ability category]`: stat, add (`+`) or multiply (`*`), percent.
    pub abilities: Vec<(String, char, f64)>,
    pub stats: BTreeMap<String, Range>,
    pub attack_delay: f64,
    pub sight: f64,
    pub warlike: f64,
    /// How much each thing about a target counts, in the order of `TARGETING`.
    pub targeting: [f32; TARGETING.len()],
    /// Item, and its chance out of 10000.
    pub drops: Vec<(i32, i32)>,
    /// The same for champions.
    pub champion_drops: Vec<(i32, i32)>,
    /// Drops with a chance for each difficulty.
    pub lone_drops: Vec<(i32, [i32; 4])>,
    /// `[attack kind]` rows, one per attack motion.
    pub attack_kinds: Vec<Vec<f64>>,
    pub superarmor_on_attack: bool,
    /// `.act` scripts, by the same names and places as the motions they play.
    pub actions: BTreeMap<String, Arc<Action>>,
    pub attack_actions: Vec<Option<Arc<Action>>>,
    pub etc_actions: Vec<Option<Arc<Action>>>,
    /// Milliseconds before each attack can be used again.
    pub cooldowns: Vec<f32>,
    /// Decision trees for each difficulty, or the same for all.
    pub minds: Vec<MindFiles>,
    /// How often it picks an attack, and how often it picks where to go, in ms.
    pub think_ms: f32,
    pub move_think_ms: f32,
    pub keep_distance: f32,
    /// Where to stay around the target, sideways and in depth, then how much that varies.
    pub keep_range: [f32; 4],
    pub turns_to_target: bool,
    pub looks: Looks,
    /// Percent chance to follow the attack plan and the movement plan, and how
    /// often the latter is rolled, in ms.
    pub intelligence: Option<[f32; 3]>,
    /// Frames of `down`: rising, falling, bouncing up, falling again, on the ground.
    pub lie_frames: Option<[usize; 5]>,
    pub throws: Vec<Throw>,
    pub leaps: Vec<Leap>,
    /// When it speaks (`on attack`…), what it says, and for attacks which one.
    pub lines: Vec<(String, String, i32)>,
    pub motions: BTreeMap<String, String>,
    pub attack_motions: Vec<Option<String>>,
    pub etc_motions: Vec<Option<String>>,
    pub attacks: Vec<Option<String>>,
    pub etc_attacks: Vec<Option<String>>,
    /// `[int data]`, which only code gives a meaning.
    pub numbers: Vec<i32>,
    /// Pieces of its picture, with the numbers that fill the holes in the names of their images.
    pub equipment: Vec<(String, Vec<u32>)>,
}

/// Files of the trees that answer what to do after an event, where to go,
/// which attack to use and whether to walk or run.
#[derive(Debug, Clone, Default)]
pub struct MindFiles {
    pub event: Option<String>,
    pub destination: Option<String>,
    pub action: Option<String>,
    pub movement: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct Minds {
    pub event: Tree,
    pub destination: Tree,
    pub action: Tree,
    pub movement: Tree,
}

impl MindFiles {
    pub fn load(&self, content: &Content) -> Result<Minds> {
        let tree = |file: &Option<String>| match file.as_ref().filter(|f| content.exists(f)) {
            Some(file) => Tree::load(content, file),
            None => Ok(Tree::default()),
        };
        Ok(Minds {
            event: tree(&self.event)?,
            destination: tree(&self.destination)?,
            action: tree(&self.action)?,
            movement: tree(&self.movement)?,
        })
    }
}

/// An attack of an older monster that throws something.
#[derive(Debug, Clone, PartialEq)]
pub struct Throw {
    pub attack: usize,
    pub particles: Vec<String>,
    /// Throw the object itself rather than a particle file that makes it.
    pub direct: bool,
    pub object: i32,
    pub power: i32,
    pub frame: usize,
    pub pos: [f32; 3],
    pub count: u32,
    pub sound: Option<String>,
}

/// An attack of an older monster that jumps at its target.
#[derive(Debug, Clone, PartialEq)]
pub struct Leap {
    pub attack: usize,
    pub frames: [usize; 2],
    pub height: f32,
    pub speed: f32,
    /// Farthest it goes sideways and in depth.
    pub limit: [f32; 2],
}

/// What a monster wears whose own file doesn't say: `remake/monster/gear.etc` lists monsters, then their gear.
fn worn_by(content: &Content, file: &str) -> Vec<(String, Vec<u32>)> {
    let script = content.script("remake/monster/gear.etc").unwrap_or_default();
    let mut out: Vec<(String, Vec<u32>)> = Vec::new();
    let (mut mine, mut listing) = (false, false);
    for token in script.block("gear").unwrap_or_default() {
        match (token.as_str(), token.as_i64()) {
            (Some(name), _) if name.ends_with(".mob") => {
                // After the gear of others comes the next group.
                mine = (mine && listing) || name.eq_ignore_ascii_case(file);
                listing = true;
            }
            (Some(name), _) => {
                listing = false;
                if mine {
                    out.push((normalize_path(name), Vec::new()));
                }
            }
            (None, Some(n)) if mine => {
                if let Some((_, numbers)) = out.last_mut() {
                    numbers.push(n as u32);
                }
            }
            _ => {}
        }
    }
    out
}

/// These sections name their values with strings rather than tags.
fn named<'a>(block: &'a [Token], key: &str) -> &'a [Token] {
    let is = |t: &Token| t.as_str().is_some_and(|s| s.trim().trim_matches(['[', ']']) == key);
    block.iter().position(is).map_or(&[], |at| &block[at + 1..])
}

fn named_number(block: &[Token], key: &str) -> f32 {
    named(block, key).first().and_then(Token::as_f64).unwrap_or(0.0) as f32
}

fn throw(block: &[Token], file: &str) -> Throw {
    let n = |key: &str| named_number(block, key);
    let files = named(block, "passive object filename").iter().map_while(Token::as_str);
    let files = files.take_while(|f| !f.trim_start().starts_with('['));
    let sound = named(block, "throw sound").first().and_then(Token::as_str);
    Throw {
        attack: n("attack index") as usize,
        particles: files.filter(|f| !f.trim().is_empty()).map(|f| crate::resolve(file, f)).collect(),
        direct: n("object type") == 0.0,
        object: n("passive object index") as i32,
        power: n("power") as i32,
        frame: n("throw frame") as usize,
        pos: ["x", "y", "z"].map(|axis| n(&format!("passive object start {axis} cood"))),
        count: n("attack number").max(1.0) as u32,
        sound: sound.filter(|s| !s.is_empty()).map(str::to_owned),
    }
}

fn leap(block: &[Token]) -> Leap {
    let n = |key: &str| named_number(block, key);
    Leap {
        attack: n("attack index") as usize,
        frames: [n("start frame index") as usize, n("end frame index") as usize],
        height: n("jump height"),
        speed: n("jump speed"),
        limit: [n("limited x cood"), n("limited y cood")],
    }
}

/// `waiting action` plays what `waiting motion` would.
fn action_name(tag: &str) -> Option<String> {
    let (before, after) = tag.split_once(" action")?;
    let own = matches!(before, "attack" | "etc" | "ready" | "proc" | "come in" | "superarmor on");
    (!own).then(|| if before == "last" { "die".to_owned() } else { format!("{before}{after}") })
}

fn mind_files(s: &Script, file: &str) -> Vec<MindFiles> {
    let Some(block) = s.block("ai pattern").or_else(|| s.get("ai pattern")) else { return Vec::new() };
    let files = |tokens: &[Token]| {
        let mut all = tokens.iter().filter_map(Token::as_str).map(|f| Some(crate::resolve(file, f)));
        let mut next = || all.next().flatten();
        MindFiles { event: next(), destination: next(), action: next(), movement: next() }
    };
    let inner = Script { tokens: block.to_vec() };
    let by_difficulty = ["normal", "expert", "master", "king"].map(|d| inner.get(d).map(files));
    if by_difficulty.iter().all(Option::is_none) {
        return vec![files(block)];
    }
    // One shipped file forgot to open `[normal]`; its files come first.
    by_difficulty.into_iter().map(|m| m.unwrap_or_else(|| files(block))).collect()
}

/// Split a block's numbers into the rows they were written as. The archive
/// keeps no line breaks in the token stream, so this works on the raw text.
fn rows(text: &str, tag: &str) -> Vec<Vec<f64>> {
    let lower = text.to_lowercase();
    let (open, close) = (format!("[{tag}]"), format!("[/{tag}]"));
    let Some(start) = lower.find(&open).map(|i| i + open.len()) else { return Vec::new() };
    let end = lower[start..].find(&close).map_or(lower.len(), |i| start + i);
    lower[start..end]
        .lines()
        .map(|line| line.split("//").next().unwrap_or("").split_whitespace().filter_map(|n| n.parse().ok()).collect())
        .filter(|row: &Vec<f64>| !row.is_empty())
        .collect()
}

impl Monster {
    pub fn load(content: &Content, file: &str) -> Result<Self> {
        let text = content.text(file)?;
        let s = dfo_formats::Script::parse(&text);
        let pair = |tag: &str| s.numbers(tag).filter(|v| !v.is_empty()).map(|v| [v[0], *v.get(1).unwrap_or(&v[0])]);
        // A few files name scripts that were never shipped.
        let act = |f: String| content.exists(&f).then(|| Action::load(content, &f).ok().map(Arc::new)).flatten();
        let (mut stats, mut motions, mut targeting) = (BTreeMap::new(), BTreeMap::new(), [0.0; TARGETING.len()]);
        for (value, bonus) in targeting.iter_mut().zip(s.numbers("targeting bonus").unwrap_or_default()).take(20) {
            *value = bonus as f32;
        }
        let mut actions = BTreeMap::<String, Arc<Action>>::new();
        for (i, token) in s.tokens.iter().enumerate() {
            let Token::Tag(tag) = token else { continue };
            if let Some(name) = action_name(tag) {
                actions.extend(path(&s, file, tag).and_then(act).map(|a| (name, a)));
            } else if let Some(how) = tag.strip_prefix("targeting ") {
                let at = TARGETING.iter().position(|t| *t == how);
                if let (Some(at), Some(on)) = (at, s.f64(tag).filter(|v| *v > 0.0)) {
                    targeting[at] = on as f32 * 100.0;
                }
            } else if let Some(name) = motion_name(tag) {
                motions.extend(path(&s, file, tag).map(|p| (name, p)));
            } else if let [Some(low), Some(high)] = [1, 2].map(|n| s.tokens.get(i + n).and_then(Token::as_f64)) {
                // Two plain numbers: a stat that scales with level.
                if !matches!(tag.as_str(), "level" | "width" | "item" | "attack kind" | "die effect") {
                    stats.entry(tag.clone()).or_insert(Range(low, high));
                }
            }
        }
        let acts = |tag: &str| paths(&s, file, tag).into_iter().map(|f| act(f?)).collect::<Vec<_>>();
        let mut attack_actions = acts("attack action");
        attack_actions.extend(acts("action list"));
        let etc_actions = acts("etc action");
        // An action plays its own animation in place of the motion.
        motions.extend(actions.iter().filter_map(|(name, a)| Some((name.clone(), a.ani.clone()?))));
        let over = |mut motions: Vec<Option<String>>, actions: &[Option<Arc<Action>>]| {
            motions.resize(motions.len().max(actions.len()), None);
            for (motion, action) in motions.iter_mut().zip(actions) {
                *motion = action.as_ref().and_then(|a| a.ani.clone()).or(motion.take());
            }
            motions
        };
        let attack_motions = over(paths(&s, file, "attack motion"), &attack_actions);
        let etc_motions = over(paths(&s, file, "etc motion"), &etc_actions);
        let mut attacks = paths(&s, file, "attack info");
        attacks.resize(attacks.len().max(attack_actions.len()), None);
        for (attack, action) in attacks.iter_mut().zip(&attack_actions) {
            *attack = action.as_ref().and_then(|a| a.attack.clone()).or(attack.take());
        }
        fn numbers_of<const N: usize>(s: &Script, tag: &str) -> [f32; N] {
            let all = s.numbers(tag).unwrap_or_default();
            std::array::from_fn(|i| all.get(i).copied().unwrap_or(0.0) as f32)
        }
        let mut lines = Vec::new();
        for w in s.block("speech on situation").unwrap_or_default().windows(3) {
            if let (Some(when), Some(line)) = (crate::name(&w[0]).filter(|n| n.starts_with("on ")), content.display(&w[1])) {
                lines.push((when, line, w[2].as_i64().unwrap_or(0) as i32));
            }
        }
        let abilities = s.block("ability category").unwrap_or_default().windows(3).filter_map(|w| {
            let op = w[1].as_str()?.chars().next().filter(|c| matches!(c, '+' | '*'))?;
            let stat = w[0].as_str()?.trim_matches(['[', ']']).replace('_', " ").to_lowercase();
            Some((stat, op, w[2].as_f64()?))
        });
        let whole = |tag: &str| -> Vec<i32> {
            s.block(tag).unwrap_or_default().iter().filter_map(|t| Some(t.as_i64()? as i32)).collect()
        };
        let drops = |tag: &str| whole(tag).chunks_exact(2).map(|p| (p[0], p[1])).collect();
        // The Exodus Golem's list opens twice and never closes.
        let equipment = s.block("equipment").or_else(|| s.get("equipment")).unwrap_or_default();
        let equipment: Vec<_> = equipment.iter().filter_map(Token::as_str).collect();
        let equipment = match equipment.is_empty() {
            true => worn_by(content, file),
            false => equipment.into_iter().map(|e| (normalize_path(e), Vec::new())).collect(),
        };
        Ok(Self {
            name: content.tag_text(&s, "name"),
            width: pair("width").unwrap_or([40.0, 10.0]).map(|v| v as f32),
            floating_height: s.f64("floating height").unwrap_or(0.0) as f32,
            die_effect: {
                let parts = s.numbers("die effect").unwrap_or_default();
                std::array::from_fn(|i| parts.get(i).map_or(0, |&n| n as i32))
            },
            face: s.get("face image").and_then(|t| {
                let file = t.first()?.as_str().filter(|f| !f.is_empty())?;
                Some((dfo_formats::normalize_path(file), t.get(1)?.as_i64()? as u32))
            }),
            level: pair("level").unwrap_or([1.0, 1.0]).map(|v| v as u32),
            categories: s.block("category").unwrap_or_default().iter().filter_map(crate::name).collect(),
            ability_table: s.f64("ability table").unwrap_or(0.0) as usize,
            skill_rise: numbers_of(&s, "summon skill status up rate"),
            abilities: abilities.collect(),
            stats,
            attack_delay: s.f64("attack delay").unwrap_or(0.0),
            sight: s.f64("sight").or(s.f64("vision")).unwrap_or(0.0),
            // Some fifty with scripts for minds do not say, bosses among them. Then their scripts alone decide.
            warlike: s.f64("warlike").unwrap_or(if s.get("ai pattern").is_some() { 100.0 } else { 0.0 }),
            targeting,
            drops: drops("item"),
            champion_drops: drops("common champion drop item"),
            lone_drops: whole("independent drop").chunks_exact(11).map(|r| (r[0], [r[1], r[2], r[3], r[4]])).collect(),
            attack_kinds: rows(&text, "attack kind"),
            superarmor_on_attack: s.f64("superarmor on attack") == Some(1.0),
            cooldowns: s.block("cooltime").unwrap_or_default().iter().filter_map(|t| Some(t.as_f64()? as f32)).collect(),
            minds: mind_files(&s, file),
            think_ms: s.f64("think term").unwrap_or(500.0) as f32,
            move_think_ms: s.f64("destination change term").unwrap_or(500.0) as f32,
            keep_distance: s.f64("keep distance with target").unwrap_or(0.0) as f32,
            keep_range: numbers_of(&s, "keep range distance with target"),
            looks: match s.f64("is direction to move") {
                Some(1.0) => Looks::Ahead,
                Some(2.0) => Looks::Away,
                _ => Looks::Target,
            },
            intelligence: s.get("intelligence").is_some().then(|| numbers_of(&s, "intelligence")),
            turns_to_target: s.f64("change direction by target") != Some(0.0),
            lie_frames: s.numbers("lie frame").and_then(|v| {
                let v: Vec<usize> = v.iter().map(|n| n.max(0.0) as usize).collect();
                v.try_into().ok()
            }),
            throws: s.blocks("throw attack").map(|b| throw(b, file)).collect(),
            leaps: s.blocks("jump attack").map(leap).collect(),
            lines,
            actions,
            attack_actions,
            etc_actions,
            motions,
            attack_motions,
            etc_motions,
            attacks,
            etc_attacks: paths(&s, file, "etc attack info"),
            numbers: whole("int data"),
            equipment,
        })
    }

    pub fn stat(&self, stat: &str, level: u32) -> Option<f64> {
        let Range(low, high) = *self.stats.get(stat)?;
        let [from, to] = self.level.map(f64::from);
        let t = if to > from { ((f64::from(level) - from) / (to - from)).clamp(0.0, 1.0) } else { 0.0 };
        Some(low + (high - low) * t)
    }
}
