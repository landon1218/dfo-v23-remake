//! Amplified gear: some of it is found with an ability of its own, which grows as it is reinforced.
//! The numbers come from `etc/amplifyitem.etc` and `etc/amplifyupgrade.etc`.

use crate::{Attempt, Content, Equipment, Upgrades, service::ability};
use anyhow::{Context, Result};
use dfo_formats::Token;

/// In the order of `[option mapping table]`, which counts them from 1.
pub const ABILITIES: [&str; 4] = ["hp max", "mp max", "physical attack", "magical attack"];

#[derive(Debug, Clone)]
pub struct Amplify {
    /// Which ability, its chance out of 10,000, and what it starts at.
    abilities: Vec<(u8, u32, f32)>,
    by_level: f32,
    /// By rarity, and by kind of gear.
    rarity: Vec<f32>,
    kinds: Vec<f32>,
    /// Gear for lower levels has none.
    from_level: u32,
    /// What takes it away again, and how many.
    pub purify: (i32, u32),
    pub upgrades: Upgrades,
}

impl Amplify {
    pub fn load(content: &Content) -> Result<Self> {
        let s = content.script("etc/amplifyitem.etc")?;
        let block = |tag: &str| s.block(tag).with_context(|| format!("[{tag}]"));
        let number = |t: &Token| t.as_f64().unwrap_or(0.0) as f32;
        let one = |r: &[Token]| Some((ability(r[0].as_str()?)?, number(&r[1]) as u32, number(&r[2])));
        let purify: Vec<i64> = s.get("purify material").unwrap_or_default().iter().filter_map(Token::as_i64).collect();
        Ok(Self {
            abilities: block("option data")?.chunks_exact(3).filter_map(one).collect(),
            by_level: s.f64("amplification weight by level").unwrap_or(0.0) as f32,
            rarity: block("rarity weight")?.iter().filter_map(Token::as_f64).map(|n| n as f32).collect(),
            kinds: block("bonus weight by equipment type")?.iter().filter_map(Token::as_f64).map(|n| n as f32).collect(),
            from_level: s.i64("equip level const").unwrap_or(0).max(0) as u32,
            purify: (purify.first().copied().unwrap_or(0) as i32, purify.get(1).copied().unwrap_or(1) as u32),
            upgrades: Upgrades::read(content, "etc/amplifyupgrade.etc")?,
        })
    }

    /// Whether this kind of thing can have an ability at all.
    pub fn suits(&self, e: &Equipment) -> bool {
        let kind = Upgrades::kind(e).and_then(|k| self.kinds.get(k)).copied().unwrap_or(0.0);
        e.min_level >= self.from_level && kind > 0.0
    }

    /// What a piece just found has, if anything. `roll` gives a number below its argument.
    pub fn find(&self, e: &Equipment, mut roll: impl FnMut(u32) -> u32) -> u8 {
        if !self.suits(e) {
            return 0;
        }
        let mut at = roll(10_000);
        for &(ability, chance, _) in &self.abilities {
            if at < chance {
                return ability;
            }
            at -= chance;
        }
        0
    }

    /// Which stat it raises and by how much. How the original puts its numbers together is not known; this
    /// lets the ability grow as fast as the table's own armor does, and faster on gear of higher levels.
    pub fn worth(&self, e: &Equipment, ability: u8, level: u8) -> Option<(&'static str, f32)> {
        let stat = *ABILITIES.get(usize::from(ability).checked_sub(1)?)?;
        let (.., base) = self.abilities.iter().find(|(a, ..)| *a == ability)?;
        let rarity = self.rarity.get(e.rarity as usize).copied().unwrap_or(1.0);
        let kind = Upgrades::kind(e).and_then(|k| self.kinds.get(k)).copied().unwrap_or(1.0);
        let grown = 1.0 + self.upgrades.step(level) * e.grade as f32 * self.by_level;
        Some((stat, (base * rarity * kind * grown).floor()))
    }

    pub fn next(&self, e: &Equipment, now: u8) -> Option<Attempt> {
        self.upgrades.next(e, now)
    }
}
