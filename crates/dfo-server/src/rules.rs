//! Experience and loot. Chances come from the publisher's own server settings:
//! `etc/serverparameter.etc` for experience and `etc/itemdropinfo_*.etc` for
//! loot. How much experience a kill is worth is not in the client and is ours:
//! [`kill_exp`].

use anyhow::{Context, Result, ensure};
use dfo_data::{Content, Goods, GoodsList, Tables};
use dfo_formats::Token;
use dfo_sim::{Rank, rules::Rng};
use std::{
    collections::{BTreeMap, HashMap},
    ops::RangeInclusive,
};

/// What can fall, in the order of the original's tables.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Group {
    /// Potions and things to throw.
    Consumable,
    Equipment,
    Recipe,
    /// For creatures.
    Artifact,
}

const GROUPS: [Group; 4] = [Group::Consumable, Group::Equipment, Group::Recipe, Group::Artifact];

/// What a kill or a broken crate leaves behind.
#[derive(Debug, Clone)]
pub struct DropTable {
    /// First and last level, then out of 10000: gold and each group.
    chances: Vec<[u32; 7]>,
    /// For each group the upper ends out of 10000: common, uncommon, rare, unique…
    rarity: Vec<Vec<u32>>,
    /// Rows for gold and each group: more for a party of 1 to 4, for harder
    /// dungeons, and for champions, super champions and bosses.
    party: Vec<Vec<f32>>,
    difficulty: Vec<Vec<f32>>,
    rank: Vec<Vec<f32>>,
    /// Level to how far below and above it the items' levels go.
    reach: BTreeMap<u32, [u32; 2]>,
}

impl DropTable {
    fn load(content: &Content, file: &str) -> Result<Self> {
        let s = content.script(file)?;
        let list = |tag: &str| floats(s.get(tag).unwrap_or_default());
        let whole = |tag: &str| list(tag).iter().map(|&v| v as u32).collect::<Vec<_>>();
        let rows = |tag: &str, n: usize| list(tag).chunks_exact(n).map(<[f32]>::to_vec).collect();
        let chances = whole("drop prob").as_chunks().0.to_vec();
        ensure!(!chances.is_empty(), "{file} has no [drop prob]");
        Ok(Self {
            chances,
            rarity: whole("basis of rarity dicision").chunks_exact(6).map(<[u32]>::to_vec).collect(),
            party: rows("party member drop bonusrate", 4),
            difficulty: rows("dungeon difficulty drop bonusrate", 4),
            rank: rows("monster type drop bonusrate", 4),
            reach: whole("item drop ref table").as_chunks().0.iter().map(|r: &[u32; 3]| (r[0], [r[1], r[2]])).collect(),
        })
    }

    /// Whether gold drops, and the group, levels and rarity of every item that does.
    pub fn roll(
        &self,
        level: u32,
        rank: usize,
        difficulty: usize,
        party: usize,
        rng: &mut Rng,
    ) -> (bool, Vec<(Group, RangeInclusive<u32>, u32)>) {
        let Some(row) = self.chances.iter().find(|r| (r[0]..=r[1]).contains(&level)) else { return (false, vec![]) };
        let more = |i: usize| {
            let of = |table: &Vec<Vec<f32>>, n: usize| table.get(i).map_or(1.0, |r| pick(r, n));
            of(&self.rank, rank) * of(&self.difficulty, difficulty) * of(&self.party, party.max(1) - 1)
        };
        let mut falls = |i: usize| rng.percent(row[i + 2] as f32 * more(i) / 100.0);
        let gold = falls(0);
        let groups: Vec<Group> = GROUPS.into_iter().enumerate().filter(|(i, _)| falls(i + 1)).map(|(_, g)| g).collect();
        let [below, above] = self.reach.get(&level).copied().unwrap_or([6, 1]);
        let item = |group: Group| {
            let ends = self.rarity.get(group as usize).map_or(&[][..], Vec::as_slice);
            (group, level.saturating_sub(below)..=level + above, roll_rarity(ends, rng))
        };
        (gold, groups.into_iter().map(item).collect())
    }
}

#[derive(Debug, Clone)]
pub struct ServerRules {
    pub party_exp: Vec<f32>,
    pub difficulty_exp: Vec<f32>,
    pub kills: DropTable,
    pub crates: DropTable,
    /// How much gold drops at each level, and the percentage it varies by.
    gold: BTreeMap<u32, [f32; 2]>,
    /// For finishing with rank B, A, S, SS and SSS.
    pub rank_exp: Vec<f32>,
    pub cards: CardRules,
    pub hell: HellRules,
    pub manners: dfo_data::Manners,
    /// `etc/worlddrop.etc`: what any monster of a level may leave, whoever it is, and the chance of each out of
    /// [`WORLD_DROPS`].
    world: BTreeMap<u32, Vec<(i32, u32)>>,
}

