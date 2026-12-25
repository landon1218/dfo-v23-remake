//! Whatever is seen for a moment: sparks, blood, flying bits, numbers, flashes.
//! The files are the original's; which one shows when was in its code. What was
//! found there is written down in `docs/PARITY.md`, "Hits and deaths".

use crate::{
    assets::{Assets, Corpse, Costume, Ink},
    paint::{Band, Painter, Spot, frame_at},
    stage::{VIEW, band},
};
use dfo_data::{Ani, AniFrame, Landing, Particle, Thrown};
use dfo_sim::{Flight, Glow, Id, Rng, Slant, Spark, Status, scatter};
use godot::prelude::*;
use std::{collections::VecDeque, f32::consts::TAU, rc::Rc, sync::Arc};

/// Where a fighter is this instant, for effects that stay with one.
#[derive(Clone, Copy)]
pub struct Host {
    pub pos: [f32; 3],
    pub left: bool,
    pub statuses: u32,
    pub scale: f32,
    /// How many frames of its motion are over up to the last one that waits for its player, or 0.
    pub waited: usize,
}

/// Frames as long as this wait until the player lets go.
pub const WAITS_MS: u32 = 5000;

/// How a skill's effect goes with whoever performs it.
pub struct Tie {
    pub file: String,
    /// Goes round until it is taken off.
    pub stay: bool,
    pub rate: f32,
}

/// An animation that plays once.
pub struct Shot {
    pub ani: Rc<Ani>,
    /// Stays with this one; `pos` then counts from there.
    pub on: Option<Id>,
    pub pos: [f32; 3],
    pub left: bool,
    pub scale: f32,
    /// In front of, or if negative behind, things at the same depth.
    pub ahead: f32,
    pub since: f64,
    pub tie: Option<Tie>,
    /// Frames whose sounds were played already.
    pub heard: usize,
}

impl Shot {
    pub fn new(ani: Rc<Ani>, pos: [f32; 3], left: bool, since: f64) -> Self {
        Self { ani, on: None, pos, left, scale: 1.0, ahead: 0.5, since, tie: None, heard: 0 }
    }

    /// One that stays with a fighter.
    pub fn with(ani: Rc<Ani>, host: Id, left: bool, since: f64) -> Self {
        Self { on: Some(host), ..Self::new(ani, [0.0; 3], left, since) }
    }

    fn age(&self, clock: f64) -> f32 {
        (clock - self.since).max(0.0) as f32 * self.tie.as_ref().map_or(1.0, |t| t.rate)
    }

    fn stays(&self) -> bool {
        self.tie.as_ref().is_some_and(|t| t.stay)
    }

    /// When the frame begins and ends that a worn one waits in until it is taken off, if it has any.
    fn wait(&self) -> Option<(f32, f32)> {
        let n = self.ani.frames.iter().position(|f| f.delay >= WAITS_MS)?;
        let start: u32 = self.ani.frames[..n].iter().map(|f| f.delay).sum();
        self.stays().then_some((start as f32, (start + self.ani.frames[n].delay) as f32))
    }

    /// Go on as if it were `ms` old.
    fn turn_to(&mut self, ms: f32, clock: f64) {
        self.since = clock - f64::from(ms / self.tie.as_ref().map_or(1.0, |t| t.rate).max(0.01));
    }
}

/// One thing thrown out by a source.
struct Speck {
    ani: Rc<Ani>,
    flight: Flight,
    path: Arc<Particle>,
    pos: [f32; 3],
    left: bool,
    scale: f32,
    since: f64,
    still: bool,
}

/// Pictures one behind the other, each turned the way it goes: a head, if there is one, and what follows it.
struct Chain {
    pictures: Vec<Rc<Ani>>,
    /// How many ms each is behind the one before.
    gap: f32,
    way: Way,
    since: f64,
}

enum Way {
    /// From a place to so high on this one: how long it takes and how far it swings aside.
    Dart { from: [f32; 3], to: Id, up: f32, ms: f32, bow: f32 },
    /// Round and round this one: the part of the circle where it began, how far, how high and how long a round takes.
    Round { file: String, host: Id, part: f32, radius: f32, up: f32, ms: f32 },
    /// After this one, along the places where it was.
    After { file: String, host: Id, places: VecDeque<(f64, [f32; 3])> },
}

impl Chain {
    /// Where on its way it was then.
    fn place(&self, clock: f64, host: &impl Fn(Id) -> Option<Host>) -> Option<[f32; 3]> {
        match &self.way {
            Way::Dart { from, to, up, ms, bow } => {
                let part = (clock - self.since) as f32 / ms.max(1.0);
                let goal = host(*to)?.pos;
                let goal = [goal[0], goal[1], goal[2] + up];
                let mut pos = [0, 1, 2].map(|i| from[i] + (goal[i] - from[i]) * part * part);
                pos[2] += bow * 4.0 * part * (1.0 - part);
                (0.0..=1.0).contains(&part).then_some(pos)
            }
            Way::Round { host: id, part, radius, up, ms, .. } => {
                let h = host(*id)?;
                let (sin, cos) = ((part + (clock - self.since) as f32 / ms.max(1.0)) * TAU).sin_cos();
                Some([h.pos[0] + cos * radius, h.pos[1] + sin * radius * 0.35, h.pos[2] + up])
            }
            Way::After { places, .. } => {
                let next = places.iter().position(|(at, _)| *at >= clock)?;
                let ((a, from), (b, to)) = (*places.get(next.checked_sub(1)?)?, places[next]);
                let part = ((clock - a) / (b - a).max(0.001)) as f32;
                Some([0, 1, 2].map(|i| from[i] + (to[i] - from[i]) * part))
            }
        }
    }

