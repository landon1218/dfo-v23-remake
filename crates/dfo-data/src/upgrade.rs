//! Reinforcing: what it costs, how often it works and what it does for a piece of gear.
//! The sums are those of the original (code 008487a0, 0045d860), the numbers come from
//! `etc/upgrade.etc` and each class's `[upgrade weapon attack power rate]`.

use crate::{Content, Equipment};
use anyhow::{Context, Result, ensure};
use dfo_formats::{Script, Token};
use std::collections::HashMap;

/// One of the lights around a reinforced weapon.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aura {
    /// Red, green, blue and alpha up to 255.
    pub color: [f32; 4],
    /// How far it reaches, in pixels.
    pub size: f32,
    /// Lies over the weapon instead of behind it.
    pub over: bool,
    /// How bright it gets and stays, in percent.
    pub glow: [f32; 2],
}

/// How a weapon shines at one level of reinforcing.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Shine {
    /// From one time it is brightest to the next.
    pub ms: f32,
    pub auras: Vec<Aura>,
}

impl Shine {
    /// For each level from +1 on; later ones shine like the last (`[upgrade effect]` in `etc/etcparameter.etc`).
    pub fn all(content: &Content) -> Result<Vec<Self>> {
        let s = content.script("etc/etcparameter.etc")?;
        let tokens = s.block("upgrade effect").unwrap_or_default();
        let heads = (0..tokens.len()).filter(|&i| !matches!(tokens[i], Token::Int(_) | Token::Float(_)));
        let heads: Vec<usize> = heads.collect();
        let levels = heads.iter().enumerate().map(|(n, &head)| {
            let end = heads.get(n + 1).copied().unwrap_or(tokens.len());
            let row: Vec<f32> = tokens[head + 1..end].iter().filter_map(Token::as_f64).map(|v| v as f32).collect();
            let aura = |a: &[f32]| Aura {
                color: [a[0], a[1], a[2], a[3]],
                size: a[4],
                over: a[5] != 0.0,
                glow: [a[6], a[7]],
            };
            let auras = row.get(2..).unwrap_or_default().chunks_exact(8).map(aura).collect();
            Self { ms: row.get(1).copied().unwrap_or(0.0), auras }
        });
        Ok(levels.collect())
    }
}

const RARITIES: [&str; 6] = ["common", "uncommon", "rare", "unique", "epic", "chronicle"];
/// In the order of the original's item kinds, which `[type]` follows.
const KINDS: [&str; 10] =
    ["weapon", "title name", "coat", "shoulder", "pants", "shoes", "waist", "amulet", "wrist", "ring"];

/// What happens to the piece when it fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    Nothing,
    /// It falls by this many levels.
    Falls(u8),
    Breaks,
}

/// One more level for one piece.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Attempt {
    pub gold: i64,
    pub material: i32,
    pub count: u32,
    /// Percent.
    pub chance: f32,
    pub failure: Failure,
}

/// What the levels a piece has add to it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Raise {
    pub physical_attack: i32,
    pub magical_attack: i32,
    pub physical_defense: i32,
    pub magical_defense: i32,
    /// Percent of damage that does not get through at all.
    pub physical_cut: f32,
    pub magical_cut: f32,
}

#[derive(Debug, Clone)]
struct Row {
    weapon: f32,
    /// Defense, and percent of damage taken off.
    armour: (f32, f32),
    jewel: (f32, f32),
    /// Of 100,000.
    fails: f32,
    penalty: i64,
    falls: u8,
    material: i32,
    count: u32,
}

#[derive(Debug, Clone)]
pub struct Upgrades {
    rows: Vec<Row>,
    /// How much an item's level matters for weapons, armour and jewels.
    level: [f32; 3],
    /// By rarity.
    cost: Vec<f32>,
    strength: Vec<f32>,
    /// By kind.
    kind: Vec<f32>,
    /// By the item's level.
    gold: Vec<f32>,
    breaks_from: HashMap<u32, u8>,
    highest: HashMap<u32, u8>,
    /// By class, then kind of weapon: physical and magical.
    weapons: Vec<(String, Vec<f32>)>,
    /// From this level on everyone hears of it.
    pub notice: u8,
}

impl Upgrades {
    pub fn load(content: &Content) -> Result<Self> {
        Self::read(content, "etc/upgrade.etc")
    }

    /// The table for amplified gear looks the same.
    pub(crate) fn read(content: &Content, file: &str) -> Result<Self> {
        let s = content.script(file)?;
        let list = |tag: &str| -> Result<Vec<f32>> {
            Ok(s.numbers(tag).with_context(|| format!("[{tag}]"))?.iter().map(|n| *n as f32).collect())
        };
        let by_rarity = |tag: &str| by_rarity(&s, tag);
        let table = list("table")?;
        let rows = table.as_chunks::<10>().0.iter().map(|r| Row {
            weapon: r[0],
            armour: (r[1], r[2]),
            jewel: (r[3], r[4]),
            fails: r[5],
            penalty: r[6] as i64,
            falls: r[7] as u8,
            material: r[8] as i32,
            count: r[9] as u32,
        });
        let mut weapons = Vec::new();
        for path in content.list("character/character.usa.lst")?.values() {
            let c = content.script(path)?;
            let rates = c.numbers("upgrade weapon attack power rate").unwrap_or_default();
            weapons.push((job_name(c.str("job").unwrap_or_default()), rates.iter().map(|n| *n as f32).collect()));
        }
        let level = list("level")?;
        ensure!(level.len() >= 3, "[level] has too few numbers");
        Ok(Self {
            rows: rows.collect(),
            level: [level[0], level[1], level[2]],
            cost: list("cost weights by rarity")?,
            strength: list("stat weights by rarity")?,
            kind: list("type")?,
            gold: list("cost")?,
            breaks_from: by_rarity("destroy level by rarity"),
            highest: by_rarity("max upgrade level by rarity"),
            weapons,
            notice: s.i64("notice").unwrap_or(12) as u8,
        })
    }