/// Ours: nothing says what the chances there are parts of. Out of 10000, as elsewhere, every monster would leave
/// something, and out of a million nobody could ever have what quests ask for.
const WORLD_DROPS: u32 = 100_000;

fn pick(list: &[f32], i: usize) -> f32 {
    list.get(i).or(list.last()).copied().unwrap_or(1.0)
}

impl ServerRules {
    pub fn load(content: &Content) -> Result<Self> {
        let s = content.script("etc/serverparameter.etc")?;
        let list = |tag: &str| -> Result<Vec<f32>> {
            let v = s.numbers(tag).with_context(|| format!("serverparameter.etc has no [{tag}]"))?;
            Ok(v.iter().map(|&n| n as f32).collect())
        };
        let common = content.script("etc/itemdropinfo_common.etc")?;
        let gold = floats(common.get("gold drop ref table").context("[gold drop ref table]")?);
        Ok(Self {
            party_exp: list("party user number exp bonusrate")?,
            difficulty_exp: list("dungeon difficulty exp bonusrate")?,
            // The original's file name has this mistake in it.
            kills: DropTable::load(content, "etc/itemdropinfo_monseter.etc")?,
            crates: DropTable::load(content, "etc/itemdropinfo_object.etc")?,
            gold: gold.as_chunks().0.iter().map(|r: &[f32; 3]| (r[0] as u32, [r[1], r[2]])).collect(),
            rank_exp: list("clear rank exp bonusrate")?,
            cards: CardRules::load(content)?,
            hell: HellRules::load(content)?,
            manners: dfo_data::Manners::load(content)?,
            world: world_drops(content)?,
        })
    }

    /// What a monster of this level leaves besides its own things.
    pub fn world_drops(&self, level: u32, rng: &mut Rng) -> Vec<i32> {
        let Some((_, row)) = self.world.range(..=level).next_back() else { return Vec::new() };
        row.iter().filter(|(_, chance)| rng.below(WORLD_DROPS) < *chance).map(|(item, _)| *item).collect()
    }

    pub fn exp(&self, base: f32, difficulty: usize, party: usize) -> i64 {
        (base * pick(&self.difficulty_exp, difficulty) * pick(&self.party_exp, party - 1)) as i64
    }

    /// What one drop of gold at this level is worth.
    pub fn gold(&self, level: u32, rng: &mut Rng) -> i64 {
        let [gold, varies] = self.gold.range(..=level).next_back().map_or([18.0, 15.0], |(_, g)| *g);
        (gold * rng.between(1.0 - varies / 100.0, 1.0 + varies / 100.0)).round().max(1.0) as i64
    }

    /// The share of a dungeon's experience that comes on top for this rank.
    pub fn rank_bonus(&self, rank: Rank) -> f32 {
        (rank as usize).checked_sub(Rank::B as usize).map_or(0.0, |i| pick(&self.rank_exp, i))
    }
}

/// A row for each level: a number that is always 0, items with their chances, and -1.
fn world_drops(content: &Content) -> Result<BTreeMap<u32, Vec<(i32, u32)>>> {
    let s = content.script("etc/worlddrop.etc")?;
    let numbers = floats(s.get("world drop").context("[world drop]")?);
    let rows = numbers.split(|n| *n < 0.0).filter(|r| r.len() > 3);
    let row = |r: &[f32]| {
        let items = r[2..].chunks_exact(2).map(|p| (p[0] as i32, p[1] as u32));
        (r[0] as u32, items.filter(|(_, chance)| *chance > 0).collect())
    };
    Ok(rows.map(row).collect())
}

fn roll_rarity(ends: &[u32], rng: &mut Rng) -> u32 {
    let roll = rng.below(10_000);
    ends.iter().position(|&end| roll < end).unwrap_or(0) as u32
}

/// What a fiend of Hell Mode leaves behind: `etc/itemdropinfo_monster_hell.etc`.
#[derive(Debug, Clone)]
pub struct HellRules {
    /// How often it is rolled.
    rolls: usize,
    /// First and last level, then the chances out of 10000 by difficulty.
    chances: Vec<[u32; 6]>,
    rarity: Vec<u32>,
    /// Level to how far below and above it the items' levels go, the last not included.
    reach: BTreeMap<u32, [u32; 2]>,
}