    fn paint(
        &self,
        assets: &Assets,
        painter: &mut Painter,
        clock: f64,
        host: &impl Fn(Id) -> Option<Host>,
        screen: &impl Fn([f32; 3]) -> Vector2,
    ) {
        for (i, ani) in self.pictures.iter().enumerate().rev() {
            let then = clock - f64::from(self.gap) * i as f64;
            let Some(pos) = self.place(then, host) else { continue };
            let mut spot = Spot::new(Band::Stand, pos[1] + 0.6 - i as f32 * 0.01, screen(pos));
            if let Some(before) = self.place(then - 8.0, host).filter(|_| i > 0) {
                let way = screen(pos) - screen(before);
                spot.turn = if way.length() > 0.1 { way.y.atan2(way.x) } else { 0.0 };
            }
            painter.play(assets, ani, (clock - self.since) as f32, true, &[0], spot);
        }
    }
}

/// What a source of specks is bound to.
#[derive(Clone, PartialEq)]
enum From {
    Place,
    /// Goes on for as long as this one has the status.
    Status(Id, Status),
    /// Goes along with this one until it is told to stop: the file, and where on the body.
    Body(Id, String, [f32; 3]),
}

/// Throws out specks, all at once or for a while.
struct Source {
    path: Arc<Particle>,
    things: Vec<Rc<Ani>>,
    from: From,
    pos: [f32; 3],
    left: bool,
    scale: f32,
    since: f64,
    made: u32,
}

/// Whose number it is, which gives its colour.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Whose {
    Mine,
    AgainstMe,
    Other,
    /// What a potion gives back.
    Health,
    Mana,
}

struct Number {
    digits: Vec<u32>,
    pos: [f32; 3],
    critical: bool,
    /// From poison and the like rather than a blow.
    wound: bool,
    since: f64,
}

/// Changes of a fighter's own picture, asked for by scripts.
#[derive(Default, Clone)]
pub struct Mood {
    tint: Option<Tint>,
    outline: Option<[f32; 4]>,
    /// Start and length of a cast.
    pub casting: Option<(f64, f32)>,
    pub says: Option<(String, f64)>,
    /// The face it shows, and since when.
    pub face: Option<(String, f64)>,
}

#[derive(Clone, Copy)]
struct Tint {
    colour: [f32; 4],
    size: f32,
    change_ms: f32,
    since: f64,
    ends: f64,
}

/// How long a line stays over someone's head.
pub const SPEECH_MS: f64 = 3500.0;
/// How long a face shows in its balloon, which is ours, and what the balloon takes to open.
pub const FACE_MS: f64 = 3000.0;
pub const FACE_WAITS_MS: f64 = 200.0;
/// The same for whoever keeps a tower, who has more to say.
pub const FLOOR_SPEECH_MS: f64 = 6000.0;

impl Mood {
    pub fn change(&mut self, colour: [f32; 4], size: Option<f32>, change_ms: f32, life_ms: f32, since: f64) {
        let ends = if life_ms > 0.0 { since + f64::from(life_ms) } else { f64::INFINITY };
        self.tint = Some(Tint { colour, size: size.unwrap_or(1.0), change_ms: change_ms.max(1.0), since, ends });
    }

    pub fn edge_with(&mut self, colour: Option<[f32; 4]>) {
        self.outline = colour;
    }

    /// The colour and size of its picture now.
    pub fn look(&self, clock: f64) -> (Color, f32) {
        let Some(t) = self.tint.filter(|t| clock < t.ends) else { return (Color::WHITE, 1.0) };
        let back = (t.ends - clock) as f32 / t.change_ms;
        let part = ((clock - t.since) as f32 / t.change_ms).min(back).clamp(0.0, 1.0);
        let [r, g, b, a] = t.colour.map(|c| 1.0 + (c / 255.0 - 1.0) * part);
        (Color::from_rgba(r, g, b, a), 1.0 + (t.size - 1.0) * part)
    }

    /// The edge drawn around it: what it suffers from, or what a script wants.
    pub fn edge(&self, statuses: u32, clock: f64) -> Option<Color> {
        // The original's edge swells and fades every 0.7 seconds.
        let swell = ((clock * 0.008_975_979).sin() as f32 + 1.0) / 2.0;
        let has = |s: Status| statuses & s.bit() != 0;
        if has(Status::Poison) {
            return Some(Color::from_rgba(1.0, 0.0, 1.0, swell));
        }
        if has(Status::Burn) || has(Status::Bleeding) {
            return Some(Color::from_rgba(1.0, 0.0, 0.0, swell));
        }
        self.outline.map(|c| {
            let [r, g, b, a] = c.map(|c| c / 255.0);
            Color::from_rgba(r, g, b, if a > 0.0 { a } else { 1.0 })
        })
    }
}

