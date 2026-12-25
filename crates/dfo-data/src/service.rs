//! What items do besides changing a fighter: recipes, pots, boxes, scrolls, contracts and the rest.
//! Scripts say it for some. The original keeps the others in code, by their number, and only their
//! descriptions say what they do; those are written out here.

use crate::{Content, Effect, Element, Powers, Stats, enchant, powers::plain_numbers, stackable::counted, tag_name};
use anyhow::{Context, Result};
use dfo_formats::{Script, Token};

/// One thing out of a box, or a set of things of which some are drawn.
#[derive(Debug, Clone, PartialEq)]
pub struct Draw {
    /// How many times one of them comes out, never the same row twice.
    pub times: u32,
    pub rows: Vec<Prize>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Prize {
    pub item: i32,
    pub weight: u32,
    pub count: u32,
    /// Of avatars: for how many days, 0 being for good, and which of the abilities to choose from it has.
    pub days: u32,
    pub option: Option<u8>,
}

/// What a contract lets one do, and for how long.
#[derive(Debug, Clone, PartialEq)]
pub struct Contract {
    pub kinds: Vec<ContractKind>,
    pub days: u32,
    /// What comes with it.
    pub gift: Option<(i32, u32)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ContractKind {
    /// Weapons, armor, or jewels of five levels more.
    Weapon,
    Armor,
    Jewel,
    /// Skills of five levels more.
    Skill,
    /// More weight, tokens, candles and gold, which all of the thirty-day contracts bring.
    Perks,
}

impl ContractKind {
    pub const ALL: [Self; 5] = [Self::Weapon, Self::Armor, Self::Jewel, Self::Skill, Self::Perks];

    pub fn name(self) -> &'static str {
        ["weapon", "armor", "jewel", "skill", "perks"][self as usize]
    }

    /// Which one lets a slot hold more.
    pub fn of_slot(slot: &str) -> Option<Self> {
        match slot {
            "weapon" => Some(Self::Weapon),
            "coat" | "shoulder" | "pants" | "shoes" | "waist" => Some(Self::Armor),
            "amulet" | "wrist" | "ring" => Some(Self::Jewel),
            _ => None,
        }
    }
}

/// By how many levels a contract goes beyond one's own.
pub const CONTRACT_LEVELS: u32 = 5;

#[derive(Debug, Clone, PartialEq)]
pub enum Service {
    /// Turns things into another: what goes in, item 0 being gold, and what comes out.
    Craft { needs: Vec<(i32, u32)>, makes: (i32, u32) },
    /// A pot, box or package. A pot's gear may come reinforced.
    Open { draws: Vec<Draw>, pot: bool },
    ForgetSkills,
    SkillPoints(u32),
    Experience(i64),
    /// Raises stats for good.
    Grow { stats: Vec<&'static str>, amount: f32 },
    /// The safe has at least so many places then, or so many more.
    Safe { least: u16, more: u16 },
    /// The safe comes to wherever one is.
    Owl,
    Token,
    Contract(Contract),
    /// Everyone reads what one says.
    Shout,
    Money(u32),
    /// More experience from dungeons: how much more of it, and for how long in milliseconds.
    Learning { rate: f32, ms: f32 },
    Fatigue(u32),
    /// Everyone sees it go up: the animation and its sound.
    Fireworks { ani: String, sound: String },
    /// Looks like this person until one moves.
    Disguise { npc: i32, ms: f32 },
    /// These need something to be used on.
    Reseal,
    Reroll,
    /// Which of the amplified abilities it gives, and whether it replaces one or is the first.
    Amplify { ability: u8, again: bool },
    Purify,
    /// Two pieces of clothing become a better one.
    Compose,
    /// Goes into clothing with a socket of one of these letters.
    Emblem { sockets: Vec<char>, stats: Stats, levels: Vec<(String, u16, i32)> },
    /// Puts what a monster card holds into gear: what it takes, that card among it, and the level an Enchanter needs.
    Enchant { card: i32, needs: Vec<(i32, u32)>, level: u8 },
    /// A monster card: for gear of which slots, and what it gives to it.
    Card { slots: Vec<String>, stats: Stats, element: Element },
}

impl Service {
    /// Whether one has to choose something to use it on.
    pub fn wants_target(&self) -> bool {
        matches!(
            self,
            Self::Reseal | Self::Reroll | Self::Amplify { .. } | Self::Purify | Self::Emblem { .. } | Self::Enchant { .. }
        )
    }

