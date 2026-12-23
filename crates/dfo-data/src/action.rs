//! `.act` scripts: an animation plus rules of the form "when this, do that".
//! Newer monsters and most objects are driven by them.
//!
//! A `[trigger]` is a row of tests ending in the numbers of the `[behavior]`
//! blocks to run. How often triggers run is in `docs/PARITY.md`.

use crate::{
    Content,
    cursor::{Compare, Cursor, Value},
    resolve,
};
use anyhow::Result;
use dfo_formats::{Script, Token};

#[derive(Debug, Clone, Default)]
pub struct Action {
    pub ani: Option<String>,
    /// Extra pictures: file, offset and layer relative to the main one.
    pub sub_anis: Vec<(String, [f32; 2], i32)>,
    /// Sound tag, the frame it starts at and its chance in percent.
    pub sounds: Vec<(String, usize, f32)>,
    /// Line, frame and chance.
    pub speech: Vec<(String, usize, f32)>,
    /// Replaces the attack info the monster lists for this action.
    pub attack: Option<String>,
    pub auto_end: bool,
    pub triggers: Vec<Trigger>,
    pub behaviors: Vec<Vec<Command>>,
    /// Tags this reader does not know, so tests can report them.
    pub unknown: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Trigger {
    /// How many times it may fire in all.
    pub limit: Option<u32>,
    pub enabled: bool,
    pub clauses: Vec<Clause>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Happening {
    Begin,
    End,
    /// This one's attack touched someone.
    Struck,
    /// Someone's attack touched this one.
    Damaged,
    Destroyed,
    /// Any object or monster in the room is gone.
    SomeoneDestroyed,
    ChildCreated,
    Blocked,
    Shaken,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Who {
    Me,
    Target,
    Master,
    LastAttacker,
    LastStruck,
    Characters,
    Monsters,
    Objects,
    Companions,
    OurTeam,
    Enemies,
    MonsterTeam,
    CharacterTeam,
    /// A party member picked by an earlier `[set party target]`.
    Party(i32, i32),
    ChildCreated,
    /// Who it was whose end this is about.
    Destroyed,
    Saved(i32),
    /// Whatever the tests before this one left over.
    Checked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Object,
    Monster,
    Active,
    Companion,
    Character,
    Trap,
    Collision,
    Breakable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Mine,
    Enemy,
    Characters,
    Monsters,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rank {
    Random,
    Distance,
    Hp,
    Level,
    Mp,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Term {
    Value(Value),
    Plus,
    Minus,
    Times,
    Over,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Clause {
    On(Happening),
    /// The animation is between these frames; such a trigger fires once per pass.
    Frame(usize, usize),
    /// Who is being looked at from here on.
    Which(Who),
    Height(Compare, f32),
    /// Axis, then the test.
    Speed(usize, Compare, f32),
    Distance(Compare, f32),
    /// The flag says the number is a percentage.
    Hp(Compare, f32, bool),
    Mp(Compare, f32, bool),
    Index(Vec<i32>),
    Kind(Vec<Kind>),
    Side(Vec<Side>),
    Category(Vec<String>),
    Grabable(bool),
    /// In front of, or behind, the one whose script this is.
    Ahead(bool),
    /// How many are left of those being looked at.
    Count(Compare, f32),
    If(Vec<Term>, Compare, Vec<Term>),
    /// Keep this many, best first; the flag prefers high values.
    Pick(usize, Rank, bool),
    Save(Who, i32),
    /// The last hit taken was of this kind, such as `physical` or `fire`.
    DamageKind(String),
    Do(Who, Value),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Switch {
    On,
    Off,
    Reset,
}

/// What something does, as scripts name it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Deed {
    Move,
    Stand,
    Damage(u8),
    Down,
    Sit,
    Overturn,
    Die,
    Guard,
    Hold,
    Attack(u8),
    Custom(u8),
    Default,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Facing {
    Left,
    Right,
    Random,
    ToTarget,
    Reverse,
    Mine,
    OppositeMine,
}

/// Whose position or direction something is measured from.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Origin {
    /// The one the behaviour is done to.
    #[default]
    Subject,
    /// The one whose script this is.
    Me,
    Map,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Spawn {
    pub index: Value,
    /// Moves an object: where it starts and how it flies.
    pub particle: Option<String>,
    pub level: Value,
    pub pos: [Value; 3],
    pub from: Origin,
    /// Whose direction it takes; `Map` means it always faces right.
    pub along: Origin,
    pub facing: Option<Facing>,
    /// Monsters only: the team number, or the same as the one it is done to.
    pub team: Option<i32>,
    pub subject_team: bool,
    pub above_ground: bool,
    /// Offset, delay in ms and size of the circle shown before it arrives.
    pub warning: Option<[Value; 4]>,
    /// A magic circle shows where it appears.
    pub effect: bool,
    /// Thrown out when it appears: speed sideways, in depth and up, and a direction for it.
    pub jump_out: Option<([Value; 3], Option<Facing>)>,
    pub life_ms: Option<f32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    /// Start and optional end on each axis; an axis left out keeps its place.
    pub from: [Option<f32>; 3],
    pub to: [Option<f32>; 3],
    pub base: Origin,
    pub along: Origin,
    /// Slows down towards the end rather than moving evenly.
    pub easing: bool,
    pub moves_me: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    Attack,
    Move,
    Etc,
    Rise,
    Die,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    CreateObject(Box<Spawn>),
    SummonMonster(Box<Spawn>),
    SummonCompanion(Box<Spawn>),
    Destroy,
    /// `which` picks the attack or custom action when it is not a fixed number.
    /// `force` throws a fighter that is made to fall: push and lift.
    SetAction { deed: Deed, which: Option<Value>, force: Option<[f32; 2]>, at_end: bool },
    ChangeAction { deed: Deed, file: String },
    /// Per axis; the direction that sideways speed is measured along.
    SetSpeed([Option<Value>; 3], Origin),
    SetFall(f32),
    Switch { deed: Option<Deed>, trigger: usize, to: Switch },
    AttackBoxes(Switch),
    /// `None` goes back to the action's own.
    ChangeAttack(Option<String>),
    Set(String, Vec<Term>),
    SetFrame(usize),
    Face(Facing),
    Teleport { to: [Value; 3], from: Origin, along: Origin, moves_me: bool },
    ForcePlace(Place),
    /// After this many milliseconds, with a bar shown, run the behaviour.
    Cast(f32, usize),
    Run(Who, usize),
    Order { to: Order, command: i32, whom: i32, ms: f32 },
    /// The flag says the number is a percentage.
    RestoreHp(f32, bool),
    RestoreMp(f32, bool),
    SetHp(f32),
    /// Name and numbers as in an equipment's status effects: chance, level, time…
    Status(String, Vec<f32>),
    /// For this long, change stats: name, percent or not, amount.
    Boost(f32, Vec<(String, bool, f32)>),
    RemoveBoost,
    Pull([f32; 3]),
    Hurt([f32; 3]),
    Invincible(bool, f32),
    Hide(bool, f32),
    Grabable(bool),
    SetTeam(i32),
    SetWidth(f32, f32),
    TurnToTarget(bool),
    MoveForward(bool),
    PickParty(i32, i32),
    PickTarget,
    // Only for show.
    Shake { power: f32, ms: f32 },
    /// Fade in, hold and fade out in ms, strength in percent, colour.
    Flash([f32; 7]),
    Particle(String, [Value; 3]),
    Sound(String),
    Say(String),
    Tint { colour: [f32; 4], size: Option<f32>, change_ms: f32, life_ms: f32 },
    Outline(bool, [f32; 4]),
    /// Known to exist, but with nothing to do here.
    Cosmetic(String),
}

impl Action {
    pub fn load(content: &Content, file: &str) -> Result<Self> {
        let s = content.script(file)?;
        let file = dfo_formats::normalize_path(file);
        let mut reader = Reader { content, file: &file, out: Self::default() };
        reader.all(&s);
        Ok(reader.out)
    }
}

struct Reader<'a> {
    content: &'a Content,
    file: &'a str,
    out: Action,
}

fn happening(tag: &str) -> Option<Happening> {
    Some(match tag {
        "on set action" => Happening::Begin,
        "on end action" => Happening::End,
        "on attacksuccess" => Happening::Struck,
        "on damage" => Happening::Damaged,
        "on destroy me" => Happening::Destroyed,
        "on destroy object" => Happening::SomeoneDestroyed,
        "on crete object" | "on create object" => Happening::ChildCreated,
        "on move collision" => Happening::Blocked,
        "on shake input" => Happening::Shaken,
        _ => return None,
    })
}

fn who(c: &mut Cursor) -> Option<Who> {
    let who = match c.tag()? {
        "me" => Who::Me,
        "target" => Who::Target,
        "summon master" => Who::Master,
        "last attacker" => Who::LastAttacker,
        "last attacksuccess" => Who::LastStruck,
        "character" => Who::Characters,
        "monster" => Who::Monsters,
        "passive" => Who::Objects,
        "ai character" => Who::Companions,
        "all our team" => Who::OurTeam,
        "all enemy" => Who::Enemies,
        "all monster team" => Who::MonsterTeam,
        "all character team" => Who::CharacterTeam,
        "create object" => Who::ChildCreated,
        "destroy object" => Who::Destroyed,
        "checkup object" => Who::Checked,
        "party target" => {
            c.next();
            return Some(Who::Party(c.int(), c.int()));
        }
        "load target" => {
            c.next();
            return Some(Who::Saved(c.int()));
        }
        _ => return None,
    };
    c.next();
    Some(who)
}

fn kind(tag: &str) -> Option<Kind> {
    Some(match tag {
        "passive object" => Kind::Object,
        "monster" => Kind::Monster,
        "active object" => Kind::Active,
        "ai character" => Kind::Companion,
        "character" => Kind::Character,
        "trap" => Kind::Trap,
        "collision object" => Kind::Collision,
        "breakable" => Kind::Breakable,
        _ => return None,
    })
}

fn side(tag: &str) -> Option<Side> {
    Some(match tag {
        "my team" => Side::Mine,
        "enemy team" => Side::Enemy,
        "charcter team" | "character team" => Side::Characters,
        "monster team" => Side::Monsters,
        _ => return None,
    })
}

fn deed(c: &mut Cursor) -> Option<Deed> {
    let deed = match c.tag()? {
        "move" => Deed::Move,
        "stay" | "stand" => Deed::Stand,
        "down" => Deed::Down,
        "sit" => Deed::Sit,
        "overturn" => Deed::Overturn,
        "die" => Deed::Die,
        "guard" => Deed::Guard,
        "hold" => Deed::Hold,
        "default" => Deed::Default,
        numbered @ ("damage" | "attack" | "custom") => {
            c.next();
            let n = c.int().clamp(0, 255) as u8;
            return Some(match numbered {
                "damage" => Deed::Damage(n),
                "attack" => Deed::Attack(n),
                _ => Deed::Custom(n),
            });
        }
        _ => return None,
    };
    c.next();
    Some(deed)
}

fn switch(c: &mut Cursor) -> Option<Switch> {
    let to = match c.tag()? {
        "on" => Switch::On,
        "off" => Switch::Off,
        "reset" => Switch::Reset,
        _ => return None,
    };
    c.next();
    Some(to)
}

fn facing(tag: &str) -> Option<Facing> {
    Some(match tag {
        "left" => Facing::Left,
        "right" => Facing::Right,
        "random" => Facing::Random,
        "to target" => Facing::ToTarget,
        "reverse" => Facing::Reverse,
        "my direction" => Facing::Mine,
        "my opposite direction" => Facing::OppositeMine,
        _ => return None,
    })
}

fn terms(c: &mut Cursor) -> Vec<Term> {
    let mut out = Vec::new();
    while let Some(first) = c.rest.first() {
        let operator = match first {
            Token::Tag(t) if t == "+" => Term::Plus,
            Token::Tag(t) if t == "-" => Term::Minus,
            Token::Tag(t) if t == "*" => Term::Times,
            // `[/]` reads as a closing tag without a name.
            Token::Close(t) if t.is_empty() => Term::Over,
            _ => match c.value() {
                Some(value) => {
                    out.push(Term::Value(value));
                    continue;
                }
                None => break,
            },
        };
        c.next();
        out.push(operator);
    }
    out
}

/// The `[%]` or `[point]` after a number.
fn percent(c: &mut Cursor) -> bool {
    let percent = c.take_tag("%");
    c.take_tag("point");
    percent
}

/// The rest of a `[trigger]` or `[behavior]`. Some files forget to close one,
/// or close it with the other's tag.
fn section<'a>(c: &mut Cursor<'a>, name: &str) -> Cursor<'a> {
    let starts_trigger = |at: usize| {
        let next = c.rest.get(at + 1);
        matches!(next, Some(Token::Tag(t)) if matches!(t.as_str(), "frame" | "which" | "limit" | "enable" | "if")
            || happening(t).is_some())
    };
    let end = c.rest.iter().enumerate().position(|(at, t)| match t {
        Token::Close(t) => t == "trigger" || t == "behavior",
        Token::Tag(t) => t == "behavior" || (t == "trigger" && starts_trigger(at)),
        _ => false,
    });
    let end = end.unwrap_or(c.rest.len());
    let (body, rest) = c.rest.split_at(end);
    c.rest = if matches!(rest.first(), Some(Token::Close(n)) if n == name || !c.closes(name)) { &rest[1..] } else { rest };
    Cursor::new(body)
}

/// `[>=] 5`, made into something.
fn test<T>(c: &mut Cursor, make: impl FnOnce(Compare, f32) -> T) -> Option<T> {
    let how = c.compare()?;
    Some(make(how, c.take_number()?))
}

/// As many of something as follow each other.
fn run<T>(c: &mut Cursor, read: impl Fn(&str) -> Option<T>) -> Vec<T> {
    let mut out = Vec::new();
    while let Some(found) = c.tag().and_then(&read) {
        c.next();
        out.push(found);
    }
    out
}

impl Reader<'_> {
    fn path(&self, file: &str) -> Option<String> {
        (!file.trim().is_empty()).then(|| resolve(self.file, file))
    }

    fn unknown(&mut self, place: &str, tag: &str) {
        self.out.unknown.push(format!("{place}: {tag}"));
    }

    fn all(&mut self, s: &Script) {
        let mut c = Cursor::new(&s.tokens);
        while let Some(token) = c.next() {
            let Token::Tag(tag) = token else { continue };
            match tag.as_str() {
                "motion" => self.motion(c.block("motion")),
                "trigger" => {
                    let trigger = self.trigger(section(&mut c, "trigger"));
                    self.out.triggers.push(trigger);
                }
                "behavior" => {
                    let commands = self.behavior(section(&mut c, "behavior"));
                    self.out.behaviors.push(commands);
                }
                "default attackinfo" | "default attack info" => self.out.attack = c.take_str().and_then(|f| self.path(f)),
                "autoend" => self.out.auto_end = c.take_number() != Some(0.0),
                _ => self.unknown("top", tag),
            }
        }
    }

    fn motion(&mut self, mut c: Cursor) {
        while let Some(token) = c.next() {
            let Token::Tag(tag) = token else { continue };
            match tag.as_str() {
                "base ani" => self.out.ani = c.take_str().and_then(|f| self.path(f)),
                "sub ani" | "sub ani with xy" => {
                    while let Some(file) = c.take_str() {
                        let (pos, layer) = match c.numbers()[..] {
                            [x, y, layer, ..] => ([x, y], layer),
                            [.., layer] => ([0.0; 2], layer),
                            [] => ([0.0; 2], 0.0),
                        };
                        self.out.sub_anis.extend(self.path(file).map(|f| (f, pos, layer as i32)));
                    }
                }
                "sound" | "sound probability" => {
                    while let Some(sound) = c.take_str() {
                        let [frame, chance] = c.array();
                        let chance = if tag == "sound" { 100.0 } else { chance };
                        self.out.sounds.push((sound.to_owned(), frame as usize, chance));
                    }
                }
                "speech" => {
                    while let Some(line) = c.rest.first().and_then(|t| self.content.display(t)) {
                        c.next();
                        let [frame, chance] = c.array();
                        self.out.speech.push((line, frame as usize, chance));
                    }
                }
                _ => self.unknown("motion", tag),
            }
        }
    }

    fn trigger(&mut self, mut c: Cursor) -> Trigger {
        let mut out = Trigger { limit: None, enabled: true, clauses: Vec::new() };
        while let Some(token) = c.next() {
            let Token::Tag(tag) = token else { continue };
            let clause = match tag.as_str() {
                "limit" => {
                    out.limit = Some(c.int().max(0) as u32);
                    None
                }
                "enable" => {
                    out.enabled = switch(&mut c) != Some(Switch::Off);
                    None
                }
                // These only group tests, or say when in a frame they are made.
                "checkup" | "trigger check" => None,
                "frame" => {
                    let from = c.int().max(0);
                    let to = c.take_number().map_or(from, |t| t.max(0.0) as i32);
                    Some(Clause::Frame(from as usize, to as usize))
                }
                "which" => who(&mut c).map(Clause::Which),
                "zpos" => test(&mut c, Clause::Height),
                "xspeed" => test(&mut c, |o, v| Clause::Speed(0, o, v)),
                "yspeed" => test(&mut c, |o, v| Clause::Speed(1, o, v)),
                "zspeed" => test(&mut c, |o, v| Clause::Speed(2, o, v)),
                "distance" => test(&mut c, Clause::Distance),
                "checked no" => test(&mut c, Clause::Count),
                "hp" => test(&mut c, |o, v| (o, v)).map(|(o, v)| Clause::Hp(o, v, percent(&mut c))),
                "mp" => test(&mut c, |o, v| (o, v)).map(|(o, v)| Clause::Mp(o, v, percent(&mut c))),
                "is grabable" => Some(Clause::Grabable(c.int() != 0)),
                "is frontpos" => Some(Clause::Ahead(true)),
                "is backpos" => Some(Clause::Ahead(false)),
                "is index" => Some(Clause::Index(c.numbers().iter().map(|n| *n as i32).collect())),
                "is object type" => Some(Clause::Kind(run(&mut c, kind))),
                "is team" => Some(Clause::Side(run(&mut c, side))),
                "is category" => {
                    let mut names = Vec::new();
                    while let Some(Token::Tag(n) | Token::Str(n)) = c.rest.first() {
                        c.next();
                        names.push(n.trim_matches(['[', ']']).to_lowercase());
                    }
                    Some(Clause::Category(names))
                }
                "if" => {
                    let mut c = c.block("if");
                    let left = terms(&mut c);
                    c.compare().map(|how| Clause::If(left, how, terms(&mut c)))
                }
                "get target" => {
                    let count = c.int().max(0) as usize;
                    let rank = match c.tag() {
                        Some("distance") => Rank::Distance,
                        Some("hp") => Rank::Hp,
                        Some("level") => Rank::Level,
                        Some("mp") => Rank::Mp,
                        _ => Rank::Random,
                    };
                    c.next();
                    let high = c.take_tag("high");
                    c.take_tag("low");
                    Some(Clause::Pick(count, rank, high))
                }
                "save target object" => who(&mut c).map(|w| Clause::Save(w, c.int())),
                "do behavior" | "direct do behavior" | "do proc behavior" => {
                    who(&mut c).and_then(|w| Some(Clause::Do(w, c.value()?)))
                }
                other => {
                    let damage = other.strip_prefix("is ").and_then(|t| t.strip_suffix(" damage"));
                    let clause =
                        happening(other).map(Clause::On).or(damage.map(|k| Clause::DamageKind(k.to_owned())));
                    if clause.is_none() {
                        self.unknown("trigger", other);
                    }
                    clause
                }
            };
            out.clauses.extend(clause);
        }
        out
    }

    fn behavior(&mut self, mut c: Cursor) -> Vec<Command> {
        let mut out = Vec::new();
        while let Some(token) = c.next() {
            let Token::Tag(tag) = token else { continue };
            let before = self.out.unknown.len();
            let command = self.movement(tag, &mut c).or_else(|| self.deeds(tag, &mut c));
            if command.is_none() && self.out.unknown.len() == before {
                self.unknown("behavior", tag);
            }
            out.extend(command);
        }
        out
    }

    /// Commands about where things are and how they move.
    fn movement(&mut self, tag: &str, c: &mut Cursor) -> Option<Command> {
        Some(match tag {
            "set speed" => {
                let mut body = if c.closes(tag) { c.block(tag) } else { Cursor::new(std::mem::take(&mut c.rest)) };
                let (mut speed, mut along) = ([None, None, None], Origin::Subject);
                while let Some(token) = body.next() {
                    let Token::Tag(tag) = token else { continue };
                    match tag.as_str() {
                        "x axis" => speed[0] = body.value(),
                        "y axis" => speed[1] = body.value(),
                        "z axis" | "z asix" => speed[2] = body.value(),
                        "use my direction" => along = Origin::Me,
                        "not use direction" | "fix direction" => along = Origin::Map,
                        "right" | "left" => {}
                        _ => self.unknown("set speed", tag),
                    }
                }
                Command::SetSpeed(speed, along)
            }
            "set x speed" => Command::SetSpeed([c.value(), None, None], Origin::Subject),
            "set y speed" => Command::SetSpeed([None, c.value(), None], Origin::Subject),
            "set z speed" => Command::SetSpeed([None, None, c.value()], Origin::Subject),
            "set z accel" => Command::SetFall(c.take_number()?),
            "set direction" => {
                let facing = facing(c.tag()?)?;
                c.next();
                Command::Face(facing)
            }
            "teleport" => {
                let s = self.spawn(c.block(tag));
                Command::Teleport { to: s.pos, from: s.from, along: s.along, moves_me: s.effect }
            }
            "set pos force" => Command::ForcePlace(self.place(c.block(tag))),
            "change direction by target" => Command::TurnToTarget(c.int() != 0),
            "is direction to move" => Command::MoveForward(c.int() != 0),
            "set width" => Command::SetWidth(c.int() as f32, c.int() as f32),
            "pull appendage" | "wind appendage" => {
                let n = c.numbers();
                let at = |i: usize| n.get(i).copied().unwrap_or(0.0);
                Command::Pull([at(0), at(1), n.last().copied().unwrap_or(0.0)])
            }
            _ => return None,
        })
    }

    fn deeds(&mut self, tag: &str, c: &mut Cursor) -> Option<Command> {
        Some(match tag {
            "create passiveobject" => Command::CreateObject(Box::new(self.spawn(c.block(tag)))),
            "summon monster" => {
                // One shipped file misspells the closing tag.
                let end = if c.closes(tag) { tag } else { "summon monseter" };
                Command::SummonMonster(Box::new(self.spawn(c.block(end))))
            }
            "summon apc" => Command::SummonCompanion(Box::new(self.spawn(c.block(tag)))),
            "destroy" => Command::Destroy,
            "set action" => {
                let deed = deed(c)?;
                let which = c.tag().is_some_and(|t| t.starts_with("random")).then(|| c.value()).flatten();
                let (mut force, mut at_end) = (None, false);
                loop {
                    if c.take_tag("end") {
                        at_end = true;
                    } else if c.take_tag("force") {
                        force = Some(c.array());
                    } else if !["now", "default", "bounce", "value", "left", "right"].iter().any(|t| c.take_tag(t)) {
                        break;
                    }
                    c.numbers();
                }
                Command::SetAction { deed, which, force, at_end }
            }
            "change action file" => {
                let deed = deed(c)?;
                Command::ChangeAction { deed, file: self.path(c.take_str()?)? }
            }
            "trigger" => {
                let deed = deed(c);
                Command::Switch { deed, trigger: c.int().max(0) as usize, to: switch(c)? }
            }
            "attackrect" => Command::AttackBoxes(switch(c)?),
            "attackrect reset" => Command::AttackBoxes(Switch::Reset),
            "change attackinfo" | "change attack info" => {
                c.take_tag("default");
                Command::ChangeAttack(c.take_str().and_then(|f| self.path(f)))
            }
            "default attackinfo" => Command::ChangeAttack(None),
            "dim" => {
                let mut c = c.block(tag);
                let name = c.take_str()?.to_owned();
                c.compare();
                Command::Set(name, terms(&mut c))
            }
            "set frame" => Command::SetFrame(c.int().max(0) as usize),
            "casting" => Command::Cast(c.take_number()?, c.int().max(0) as usize),
            "send do behavior" => Command::Run(who(c)?, c.int().max(0) as usize),
            "send message" => {
                let to = match c.tag()? {
                    "attack_command" => Order::Attack,
                    "move_command" => Order::Move,
                    "etc_command" => Order::Etc,
                    "rise_command" => Order::Rise,
                    "die_command" => Order::Die,
                    _ => return None,
                };
                c.next();
                let [command, whom, ms] = c.array();
                Command::Order { to, command: command as i32, whom: whom as i32, ms }
            }
            "restore" => {
                let hp = c.take_tag("hp") || !c.take_tag("mp");
                let amount = c.take_number()?;
                let percent = percent(c);
                if hp { Command::RestoreHp(amount, percent) } else { Command::RestoreMp(amount, percent) }
            }
            "set hp" => Command::SetHp(c.take_number()?),
            "active status" => {
                let (Token::Str(name) | Token::Tag(name)) = c.next()? else { return None };
                Command::Status(name.trim_matches(['[', ']']).to_lowercase(), c.numbers())
            }
            // Older spellings of the same: chance, level, time and strength.
            "ice appendage" => Command::Status("freeze".to_owned(), c.numbers()),
            "curse appendage" => Command::Status("curse".to_owned(), c.numbers()),
            "appendage" => boost(c.block(tag)),
            "delete appendage" => {
                c.block(tag);
                Command::RemoveBoost
            }
            "append hit" => Command::Hurt(c.array()),
            "set damage check" => Command::Invincible(c.int() != 0, c.take_number().unwrap_or(0.0)),
            "camouflage" => Command::Hide(c.int() != 0, c.take_number().unwrap_or(0.0)),
            "set grabable" => Command::Grabable(c.int() != 0),
            "set team" => Command::SetTeam(c.int()),
            "set party target" => Command::PickParty(c.int(), c.int()),
            "set random target" => Command::PickTarget,
            _ => return self.show(tag, c),
        })
    }

    /// Commands that only change what one sees and hears.
    fn show(&mut self, tag: &str, c: &mut Cursor) -> Option<Command> {
        Some(match tag {
            "shaking" => {
                let [power, ms] = c.array();
                Command::Shake { power, ms }
            }
            "flash screen" => Command::Flash(c.array()),
            "particle" => Command::Particle(self.path(c.take_str()?)?, c.values()),
            "play sound" => Command::Sound(c.take_str()?.to_owned()),
            "say speech" => Command::Say(self.content.display(c.next()?)?),
            "speech" => Command::Say(self.content.display(c.block(tag).rest.first()?)?),
            "color change effect" => tint(c.block(tag)),
            "set outline" => Command::Outline(c.int() != 0, c.array()),
            "set hold downani" | "set overturn" | "add layer" | "remove layer" | "set color" | "set passtype"
            | "mind control appendage" => {
                while c.value().is_some() {}
                Command::Cosmetic(tag.to_owned())
            }
            _ => return None,
        })
    }

    /// `[create passiveobject]`, `[summon …]` and `[teleport]` share their options.
    fn spawn(&mut self, mut c: Cursor) -> Spawn {
        let mut s = Spawn::default();
        while let Some(token) = c.next() {
            let Token::Tag(tag) = token else { continue };
            match tag.as_str() {
                "index" => s.index = c.value().unwrap_or_default(),
                "level" => s.level = c.value().unwrap_or_default(),
                "particle filename" => s.particle = c.take_str().and_then(|f| self.path(f)),
                "pos" => s.pos = c.values(),
                "use map pos" => s.from = Origin::Map,
                "use my basepos" => s.from = Origin::Me,
                "use my direction" => s.along = Origin::Me,
                "not use object direction" => s.along = Origin::Map,
                "fix direction" => {
                    s.facing = c.tag().and_then(facing);
                    c.next();
                }
                "use target team" => s.subject_team = true,
                "use object zpos" => s.above_ground = true,
                "warning mark" => s.warning = Some(c.values()),
                "team" => s.team = Some(c.int()),
                "summon time" => s.life_ms = c.take_number(),
                // For a teleport this says that the script's owner moves rather than the subject.
                "magic circle" | "move me" => s.effect = true,
                "jump out" => {
                    let speed = c.values();
                    let turn = c.tag().and_then(facing);
                    while ["left", "right", "up", "down", "neutral", "random"].iter().any(|t| c.take_tag(t)) {}
                    s.jump_out = Some((speed, turn));
                }
                "no effect" | "use my team" | "move target" => {}
                _ => self.unknown("spawn", tag),
            }
        }
        s
    }

    fn place(&mut self, mut c: Cursor) -> Place {
        let mut p = Place {
            from: [None; 3],
            to: [None; 3],
            base: Origin::Map,
            along: Origin::Subject,
            easing: false,
            moves_me: false,
        };
        while let Some(token) = c.next() {
            let Token::Tag(tag) = token else { continue };
            match tag.as_str() {
                "x start" => p.from[0] = c.take_number(),
                "y start" => p.from[1] = c.take_number(),
                "z start" => p.from[2] = c.take_number(),
                "x end" => p.to[0] = c.take_number(),
                "y end" => p.to[1] = c.take_number(),
                "z end" => p.to[2] = c.take_number(),
                "use my basepos" => p.base = Origin::Me,
                "use target pos" => p.base = Origin::Subject,
                "use my direction" => p.along = Origin::Me,
                "move reduce" => p.easing = true,
                "move me" => p.moves_me = true,
                "move uniform" | "move target" => {}
                _ => self.unknown("set pos force", tag),
            }
        }
        p
    }
}

fn boost(mut c: Cursor) -> Command {
    let ms = c.take_number().unwrap_or(0.0);
    let mut changes = Vec::new();
    while let Some(token) = c.next() {
        let Token::Tag(stat) = token else { continue };
        let percent = c.take_tag("%");
        c.take_tag("+");
        changes.push((stat.clone(), percent, c.take_number().unwrap_or(0.0)));
    }
    Command::Boost(ms, changes)
}

fn tint(mut c: Cursor) -> Command {
    let (mut colour, mut size, mut change_ms, mut life_ms) = ([0.0; 4], None, 0.0, 0.0);
    while let Some(token) = c.next() {
        let Token::Tag(tag) = token else { continue };
        let n = c.take_number().unwrap_or(0.0);
        match tag.as_str() {
            "effect red end" => colour[0] = n,
            "effect green end" => colour[1] = n,
            "effect blue end" => colour[2] = n,
            "effect alpha end" => colour[3] = n,
            "change size end" => size = Some(n),
            "change time" => change_ms = n,
            "life time" => life_ms = n,
            _ => {}
        }
    }
    Command::Tint { colour, size, change_ms, life_ms }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expressions_compare_both_sides() {
        let s = Script::parse("`time` [+] 2000 [<=] [GET TIME]");
        let mut c = Cursor::new(&s.tokens);
        assert_eq!(terms(&mut c).len(), 3);
        assert_eq!(c.compare(), Some(Compare::AtMost));
        assert_eq!(terms(&mut c), [Term::Value(Value::Now)]);
    }
}