/// `[flash screen]`: fade in, hold, fade out, strength out of 255, colour; and its start.
struct Flash([f32; 7], f64);

/// Who makes it dark, from which shade to which, and since when.
struct Dark(Id, [f32; 2], f64);

impl Dark {
    fn shade(&self, clock: f64) -> f32 {
        let [from, to] = self.1;
        from + (to - from) * ((clock - self.2) as f32 / 400.0).clamp(0.0, 1.0)
    }
}

#[derive(Default)]
pub struct Effects {
    shots: Vec<Shot>,
    specks: Vec<Speck>,
    sources: Vec<Source>,
    chains: Vec<Chain>,
    numbers: Vec<Number>,
    flashes: Vec<Flash>,
    darks: Vec<Dark>,
    /// Strength, length and start.
    shakes: Vec<(f32, f32, f64)>,
    /// Place, size, length and start.
    warnings: Vec<([f32; 3], f32, f32, f64)>,
    dice: Dice,
}

struct Dice(Rng);

impl Default for Dice {
    fn default() -> Self {
        Self(Rng(0x2545_f491))
    }
}

const MOST_SPECKS: usize = 600;
const SPARKS: &str = "common/hiteffect/animation";
const DIGITS: &str = "common/etc/combo.img";

impl Effects {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    // ---- things that happen ----

    pub fn shot(&mut self, shot: Shot) {
        self.shots.push(shot);
    }

    /// Put an effect on a fighter. One that stays is there only once.
    pub fn tie(&mut self, shot: Shot) {
        if let (Some(Tie { file, stay: true, .. }), Some(host)) = (&shot.tie, shot.on) {
            self.untie(host, file);
        }
        self.shots.push(shot);
    }

    /// Take one off. One that waited for this in a long frame plays the rest of itself first.
    pub fn let_go(&mut self, host: Id, file: &str, clock: f64) {
        for s in self.shots.iter_mut().filter(|s| s.on == Some(host) && s.tie.as_ref().is_some_and(|t| t.file == file)) {
            if let Some((_, end)) = s.wait().filter(|&(start, _)| s.age(clock) >= start) {
                s.turn_to(end, clock);
                if let Some(tie) = &mut s.tie {
                    (tie.stay, tie.file) = (false, String::new());
                }
            }
        }
        self.untie(host, file);
        self.unround(host, file);
    }

    /// Take one off, or without a name all that do not stay.
    pub fn untie(&mut self, host: Id, file: &str) {
        let same = |t: &Tie| if file.is_empty() { !t.stay } else { t.file == file };
        self.shots.retain(|s| s.on != Some(host) || !s.tie.as_ref().is_some_and(same));
    }

    /// Take off all that stay, since whoever wore them has fallen apart.
    pub fn strip(&mut self, host: Id) {
        self.shots.retain(|s| s.on != Some(host) || !s.tie.as_ref().is_some_and(|t| t.stay));
    }

    pub fn flash(&mut self, flash: [f32; 7], clock: f64) {
        self.flashes.push(Flash(flash, clock));
    }

    pub fn shake(&mut self, power: f32, ms: f32, clock: f64) {
        self.shakes.push((power, ms, clock));
    }

    pub fn warn(&mut self, at: [f32; 3], size: f32, ms: f32, clock: f64) {
        self.warnings.push((at, size, ms, clock));
    }

    /// Start a particle file somewhere.
    pub fn burst(&mut self, assets: &Assets, file: &str, pos: [f32; 3], left: bool, clock: f64) {
        if let Some(path) = assets.particle(file) {
            let things = things(assets, &path);
            self.add(Source { path, things, from: From::Place, pos, left, scale: 1.0, since: clock, made: 0 });
        }
    }

    /// Start one that stays with a fighter for as long as it has a status.
    pub fn attach(&mut self, assets: &Assets, file: &str, host: Id, status: Status, clock: f64) {
        if let Some(path) = assets.particle(file) {
            let (things, from) = (things(assets, &path), From::Status(host, status));
            self.add(Source { path, things, from, pos: [0.0; 3], left: false, scale: 1.0, since: clock, made: 0 });
        }
    }

    /// Start one that goes along with a fighter or a thing, unless that is done already.
    pub fn pour_from(&mut self, assets: &Assets, file: &str, host: Id, at: [f32; 3], clock: f64) {
        let from = From::Body(host, file.to_owned(), at);
        if self.sources.iter().any(|s| s.from == from) {
            return;
        }
        if let Some(path) = assets.particle(file) {
            let things = things(assets, &path);
            self.add(Source { path, things, from, pos: [0.0; 3], left: false, scale: 1.0, since: clock, made: 0 });
        }
    }

