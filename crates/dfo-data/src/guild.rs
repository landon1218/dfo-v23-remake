//! What guilds cost, how they grow and what they can learn. From `etc/guild.etc` and the two skills of guilds.

use crate::{Content, Skill};
use anyhow::{Context, Result};
use dfo_formats::Token;

/// Every class has these two in its own list, all alike.
const SKILLS: [(u16, &str); 2] = [(200, "skill/swordman/statusup.skl"), (201, "skill/swordman/experienceup.skl")];

/// One of the skills that all of a guild but its recruits have.
#[derive(Debug, Clone)]
pub struct GuildSkill {
    pub index: u16,
    pub name: String,
    pub explain: String,
    pub icon: (String, u32),
    pub max_level: u8,
    /// Points and gold for each level.
    pub points: u32,
    pub gold: i64,
    /// The level of the guild for the first level of the skill, and how many more for each after it.
    required: [u32; 2],
    /// What each level gives.
    levels: Vec<Vec<f64>>,
}

impl GuildSkill {
    /// The level a guild needs to learn this level of the skill.
    pub fn required(&self, level: u8) -> u32 {
        self.required[0] + self.required[1] * u32::from(level.saturating_sub(1))
    }

    pub fn worth(&self, level: u8) -> &[f64] {
        usize::from(level).checked_sub(1).and_then(|i| self.levels.get(i)).map_or(&[], Vec::as_slice)
    }
}

#[derive(Debug, Clone)]
pub struct GuildRules {
    /// Gold to found one.
    pub price: i64,
    /// Experience and gold it takes to leave each level behind.
    levels: Vec<(i64, i64)>,
    /// How many of a hundred monsters bring the guild something.
    pub chance: f64,
    /// Levels of a member, and what they bring then, in hundredths.
    weights: Vec<(u32, u32, f64)>,
    /// Gold for a letter to everyone.
    pub letter: i64,
    pub skills: Vec<GuildSkill>,
}

impl GuildRules {
    pub fn load(content: &Content) -> Result<Self> {
        let s = content.script("etc/guild.etc")?;
        let rows = |tag: &str| s.numbers(tag).unwrap_or_default();
        let skill = |(index, file): (u16, &str)| -> Result<GuildSkill> {
            let (skill, s) = (Skill::load(content, file)?, content.script(file)?);
            let number = |tag: &str| {
                let values = s.block(tag).or_else(|| s.get(tag)).unwrap_or_default();
                values.iter().find_map(Token::as_f64).unwrap_or(0.0)
            };
            let info: Vec<f64> = s.block("level info").unwrap_or_default().iter().filter_map(Token::as_f64).collect();
            let (many, values) = info.split_first().context("a guild skill does nothing")?;
            Ok(GuildSkill {
                index,
                icon: skill.icons.first().cloned().unwrap_or_default(),
                max_level: skill.most(0, u32::MAX).min(skill.max_level) as u8,
                points: number("purchase gsp") as u32,
                gold: number("purchase gold") as i64,
                required: [skill.required_level, skill.required_level_step],
                levels: values.chunks_exact((*many as usize).max(1)).map(<[f64]>::to_vec).collect(),
                name: skill.name,
                explain: skill.explain,
            })
        };
        Ok(Self {
            price: s.i64("guild create cost").context("founding a guild has no price")?,
            levels: rows("guild levelup cost").chunks_exact(3).map(|r| (r[1] as i64, r[2] as i64)).collect(),
            chance: s.f64("guild exp prob").unwrap_or(0.0),
            weights: rows("guild exp weight").chunks_exact(3).map(|r| (r[0] as u32, r[1] as u32, r[2])).collect(),
            letter: s.i64("guild mail").unwrap_or(0),
            skills: SKILLS.into_iter().map(skill).collect::<Result<_>>()?,
        })
    }

    pub fn highest(&self) -> u32 {
        self.levels.len() as u32
    }

    /// Experience and gold for the next level; nothing at the highest.
    pub fn next(&self, level: u32) -> Option<(i64, i64)> {
        self.levels.get((level as usize).checked_sub(1)?).filter(|_| level < self.highest()).copied()
    }

    /// What a member of this level brings the guild now and then.
    pub fn brings(&self, level: u32) -> i64 {
        let row = self.weights.iter().find(|(from, to, _)| (*from..=*to).contains(&level));
        row.map_or(0, |(.., weight)| (weight / 100.0).round() as i64)
    }
}