impl HellRules {
    fn load(content: &Content) -> Result<Self> {
        let s = content.script("etc/itemdropinfo_monster_hell.etc")?;
        let whole = |tag: &str| -> Result<Vec<u32>> {
            let list = s.get(tag).with_context(|| format!("itemdropinfo_monster_hell.etc has no [{tag}]"))?;
            Ok(floats(list).iter().map(|&v| v as u32).collect())
        };
        Ok(Self {
            rolls: whole("drop prob count")?.first().map_or(0, |n| *n as usize),
            chances: whole("dungeon difficulty drop prob")?.as_chunks().0.to_vec(),
            rarity: whole("basis of rarity dicision")?,
            reach: whole("item drop ref table")?.as_chunks().0.iter().map(|r: &[u32; 3]| (r[0], [r[1], r[2]])).collect(),
        })
    }

    /// The levels and the rarity of each thing it leaves.
    pub fn roll(&self, level: u32, difficulty: usize, rng: &mut Rng) -> Vec<(RangeInclusive<u32>, u32)> {
        let Some(row) = self.chances.iter().find(|r| (r[0]..=r[1]).contains(&level)) else { return Vec::new() };
        let chance = row[2 + difficulty.min(3)] as f32 / 100.0;
        let [below, above] = self.reach.get(&level).copied().unwrap_or([6, 2]);
        let levels = level.saturating_sub(below)..=(level + above).saturating_sub(1);
        let mut found = Vec::new();
        for _ in 0..self.rolls {
            if rng.percent(chance) {
                found.push((levels.clone(), roll_rarity(&self.rarity, rng)));
            }
        }
        found
    }
}

/// What lies under the cards after a dungeon: `etc/itemdropinfo_clearreward.etc`.
#[derive(Debug, Clone)]
pub struct CardRules {
    /// First and last level, and the chance of an item out of 10000: under free cards, then paid ones.
    chances: [Vec<[u32; 3]>; 2],
    difficulty_chance: Vec<f32>,
    rarity: Vec<u32>,
    party_gold: Vec<f32>,
    difficulty_gold: Vec<f32>,
    /// Dungeon level to the price of a gold card.
    prices: BTreeMap<u32, i64>,
    /// Dungeon level to how far below and above it the items' levels go.
    reach: BTreeMap<u32, [u32; 2]>,
}

impl CardRules {
    fn load(content: &Content) -> Result<Self> {
        let s = content.script("etc/itemdropinfo_clearreward.etc")?;
        let of = |tag: &str| s.get(tag).with_context(|| format!("itemdropinfo_clearreward.etc has no [{tag}]"));
        let list = |tag: &str| -> Result<Vec<f32>> { Ok(floats(of(tag)?)) };
        let table = |tag: &str, n: usize| -> Result<Vec<Vec<u32>>> {
            Ok(list(tag)?.chunks_exact(n).map(|r| r.iter().map(|&v| v as u32).collect()).collect())
        };
        let chances = |group: &str| -> Result<Vec<[u32; 3]>> {
            let rows = of("drop prob")?.iter().skip_while(|t| t.as_str() != Some(group)).skip(1);
            let rows: Vec<u32> = rows.map_while(Token::as_i64).map(|v| v as u32).collect();
            ensure!(!rows.is_empty(), "[drop prob] has no {group}");
            Ok(rows.as_chunks().0.to_vec())
        };
        Ok(Self {
            chances: [chances("default")?, chances("event")?],
            difficulty_chance: list("dungeon difficulty drop bonusrate")?,
            rarity: list("basis of rarity dicision")?.iter().map(|&v| v as u32).collect(),
            party_gold: list("party member drop bonusrate")?,
            difficulty_gold: list("dungeon difficulty gold drop bonusrate")?,
            prices: table("gold card cost table", 2)?.iter().map(|r| (r[0], r[1].into())).collect(),
            reach: table("item drop ref table", 3)?.iter().map(|r| (r[0], [r[1], r[2]])).collect(),
        })
    }

    pub fn price(&self, level: u32) -> i64 {
        self.prices.range(..=level).next_back().map_or(100, |(_, price)| *price)
    }