    /// A picture flies from a place to this one, with a tail behind it.
    pub fn dart(&mut self, assets: &Assets, [file, tail]: [&str; 2], to: Id, way: ([f32; 3], [f32; 3]), clock: f64) {
        let (from, [up, ms, bow]) = way;
        let mut pictures: Vec<_> = Some(file).filter(|f| !f.is_empty()).and_then(|f| assets.ani(f)).into_iter().collect();
        pictures.extend(numbered(assets, tail));
        let way = Way::Dart { from, to, up, ms, bow };
        self.chains.push(Chain { pictures, gap: 25.0, way, since: clock });
    }

    /// A picture goes round this one: from this part of the circle, how far, how high, how long a round takes.
    pub fn orbit(&mut self, assets: &Assets, file: String, host: Id, way: [f32; 4], clock: f64) {
        self.unround(host, &file);
        let [part, radius, up, ms] = way;
        let pictures = assets.ani(&file).into_iter().collect();
        self.chains.push(Chain { pictures, gap: 0.0, way: Way::Round { file, host, part, radius, up, ms }, since: clock });
    }

    fn unround(&mut self, host: Id, file: &str) {
        self.chains.retain(|c| !matches!(&c.way, Way::Round { file: f, host: h, .. } if *h == host && f == file));
    }

    /// Everything behind the fighters gets darker because of this one, or light again.
    pub fn darken(&mut self, host: Id, percent: f32, clock: f64) {
        let was = self.darks.iter().find(|d| d.0 == host).map_or(0.0, |d| d.shade(clock));
        self.darks.retain(|d| d.0 != host);
        self.darks.push(Dark(host, [was, percent / 100.0], clock));
    }

    /// Pictures follow this one wherever it goes.
    pub fn follow(&mut self, assets: &Assets, file: String, host: Id, gap: f32, clock: f64) {
        let same = |c: &Chain| matches!(&c.way, Way::After { file: f, host: h, .. } if *h == host && *f == file);
        self.chains.retain(|c| !same(c));
        let pictures = numbered(assets, &file);
        self.chains.push(Chain { pictures, gap, way: Way::After { file, host, places: VecDeque::new() }, since: clock });
    }

    /// Stop it again.
    pub fn stem(&mut self, file: &str, host: Id) {
        self.sources.retain(|s| !matches!(&s.from, From::Body(h, f, _) if *h == host && f == file));
    }

    fn add(&mut self, source: Source) {
        if !source.things.is_empty() {
            self.sources.push(source);
        }
    }

    pub fn number(&mut self, amount: f32, whose: Whose, critical: bool, wound: bool, pos: [f32; 3], since: f64) {
        // Where each colour's zero is in the original's sheet of digits.
        let zero = match whose {
            Whose::Mine => 143,
            Whose::AgainstMe => 54,
            Whose::Other => 44,
            Whose::Health => 64,
            Whose::Mana => 74,
        };
        let text = format!("{:.0}", amount.abs().min(999_999.0));
        let digits = text.bytes().map(|b| zero + u32::from(b.saturating_sub(b'0'))).collect();
        // A blow's number lands up to ten pixels aside and up to twenty higher.
        let dice = &mut self.dice.0;
        let off = if wound { [0.0; 2] } else { [dice.between(-10.0, 10.0), dice.between(0.0, 20.0)] };
        let pos = [pos[0] + off[0], pos[1], pos[2] + off[1]];
        self.numbers.push(Number { digits, pos, critical, wound, since });
    }

    /// The mark of a hit.
    pub fn spark(&mut self, assets: &Assets, spark: Spark, at: [f32; 3], clock: f64) {
        let large = self.dice.0.percent(50.0);
        let mut add = |file: String, ahead: f32, scale: f32| {
            let ani = assets.ani(&format!("{SPARKS}/{file}.ani"));
            self.shots.extend(ani.map(|ani| Shot { ahead, scale, ..Shot::new(ani, at, spark.left, clock) }));
        };
        let scale = if spark.counter { 1.5 } else { 1.0 };
        if spark.blood {
            let way = match spark.slant {
                Slant::Down => 1,
                Slant::Level => 2,
                Slant::Up => 3,
            };
            add(if large { "splashbloodlarge".into() } else { format!("splashbloodsmall{way}") }, 0.5, 1.0);
        }
        let (name, layers): (&str, &[&str]) = match spark.glow {
            Glow::None => ("", &[]),
            Glow::Magic => ("none", &["normal"]),
            Glow::Fire => ("fire", &["bg", "normal"]),
            Glow::Light => ("light", &["bg", "normal"]),
            Glow::Water => ("water", &["bg", "glow", "normal"]),
            Glow::Dark => ("dark", &["bg", "glow", "normal"]),
        };
        for (i, layer) in layers.iter().enumerate() {
            add(format!("elementalhiteffect/{name}_{layer}"), 0.51 + i as f32 * 0.01, scale);
        }
        let size = if large { "large" } else { "small" };
        let way = match spark.slant {
            Slant::Up => 1,
            Slant::Level => 2,
            Slant::Down => 3,
        };
        match spark.cut {
            Some(true) => add(format!("slash{size}{way}"), 0.6, scale),
            Some(false) => add(format!("knock{size}"), 0.6, scale),
            None => {}
        }
        if spark.counter {
            add("counter+".into(), 0.7, 0.7);
        }
    }

