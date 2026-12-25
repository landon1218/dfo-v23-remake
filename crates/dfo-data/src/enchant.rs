//! The Enchanter's craft: a scroll puts what a monster card holds into a piece of gear for good. The numbers are the
//! original's, which had it switched off in this version. How they go together is written out here.

use crate::{Content, Equipment, normalize_job, tag_name};
use anyhow::{Context, Result};
use dfo_formats::Token;
use std::collections::BTreeMap;

/// The skill that stands for the craft.
pub const ENCHANTING: u16 = 191;

#[derive(Debug, Clone, Default)]
pub struct Enchanting {
    /// Lowest and highest level of gear, and how much less often it works on it.
    harder: Vec<[f32; 3]>,
    /// How much one has to have done to leave each level behind, and how often it works on that level, in percent.
    levels: Vec<(u32, f32)>,
    /// Lowest and highest chance, and what one learns from trying, and from it working.
    lessons: Vec<[u32; 4]>,
    /// The sub-class of each class that is gifted, and by how much more it works and one learns then.
    gifted: BTreeMap<String, u8>,
    gift: (f32, u32),
    gear: Vec<f32>,
    cards: Vec<f32>,
    /// What monsters leave behind for it: monster to items and chances, in parts of ten thousand.
    pub drops: BTreeMap<i32, Vec<(i32, i32)>>,
}

impl Enchanting {
    pub fn load(content: &Content) -> Result<Self> {
        let s = content.script("character/expertjob.etc")?;
        let numbers = |tag: &str| -> Result<Vec<f32>> {
            let tokens = s.block(tag).or_else(|| s.get(tag)).with_context(|| format!("[{tag}]"))?;
            Ok(tokens.iter().filter_map(Token::as_f64).map(|n| n as f32).collect())
        };
        // This one closes with the same tag it opens with.
        let levels = s.numbers("expertness exp").context("[expertness exp]")?;
        let mut gifted = BTreeMap::new();
        for pair in s.block("speciality class").unwrap_or_default().chunks_exact(2) {
            if let Some((job, class)) = pair[0].as_str().zip(pair[1].as_i64()) {
                gifted.insert(normalize_job(job), class as u8);
            }
        }
        let gift = s.numbers("speciality bonus").unwrap_or_default();
        let mut drops: BTreeMap<i32, Vec<(i32, i32)>> = BTreeMap::new();
        let left = content.script("remake/enchanter.etc")?;
        for row in left.block("drop").unwrap_or_default().chunks_exact(3) {
            if let [Some(item), Some(monster), Some(chance)] = [0, 1, 2].map(|i| row[i].as_i64()) {
                drops.entry(monster as i32).or_default().push((item as i32, chance as i32));
            }
        }
        Ok(Self {
            harder: numbers("rate of success decrease")?.as_chunks().0.to_vec(),
            levels: levels.as_chunks::<2>().0.iter().map(|[exp, rate]| (*exp as u32, *rate as f32)).collect(),
            lessons: numbers("expertness increase")?.as_chunks::<4>().0.iter().map(|r| r.map(|n| n as u32)).collect(),
            gifted,
            gift: (gift.first().copied().unwrap_or(0.0) as f32, gift.get(1).copied().unwrap_or(0.0) as u32),
            gear: numbers("equipment rarity")?,
            cards: numbers("monster card rarity")?,
            drops,
        })
    }

    /// Which level one is on, from 1.
    pub fn level(&self, learned: u32) -> u8 {
        let before = self.levels.iter().filter(|(exp, _)| learned > *exp).count();
        (before + 1).min(self.levels.len().max(1)) as u8
    }

    /// The most one can learn, and what it takes to leave the level one is on.
    pub fn span(&self, learned: u32) -> [u32; 2] {
        let level = usize::from(self.level(learned));
        let exp = |n: usize| self.levels.get(n).map_or(0, |l| l.0);
        [if level > 1 { exp(level - 2) } else { 0 }, exp(level - 1)]
    }

    fn is_gifted(&self, job: &str, class: u8) -> bool {
        self.gifted.get(&normalize_job(job)) == Some(&class)
    }

    /// How often it works, in percent: what one can do less what the gear's level costs, and that shared out by how
    /// rare both are.
    pub fn chance(&self, learned: u32, gear: &Equipment, card: u32, job: &str, class: u8) -> f32 {
        let rate = self.levels.get(usize::from(self.level(learned)) - 1).map_or(0.0, |l| l.1);
        let level = gear.grade as f32;
        let harder = self.harder.iter().find(|[from, to, _]| (*from..=*to).contains(&level));
        let harder = harder.or(self.harder.last()).map_or(0.0, |h| h[2]);
        let factor = |of: &[f32], rarity: u32| of.get(rarity as usize).or(of.last()).copied().unwrap_or(1.0);
        let gift = if self.is_gifted(job, class) { self.gift.0 } else { 0.0 };
        let rate = (rate - harder) / (factor(&self.gear, gear.rarity) * factor(&self.cards, card));
        (rate + gift).clamp(0.0, 100.0)
    }

    /// What one has learned after an attempt that worked so often.
    pub fn learn(&self, learned: u32, chance: f32, worked: bool, job: &str, class: u8) -> u32 {
        let chance = chance.round() as u32;
        let lesson = self.lessons.iter().find(|[from, to, ..]| (*from..=*to).contains(&chance));
        let mut more = lesson.map_or(0, |l| l[2] + if worked { l[3] } else { 0 });
        if worked && self.is_gifted(job, class) {
            more += self.gift.1;
        }
        (learned + more).min(self.levels.last().map_or(0, |l| l.0))
    }
}

/// The slots a card goes into, by the names of gear.
pub(crate) fn slots(tokens: &[Token]) -> Vec<String> {
    const GEAR: [&str; 10] =
        ["weapon", "coat", "shoulder", "pants", "shoes", "waist", "amulet", "wrist", "ring", "title name"];
    tokens.iter().filter_map(crate::name).filter(|n| GEAR.contains(&n.as_str())).collect()
}

/// Whether a recipe is one of the Enchanter's.
pub(crate) fn is_scroll(s: &dfo_formats::Script) -> bool {
    tag_name(s, "string data").or_else(|| crate::name(s.block("string data")?.first()?)).as_deref() == Some("enchant")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn craft() -> Enchanting {
        Enchanting {
            harder: vec![[0.0, 19.0, 1.0], [20.0, 29.0, 20.0]],
            levels: vec![(224, 60.0), (449, 70.0)],
            lessons: vec![[0, 10, 0, 5], [11, 100, 0, 1]],
            gifted: BTreeMap::from([("mage".into(), 1)]),
            gift: (0.0, 1),
            gear: vec![1.0, 1.25],
            cards: vec![1.0, 1.6],
            drops: BTreeMap::new(),
        }
    }

    #[test]
    fn chances_and_lessons() {
        let (c, gear) = (craft(), Equipment { grade: 25, rarity: 1, ..Equipment::default() });
        assert_eq!([0, 224, 225, 449].map(|n| c.level(n)), [1, 1, 2, 2]);
        assert_eq!([c.span(10), c.span(300)], [[0, 224], [224, 449]]);
        assert_eq!(c.chance(0, &gear, 1, "mage", 0), 20.0);
        assert_eq!(c.chance(300, &gear, 0, "mage", 0), 40.0);
        assert_eq!((c.learn(0, 5.0, true, "mage", 0), c.learn(0, 5.0, true, "mage", 1)), (5, 6));
        assert_eq!((c.learn(0, 5.0, false, "mage", 1), c.learn(448, 5.0, true, "mage", 1)), (0, 449));
    }
}
