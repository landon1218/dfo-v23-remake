use crate::{Content, resolve};
use anyhow::{Context, Result};
use dfo_formats::Token;

/// The small companion of whoever wears one.
#[derive(Debug, Clone, Default)]
pub struct Creature {
    pub name: String,
    pub stay: String,
    /// Those that fly have none and only ever hover.
    pub walk: Option<String>,
    pub run: Option<String>,
    /// How far above the ground it flies, 0 for those on foot.
    pub height: f32,
    /// Pixels a second along x and y.
    pub speed: [f32; 2],
    /// It looks where it goes.
    pub turns: bool,
    /// Moves its picture in the bag.
    pub shift: [f32; 2],
}

impl Creature {
    pub fn load(content: &Content, file: &str) -> Result<Self> {
        let s = content.script(file)?;
        let number = |tag: &str| s.f64(tag).unwrap_or(0.0) as f32;
        let ani = |tag: &str| {
            let path = s.get(tag)?.first().and_then(Token::as_str).filter(|p| !p.trim().is_empty())?;
            Some(resolve(file, path)).filter(|p| content.exists(p))
        };
        // Straight and slanting for x, then the same for y.
        let speed: Vec<f32> = s.numbers("move speed").unwrap_or_default().iter().map(|&n| n as f32).collect();
        Ok(Self {
            name: content.tag_text(&s, "name"),
            stay: ani("basic motion").context("it has no animation")?,
            walk: ani("walk motion"),
            run: ani("run motion"),
            height: number("floating height"),
            speed: [speed.first().copied().unwrap_or(286.0), speed.get(2).copied().unwrap_or(114.0)],
            turns: s.i64("direction correct").unwrap_or(1) != 0,
            shift: [number("revision x"), number("revision y")],
        })
    }
}