    /// A monster falls apart. `last` is how it was struck last.
    pub fn fall_apart(&mut self, assets: &Assets, body: Corpse, last: Spark, pos: [f32; 3], clock: f64) {
        let [hidden, pieces, without] = body.effect;
        if hidden != 0 {
            return;
        }
        // Heavier ones leave more behind, over a wider area.
        let heavy = ((body.weight - 30_000.0) / 140_000.0).clamp(0.0, 1.0);
        let thrown = |file: &str| {
            let mut p = (*assets.particle(file)?).clone();
            let wide = 50.0 + 100.0 * heavy;
            p.area = [wide, wide * 2.0, p.area[2]];
            p.max = 10 + (20.0 * heavy) as u32;
            // A guess: the original tells five ways to die apart, and what they are is not known.
            let (speed, spread) = if last.slant == Slant::Up { (800.0, 10.0) } else { (400.0, 100.0) };
            p.travel[2].first = [speed; 2];
            p.spread = [spread; 2];
            Some(Arc::new(p))
        };
        let source = |path: Arc<Particle>, things, scale, since| {
            let pos = [pos[0], pos[1], pos[2] + 30.0];
            Source { path, things, from: From::Place, pos, left: last.left, scale, since, made: 0 }
        };
        let scale = 0.5 + 0.5 * heavy;
        const FOLDER: &str = "monster/common/particle";
        if without & 8 == 0 {
            let flash = assets.ani("monster/common/animation/monsterdieflash.ani");
            self.shots.extend(flash.map(|ani| Shot::new(ani, pos, last.left, clock)));
        }
        if without & 2 == 0
            && let Some(path) = thrown(&format!("{FOLDER}/monsterdieblood.ptl"))
        {
            self.add(source(path.clone(), things(assets, &path), scale, clock));
        }
        if without & 1 == 0
            && pieces != 0
            && let Some(path) = thrown(&format!("{FOLDER}/monsterdiepiece.ptl"))
        {
            // The file leaves the picture open: each kind of monster has four.
            let with = |ani: &Rc<Ani>, n: u32| {
                let mut ani = (**ani).clone();
                ani.frames.iter_mut().for_each(|f| f.image = Some((format!("monster/common/m{pieces:04}.img"), n)));
                Rc::new(ani)
            };
            let all = things(assets, &path).iter().flat_map(|ani| (0..4).map(move |n| with(ani, n))).collect();
            self.add(source(path, all, scale, clock));
        }
        if without & 4 == 0
            && let Some(path) = assets.particle(&format!("{FOLDER}/monsterdiesmoke.ptl"))
        {
            self.add(source(path.clone(), things(assets, &path), 1.0, clock + 100.0));
        }
    }

    // ---- time ----

    /// Returns the sounds that animations ask for.
    pub fn step(&mut self, dt: f32, clock: f64, host: impl Fn(Id) -> Option<Host>) -> Vec<String> {
        let mut sounds = Vec::new();
        for s in &mut self.shots {
            // What waits in the same frame as its host goes on together with it.
            if let Some(tie) = s.tie.as_ref().filter(|t| !t.stay)
                && let Some(n) = s.on.and_then(&host).map(|h| h.waited).filter(|&n| n > 0)
                && s.ani.frames.get(n - 1).is_some_and(|f| f.delay >= WAITS_MS)
                && frame_at(&s.ani, s.age(clock), false).is_some_and(|(i, _)| i == n - 1)
            {
                let over: f64 = s.ani.frames[..n].iter().map(|f| f64::from(f.delay)).sum();
                s.since = clock - over / f64::from(tie.rate.max(0.01));
            }
            if let Some((start, _)) = s.wait().filter(|&(start, _)| s.age(clock) > start + 1.0) {
                s.turn_to(start + 1.0, clock);
            }
            let all = s.ani.frames.len();
            let now = frame_at(&s.ani, s.age(clock), false).map_or(all, |(i, _)| i + 1);
            sounds.extend(s.ani.frames[..now].iter().skip(s.heard).filter_map(|f| f.sound.clone()));
            s.heard = now.max(s.heard);
        }
        self.shots.retain(|s| {
            let plays = s.stays() || s.age(clock) < s.ani.duration() as f32;
            plays && s.on.is_none_or(|id| host(id).is_some())
        });
        self.numbers.retain(|n| clock - n.since < 500.0);
        self.darks.retain(|d| (d.1[1] > 0.0 || clock - d.2 < 400.0) && host(d.0).is_some());
        self.flashes.retain(|f| clock - f.1 < f64::from(f.0[0] + f.0[1] + f.0[2]));
        self.shakes.retain(|s| clock - s.2 < f64::from(s.1));
        self.warnings.retain(|w| clock - w.3 < f64::from(w.2));

        self.chains.retain_mut(|c| match &mut c.way {
            Way::Round { host: id, .. } => host(*id).is_some(),
            Way::Dart { ms, to, .. } => {
                let all = f64::from(*ms + c.gap * c.pictures.len() as f32);
                clock - c.since < all && host(*to).is_some()
            }
            Way::After { host: id, places, .. } => {
                let Some(now) = host(*id) else { return false };
                places.push_back((clock, now.pos));
                let long = f64::from(c.gap * c.pictures.len() as f32) + 50.0;
                while places.front().is_some_and(|(at, _)| clock - at > long) {
                    places.pop_front();
                }
                true
            }
        });

        let mut sources = std::mem::take(&mut self.sources);
        sources.retain_mut(|s| self.pour(s, clock, &host));
        self.sources = sources;

        for s in self.specks.iter_mut().filter(|s| !s.still) {
            let speed = s.flight.speed(dt);
            (0..3).for_each(|i| s.pos[i] += speed[i] * dt);
            if s.pos[2] <= 0.0 && speed[2] < 0.0 {
                match s.path.landing {
                    Landing::Pierce => {}
                    Landing::Slide => s.pos[2] = 0.0,
                    Landing::Stop => (s.pos[2], s.still) = (0.0, true),
                    Landing::Vanish => s.since = f64::NEG_INFINITY,
                }
            }
        }
        self.specks.retain(|s| clock - s.since < f64::from(s.life()));
        sounds
    }

