use crate::{Content, name, tag_name};
use anyhow::Result;
use dfo_formats::{Script, Token};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum HitKind {
    #[default]
    Physical,
    Magical,
    IgnoreDefense,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Element {
    #[default]
    None,
    Fire,
    Water,
    Dark,
    Light,
}

impl Element {
    /// What an attack or a weapon is made of.
    pub(crate) fn of(s: &Script) -> Self {
        match tag_name(s, "elemental property").as_deref() {
            Some("fire element") => Self::Fire,
            Some("water element") => Self::Water,
            Some("dark element") => Self::Dark,
            Some("light element") => Self::Light,
            _ => Self::None,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Reaction {
    #[default]
    None,
    /// Flinch on the spot.
    Damage,
    /// Knocked off the feet.
    Down,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Direction {
    LiftUp,
    #[default]
    Horizon,
    Down,
}

/// What kind of mark a hit leaves.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Strike {
    Blow,
    Cut,
    /// No mark of its own.
    #[default]
    Other,
}

/// One `.atk` file: what happens to a target that an attack box touches.
#[derive(Debug, Clone)]
pub struct AttackInfo {
    pub kind: HitKind,
    pub damage: f32,
    /// Damage that skips defense.
    pub absolute_damage: f32,
    /// As if the target had no defense.
    pub pierces: bool,
    pub damage_bonus: f32,
    pub weapon_damage: bool,
    pub hits_self: bool,
    pub hits_friends: bool,
    pub hits_enemies: bool,
    pub element: Element,
    pub reaction: Reaction,
    pub push_aside: f32,
    pub lift_up: f32,
    pub knock_back: bool,
    pub critical: f32,
    pub stuck: f32,
    pub stuck_grows: bool,
    pub direction: Direction,
    pub hit_sound: Option<String>,
    /// `None` follows the weapon, as does `blood`.
    pub strike: Option<Strike>,
    pub blood: bool,
    /// Freeze on hit in milliseconds, and hit-stun multiplier. `None` follows the weapon.
    pub hit_stop: Option<f32>,
    pub hit_delay: Option<f32>,
    /// Status effect: name, then chance, level, time in ms and up to four strengths.
    pub status: Option<(String, Vec<f32>)>,
}

impl AttackInfo {
    pub fn load(content: &Content, path: &str) -> Result<Self> {
        Ok(Self::parse(&content.script(path)?))
    }

    pub fn parse(s: &Script) -> Self {
        let num = |tag: &str| s.f64(tag).unwrap_or(0.0) as f32;
        let flag = |tag: &str, default: bool| s.f64(tag).map_or(default, |v| v != 0.0);
        let hit = s.get("hit info").unwrap_or_default();
        let hit_number = |i: usize| hit.get(i).and_then(Token::as_f64).filter(|v| *v >= 0.0).map(|v| v as f32);
        let status = s.get("active status").and_then(|v| {
            let kind = name(v.first()?).filter(|n| n != "none")?;
            Some((kind, v[1..].iter().map_while(Token::as_f64).map(|n| n as f32).collect()))
        });
        Self {
            kind: match tag_name(s, "attack type").as_deref() {
                Some("magic") => HitKind::Magical,
                Some("ignore defense") => HitKind::IgnoreDefense,
                _ => HitKind::Physical,
            },
            damage: num("damage"),
            absolute_damage: num("absolute damage"),
            pierces: flag("ignore defense", false),
            damage_bonus: num("damage bonus"),
            weapon_damage: flag("weapon damage apply", false),
            hits_self: flag("attack myself", false),
            hits_friends: flag("attack friend", false),
            hits_enemies: flag("attack enemy", true),
            element: Element::of(s),
            reaction: match tag_name(s, "damage reaction").as_deref() {
                Some("damage") => Reaction::Damage,
                Some("down") => Reaction::Down,
                _ => Reaction::None,
            },
            push_aside: num("push aside"),
            lift_up: num("lift up"),
            knock_back: flag("knuck back", false),
            critical: num("critical hit"),
            stuck: num("stuck"),
            stuck_grows: flag("stuck prob increase", false),
            direction: match tag_name(s, "attack direction").as_deref() {
                Some("hit lift up") => Direction::LiftUp,
                Some("hit down") => Direction::Down,
                _ => Direction::Horizon,
            },
            hit_sound: s.str("hit wav").filter(|w| !w.is_empty()).map(str::to_owned),
            strike: hit.first().and_then(name).filter(|n| !n.is_empty()).map(|n| match n.as_str() {
                "blow" | "knock" => Strike::Blow,
                "cut" | "slash" => Strike::Cut,
                _ => Strike::Other,
            }),
            blood: hit.get(1).and_then(name).as_deref() == Some("blood"),
            hit_stop: hit_number(2),
            hit_delay: hit_number(3),
            status,
        }
    }
}
