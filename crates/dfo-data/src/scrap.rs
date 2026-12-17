//! Taking gear apart, from `etc/disjoint.etc`. The client only has the constants; putting them together
//! was up to the original's server, so the sums here are ours (`docs/PARITY.md`, "Forging").

use crate::{Content, Equipment};
use anyhow::{Context, Result, ensure};

#[derive(Debug, Clone)]
pub struct Scraps {
    /// What every piece yields, and for how much of its worth one of them.
    cube: i32,
    worth: f64,
    /// By rarity.
    rates: Vec<f64>,
    /// Also by rarity: one of these may come on top, and what its chance goes by.
    extras: Vec<(Vec<i32>, f64)>,
}

impl Scraps {
    pub fn load(content: &Content) -> Result<Self> {
        let s = content.script("etc/disjoint.etc")?;
        let numbers = |tag: &str| s.numbers(tag).with_context(|| format!("[{tag}]"));
        // The first of these lists is for what has no element.
        let cubes = s.block("cube index").context("[cube index]")?;
        let cube = cubes.iter().find_map(|t| t.as_i64()).context("[cube index] is empty")?;
        let count = numbers("cube creation const")?;
        let (worth, rates) = count.split_first().context("[cube creation const] is empty")?;
        ensure!(*worth > 0.0, "[cube creation const] begins with nothing");
        // How many there are, then which.
        let (listed, mut at, mut extras) = (numbers("additional result")?, 0, Vec::new());
        while let Some(many) = listed.get(at).map(|n| *n as usize) {
            let these = listed.get(at + 1..at + 1 + many).context("[additional result] ends early")?;
            extras.push((these.iter().map(|n| *n as i32).collect::<Vec<_>>(), 0.0));
            at += 1 + many;
        }
        // Nothing for common things, then three numbers for each rarity.
        let chances = numbers("additional result const")?;
        for (rarity, extra) in extras.iter_mut().enumerate().skip(1) {
            extra.1 = chances.get(rarity * 3 - 2).copied().unwrap_or_default();
        }
        Ok(Self { cube: cube as i32, worth: *worth, rates: rates.to_vec(), extras })
    }

    /// Items and how many. `fetches` is what a shop would pay for the whole piece, and `below` rolls
    /// a number below the one given.
    pub fn yields(&self, e: &Equipment, fetches: i64, mut below: impl FnMut(u32) -> u32) -> Vec<(i32, u32)> {
        let rate = self.rates.get(e.rarity as usize).copied().unwrap_or(1.0);
        let mut out = vec![(self.cube, ((fetches as f64 / self.worth * rate) as u32).max(1))];
        if let Some((items, divisor)) = self.extras.get(e.rarity as usize)
            && !items.is_empty()
            && *divisor > 0.0
            && f64::from(below(1000)) < f64::from(e.grade) / divisor
        {
            out.push((items[below(items.len() as u32) as usize], 1));
        }
        out
    }
}