    /// Throw out what is due; false once the source has run dry.
    fn pour(&mut self, s: &mut Source, clock: f64, host: &impl Fn(Id) -> Option<Host>) -> bool {
        let age = (clock - s.since) as f32;
        if age < 0.0 {
            return true;
        }
        let mut length = if s.path.source_ms > 0.0 { s.path.source_ms } else { 1000.0 };
        let mut most = if s.path.max > 0 { s.path.max } else { u32::MAX };
        match &s.from {
            From::Place => {}
            From::Status(id, status) => {
                let Some(h) = host(*id).filter(|h| h.statuses & status.bit() != 0) else { return false };
                (s.pos, s.left) = (h.pos, h.left);
                (length, most) = (f32::INFINITY, u32::MAX);
            }
            From::Body(id, _, at) => {
                let Some(h) = host(*id) else { return false };
                let ahead = if h.left { -at[0] } else { at[0] };
                s.pos = [h.pos[0] + ahead, h.pos[1] + at[1], h.pos[2] + at[2]];
                s.left = h.left;
                length = f32::INFINITY;
            }
        }
        let rate = s.path.rate.filter(|r| *r > 0.0);
        let due = match rate {
            None => s.path.max.max(1),
            Some(rate) => ((age.min(length) * rate / 1000.0) as u32 + 1).min(most),
        };
        while s.made < due && self.specks.len() < MOST_SPECKS {
            let dice = &mut self.dice.0;
            let n = if s.path.in_order { s.made } else { dice.below(s.things.len() as u32) };
            let [x, y, z] = scatter(&s.path, dice);
            self.specks.push(Speck {
                ani: s.things[n as usize % s.things.len()].clone(),
                flight: Flight::new(s.path.clone(), s.left, dice),
                path: s.path.clone(),
                pos: [s.pos[0] + if s.left { -x } else { x }, s.pos[1] + y, (s.pos[2] + z).max(0.0)],
                left: s.left,
                scale: s.scale,
                since: clock,
                still: false,
            });
            s.made += 1;
        }
        s.made = s.made.max(due);
        rate.is_some() && age < length && s.made < most
    }

    // ---- drawing ----

    /// How far the picture is shaken.
    pub fn quake(&self, clock: f64) -> Vector2 {
        let power = self.shakes.iter().map(|s| s.0).fold(0.0, f32::max);
        // Up and down in quick turns, as strong as the strongest one asks.
        let up = (clock / 30.0) as i64 % 2 == 0;
        Vector2::new(0.0, if up { power } else { -power }).round()
    }