    pub(crate) fn read(content: &Content, index: i32, s: &Script) -> Option<Self> {
        let kind = tag_name(s, "stackable type").unwrap_or_default();
        let numbers = || -> Vec<i64> {
            let tokens = s.block("int data").or_else(|| s.get("int data")).unwrap_or_default();
            tokens.iter().filter_map(Token::as_i64).collect()
        };
        match kind.as_str() {
            "recipe" if enchant::is_scroll(s) => return scroll(&numbers()),
            "recipe" => return recipe(&numbers()),
            // Only monster cards have a kind of their own among these.
            "material" if s.i64("sub type") == Some(1) && s.block("enchant").is_some() => {
                let gives = Script::of(s.block("enchant")?);
                return Some(Self::Card {
                    slots: enchant::slots(s.block("string data").unwrap_or_default()),
                    stats: plain_numbers(&gives).0,
                    element: Element::of(&gives),
                });
            }
            "legacy" | "upgradable legacy" => {
                let mut n = numbers();
                // The first one, written without a count, is what comes out most often there.
                let row = |r: &[i64], count: i64| Prize {
                    item: r[0] as i32,
                    weight: r[1].max(0) as u32,
                    count: count.max(1) as u32,
                    days: 0,
                    option: None,
                };
                let mut rows: Vec<Prize> = Vec::new();
                if kind == "legacy" {
                    let rest = if n.len() % 2 == 1 { n.split_off(1) } else { std::mem::take(&mut n) };
                    rows.extend(rest.chunks_exact(2).map(|r| row(r, 1)));
                } else {
                    let rest = n.split_off(2.min(n.len()));
                    rows.extend(rest.chunks_exact(3).map(|r| row(r, r[2])));
                }
                // Those that nothing else is in only have their first.
                let all: u32 = rows.iter().map(|r| r.weight).sum();
                if let Some(first) = n.first() {
                    let whole = if kind == "legacy" { 30_000 } else { 100_000 };
                    let left = if kind == "legacy" && rows.is_empty() { 1 } else { whole.max(all) - all };
                    rows.push(Prize { item: *first as i32, weight: left, count: 1, days: 0, option: None });
                }
                return Some(Self::Open { draws: vec![Draw { times: 1, rows }], pot: true });
            }
            "booster" | "cera booster" => return Some(Self::Open { draws: draws(s), pot: false }),
            "cera package" => {
                let all = counted(s.block("package data").unwrap_or_default());
                let one = |(item, count)| Draw {
                    times: 1,
                    rows: vec![Prize { item, weight: 1, count, days: 0, option: None }],
                };
                return Some(Self::Open { draws: all.into_iter().map(one).collect(), pot: false });
            }
            "disguise" => {
                let n = numbers();
                return Some(Self::Disguise { npc: *n.first()? as i32, ms: *n.get(1)? as f32 * 1000.0 });
            }
            "avatar jewel" => {
                let sockets = s.block("avatar jewel target type").unwrap_or_default().iter().filter_map(crate::name);
                let gives = Script::of(s.block("enchant")?);
                return Some(Self::Emblem {
                    sockets: sockets.filter_map(|n| n.to_uppercase().chars().next()).collect(),
                    stats: plain_numbers(&gives).0,
                    levels: Powers::read(&gives).levels,
                });
            }
            _ => {}
        }
        if let Some(rate) = s.f64("exp bonus rate") {
            let ms = s.f64("stat change duration").unwrap_or(0.0) as f32;
            return Some(Self::Learning { rate: rate as f32, ms });
        }
        if s.i64("shared effect").is_some() {
            let mut texts = s.block("string data")?.iter().filter_map(Token::as_str);
            let ani = dfo_formats::normalize_path(texts.next()?);
            return Some(Self::Fireworks { ani, sound: texts.next().unwrap_or_default().to_owned() });
        }
        amplifies(content, index).or_else(|| coded(index))
    }
}

/// How many, that many times an item and its count, how many come out, and those the same way.
fn recipe(n: &[i64]) -> Option<Service> {
    let count = usize::try_from(*n.first()?).ok()?;
    let needs = n.get(1..1 + count * 2)?;
    let made = n.get(1 + count * 2 + 1..)?;
    let pair = |p: &[i64]| (p[0] as i32, p[1].max(0) as u32);
    Some(Service::Craft { needs: needs.chunks_exact(2).map(pair).collect(), makes: made.get(..2).map(pair)? })
}

/// The same with nothing that comes out. Behind it stands the skill it takes, and its level.
fn scroll(n: &[i64]) -> Option<Service> {
    let count = usize::try_from(*n.first()?).ok()?;
    let needs = n.get(1..1 + count * 2)?.chunks_exact(2).map(|p| (p[0] as i32, p[1].max(0) as u32));
    let needs: Vec<(i32, u32)> = needs.collect();
    let skills = n.get(1 + count * 2 + 2..).unwrap_or_default().chunks_exact(2);
    let level = skills.clone().find(|s| s[0] == i64::from(enchant::ENCHANTING)).map_or(1, |s| s[1].clamp(1, 99) as u8);
    Some(Service::Enchant { card: needs.first()?.0, needs, level })
}

/// `[booster info]` has one block for each thing that comes out, named after its kind.
fn draws(s: &Script) -> Vec<Draw> {
    let mut out = Vec::new();
    let mut inside: Option<(String, Vec<i64>)> = None;
    for token in s.block("booster info").unwrap_or_default() {
        match token {
            Token::Tag(tag) => inside = Some((tag.to_lowercase(), Vec::new())),
            Token::Close(_) => {
                let Some((tag, n)) = inside.take() else { continue };
                let Some((times, rows)) = n.split_first() else { continue };
                let wide = if tag == "special avatar" { 5 } else { 3 };
                let row = |r: &[i64]| Prize {
                    item: r[0] as i32,
                    weight: r[1].max(0) as u32,
                    count: r[2].max(1) as u32,
                    days: r.get(3).copied().unwrap_or(0).max(0) as u32,
                    option: r.get(4).and_then(|n| u8::try_from(*n).ok()),
                };
                let rows = rows.chunks_exact(wide).map(row).collect();
                out.push(Draw { times: (*times).max(1) as u32, rows });
            }
            other => {
                if let (Some((_, n)), Some(number)) = (&mut inside, other.as_i64()) {
                    n.push(number);
                }
            }
        }
    }
    out
}

/// The scrolls that `etc/amplifyitem.etc` names.
fn amplifies(content: &Content, index: i32) -> Option<Service> {
    // Reading it for every item would be slow, and all of them lie here.
    if !(1183..1192).contains(&index) {
        return None;
    }
    let s = content.script("etc/amplifyitem.etc").ok()?;
    if s.i64("purify material") == Some(index.into()) {
        return Some(Service::Purify);
    }
    let named = |tag: &str| {
        let rows = s.block(tag)?.chunks_exact(3);
        rows.filter(|r| r[1].as_i64() == Some(index.into())).find_map(|r| ability(r[0].as_str()?))
    };
    let first = named("invest option").map(|ability| Service::Amplify { ability, again: false });
    first.or_else(|| named("reinvest option").map(|ability| Service::Amplify { ability, again: true }))
}

/// Which of the abilities this is, as `[option mapping table]` counts them.
pub(crate) fn ability(name: &str) -> Option<u8> {
    let name = name.trim_matches(['[', ']']).to_lowercase();
    crate::amplify::ABILITIES.iter().position(|a| *a == name).map(|i| i as u8 + 1)
}

/// What the original does in code.
fn coded(index: i32) -> Option<Service> {
    use ContractKind::{Armor, Jewel, Perks, Skill, Weapon};
    let grow = |stats: &[&'static str], amount| Service::Grow { stats: stats.to_vec(), amount };
    let safe = |least, more| Service::Safe { least, more };
    let contract = |kinds: &[ContractKind], days, gift| Service::Contract(Contract { kinds: kinds.to_vec(), days, gift });
    Some(match index {
        1 | 42 => Service::Token,
        3 | 28 | 109 | 161 | 162 => Service::ForgetSkills,
        // Kits from before the safes had their present sizes.
        5 => safe(12, 0),
        6 => safe(32, 0),
        7 => safe(64, 0),
        50 => safe(24, 0),
        57..=62 => safe(40 + 16 * (index as u16 - 57), 0),
        68 => safe(0, 72),
        110 => safe(0, 40),
        2_700_072 => safe(0, 56),
        10 | 51 => Service::Owl,
        14 => Service::Reseal,
        15 => Service::Reroll,
        // Fifty Owls, Mana-Aids or Remy's Touches come with them.
        18 => contract(&[Weapon, Perks], 30, Some((10, 50))),
        19 => contract(&[Armor, Perks], 30, Some((1085, 50))),
        20 => contract(&[Jewel, Perks], 30, Some((8, 50))),
        30..=34 => contract(&[Weapon, Armor], [1, 3, 5, 7, 15][index as usize - 30], None),
        43..=47 => contract(&[Skill], [1, 3, 5, 7, 15][index as usize - 43], None),
        36 | 37 | 1120 | 2_700_003 => Service::Shout,
        133 => Service::Money(5_000),
        134 => Service::Money(10_000),
        135 => Service::Money(30_000),
        136 => Service::Money(50_000),
        216 => Service::Compose,
        1031 | 80_003 => Service::SkillPoints(5),
        1038 => Service::SkillPoints(20),
        1034..=1037 => Service::Experience(100 * 10_i64.pow(index as u32 - 1034)),
        1039 => grow(&["physical attack"], 5.0),
        1040 => grow(&["magical attack"], 5.0),
        1041 => grow(&["physical defense"], 5.0),
        1042 => grow(&["magical defense"], 5.0),
        1043 => grow(&["hp max"], 25.0),
        1044 => grow(&["mp max"], 25.0),
        // Speeds count in tenths of a percent.
        1045 => grow(&["move speed"], 10.0),
        1046 => grow(&["all elemental resistance"], 1.0),
        2_700_059 | 2_700_069 => Service::Fatigue(50),
        _ => return None,
    })
}

/// Potions, flasks and scrolls that work in code. Each effect with whether the whole party gets it.
pub(crate) fn coded_effects(index: i32) -> Vec<(Effect, bool)> {
    const MINUTE: f32 = 60_000.0;
    let recover = |mana, amount| (Effect::Recover { mana, percent: true, amount, ms: 0.0 }, false);
    let change = |all: &[(&str, bool, f32)], ms, most, party| {
        let changes = all.iter().map(|(stat, percent, n)| ((*stat).to_owned(), *percent, *n)).collect();
        (Effect::Change { changes, ms, most }, party)
    };
    let blast = |radius, damage, element, flying| Effect::Blast { radius, damage, element, flying };
    vec![match index {
        1047 => (Effect::Gamble { percent: 30.0 }, false),
        1091 => (Effect::Enchant { ms: 30_000.0 }, false),
        1126 => (blast(300.0, 100.0, Element::Fire, true), false),
        1127 => (Effect::SuperArmor { ms: 30_000.0 }, false),
        6500 => recover(false, 50.0),
        6501 => recover(true, 50.0),
        6502 => change(&[("move speed", true, 10.0), ("attack speed", true, 10.0)], 30.0 * MINUTE, 5, false),
        6503 => change(
            &[("equipment physical attack", true, 10.0), ("equipment physical defense", true, 10.0)],
            30.0 * MINUTE,
            5,
            false,
        ),
        6504 => change(&[("evasion", false, 70.0)], 30.0 * MINUTE, 5, false),
        6505 => change(&[("all elemental resistance", false, 15.0)], 30.0 * MINUTE, 5, false),
        6506 => (blast(300.0, 0.0, Element::None, false), false),
        6507 => change(&[("physical attack", false, 15.0)], MINUTE, 1, true),
        6508 => change(&[("physical critical hit", false, 50.0)], 20_000.0, 1, true),
        6509 => {
            change(&[("magical attack", false, 20.0), ("all activestatus resistance", false, 50.0)], MINUTE, 1, false)
        }
        6510 => change(&[("physical attack", false, 15.0)], 10.0 * MINUTE, 1, false),
        6511 => change(&[("physical critical hit", false, 50.0)], MINUTE, 1, false),
        6512 => (Effect::Cure { status: None, level: -1 }, false),
        6513 => change(
            &[
                ("physical attack", false, 150.0),
                ("magical attack", false, 150.0),
                ("all elemental resistance", true, -100.0),
            ],
            MINUTE,
            1,
            false,
        ),
        6514 => change(
            &[("equipment magical attack", true, 10.0), ("equipment magical defense", true, 10.0)],
            30.0 * MINUTE,
            5,
            false,
        ),
        _ => return Vec::new(),
    }]
}

/// What it takes to seal a piece again (`etc/reseal.etc`).
#[derive(Debug, Clone)]
pub struct Reseal {
    /// By tens of levels, then by rarity.
    grade: Vec<u32>,
    rarity: Vec<u32>,
    /// More for each time it was sealed before.
    again: Vec<u32>,
}

/// What seals things.
pub const CANDLE: i32 = 14;

impl Reseal {
    pub fn load(content: &Content) -> Result<Self> {
        let s = content.script("etc/reseal.etc")?;
        let list = |tag: &str| -> Result<Vec<u32>> {
            let tokens = s.block(tag).with_context(|| format!("[{tag}]"))?;
            Ok(tokens.iter().filter_map(Token::as_i64).map(|n| n.max(0) as u32).collect())
        };
        Ok(Self { grade: list("grade")?, rarity: list("rarity weight")?, again: list("extended rarity weight")? })
    }

    pub fn candles(&self, level: u32, rarity: u32, before: u8) -> u32 {
        let tens = (level.max(1) - 1) as usize / 10;
        let base = self.grade.get(tens).or(self.grade.last()).copied().unwrap_or(1);
        let of = |list: &[u32]| list.get(rarity as usize).or(list.last()).copied().unwrap_or(0);
        (base * of(&self.rarity) + of(&self.again) * u32::from(before)).max(1)
    }
}

/// How often gear comes reinforced out of a pot, or from whoever made it (`etc/serverparameter.etc`).
#[derive(Debug, Clone, Default)]
pub struct Lucky {
    /// Lowest and highest level, and chances out of 10,000.
    pot: Vec<[u32; 3]>,
    made: Vec<[u32; 3]>,
    /// Everybody hears of what comes out of pots from this rarity or level on.
    pub notice_rarity: u32,
    pub notice_upgrade: u8,
}

impl Lucky {
    pub fn load(content: &Content) -> Result<Self> {
        let s = content.script("etc/serverparameter.etc")?;
        let rows = |tag: &str| -> Vec<[u32; 3]> {
            let numbers: Vec<u32> = s.numbers(tag).unwrap_or_default().iter().map(|n| n.max(0.0) as u32).collect();
            numbers.as_chunks::<3>().0.to_vec()
        };
        Ok(Self {
            pot: rows("upgrade with legacy"),
            made: rows("upgrade with compound"),
            notice_rarity: s.i64("notice legacy with rarity").unwrap_or(2).max(0) as u32,
            notice_upgrade: s.i64("notice legacy with upgrade").unwrap_or(10).max(0) as u8,
        })
    }

    pub fn roll(&self, pot: bool, mut roll: impl FnMut(u32) -> u32) -> u8 {
        let mut at = roll(10_000);
        for &[low, high, chance] in if pot { &self.pot } else { &self.made } {
            if at < chance {
                return (low + roll(high.saturating_sub(low) + 1)) as u8;
            }
            at -= chance;
        }
        0
    }
}

/// What comes out when two pieces of clothing are put together (`etc/compoundavatar.etc`).
#[derive(Debug, Clone, Default)]
pub struct Composer {
    /// By class, then slot: how many of the first are the rare ones, then all with their weights.
    tables: Vec<(String, Vec<Mold>)>,
}

#[derive(Debug, Clone, Default)]
struct Mold {
    slot: String,
    /// Out of 10,000: from ordinary pieces, and from those of a higher grade.
    rare: [u32; 2],
    rares: Vec<(i32, u32)>,
    others: Vec<(i32, u32)>,
}

impl Composer {
    pub fn load(content: &Content) -> Result<Self> {
        let mut tables = Vec::new();
        for path in content.list("etc/compoundavatar.etc")?.values() {
            let s = content.script(path)?;
            let job = crate::normalize_job(&tag_name(&s, "character type").context("[character type]")?);
            let rate = |tag: &str, part: &str| {
                let mut rows = s.block(tag).unwrap_or_default().chunks_exact(2);
                rows.find_map(|r| (r[0].as_str()? == part).then(|| r[1].as_i64()).flatten()).unwrap_or(0).max(0) as u32
            };
            let mold = |part: &str| {
                let slot = format!("{part} avatar");
                let numbers: Vec<i64> = s.block(&slot)?.iter().filter_map(Token::as_i64).collect();
                let (rares, rows) = numbers.split_first()?;
                let pair = |r: &[i64]| (r[0] as i32, r[1].max(0) as u32);
                let mut all: Vec<(i32, u32)> = rows.chunks_exact(2).map(pair).collect();
                let others = all.split_off((*rares).max(0) as usize % (all.len() + 1));
                // The files call two of them otherwise than the clothes do.
                let slot = match part {
                    "neck" => "breast avatar".to_owned(),
                    "belt" => "waist avatar".to_owned(),
                    _ => slot,
                };
                Some(Mold { slot, rare: [rate("rare rate", part), rate("upper rare rate", part)], rares: all, others })
            };
            let parts = ["hat", "hair", "face", "neck", "coat", "pants", "belt", "shoes"];
            tables.push((job, parts.into_iter().filter_map(mold).collect()));
        }
        Ok(Self { tables })
    }

    /// `better` is how many of the two are of a higher grade.
    pub fn draw(&self, job: &str, slot: &str, better: u32, mut roll: impl FnMut(u32) -> u32) -> Option<i32> {
        let job = crate::normalize_job(job);
        let mold = self.tables.iter().find(|(j, _)| *j == job)?.1.iter().find(|m| m.slot == slot)?;
        // Each piece of a higher grade adds its share on top of what any two have.
        let rare = roll(10_000) < mold.rare[0] + better * mold.rare[1];
        let rows = if rare && !mold.rares.is_empty() { &mold.rares } else { &mold.others };
        let mut at = roll(rows.iter().map(|r| r.1).sum());
        rows.iter().find(|(_, weight)| {
            let hit = at < *weight;
            at = at.saturating_sub(*weight);
            hit
        }).map(|(item, _)| *item)
    }

    /// Any piece for this class, of all that ordinary ones come from.
    pub fn any(&self, job: &str, mut roll: impl FnMut(u32) -> u32) -> Option<i32> {
        let job = crate::normalize_job(job);
        let molds = &self.tables.iter().find(|(j, _)| *j == job)?.1;
        let slot = molds.get(roll(molds.len() as u32) as usize)?.slot.clone();
        self.draw(&job, &slot, 0, roll)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_recipes() {
        let n = [3, 0, 500, 3037, 2, 3001, 10, 1, 27650, 1, 0];
        let Some(Service::Craft { needs, makes }) = recipe(&n) else { panic!() };
        assert_eq!((needs, makes), (vec![(0, 500), (3037, 2), (3001, 10)], (27650, 1)));
        assert_eq!(recipe(&[4, 1, 1]), None);
    }

    #[test]
    fn reads_boxes() {
        let text = "[booster info]\n[etc]\n2\n10 700 1\n11 300 2\n[/etc]\n[special avatar]\n1\n53 7800 1 60 3\n[/special avatar]\n[/booster info]";
        let draws = draws(&Script::parse(text));
        assert_eq!((draws[0].times, draws[0].rows.len(), draws[0].rows[1].count), (2, 2, 2));
        assert_eq!((draws[1].rows[0].days, draws[1].rows[0].option), (60, Some(3)));
    }
}
