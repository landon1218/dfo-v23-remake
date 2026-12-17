//! The original's combat arithmetic. Sources are in `docs/PARITY.md`.

use crate::status::Status;
use dfo_data::{AttackInfo, Element, HitKind};

pub const GRAVITY: f32 = 1500.0;
/// Percent chance every attack starts with.
const BASE_CRITICAL: f32 = 3.0;
/// Not recovered from the client: the variable's writer was not found.
const CRITICAL_RATE: f32 = 1.5;

/// The client's generator, kept so equal seeds give equal rolls.
#[derive(Debug, Clone)]
pub struct Rng(pub u32);

impl Rng {
    pub fn roll(&mut self) -> u32 {
        let mut step = || {
            self.0 = self.0.wrapping_mul(0x41C6_4E6D).wrapping_add(0x3039);
            self.0 >> 16
        };
        let (a, b, c) = (step(), step(), step());
        (c & 0x3ff) ^ (((b & 0x3ff) ^ ((a & 0x7ff) << 10)) << 10)
    }

    pub fn below(&mut self, limit: u32) -> u32 {
        self.roll() % limit.max(1)
    }

    /// Anywhere from `low` to `high`, both included, in a thousand steps.
    pub fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.below(1000) as f32 / 999.0
    }

    pub fn percent(&mut self, chance: f32) -> bool {
        chance * 100.0 > self.below(10_000) as f32
    }
}

/// Speed in px/s that a push, lift or jump of `power` gives a body.
pub fn launch_speed(power: f32, weight: f32) -> f32 {
    power * 4000.0 / ((weight - 10_000.0) * 0.0121 + 2100.0)
}

pub fn hit_stun_ms(hit_recovery: f32, rate: f32) -> f32 {
    (2000.0 - hit_recovery).max(0.0) * 0.25 * rate
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Stats {
    pub level: u32,
    pub hp_max: f32,
    pub mp_max: f32,
    /// Points a minute, as the client's own item texts say.
    pub hp_regen: f32,
    pub mp_regen: f32,
    pub strength: f32,
    pub vitality: f32,
    pub intelligence: f32,
    pub spirit: f32,
    pub physical_attack: (f32, f32),
    pub magical_attack: (f32, f32),
    pub physical_defense: f32,
    pub magical_defense: f32,
    /// Percent of damage that does not get through at all, from reinforced gear.
    pub physical_cut: f32,
    pub magical_cut: f32,
    pub physical_critical: f32,
    pub magical_critical: f32,
    /// Level of the weapon, which sets how much damage varies.
    pub weapon_level: u32,
    /// Fire, water, dark, light.
    pub resistance: [f32; 4],
    /// Percent off the chance of each status effect, in the order of `Status::ALL`.
    pub tolerance: [f32; Status::ALL.len()],
    pub move_speed: f32,
    pub attack_speed: f32,
    pub cast_speed: f32,
    pub hit_recovery: f32,
    pub jump_power: f32,
    pub weight: f32,
    /// How much one can carry, in grams.
    pub carries: f32,
}

impl Stats {
    /// Raise or lower a stat, by its name in the scripts.
    pub fn change(&mut self, stat: &str, percent: bool, amount: f32) {
        let on = |v: &mut f32| *v = if percent { *v * (1.0 + amount / 100.0) } else { *v + amount };
        let both = |(low, high): &mut (f32, f32)| {
            on(low);
            on(high);
        };
        match stat.trim() {
            "hp max" => on(&mut self.hp_max),
            "mp max" => on(&mut self.mp_max),
            "hp regen speed" => on(&mut self.hp_regen),
            "mp regen speed" => on(&mut self.mp_regen),
            "physical attack" => on(&mut self.strength),
            "physical defense" => on(&mut self.vitality),
            "magical attack" => on(&mut self.intelligence),
            "magical defense" => on(&mut self.spirit),
            "equipment physical attack" => both(&mut self.physical_attack),
            "equipment magical attack" => both(&mut self.magical_attack),
            "equipment physical defense" => on(&mut self.physical_defense),
            "equipment magical defense" => on(&mut self.magical_defense),
            "physical critical hit" | "physical critical hit rate" => on(&mut self.physical_critical),
            "magical critical hit" | "magical critical hit rate" => on(&mut self.magical_critical),
            "fire resistance" => on(&mut self.resistance[0]),
            "water resistance" => on(&mut self.resistance[1]),
            "dark resistance" => on(&mut self.resistance[2]),
            "light resistance" => on(&mut self.resistance[3]),
            "all elemental resistance" => self.resistance.iter_mut().for_each(on),
            "move speed" => on(&mut self.move_speed),
            "attack speed" => on(&mut self.attack_speed),
            "cast speed" => on(&mut self.cast_speed),
            "hit recovery" => on(&mut self.hit_recovery),
            "jump power" => on(&mut self.jump_power),
            "weight" => on(&mut self.weight),
            "inventory limit" => on(&mut self.carries),
            "all activestatus resistance" => self.tolerance.iter_mut().for_each(on),
            other => {
                if let Some(status) = other.strip_suffix(" resistance").and_then(Status::named) {
                    on(&mut self.tolerance[status as usize]);
                }
            }
        }
    }
}

/// What a skill level adds to an attack's own numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Boost {
    /// Multiplies the attack: 1.0 is a plain hit.
    pub rate: f32,
    pub add: f32,
}