    pub fn paint(
        &self,
        assets: &Assets,
        painter: &mut Painter,
        camera: Vector2,
        clock: f64,
        host: impl Fn(Id) -> Option<Host>,
        numbers: bool,
    ) {
        let screen = |pos: [f32; 3]| Vector2::new(pos[0], pos[1] - pos[2]) - camera;
        for s in self.shots.iter().filter(|s| s.since <= clock) {
            let host = s.on.and_then(&host);
            let (base, left, scale) = host.map_or(([0.0; 3], s.left, 1.0), |h| (h.pos, h.left, h.scale));
            let ahead = if host.is_some() && left { -s.pos[0] } else { s.pos[0] };
            let pos = [base[0] + ahead, base[1] + s.pos[1], base[2] + s.pos[2]];
            // So far behind that it lies on the floor, under everyone.
            let band = if s.ahead <= -1.0 { Band::Floor } else { Band::Stand };
            let mut spot = Spot::new(band, pos[1] + s.ahead, screen(pos));
            (spot.left, spot.scale) = (left, Vector2::ONE * s.scale * scale);
            painter.play(assets, &s.ani, s.age(clock), s.stays(), &[0], spot);
        }
        self.chains.iter().for_each(|c| c.paint(assets, painter, clock, &host, &screen));
        for s in &self.specks {
            let age = (clock - s.since) as f32;
            let mut spot = Spot::new(s.path.layer.map_or(Band::Stand, band), s.pos[1] + 0.4, screen(s.pos));
            let [from, to] = s.path.fade.map(|f| f / 100.0);
            spot.tint.a = from + (to - from) * (age / s.life()).clamp(0.0, 1.0);
            (spot.left, spot.scale) = (s.left, Vector2::ONE * s.scale);
            spot.turn = s.path.angle[2].to_radians();
            painter.play_on(assets, &s.ani, age, &[0], spot);
        }
        for &(at, size, ms, since) in &self.warnings {
            // Ours: the original draws its circle with code of its own.
            let wide = size * ((clock - since) as f32 / ms.max(1.0)).clamp(0.1, 1.0);
            for i in 0..24 {
                let (sin, cos) = (i as f32 / 24.0 * TAU).sin_cos();
                let pos = [at[0] + cos * wide, at[1] + sin * wide * 0.35, at[2]];
                let mut spot = Spot::new(Band::Floor, pos[1], screen(pos));
                spot.tint = Color::from_rgba(1.0, 0.2, 0.1, 0.8);
                painter.fill(Vector2::new(3.0, 2.0), spot);
            }
        }
        let dark = self.darks.iter().map(|d| d.shade(clock)).fold(0.0, f32::max);
        if dark > 0.0 {
            let mut spot = Spot::new(Band::Floor, f32::NEG_INFINITY, Vector2::ZERO);
            spot.tint = Color::from_rgba(0.0, 0.0, 0.0, dark);
            painter.fill(VIEW, spot);
        }
        for Flash([rise, hold, fall, most, r, g, b], since) in &self.flashes {
            let ms = (clock - since) as f32;
            let strength = (ms / rise.max(1.0)).min((rise + hold + fall - ms) / fall.max(1.0)).clamp(0.0, 1.0);
            let mut spot = Spot::new(Band::Veil, 0.0, Vector2::ZERO);
            spot.tint = Color::from_rgba(r / 255.0, g / 255.0, b / 255.0, most / 255.0 * strength);
            painter.fill(VIEW, spot);
        }
        if numbers {
            self.numbers.iter().for_each(|n| n.paint(assets, painter, screen(n.pos), clock));
        }
    }
}

/// The animations `name1`, `name2` … as many as there are.
fn numbered(assets: &Assets, name: &str) -> Vec<Rc<Ani>> {
    let stem = name.trim_end_matches(".ani");
    let files = (1..=9).map(|n| format!("{stem}{n}.ani")).take_while(|f| assets.content.exists(f));
    files.filter_map(|f| assets.ani(&f)).collect()
}

/// What a particle file throws out, as animations.
fn things(assets: &Assets, path: &Particle) -> Vec<Rc<Ani>> {
    let thing = |t: &Thrown| match t {
        Thrown::Animation(file) => assets.ani(file),
        Thrown::Picture { file, frame } => {
            let size = assets.picture(file, *frame, Ink::Plain)?.size;
            let pos = [-size.x / 2.0, -size.y / 2.0];
            let frame = AniFrame { image: Some((file.clone(), *frame)), pos, delay: 100, ..AniFrame::default() };
            Some(Rc::new(Ani { frames: vec![frame], looped: true, ..Ani::default() }))
        }
        // Those are the server's business.
        Thrown::Object(_) => None,
    };
    path.things.iter().filter_map(thing).collect()
}

impl Speck {
    fn life(&self) -> f32 {
        if self.path.life_ms > 0.0 { self.path.life_ms } else { self.ani.duration() as f32 }
    }
}

impl Number {
    /// Size, height and opacity over half a second, in the original's five steps.
    fn look(&self, age: f32) -> (f32, f32, f32) {
        let (start, rest) = if self.wound { (1.2, 1.2) } else { (2.0, 1.0) };
        let part = age % 100.0 / 100.0;
        match age {
            ..100.0 => (start + (rest - start) * part, 0.0, 1.0),
            ..300.0 => (rest, 0.0, 1.0),
            ..400.0 => (rest, 23.0 * part, 1.0 - 0.5 * part),
            _ => (rest, 23.0 + 15.0 * part, 0.5 - 0.5 * part),
        }
    }

    fn paint(&self, assets: &Assets, painter: &mut Painter, at: Vector2, clock: f64) {
        let age = (clock - self.since).clamp(0.0, 499.0) as f32;
        let (size, up, alpha) = self.look(age);
        let mut spot = Spot::new(Band::Over, 0.0, at - Vector2::new(0.0, up));
        spot.scale = Vector2::ONE * size;
        spot.tint.a = alpha;
        // Some flare up in white at first.
        let flares = (self.critical || self.wound) && age < 100.0;
        for ink in [Some(Ink::Plain), flares.then_some(Ink::Shape)].into_iter().flatten() {
            let pictures: Vec<_> = self.digits.iter().filter_map(|&d| assets.picture(DIGITS, d, ink)).collect();
            // Each digit covers five pixels of the one before.
            let mut x = -pictures.iter().map(|p| p.size.x - 5.0).sum::<f32>() / 2.0;
            for picture in &pictures {
                painter.picture_at(picture, Vector2::new(x, 0.0), spot);
                x += picture.size.x - 5.0;
            }
        }
        if self.critical
            && let Some(ani) = assets.ani(&format!("{SPARKS}/criticalhit.ani"))
        {
            let below = Spot { at: spot.at + Vector2::new(0.0, 20.0), scale: Vector2::ONE, depth: -1.0, ..spot };
            painter.play(assets, &ani, age, false, &[0], below);
        }
    }
}

