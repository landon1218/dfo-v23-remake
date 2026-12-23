use crate::{Content, name};
use anyhow::{Result, ensure};
use dfo_formats::{Token, normalize_path};

/// A box in world units: x along the screen, y into it, z up. Corner + size,
/// relative to the owner's position and facing right.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Box3 {
    pub pos: [f32; 3],
    pub size: [f32; 3],
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DamageType {
    #[default]
    Normal,
    SuperArmor,
    Unbreakable,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub enum GraphicEffect {
    #[default]
    None,
    LinearDodge,
    Dodge,
    Dark,
    Xor,
    Other(String),
}

#[derive(Debug, Clone)]
pub struct AniFrame {
    /// Sprite container (archive path without the `sprite/` prefix) and frame.
    /// `None` for an empty frame, which still has a duration.
    pub image: Option<(String, u32)>,
    pub pos: [f32; 2],
    pub scale: [f32; 2],
    /// Radians against the clock, about the animation's origin.
    pub rotate: f32,
    pub rgba: [u8; 4],
    pub interpolate: bool,
    pub effect: GraphicEffect,
    pub flip_x: bool,
    pub flip_y: bool,
    /// Milliseconds at normal speed.
    pub delay: u32,
    pub damage_type: DamageType,
    pub attack_boxes: Vec<Box3>,
    pub damage_boxes: Vec<Box3>,
    pub sound: Option<String>,
    pub flag: Option<i32>,
    pub loop_start: bool,
    pub loop_end: Option<u32>,
}

#[derive(Debug, Clone, Default)]
pub struct Ani {
    pub looped: bool,
    pub shadow: bool,
    pub frames: Vec<AniFrame>,
    /// Tags this reader does not know, so tests can report them.
    pub unknown: Vec<String>,
}

impl Default for AniFrame {
    fn default() -> Self {
        Self {
            image: None,
            pos: [0.0; 2],
            scale: [1.0; 2],
            rotate: 0.0,
            rgba: [255; 4],
            interpolate: false,
            effect: GraphicEffect::None,
            flip_x: false,
            flip_y: false,
            delay: 0,
            damage_type: DamageType::Normal,
            attack_boxes: Vec::new(),
            damage_boxes: Vec::new(),
            sound: None,
            flag: None,
            loop_start: false,
            loop_end: None,
        }
    }
}

impl Ani {
    pub fn load(content: &Content, path: &str) -> Result<Self> {
        Self::parse(&content.script(path)?.tokens)
    }

    pub fn parse(tokens: &[Token]) -> Result<Self> {
        let mut ani = Self::default();
        let mut at = 0;
        while at < tokens.len() {
            let Token::Tag(tag) = &tokens[at] else {
                at += 1;
                continue;
            };
            let values = &tokens[at + 1..];
            let end = values.iter().position(|t| matches!(t, Token::Tag(_) | Token::Close(_)));
            let values = &values[..end.unwrap_or(values.len())];
            at += 1 + values.len();

            let num = |i: usize| values.get(i).and_then(Token::as_f64).unwrap_or(0.0) as f32;
            let first = || values.first().and_then(name);
            if tag.strip_prefix("frame").is_some_and(|n| n.parse::<u32>().is_ok()) {
                ani.frames.push(AniFrame::default());
                continue;
            }
            let Some(frame) = ani.frames.last_mut() else {
                match tag.as_str() {
                    "loop" => ani.looped = num(0) != 0.0,
                    "shadow" => ani.shadow = num(0) != 0.0,
                    "frame max" => {}
                    _ => ani.unknown.push(tag.clone()),
                }
                continue;
            };
            let box3 = || -> Result<Box3> {
                ensure!(values.len() >= 6, "[{tag}] has {} numbers", values.len());
                Ok(Box3 { pos: [num(0), num(1), num(2)], size: [num(3), num(4), num(5)] })
            };
            match tag.as_str() {
                "image" => {
                    let file = values.first().and_then(Token::as_str).unwrap_or_default().trim();
                    frame.image = (!file.is_empty()).then(|| (normalize_path(file), num(1).max(0.0) as u32));
                }
                "image pos" => frame.pos = [num(0), num(1)],
                "image rate" => frame.scale = [num(0), num(1)],
                "image rotate" => frame.rotate = num(0),
                "rgba" => frame.rgba = std::array::from_fn(|i| num(i).clamp(0.0, 255.0) as u8),
                "interpolation" => frame.interpolate = num(0) != 0.0,
                "graphic effect" => {
                    frame.effect = match first().as_deref() {
                        None | Some("none" | "") => GraphicEffect::None,
                        Some("lineardodge") => GraphicEffect::LinearDodge,
                        Some("dodge") => GraphicEffect::Dodge,
                        Some("dark") => GraphicEffect::Dark,
                        Some("xor") => GraphicEffect::Xor,
                        Some(other) => GraphicEffect::Other(other.to_owned()),
                    }
                }
                "flip type" => match first().as_deref() {
                    Some("horizon") => frame.flip_x = true,
                    Some("vertical") => frame.flip_y = true,
                    Some("all") => (frame.flip_x, frame.flip_y) = (true, true),
                    _ => {}
                },
                "delay" => frame.delay = num(0).max(0.0) as u32,
                "damage type" => {
                    frame.damage_type = match first().as_deref() {
                        Some("superarmor") => DamageType::SuperArmor,
                        Some("unbreakable") => DamageType::Unbreakable,
                        _ => DamageType::Normal,
                    }
                }
                "attack box" => frame.attack_boxes.push(box3()?),
                "damage box" => frame.damage_boxes.push(box3()?),
                "play sound" => frame.sound = values.first().and_then(Token::as_str).map(str::to_owned),
                "set flag" => frame.flag = Some(num(0) as i32),
                "loop start" => frame.loop_start = true,
                "loop end" => frame.loop_end = Some(num(0).max(0.0) as u32),
                _ => ani.unknown.push(tag.clone()),
            }
        }
        Ok(ani)
    }

    pub fn duration(&self) -> u32 {
        self.frames.iter().map(|f| f.delay).sum()
    }
}