    /// Its place among the original's kinds of gear.
    pub(crate) fn kind(e: &Equipment) -> Option<usize> {
        KINDS.iter().position(|k| *k == e.slot)
    }

    /// The table's number for armor at this level.
    pub(crate) fn step(&self, level: u8) -> f32 {
        usize::from(level).checked_sub(1).and_then(|i| self.rows.get(i)).map_or(0.0, |r| r.armour.0)
    }

    /// What it takes to bring a piece at `now` one level up. None if it cannot go higher or never could.
    pub fn next(&self, e: &Equipment, now: u8) -> Option<Attempt> {
        let kind = *self.kind.get(Self::kind(e)?)?;
        let row = self.rows.get(usize::from(now))?;
        if kind <= 0.0 || self.highest.get(&e.rarity).is_some_and(|most| now >= *most) {
            return None;
        }
        // Cut off after each step, as in the original.
        let gold = (self.gold.get(e.grade as usize)? * kind).trunc() * self.cost.get(e.rarity as usize)?;
        let failure = match (self.breaks_from.get(&e.rarity), row.penalty) {
            (Some(from), _) if now + 1 >= *from => Failure::Breaks,
            (None, 3) => Failure::Breaks,
            (_, 2 | 3) => Failure::Falls(row.falls),
            _ => Failure::Nothing,
        };
        Some(Attempt {
            gold: gold as i64,
            material: row.material,
            count: row.count,
            chance: 100.0 - row.fails / 1000.0,
            failure,
        })
    }

    /// What `level` levels are worth on this piece.
    pub fn raise(&self, e: &Equipment, level: u8) -> Raise {
        let mut out = Raise::default();
        let Some(row) = usize::from(level).checked_sub(1).and_then(|i| self.rows.get(i)) else { return out };
        let Some(kind) = Self::kind(e) else { return out };
        let rarity = self.strength.get(e.rarity as usize).copied().unwrap_or(1.0);
        let worth = |base: f32, weight: f32| (e.grade as f32 / weight + 1.0) * base * rarity;
        match kind {
            0 => {
                let base = worth(row.weapon, self.level[0]);
                let [physical, magical] = self.weapon_rates(e);
                let has = |stat: &str| e.ranges.get(stat).is_some_and(|r| r.1 != 0.0);
                out.physical_attack = if has("equipment physical attack") { (base * physical) as i32 } else { 0 };
                out.magical_attack = if has("equipment magical attack") { (base * magical) as i32 } else { 0 };
            }
            1 => {}
            2..7 => {
                out.physical_defense = worth(row.armour.0, self.level[1]) as i32;
                out.physical_cut = row.armour.1 * rarity;
            }
            _ => {
                out.magical_defense = worth(row.jewel.0, self.level[2]) as i32;
                out.magical_cut = row.jewel.1 * rarity;
            }
        }
        out
    }

    /// By the first class that can use it.
    fn weapon_rates(&self, e: &Equipment) -> [f32; 2] {
        let fits = |job: &str| e.jobs.iter().any(|j| job_name(j) == job || j == "all");
        let rates = self.weapons.iter().find(|(job, _)| fits(job)).map(|(_, rates)| rates.as_slice());
        let at = e.sub_type as usize * 2;
        let get = |i: usize| rates.and_then(|r| r.get(i)).copied().unwrap_or(1.0);
        [get(at), get(at + 1)]
    }

    /// Give a piece what its levels are worth.
    pub fn apply(&self, e: &mut Equipment, level: u8) {
        let r = self.raise(e, level);
        for (stat, more) in [("equipment physical attack", r.physical_attack), ("equipment magical attack", r.magical_attack)] {
            if let Some((low, high)) = e.ranges.get_mut(stat) {
                *low += f64::from(more);
                *high += f64::from(more);
            }
        }
        for (stat, more) in [
            ("equipment physical defense", r.physical_defense as f32),
            ("equipment magical defense", r.magical_defense as f32),
            ("physical damage cut", r.physical_cut),
            ("magical damage cut", r.magical_cut),
        ] {
            if more != 0.0 {
                *e.stats.0.entry(stat.into()).or_default() += f64::from(more);
            }
        }
    }
}

/// `at gunner` and `[at gunner]` are the same class.
fn job_name(job: &str) -> String {
    job.trim_matches(['[', ']']).to_lowercase()
}

/// Pairs of a rarity's name and a number.
fn by_rarity(s: &Script, tag: &str) -> HashMap<u32, u8> {
    let tokens = s.get(tag).unwrap_or_default();
    let pairs = tokens.windows(2).filter_map(|pair| match pair {
        [Token::Str(name), number] => {
            Some((RARITIES.iter().position(|r| r == name)? as u32, number.as_i64()? as u8))
        }
        _ => None,
    });
    pairs.collect()
}
