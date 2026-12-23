//! What worn things do beyond their plain numbers: better skills, effects that something sets off, and sets.

use crate::{Element, Equipment, HitKind, Stats, stackable::Effect};
use dfo_formats::{Script, Token};
use std::collections::BTreeMap;

/// Which number of a skill something changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillPart {
    /// A column of `[level info]`, or an entry of `[static data]`.
    Column(usize),
    Fixed(usize),
    Mana,
    Cooldown,
}

/// A number of one skill that gets better or worse.
#[derive(Debug, Clone, PartialEq)]
pub struct SkillChange {
    pub job: String,
    pub skill: u16,
    pub part: SkillPart,
    pub percent: bool,
    pub amount: f32,
}

/// What sets an effect off.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Moment {
    /// Nothing in particular: again and again while the conditions hold.
    #[default]
    Always,
    /// Its wearer hit someone, or was hit.
    Struck,
    Hurt,
    Killed,
    Cast,
    Died,
    Revived,
}

/// Who has to bear it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Whom {
    Myself,
    #[default]
    Other,
    Party,
    AllEnemies,
    /// Everyone, or the weakest or strongest one, this close.
    Near(f32),
    Weakest(f32),
    Strongest(f32),
}

/// What must be true besides.
#[derive(Debug, Clone, PartialEq)]
pub enum Only {
    /// `undead`, `human` and other kinds of target.
    Kind(String),
    /// The other one suffers from this, or the wearer does.
    Suffers(String),
    Suffering(String),
    Critical,
    Counter,
    FromBehind,
    Overkill,
    Element(Element),
    Attack(HitKind),
    /// `stand`, `dash`, `attack`, `jump attack` or `dash attack`.
    Doing(String),
    /// Less health or mana than this share, in percent.
    Below { mana: bool, percent: f32 },
    Skill(String, u16),
    Near,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Does(Effect),
    /// The blow that set it off hurts more or less. The kind is `None` for every kind.
    Harder { kind: Option<HitKind>, percent: bool, amount: f32 },
    Softer { kind: Option<HitKind>, percent: bool, amount: f32 },
    /// This share of it comes back, in percent.
    Returns(f32),
    /// Something appears: object, place from the wearer, level and how it flies.
    Throws { object: i32, at: [f32; 3], level: u32, particle: Option<String> },
    /// Friends this close have some more of it.
    Aura { changes: Vec<(String, bool, f32)>, ms: f32, radius: f32 },
    KnocksDown,
    /// Ends what makes the other one stronger.
    Dispels,
}

/// `[if]` something happens `[then]` something else does.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Answer {
    pub when: Moment,
    pub only: Vec<Only>,
    /// In percent.
    pub chance: f32,
    /// How long before it can happen again.
    pub rest_ms: f32,
    /// What it takes out of the bag.
    pub costs: Option<(i32, u32)>,
    /// What happens and to whom.
    pub outcomes: Vec<(Whom, Outcome)>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Powers {
    pub stats: Stats,
    /// Class or `common`, skill, and levels on top.
    pub levels: Vec<(String, u16, i32)>,
    pub skills: Vec<SkillChange>,
    pub answers: Vec<Answer>,
    /// What everyone of one's party within so many pixels gains: the stat, whether it is a share, how much.
    pub auras: Vec<(String, bool, f32, f32)>,
}

/// Tags with numbers that are not stats.
const NOT_STATS: &[&str] = &[
    "grade", "rarity", "sub type", "minimum level", "durability", "price", "value", "cash", "cool time",
    "variation", "creation rate", "weight", "layer", "layer variation", "repair price", "medal",
    "finish point price", "required skill", "packagable", "int data", "string data", "need material",
    "part set index", "set item master", "piece set ability", "item aura",
];

/// Blocks that hold something else than the item's own numbers.
const APART: [&str; 9] = [
    "piece set ability", "set ability", "set item", "if", "then", "skill data up", "skill levelup",
    "avatar type select", "avatar select ability",
];

/// Numbers after tags: their sums, and those that are a range.
pub(crate) fn plain_numbers(s: &Script) -> (Stats, BTreeMap<String, (f64, f64)>) {
    let (mut stats, mut ranges) = (Stats::default(), BTreeMap::new());
    let mut inside: Option<&str> = None;
    for (i, token) in s.tokens.iter().enumerate() {
        match (token, inside) {
            (Token::Tag(tag), None) if APART.contains(&tag.as_str()) && has_end(s, i, tag) => inside = Some(tag),
            (Token::Close(tag), Some(open)) if tag == open => inside = None,
            (Token::Tag(tag), None) if !NOT_STATS.contains(&tag.as_str()) => {
                let number = |n: usize| s.tokens.get(i + n).and_then(Token::as_f64);
                let Some(low) = number(1) else { continue };
                *stats.0.entry(tag.clone()).or_default() += low;
                ranges.extend(number(2).map(|high| (tag.clone(), (low, high))));
            }
            _ => {}
        }
    }
    (stats, ranges)
}

