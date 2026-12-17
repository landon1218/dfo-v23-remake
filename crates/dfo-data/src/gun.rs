//! How guns shoot: `etc/gunnerdefaultguninfo.etc`, and what a weapon changes about it.

use crate::{Content, Equipment};
use anyhow::{Context, Result};
use dfo_formats::Token;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Gun {
    /// Shots in a row on the ground, not counting that the last one is always
    /// fired from the other hand.
    pub shots: u32,
    pub jump_shots: u32,
    /// A shot in the air pushes back, and up, at this speed.
    pub recoil: f32,
    /// From the press to the shot, and from the shot until the next may start.
    pub reaction_ms: f32,
    pub delay_ms: f32,
    /// 1 is normal.
    pub reload_speed: f32,
    pub rapid_speed: f32,
    pub walk_delay_ms: f32,
    /// Chance in a thousand that a bullet goes on through whom it hits.
    pub piercing: f32,
    pub draw_speed: f32,
    /// Particle files that send the bullets: level, low and in the air.
    pub bullets: [String; 3],
    pub shot_sound: String,
    pub last_shot_sound: String,
    pub hit_sound: String,
    pub head_hit_sound: String,
}

impl Gun {
    pub fn load(content: &Content, file: &str, weapon: &Equipment) -> Result<Self> {
        let s = content.script(file)?;
        let kind = i64::from(weapon.sub_type);
        let own = |t: &&[Token]| t.first().and_then(Token::as_i64) == Some(kind);
        let nth = s.all("sub type").position(|t| own(&t)).with_context(|| format!("{file}: no gun of kind {kind}"))?;
        let numbers = s.all("integer").nth(nth).unwrap_or_default();
        let strings = s.all("string").nth(nth).unwrap_or_default();
        // The weapon's own values count unless they are missing, -1 or empty.
        let number = |i: usize| {
            let own = weapon.int_data.get(i).copied().filter(|&v| v != -1);
            own.or_else(|| numbers.get(i)?.as_i64()).unwrap_or(0) as f32
        };
        let string = |i: usize| {
            let own = weapon.string_data.get(i).map(String::as_str).filter(|v| !v.is_empty());
            own.or_else(|| strings.get(i)?.as_str()).unwrap_or_default().to_owned()
        };
        Ok(Self {
            shots: number(0).max(1.0) as u32,
            jump_shots: number(1).max(1.0) as u32,
            recoil: number(2),
            reaction_ms: number(3),
            delay_ms: number(4),
            reload_speed: number(5) / 1000.0,
            rapid_speed: number(6) / 100.0,
            walk_delay_ms: number(7),
            piercing: number(8),
            draw_speed: number(9) / 1000.0,
            bullets: [0, 1, 2].map(string),
            shot_sound: string(3),
            last_shot_sound: string(4),
            hit_sound: string(5),
            head_hit_sound: string(6),
        })
    }
}