    /// The levels and the rarity of the item under a card, if there is one.
    pub fn roll(&self, paid: bool, level: u32, difficulty: usize, rng: &mut Rng) -> Option<(RangeInclusive<u32>, u32)> {
        let row = self.chances[usize::from(paid)].iter().find(|r| (r[0]..=r[1]).contains(&level))?;
        let chance = row[2] as f32 + pick(&self.difficulty_chance, difficulty);
        let [below, above] = self.reach.get(&level).copied().unwrap_or([6, 1]);
        rng.percent(chance / 100.0)
            .then(|| (level.saturating_sub(below)..=level + above, roll_rarity(&self.rarity, rng)))
    }

    /// Ours: the client has the rates but not the amount, so it is that of five monsters.
    pub fn gold(&self, one: i64, difficulty: usize, party: usize) -> i64 {
        let more = pick(&self.difficulty_gold, difficulty) * pick(&self.party_gold, party - 1);
        (one as f32 * 5.0 * more) as i64
    }
}

fn floats(tokens: &[Token]) -> Vec<f32> {
    tokens.iter().map_while(Token::as_f64).map(|v| v as f32).collect()
}

/// Ours: about thirty even-level kills for level 2, and a little more each level.
pub fn kill_exp(tables: &Tables, level: u32) -> f32 {
    let need = |l: u32| l.checked_sub(1).and_then(|i| tables.exp.get(i as usize)).copied().unwrap_or(0);
    (need(level) - need(level.saturating_sub(1))).max(0) as f32 / (25.0 + 5.0 * level as f32)
}

/// Everything that may be found, by group.
#[derive(Debug, Clone, Default)]
pub struct LootTable(HashMap<Group, Vec<Loot>>);

#[derive(Debug, Clone)]
struct Loot {
    item: i32,
    level: u32,
    rarity: u32,
    weight: u32,
}

/// The chance, next to each other, of things whose files give none. Most that have one say 1000.
const USUAL_RATE: u32 = 1000;

fn group_of(goods: &Goods, path: &str) -> Option<(Group, u32)> {
    match goods {
        Goods::Equipment(e) => {
            let slots = ["weapon", "coat", "pants", "shoulder", "waist", "shoes", "amulet", "wrist", "ring"];
            let group = if e.slot.starts_with("artifact") { Group::Artifact } else { Group::Equipment };
            let wanted = group == Group::Artifact || slots.contains(&e.slot.as_str());
            (wanted && e.creation_rate > 0).then_some((group, e.creation_rate))
        }
        Goods::Stackable(s) => match s.kind.as_str() {
            "recipe" => Some((Group::Recipe, s.creation_rate.filter(|r| *r > 0)?)),
            // Things from the cash shop and from events have no price.
            "waste" | "throw" if s.price > 0 && !path.contains("cash") && !path.contains("extention") => {
                let rate = s.creation_rate.unwrap_or(USUAL_RATE);
                (rate > 0).then_some((Group::Consumable, rate))
            }
            _ => None,
        },
    }
}

impl LootTable {
    /// Reads every item, which takes a while.
    pub fn load(content: &Content) -> Result<Self> {
        let list = GoodsList::load(content)?;
        let mut all: HashMap<Group, Vec<Loot>> = HashMap::new();
        let wanted = list.equipment.iter().filter(|(_, path)| !path.contains("avatar"));
        for (&item, path) in wanted.chain(&list.stackables) {
            let Ok(goods) = list.read(content, item) else { continue };
            // Never translated, so never meant to be found in this version.
            if goods.name().contains(|c: char| ('가'..='힣').contains(&c)) {
                continue;
            }
            if let Some((group, weight)) = group_of(&goods, path) {
                let level = if group == Group::Equipment { goods.min_level() } else { goods.grade() };
                all.entry(group).or_default().push(Loot { item, level, rarity: goods.rarity(), weight });
            }
        }
        Ok(Self(all))
    }

    pub fn len(&self) -> usize {
        self.0.values().map(Vec::len).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Something of this rarity for one of these levels; nothing if there is no such item.
    pub fn pick(&self, group: Group, levels: RangeInclusive<u32>, rarity: u32, rng: &mut Rng) -> Option<i32> {
        let near = |l: &&Loot| l.rarity == rarity && levels.contains(&l.level);
        let all = self.0.get(&group)?;
        let total: u32 = all.iter().filter(near).map(|l| l.weight).sum();
        let mut roll = rng.below(total.max(1));
        all.iter().filter(near).find_map(|l| {
            let found = roll < l.weight;
            roll = roll.saturating_sub(l.weight);
            found.then_some(l.item)
        })
    }
}