fn has_end(s: &Script, from: usize, tag: &str) -> bool {
    s.tokens[from..].iter().any(|t| matches!(t, Token::Close(end) if end == tag))
}

fn number(t: Option<&Token>) -> f32 {
    t.and_then(Token::as_f64).unwrap_or(0.0) as f32
}

/// Plain words are written `` `like this` ``, sometimes with brackets.
fn word(t: Option<&Token>) -> Option<String> {
    let text = t?.as_str()?.trim().trim_start_matches('[').trim_end_matches(']');
    (!text.is_empty()).then(|| text.to_lowercase())
}

impl Powers {
    /// Everything but the plain numbers, which can be a range.
    pub(crate) fn read(s: &Script) -> Self {
        let mut out = Self::default();
        for t in s.blocks("skill levelup") {
            for w in t.chunks(3) {
                out.levels.extend(word(w.first()).map(|job| (job, number(w.get(1)) as u16, number(w.get(2)) as i32)));
            }
        }
        for t in s.blocks("skill data up") {
            out.skills.extend(t.chunks(7).filter_map(SkillChange::read));
        }
        let ends = s.blocks("then").map(|t| Script { tokens: t.to_vec() });
        for (when, then) in s.blocks("if").map(|t| Script { tokens: t.to_vec() }).zip(ends) {
            out.answers.push(Answer::read(&when, &then));
        }
        for t in s.all("item aura") {
            let percent = word(t.get(1)).as_deref() == Some("%");
            out.auras.extend(word(t.first()).map(|stat| (stat, percent, number(t.get(2)), number(t.get(3)))));
        }
        out
    }

    /// The same with the plain numbers, for what sets give.
    pub(crate) fn whole(tokens: &[Token]) -> Self {
        let s = Script { tokens: tokens.to_vec() };
        Self { stats: plain_numbers(&s).0, ..Self::read(&s) }
    }

    fn add(&mut self, other: &Self) {
        self.stats.add_scaled(&other.stats, 1.0);
        self.levels.extend_from_slice(&other.levels);
        self.skills.extend_from_slice(&other.skills);
        self.answers.extend_from_slice(&other.answers);
        self.auras.extend_from_slice(&other.auras);
    }

    pub fn is_empty(&self) -> bool {
        self == &Self::default()
    }

    /// What all of this does together, sets included. The items' plain numbers are not in it.
    pub fn of(worn: &[Equipment]) -> Self {
        let mut all = Self::default();
        worn.iter().for_each(|e| all.add(&e.powers));
        // The pieces of a set all say the same; it counts once.
        let mut seen = Vec::new();
        for e in worn.iter().filter(|e| e.part_set > 0 && !e.pieces.is_empty()) {
            if seen.contains(&(e.part_set, &e.pieces)) {
                continue;
            }
            seen.push((e.part_set, &e.pieces));
            let have = worn.iter().filter(|w| w.part_set == e.part_set && w.pieces == e.pieces).count();
            e.pieces.iter().filter(|(n, _)| have >= *n as usize).for_each(|(_, p)| all.add(p));
        }
        // Older sets work when everything is worn. Only one of them says what that does.
        for e in worn {
            let Some((parts, powers)) = &e.set else { continue };
            let belongs = |w: &&Equipment| w.set_of.is_some_and(|main| parts.contains(&main)) || w.set == e.set;
            if worn.iter().filter(belongs).count() >= parts.len() {
                all.add(powers);
            }
        }
        all
    }
}

impl SkillChange {
    fn read(t: &[Token]) -> Option<Self> {
        let [job, skill, mode, what, index, how, amount] = t else { return None };
        // Some only count against other players.
        (word(Some(mode))? != "pvp").then_some(())?;
        let index = index.as_i64()?.max(0) as usize;
        let part = match word(Some(what))?.as_str() {
            "level" => SkillPart::Column(index),
            "static" => SkillPart::Fixed(index),
            "mp" => SkillPart::Mana,
            "cooltime" => SkillPart::Cooldown,
            _ => return None,
        };
        let (how, amount) = (how.as_str()?, amount.as_f64()? as f32);
        let amount = if how == "-" { -amount } else { amount };
        Some(Self { job: word(Some(job))?, skill: skill.as_i64()? as u16, part, percent: how == "%", amount })
    }
}

fn hit_kind(word: &str) -> Option<HitKind> {
    match word {
        "physical" => Some(HitKind::Physical),
        "magical" => Some(HitKind::Magical),
        _ => None,
    }
}