impl Default for Boost {
    fn default() -> Self {
        Self { rate: 1.0, add: 0.0 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Damage {
    pub amount: f32,
    pub critical: bool,
}

pub fn damage(info: &AttackInfo, boost: Boost, from: &Stats, to: &Stats, rng: &mut Rng) -> Damage {
    // Power, weapon, critical, toughness and defense; "ignore defense" hits use few of them.
    let (power, (low, high), crit) = match info.kind {
        HitKind::Physical => (from.strength, from.physical_attack, from.physical_critical),
        HitKind::Magical => (from.intelligence, from.magical_attack, from.magical_critical),
        HitKind::IgnoreDefense => (0.0, from.physical_attack, 0.0),
    };
    let mut amount = info.damage;
    if info.weapon_damage {
        amount += rng.between(low, high);
    }
    let bonus = (1.0 + info.damage_bonus * 0.01) * boost.rate;
    amount *= bonus * (1.0 + power / 250.0);
    let element = match info.element {
        Element::None => None,
        Element::Fire => Some(0),
        Element::Water => Some(1),
        Element::Dark => Some(2),
        Element::Light => Some(3),
    };
    if let Some(e) = element {
        amount *= (105.0 - to.resistance[e]) * 0.01;
    }
    let grade = if info.weapon_damage { from.weapon_level } else { from.level };
    let spread = if info.kind == HitKind::IgnoreDefense { amount * 0.07 } else { 3.0 + 0.28 * grade as f32 };
    amount += rng.between(-spread, spread);
    if info.kind != HitKind::IgnoreDefense {
        let (toughness, defense, cut) = match info.kind {
            HitKind::Magical => (to.spirit, to.magical_defense, to.magical_cut),
            _ => (to.vitality, to.physical_defense, to.physical_cut),
        };
        let reduced = if defense < 0.0 && from.level < 10 {
            defense * 0.0025
        } else {
            defense / (defense + 200.0 * from.level as f32).max(1.0)
        };
        amount = amount * (1.0 - reduced - cut * 0.01) - toughness / 5.0;
    }
    amount += power / 3.0 + (info.absolute_damage + boost.add) * bonus;
    amount = amount.max(0.0);
    let critical = rng.percent(BASE_CRITICAL + info.critical + crit);
    if critical {
        amount *= CRITICAL_RATE;
    }
    Damage { amount: amount.max(1.0).floor(), critical }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jump_height_and_stun_match_the_notes() {
        let speed = launch_speed(430.0, 68_000.0);
        assert!((speed - 613.9).abs() < 0.1, "{speed}");
        assert!((speed * speed / (2.0 * GRAVITY) - 125.6).abs() < 0.2);
        assert_eq!(hit_stun_ms(500.0, 1.0), 375.0);
        assert_eq!(hit_stun_ms(600.0, 1.0), 350.0);
        assert_eq!(hit_stun_ms(2500.0, 1.0), 0.0);
    }

    #[test]
    fn rolls_are_even_and_repeatable() {
        let (mut a, mut b) = (Rng(7), Rng(7));
        assert!((0..100).all(|_| a.roll() == b.roll()));
        let hits = (0..100_000).filter(|_| a.percent(3.0)).count();
        assert!((2700..3300).contains(&hits), "{hits}");
    }
}
