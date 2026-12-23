use crate::{Content, path, paths, tag_name};
use anyhow::{Context, Result};
use dfo_formats::{Script, Token};
use std::collections::BTreeMap;

/// Named numbers exactly as the scripts spell them (`hp max`, `move speed`…).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Stats(pub BTreeMap<String, f64>);

impl Stats {
    pub fn get(&self, stat: &str) -> f64 {
        self.0.get(stat).copied().unwrap_or(0.0)
    }

    pub fn add_scaled(&mut self, other: &Self, times: f64) {
        for (stat, value) in &other.0 {
            *self.0.entry(stat.clone()).or_default() += value * times;
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Growth {
    /// Added per level.
    pub per_level: Stats,
    /// Skill index and level granted on taking this job.
    pub skills: Vec<(i32, i32)>,
}

/// How a weapon type feels on hit, from `[weapon hit info]`.
#[derive(Debug, Clone)]
pub struct WeaponHit {
    pub cut: bool,
    pub blood: bool,
    pub hit_stop: f32,
    pub hit_delay: f32,
}

#[derive(Debug, Clone)]
pub struct Character {
    pub job: String,
    pub growth_names: Vec<String>,
    pub width: [f32; 2],
    pub initial: Stats,
    pub initial_skills: Vec<(i32, i32)>,
    /// `[growtype 1]` (the base class) first.
    pub growth: Vec<Growth>,
    /// `[awakening 1]`.. skills granted on awakening, if defined in the `.chr` file.
    pub awakening_skills: Vec<Vec<(i32, i32)>>,
    /// `waiting`, `move`, `jump`, `damage 1`… to animation path.
    pub motions: BTreeMap<String, String>,
    pub attack_motions: Vec<Option<String>>,
    /// Skill motions and attacks. The client refers to them by position.
    pub etc_motions: Vec<Option<String>>,
    pub jump_attack: Option<String>,
    pub dash_attack: Option<String>,
    pub attacks: Vec<Option<String>>,
    pub etc_attacks: Vec<Option<String>>,
    pub weapon_hits: Vec<WeaponHit>,
    pub body_image: Option<String>,
    /// Sound tags per weapon type: swing, hard swing, hit, hard hit.
    pub weapon_sounds: Vec<Vec<String>>,
}

fn pairs(tokens: &[Token]) -> Vec<(i32, i32)> {
    let numbers: Vec<i32> = tokens.iter().filter_map(|t| Some(t.as_i64()? as i32)).collect();
    numbers.chunks_exact(2).map(|p| (p[0], p[1])).collect()
}

fn stats(tokens: &[Token]) -> Stats {
    let mut out = Stats::default();
    for pair in tokens.windows(2) {
        if let (Token::Tag(tag), Some(value)) = (&pair[0], pair[1].as_f64()) {
            if tag != "skill" && tag != "module damage rate" {
                out.0.entry(tag.clone()).or_insert(value);
            }
        }
    }
    out
}

/// Motion name if this tag names a single animation.
pub(crate) fn motion_name(tag: &str) -> Option<String> {
    let (before, after) = tag.split_once(" motion")?;
    (!matches!(before, "attack" | "etc")).then(|| format!("{before}{after}"))
}

impl Character {
    /// The numbers of all skills that come with an awakening.
    pub fn awakening(&self) -> Vec<u16> {
        self.awakening_skills.iter().flatten().map(|(skill, _)| *skill as u16).collect()
    }

    pub fn load(content: &Content, file: &str) -> Result<Self> {
        let s = content.script(file)?;
        // Stat sections have no closing tag: each runs until the next one starts.
        let is_start = |n: &str| {
            n == "initial value"
                || n.strip_prefix("growtype ").is_some_and(|n| n.parse::<u32>().is_ok())
                || n.starts_with("awakening ")
                || n.contains(" motion")
        };
        let starts: Vec<(usize, &str)> = s
            .tokens
            .iter()
            .enumerate()
            .filter_map(|(i, t)| match t {
                Token::Tag(n) if is_start(n) => Some((i, n.as_str())),
                _ => None,
            })
            .collect();
        let section = |want: &str| {
            let at = starts.iter().position(|(_, n)| *n == want)?;
            let end = starts.get(at + 1).map_or(s.tokens.len(), |(i, _)| *i);
            Some(Script { tokens: s.tokens[starts[at].0 + 1..end].to_vec() })
        };
        let skills = |section: &Script| section.block("skill").map(pairs).unwrap_or_default();

        let initial = section("initial value").context("no [initial value]")?;
        let growth = (1..)
            .map_while(|i| section(&format!("growtype {i}")))
            .map(|g| Growth { per_level: stats(&g.tokens), skills: skills(&g) })
            .collect();
        let awakening_skills = (1..)
            .map_while(|i| section(&format!("awakening {i}")))
            .map(|a| skills(&a))
            .collect();
        let mut motions = BTreeMap::new();
        for token in &s.tokens {
            if let Token::Tag(tag) = token {
                motions.extend(motion_name(tag).and_then(|name| Some((name, path(&s, file, tag)?))));
            }
        }
        let weapon_hits = s.all("weapon hit info").next().unwrap_or_default();
        let weapon_hits = weapon_hits
            .chunks_exact(6)
            .map(|c| WeaponHit {
                cut: c[0].as_str() == Some("[cut]"),
                blood: c[1].as_str() == Some("[blood]"),
                hit_stop: c[2].as_f64().unwrap_or(0.0) as f32,
                hit_delay: c[3].as_f64().unwrap_or(1.0) as f32,
            })
            .collect();
        let width = s.numbers("width").unwrap_or_default();
        let names = s.get("growtype name").unwrap_or_default();
        Ok(Self {
            job: tag_name(&s, "job").context("no [job]")?,
            growth_names: names.iter().filter_map(|t| content.display(t)).collect(),
            width: [0, 1].map(|i| width.get(i).copied().unwrap_or(0.0) as f32),
            initial: stats(&initial.tokens),
            initial_skills: skills(&initial),
            growth,
            awakening_skills,
            motions,
            attack_motions: paths(&s, file, "attack motion"),
            etc_motions: paths(&s, file, "etc motion"),
            jump_attack: path(&s, file, "jumpattack info"),
            dash_attack: path(&s, file, "dashattack info"),
            attacks: paths(&s, file, "attack info"),
            etc_attacks: paths(&s, file, "etc attack info"),
            weapon_hits,
            body_image: s.str("body image path").map(dfo_formats::normalize_path),
            weapon_sounds: s
                .blocks("weapon wav")
                .map(|b| b.iter().filter_map(|t| Some(t.as_str()?.to_owned())).collect())
                .collect(),
        })
    }

    /// Display name for a grow type (0 = base class, 1..4 = subclass).
    pub fn grow_name(&self, grow_type: usize) -> &str {
        self.growth_names
            .get(grow_type)
            .filter(|n| !n.is_empty())
            .or_else(|| self.growth_names.first().filter(|n| !n.is_empty()))
            .map(String::as_str)
            .unwrap_or(&self.job)
    }

    /// Stats at `level` for a grow type (0 = base class).
    pub fn stats_at(&self, level: u32, grow_type: usize) -> Stats {
        let mut out = self.initial.clone();
        if let Some(growth) = self.growth.get(grow_type).or(self.growth.first()) {
            out.add_scaled(&growth.per_level, f64::from(level.saturating_sub(1)));
        }
        out
    }
}