impl Answer {
    fn read(when: &Script, then: &Script) -> Self {
        let has = |tag: &str| when.get(tag).is_some();
        let mut only = Vec::new();
        for (i, token) in when.tokens.iter().enumerate() {
            let Token::Tag(tag) = token else { continue };
            let values = &when.tokens[i + 1..];
            let Some(first) = word(values.first()) else {
                only.extend((tag == "overkill").then_some(Only::Overkill));
                continue;
            };
            only.extend(match tag.as_str() {
                "target type" => Some(Only::Kind(first)),
                "target active status" => Some(Only::Suffers(first)),
                "my active status" => Some(Only::Suffering(first)),
                "attack condition" => match first.as_str() {
                    "critical" => Some(Only::Critical),
                    "counter" => Some(Only::Counter),
                    _ => Some(Only::FromBehind),
                },
                "element" => match first.as_str() {
                    "fire" => Some(Only::Element(Element::Fire)),
                    "water" => Some(Only::Element(Element::Water)),
                    "dark" => Some(Only::Element(Element::Dark)),
                    "light" => Some(Only::Element(Element::Light)),
                    _ => None,
                },
                "attack type" => hit_kind(&first).map(Only::Attack),
                "my state" => Some(Only::Doing(first)),
                "stat change" => Some(Only::Below { mana: first == "mp", percent: number(values.get(3)) }),
                "use skill" => Some(Only::Skill(first, number(values.get(1)) as u16)),
                "distance" => Some(Only::Near),
                _ => None,
            });
        }
        let moment = [
            ("target death", Moment::Killed),
            ("overkill", Moment::Killed),
            ("attack success", Moment::Struck),
            ("hit", Moment::Hurt),
            ("casting", Moment::Cast),
            ("use skill", Moment::Cast),
            ("my death", Moment::Died),
            ("revive", Moment::Revived),
        ];
        let ms = then.f64("duration").unwrap_or(0.0) as f32;
        let cost = then.get("consume item").unwrap_or_default();
        Self {
            when: moment.into_iter().find(|(tag, _)| has(tag)).map_or(Moment::Always, |m| m.1),
            only,
            chance: then.f64("probability").unwrap_or(100.0) as f32,
            rest_ms: when.f64("cooltime").unwrap_or(0.0) as f32,
            costs: cost.first().and_then(Token::as_i64).map(|item| (item as i32, number(cost.get(1)) as u32)),
            outcomes: for_each_target(then, ms),
        }
    }
}

impl Whom {
    fn read(target: &[Token]) -> Self {
        let reach = number(target.get(1));
        match word(target.first()).as_deref() {
            Some("myself") => Self::Myself,
            Some("party") => Self::Party,
            Some("all enemy") => Self::AllEnemies,
            Some("enemy near") => Self::Near(reach),
            Some("enemy hp min") => Self::Weakest(reach),
            Some("enemy hp max") => Self::Strongest(reach),
            _ => Self::Other,
        }
    }
}

/// One answer can do different things to different people: each `[target]` starts a new list.
fn for_each_target(then: &Script, ms: f32) -> Vec<(Whom, Outcome)> {
    let is_target = |t: &Token| matches!(t, Token::Tag(tag) if tag == "target");
    let starts: Vec<usize> = then.tokens.iter().enumerate().filter(|(_, t)| is_target(t)).map(|(i, _)| i).collect();
    let first = starts.first().copied().unwrap_or(then.tokens.len());
    let mut parts = vec![(Whom::Other, &then.tokens[..first])];
    for (n, &from) in starts.iter().enumerate() {
        let to = starts.get(n + 1).copied().unwrap_or(then.tokens.len());
        parts.push((Whom::read(&then.tokens[from + 1..to]), &then.tokens[from..to]));
    }
    let mut out = Vec::new();
    for (whom, tokens) in parts {
        out.extend(outcomes(&Script { tokens: tokens.to_vec() }, ms).into_iter().map(|outcome| (whom, outcome)));
    }
    out
}