/// The pictures that go with what a fighter suffers from. `spot` is where its
/// body is drawn and `ground` the place below it.
pub fn paint_statuses(
    assets: &Assets,
    painter: &mut Painter,
    costume: &Costume,
    (statuses, lying): (u32, bool),
    spot: Spot,
    ground: Vector2,
    clock: f64,
) {
    const OWN: &str = "common/activestatus/animation";
    const SHARED: &str = "common/commoneffect/animation/status_effect";
    if statuses == 0 {
        return;
    }
    let one = Vector2::ONE;
    let height = costume.height(assets);
    let over = |up: f32| spot.at - Vector2::new(0.0, up);
    let mut draw = |folder: &str, name: &str, at: Vector2, ahead: f32, scale: Vector2| {
        let look = Spot { at, depth: spot.depth + ahead, scale, tint: Color::WHITE, ..spot };
        if let Some(ani) = assets.ani(&format!("{folder}/{name}.ani")) {
            painter.play_on(assets, &ani, clock as f32, &[0], look);
        }
    };
    for (status, _) in Status::ALL.iter().filter(|(s, _)| statuses & s.bit() != 0) {
        match status {
            Status::Slow => draw(OWN, "slow", ground, 0.3, one),
            Status::Freeze => {
                let size = costume.size(assets);
                let scale = Vector2::new(size.x / 130.0, size.y / 140.0);
                draw(OWN, "freeze1", spot.at, -0.3, scale);
                draw(OWN, "freeze2", spot.at, 0.3, scale);
            }
            Status::Stun => {
                draw(OWN, "stun1", over(height + 5.0), 0.3, one);
                draw(OWN, "stun2", over(height + 5.0), -0.3, one);
            }
            Status::Blind => {
                draw(OWN, "blind1", over(height + 5.0), 0.3, one);
                draw(OWN, "blind2", over(height + 5.0), -0.3, one);
            }
            Status::Lightning => draw(OWN, "lightning", spot.at, 0.3, one),
            Status::Stone => draw(OWN, "stonecurse", spot.at, 0.3, costume.size(assets) / 60.0),
            Status::Sleep if lying => draw(OWN, "sleep", over(20.0), 0.3, one),
            Status::Burn => draw(OWN, "activestatus_burndamage_effect", spot.at, 0.3, one),
            // How high these two are is a guess.
            Status::Bleeding => draw(OWN, "bleeding12age", over(height / 2.0), 0.3, one),
            Status::Hold => [0.25, 0.5, 0.75].iter().for_each(|up| draw(OWN, "hold", over(height * up), 0.3, one)),
            Status::Haste => {
                draw(SHARED, "move_speed_up", ground, 0.3, one);
                draw(SHARED, "attack_speed_up_front", ground, 0.31, one);
                draw(SHARED, "attack_speed_up_back", ground, -0.3, one);
            }
            Status::Confuse => {
                draw(OWN, "confuse", over(height + 50.0), 0.3, one);
                draw(OWN, "confuseglow", over(height + 50.0), 0.31, one);
            }
            _ => {}
        }
    }
}

/// The particle files that go on for as long as a status does.
pub fn status_particles(status: Status) -> &'static [&'static str] {
    match status {
        Status::Poison => &["common/activestatus/particle/poisonparticle.ptl"],
        Status::Curse => &["common/activestatus/particle/curseparticle.ptl"],
        Status::WeaponBreak | Status::ArmorBreak => &["common/activestatus/particle/badeffectparticle.ptl"],
        Status::Bless => &[
            "common/commoneffect/particle/status_effect/pmattack.ptl",
            "common/commoneffect/particle/status_effect/pmdefense.ptl",
            "common/commoneffect/particle/status_effect/pattack.ptl",
            "common/commoneffect/particle/status_effect/pdefense.ptl",
        ],
        _ => &[],
    }
}

/// What is heard as a status begins.
pub fn status_sound(status: Status) -> Option<&'static str> {
    Some(match status {
        Status::Slow => "CONDITION_SLOW",
        Status::Freeze => "FROZEN",
        Status::Curse => "CONDITION_CURSE",
        Status::Blind => "CONDITION_BLIND",
        Status::Stun => "CONDITION_STUN",
        _ => return None,
    })
}

/// What is heard for as long as a status lasts.
pub fn status_loop(status: Status) -> Option<&'static str> {
    Some(match status {
        Status::Poison => "G_POISON_LOOP",
        Status::Bleeding => "BLOOD_DROP_LOOP",
        _ => return None,
    })
}
