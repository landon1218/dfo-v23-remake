//! `.ptl` scripts: how a source throws out pictures or objects. A projectile is
//! an object thrown by one of these, so its speed and range are here.

use crate::{Content, Layer, cursor::Cursor, name, resolve};
use anyhow::Result;
use dfo_formats::Token;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Path {
    #[default]
    Still,
    Straight,
    Sine,
    Cosine,
}

/// Movement along one axis.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Travel {
    pub path: Path,
    /// Speed, or how far it swings; from a first to a last value.
    pub first: [f32; 2],
    /// How long one swing takes.
    pub second: [f32; 2],
}

/// How values get from their first to their last, once per changing term.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Change {
    #[default]
    Repeat,
    Stay,
    PingPong,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Landing {
    #[default]
    Pierce,
    Slide,
    Stop,
    Vanish,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Thrown {
    Picture { file: String, frame: u32 },
    Animation(String),
    Object(i32),
}

#[derive(Debug, Clone, Default)]
pub struct Particle {
    pub travel: [Travel; 3],
    pub term_ms: f32,
    pub change: Change,
    pub gravity: f32,
    /// Degrees: sideways turn, upward tilt and spin.
    pub angle: [f32; 3],
    /// How wide the directions spread, on a disc or as two separate ranges.
    pub spread: [f32; 2],
    pub round_spread: bool,
    pub life_ms: f32,
    pub landing: Landing,
    /// Opacity in percent at the start and at the end of its life.
    pub fade: [f32; 2],
    /// How many a second, or `None` for all at once.
    pub rate: Option<f32>,
    /// 0 is no limit.
    pub max: u32,
    pub source_ms: f32,
    pub area: [f32; 3],
    /// Values vary by half this many percent either way.
    pub vary: f32,
    /// Take the things in turn rather than at random.
    pub in_order: bool,
    pub things: Vec<Thrown>,
    pub layer: Option<Layer>,
    pub unknown: Vec<String>,
}

impl Particle {
    pub fn load(content: &Content, file: &str) -> Result<Self> {
        let s = content.script(file)?;
        let file = dfo_formats::normalize_path(file);
        let mut c = Cursor::new(&s.tokens);
        let mut p = Self { fade: [100.0; 2], ..Self::default() };
        let (mut axis, mut objects) = (0, false);
        while let Some(token) = c.next() {
            let Token::Tag(tag) = token else { continue };
            let word = |c: &mut Cursor| c.next().and_then(name).unwrap_or_default();
            match tag.as_str() {
                "x axis" => axis = 0,
                "y axis" => axis = 1,
                "z axis" => axis = 2,
                "move type" => {
                    p.travel[axis].path = match word(&mut c).as_str() {
                        "straight line" => Path::Straight,
                        "sin" => Path::Sine,
                        "cos" => Path::Cosine,
                        _ => Path::Still,
                    }
                }
                "move variable 1" => p.travel[axis].first = c.array(),
                "move variable 2" => p.travel[axis].second = c.array(),
                "changing term" => p.term_ms = c.int() as f32,
                "changing type" => {
                    p.change = match word(&mut c).as_str() {
                        "keep last value" => Change::Stay,
                        "ping pong" => Change::PingPong,
                        _ => Change::Repeat,
                    }
                }
                "gravity" => p.gravity = c.take_number().unwrap_or(0.0),
                "rotation angle" => p.angle = c.array(),
                "rotation angle range type" => p.round_spread = word(&mut c) == "circle",
                "rotation angle variable" => p.spread = c.array(),
                "life time" => p.life_ms = c.take_number().unwrap_or(0.0),
                "landing type" => {
                    p.landing = match word(&mut c).as_str() {
                        "slide" => Landing::Slide,
                        "stop" => Landing::Stop,
                        "vanish" => Landing::Vanish,
                        _ => Landing::Pierce,
                    }
                }
                "transparent value" => p.fade = c.array(),
                "creation frequency" => p.rate = c.take_number().filter(|r| *r >= 0.0),
                "maximum create number" => p.max = c.int().max(0) as u32,
                "maximum create time" => p.source_ms = c.take_number().unwrap_or(0.0),
                "create area size" => p.area = c.array(),
                "random range" => p.vary = c.take_number().unwrap_or(0.0),
                "how to create object" => p.in_order = word(&mut c) == "in order",
                "object type" => objects = word(&mut c) == "passive object",
                "object" => {
                    let mut c = c.block("object");
                    while let Some(thing) = c.take_str() {
                        let number = c.int();
                        p.things.push(match thing.trim() {
                            _ if objects => Thrown::Object(number),
                            f if f.to_lowercase().ends_with(".ani") => Thrown::Animation(resolve(&file, f)),
                            f => Thrown::Picture { file: dfo_formats::normalize_path(f), frame: number.max(0) as u32 },
                        });
                    }
                }
                "layer" => p.layer = c.next().and_then(Layer::parse),
                // An editor's preview position, corner cases of drawing and how much to draw on slow computers.
                "creation pos" | "create area rotation angle" | "create pos correct" | "display effect rate" => {}
                other => p.unknown.push(other.to_owned()),
            }
        }
        Ok(p)
    }

    /// Progress from first to last value after this long.
    fn progress(&self, ms: f32) -> f32 {
        let term = if self.term_ms > 0.0 { self.term_ms } else { self.life_ms };
        if term <= 0.0 {
            return 0.0;
        }
        let t = ms / term;
        match self.change {
            Change::Repeat => t.fract(),
            Change::Stay => t.min(1.0),
            Change::PingPong => 1.0 - (t % 2.0 - 1.0).abs(),
        }
    }

    /// Speed along each axis after this long, before turning it to its direction.
    pub fn speed(&self, ms: f32) -> [f32; 3] {
        let t = self.progress(ms);
        self.travel.map(|axis| {
            let at = |[from, to]: [f32; 2]| from + (to - from) * t;
            let turn = std::f32::consts::TAU;
            match axis.path {
                Path::Still => 0.0,
                Path::Straight => at(axis.first),
                // The size of the swing and its period give the place; this is how fast that changes.
                Path::Sine | Path::Cosine => {
                    let period = at(axis.second).max(1.0);
                    let angle = ms / period * turn;
                    let slope = if axis.path == Path::Sine { angle.cos() } else { -angle.sin() };
                    at(axis.first) * turn * 1000.0 / period * slope
                }
            }
        })
    }
}