fn outcomes(then: &Script, ms: f32) -> Vec<Outcome> {
    let mut out = Vec::new();
    let mut changes = Vec::new();
    let change = |t: &[Token]| Some((word(t.first())?, word(t.get(1))? == "%", number(t.get(2))));
    for (i, token) in then.tokens.iter().enumerate() {
        let Token::Tag(tag) = token else { continue };
        let rest = &then.tokens[i + 1..];
        let end = rest.iter().position(|t| matches!(t, Token::Tag(_) | Token::Close(_))).unwrap_or(rest.len());
        let t = &rest[..end];
        let kind = || word(t.first()).and_then(|w| hit_kind(&w));
        let (percent, amount) = (word(t.get(1)).as_deref() == Some("%"), number(t.get(2)));
        match tag.as_str() {
            "active status" => {
                // The chance was decided already; then come level, time and strengths.
                let mut numbers = vec![100.0, number(t.get(1)), ms];
                numbers.extend(t.iter().skip(2).map(|n| number(Some(n))));
                out.extend(word(t.first()).map(|status| Outcome::Does(Effect::Afflict { status, numbers })));
            }
            "stat" => changes.extend(t.chunks(3).filter_map(change)),
            "add absolute damage" => out.push(Outcome::Harder { kind: kind(), percent, amount }),
            "add absolute defense" => out.push(Outcome::Softer { kind: kind(), percent, amount }),
            "thorn" => out.push(Outcome::Returns(number(t.first()))),
            "knockback" => out.push(Outcome::KnocksDown),
            "disenchant" => out.push(Outcome::Dispels),
            "restore" => out.push(Outcome::Does(Effect::Recover {
                mana: word(t.first()).as_deref() == Some("mp"),
                percent,
                amount,
                ms: number(t.get(3)),
            })),
            "buff" => match word(t.first()).as_deref() {
                Some("superarmor") => out.push(Outcome::Does(Effect::SuperArmor { ms })),
                Some("unbreakable") => out.push(Outcome::Does(Effect::Unbreakable { ms })),
                Some(_) => out.push(Outcome::Does(Effect::Hide { ms })),
                None => {}
            },
            "summon monster" => out.push(Outcome::Does(Effect::Summon {
                index: number(t.first()) as i32,
                level: number(t.get(1)) as i32,
                ms,
                count: number(t.get(2)).max(1.0) as u32,
            })),
            "passive object" => {
                // Object, place, level and one more number, then how it flies.
                for t in t.chunks(7).filter(|t| t.len() >= 5) {
                    let file = t.get(6).and_then(Token::as_str).filter(|f| !f.trim().is_empty());
                    out.push(Outcome::Throws {
                        object: number(t.first()) as i32,
                        at: [1, 2, 3].map(|i| number(t.get(i))),
                        level: number(t.get(4)).max(1.0) as u32,
                        particle: file.map(str::to_owned),
                    });
                }
            }
            "aura active" => out.push(Outcome::Aura {
                changes: change(t).into_iter().collect(),
                ms,
                radius: number(t.get(3)),
            }),
            _ => {}
        }
    }
    if !changes.is_empty() {
        out.push(Outcome::Does(Effect::Change { changes, ms, most: 1 }));
    }
    out
}

/// Pieces and sets of one item, from its file.
pub(crate) struct Sets {
    pub pieces: Vec<(u32, Powers)>,
    pub set: Option<(Vec<i32>, Powers)>,
}

impl Sets {
    pub fn read(s: &Script) -> Self {
        let pieces = s.blocks("piece set ability");
        let parts: Vec<i32> =
            s.block("set item").unwrap_or_default().iter().filter_map(|t| Some(t.as_i64()? as i32)).collect();
        Self {
            pieces: pieces.map(|t| (number(t.first()) as u32, Powers::whole(t.get(1..).unwrap_or_default()))).collect(),
            set: s.block("set ability").filter(|_| !parts.is_empty()).map(|t| (parts, Powers::whole(t))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ITEM: &str = "[physical attack] +3 [skill levelup] `[swordman]` 25 1 [/skill levelup]
        [skill data up] `[swordman]` 9 `[dungeon]` `[cooltime]` 0 `%` -8 [/skill data up]
        [if] [cooltime] 1000 [hit] 1 [/if]
        [then] [target] `myself` [duration] 20000 [probability] 2 [active status] `haste` 40 10 10 [/then]
        [piece set ability] 2 [physical attack] +5 [/piece set ability]";

    #[test]
    fn keeps_apart_what_sets_and_triggers_give() {
        let s = Script::parse(ITEM);
        let (stats, powers, sets) = (plain_numbers(&s).0, Powers::read(&s), Sets::read(&s));
        assert_eq!((stats.0.len(), stats.get("physical attack")), (1, 3.0));
        assert_eq!(powers.levels, [("swordman".to_owned(), 25, 1)]);
        assert_eq!(powers.skills[0].part, SkillPart::Cooldown);
        let t = &powers.answers[0];
        assert_eq!((t.when, t.chance, t.rest_ms), (Moment::Hurt, 2.0, 1000.0));
        let haste = Effect::Afflict { status: "haste".into(), numbers: vec![100.0, 40.0, 20000.0, 10.0, 10.0] };
        assert_eq!(t.outcomes, [(Whom::Myself, Outcome::Does(haste))]);
        let item = Equipment { part_set: 2, pieces: sets.pieces, ..Equipment::default() };
        assert!(Powers::of(std::slice::from_ref(&item)).is_empty());
        assert_eq!(Powers::of(&[item.clone(), item]).stats.get("physical attack"), 5.0);
    }
}
