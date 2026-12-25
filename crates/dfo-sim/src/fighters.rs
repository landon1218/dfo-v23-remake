//! Player characters that the computer plays (APCs): made like players, with gear and skills of their own.

use crate::{
    body::{Body, Habits, Library, Sort, cached},
    code::Skills,
};
use anyhow::{Context, Result};
use dfo_data::{Equipment, Fighter, Goods, GoodsList, Skill, Stackable, Upgrades};
use std::{
    collections::{BTreeMap, HashMap},
    sync::Arc,
};

/// Who is playing, for a body that the computer moves like a player's.
#[derive(Debug, Clone)]
pub struct Role {
    /// Its number in the list of such fighters.
    pub index: i32,
    pub who: Arc<Fighter>,
    pub skills: Arc<Skills>,
    /// What lies on the keys 1 to 6, and how many.
    pub items: Vec<Option<(Arc<Stackable>, u32)>>,
    /// How far its weapon is reinforced.
    pub shine: u8,
}

impl Role {
    /// Whatever its skills use up it has enough of, clear cubes included.
    pub(crate) fn pockets(&self) -> HashMap<i32, u32> {
        let costs = self.skills.values().filter_map(|l| l.costs());
        costs.map(|(item, _)| (item, PLENTY)).collect()
    }
}

/// How many of the things that skills use up a fighter has.
pub(crate) const PLENTY: u32 = 9999;

/// What fighters wear and use, and what reinforcing adds.
#[derive(Default)]
pub struct Wardrobe {
    goods: Vec<GoodsList>,
    upgrades: Option<Upgrades>,
}

/// Make what a piece is made of as strong as if it were for this level. The original's notes only say that a level adds
/// to what gear gives; how much is ours, going by how weapons and armor of all levels in the game compare.
fn grow(piece: &mut Equipment, level: u32) {
    let of = |level: u32| f64::from(level) + 10.0;
    let times = of(level) / of(piece.min_level);
    if times <= 1.0 {
        return;
    }
    piece.ranges.values_mut().for_each(|(low, high)| (*low, *high) = (*low * times, *high * times));
    let made_of = |stat: &str| stat.starts_with("equipment ");
    piece.stats.0.iter_mut().filter(|(stat, _)| made_of(stat)).for_each(|(_, n)| *n *= times);
}

impl Library {
    fn wardrobe(&self) -> &Wardrobe {
        self.wardrobe.get_or_init(|| Wardrobe {
            goods: [GoodsList::load(&self.content), GoodsList::everywhere(&self.content)]
                .into_iter()
                .filter_map(|list| list.inspect_err(|e| eprintln!("goods: {e:#}")).ok())
                .collect(),
            upgrades: Upgrades::load(&self.content).inspect_err(|e| eprintln!("upgrades: {e:#}")).ok(),
        })
    }

    /// A fighter by its number, at its own level unless told otherwise.
    pub fn fighter(&self, index: i32, level: Option<u32>, difficulty: usize) -> Result<Arc<Body>> {
        let key = (Sort::Player, index, level.unwrap_or(0), difficulty);
        cached(&self.bodies, key, || self.load_fighter(index, level, difficulty))
    }

    /// Whatever has this number, here or elsewhere in the world.
    fn thing(&self, item: i32) -> Option<Goods> {
        self.wardrobe().goods.iter().find_map(|list| list.read(&self.content, item).ok())
    }

    fn piece(&self, item: i32, reinforced: u8) -> Option<Equipment> {
        let Goods::Equipment(e) = self.thing(item)? else { return None };
        let mut piece = Equipment::clone(&e);
        // The original rolls the quality each time.
        piece.at_quality(50);
        if let Some(upgrades) = self.wardrobe().upgrades.as_ref().filter(|_| reinforced > 0) {
            upgrades.apply(&mut piece, reinforced);
        }
        Some(piece)
    }

    fn load_fighter(&self, index: i32, level: Option<u32>, difficulty: usize) -> Result<Body> {
        let file = self.fighters.get(&index).with_context(|| format!("no fighter {index}"))?;
        let who = Fighter::load(&self.content, file)?;
        let mut worn: Vec<Equipment> = who.worn.iter().filter_map(|(item, up)| self.piece(*item, *up)).collect();
        let weapon = |(item, _): &&(i32, u8)| self.piece(*item, 0).is_some_and(|e| e.slot == "weapon");
        let shine = who.worn.iter().find(weapon).map_or(0, |(_, up)| *up);
        let level = level.unwrap_or(who.level);
        if who.gear_grows {
            worn.iter_mut().for_each(|piece| grow(piece, level));
        }
        let mut body = self.character(who.job, who.grow_type, level, &worn, &|stats| {
            for (stat, rate) in &who.rates {
                stats.0.entry((*stat).to_owned()).and_modify(|n| *n *= rate);
            }
            for (stat, more) in &who.more {
                *stats.0.entry((*stat).to_owned()).or_default() += more;
            }
        })?;
        // Whoever has skills at level 0 uses them nevertheless, so that must mean the best it can have. A guess.
        let list = self.skill_list(&body.name)?;
        let best = |skill: u16| {
            let info = Skill::load(&self.content, list.get(&skill.into())?).ok()?;
            Some(info.most(who.grow_type, level).max(u32::from(level >= info.required_level)).min(255) as u8)
        };
        let known = who.skills.iter().chain(&who.quick);
        let set = |skill: u16| {
            let row = who.levels.iter().find(|[s, _, from, to]| *s == skill.into() && (*from..=*to).contains(&level))?;
            Some(row[1].min(255) as u8)
        };
        let of = |skill: u16, n: u8| set(skill).unwrap_or_else(|| if n == 0 { best(skill).unwrap_or(0) } else { n });
        let known: BTreeMap<u16, u8> = known.map(|&(skill, n)| (skill, of(skill, n))).collect();
        let skills = Arc::new(self.learn_with(&body.name, &known, &body.gear)?);
        let item = |(item, n): &(i32, u32)| match self.thing(*item)? {
            Goods::Stackable(s) => Some((s, *n)),
            Goods::Equipment(_) => None,
        };
        // `[warlike]` has counted for nothing since 2007, their notes say.
        (body.stats.sight, body.stats.warlike) = (who.sight, 100.0);
        body.habits = Some(Habits {
            minds: Some(Arc::new(who.minds(&self.content, difficulty)?)),
            think_ms: who.think_ms,
            move_think_ms: who.move_ms,
            keep_distance: who.keep_distance,
            keep_range: who.keep_range,
            obedience: 100.0,
            obedience_ms: 1000.0,
            targeting: who.targeting,
            ..Habits::default()
        });
        let items = who.items.iter().map(item).collect();
        body.role = Some(Arc::new(Role { index, who: Arc::new(who), skills, items, shine }));
        Ok(body)
    }
}
