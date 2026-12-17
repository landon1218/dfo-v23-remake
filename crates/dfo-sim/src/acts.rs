//! Skills as data. The original's `.skl` holds a skill's numbers; what the
//! fighter does with them was code, and is now a small script beside it:
//! `skill/<job>/<name>.skl` is performed by `remake/skill/<job>/<name>.act`.

use crate::{
    actor::{Act, ActStep, Swing},
    body::{Library, Motion},
    rules::Boost,
};
use anyhow::{Context, Result, bail};
use dfo_data::{AttackInfo, Skill, name};
use dfo_formats::Script;
use std::sync::Arc;

/// Between the values for the first and the last level.
fn at_level([first, last]: [f32; 2], level: usize, max_level: u32) -> f32 {
    first + (last - first) * (level.saturating_sub(1) as f32 / max_level.saturating_sub(1).max(1) as f32).min(1.0)
}

impl Library {
    /// All of a class's skills by index. `job` is the name in its `.chr`.
    pub fn skill_list(&self, job: &str) -> Result<dfo_data::List> {
        self.content.list(&format!("skill/{}skill.lst", job.replace(' ', "")))
    }

    /// How to perform a skill, or `None` while nobody has written its script.
    pub fn act(&self, job: &str, skill: u16, level: u8) -> Result<Option<Act>> {
        let list = self.skill_list(job)?;
        let file = list.get(&i32::from(skill)).with_context(|| format!("{job} has no skill {skill}"))?;
        let script = format!("remake/{}.act", file.trim_end_matches(".skl"));
        if !self.content.exists(&script) {
            return Ok(None);
        }
        let info = Skill::load(&self.content, file)?;
        let level = usize::from(level.max(1));
        let row = info.dungeon.levels.get(level - 1).or(info.dungeon.levels.last()).cloned().unwrap_or_default();
        let script_text = self.content.script(&script)?;
        let steps = script_text
            .blocks("step")
            .map(|tokens| self.act_step(&Script { tokens: tokens.to_vec() }, &row, &info.dungeon.static_data))
            .collect::<Result<Vec<_>>>()
            .with_context(|| script.clone())?;
        if steps.is_empty() {
            bail!("{script} has no [step]");
        }
        Ok(Some(Act {
            skill,
            mp: at_level(info.dungeon.mp, level, info.max_level),
            cooldown_ms: at_level(info.dungeon.cooldown_ms, level, info.max_level),
            steps,
        }))
    }

    fn act_step(&self, s: &Script, row: &[f32], fixed: &[f32]) -> Result<ActStep> {
        let motion = s.get("motion").context("a step needs a [motion]")?;
        let kind = motion.first().and_then(name).unwrap_or_default();
        let index = motion.get(1).and_then(|t| t.as_i64()).unwrap_or(0) as u8;
        let motion = match kind.as_str() {
            "attack" => Motion::Attack(index),
            "etc" => Motion::Etc(index),
            other => bail!("unknown motion `{other}`"),
        };
        let column = |tag: &str| -> Result<Option<f32>> {
            let Some(i) = s.i64(tag) else { return Ok(None) };
            row.get(i as usize).copied().map(Some).with_context(|| format!("[{tag}] {i} is not in the skill"))
        };
        let swing = match s.str("attack") {
            Some(file) => {
                let mut swing = Swing::new(Arc::new(AttackInfo::load(&self.content, file)?));
                swing.boost = Boost { rate: column("rate column")?.unwrap_or(100.0) * 0.01, add: 0.0 };
                swing.lift = column("lift column")?.unwrap_or(swing.lift);
                swing.push = column("push column")?.unwrap_or(swing.push);
                Some(swing)
            }
            None => None,
        };
        let slide = match s.numbers("slide static") {
            Some(at) => {
                let get = |i: usize| at.get(i).and_then(|&n| fixed.get(n as usize)).copied().unwrap_or(0.0);
                [get(0), get(1), get(0) + get(2), get(1) + get(3)]
            }
            None => [0.0; 4],
        };
        Ok(ActStep {
            motion,
            swing,
            slide,
            cast: s.get("cast speed").is_some(),
            superarmor: s.get("superarmor").is_some(),
            launch: None,
        })
    }
}
