//! Items that lie in stacks, and where things are bought.

use crate::{Content, Element, Goods, List, Service, equipment::image, name, service, tag_name};
use anyhow::{Context, Result};
use dfo_formats::{Script, Token};

/// What happens when an item is used.
#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    /// Health, or mana, over some time.
    Recover { mana: bool, percent: bool, amount: f32, ms: f32 },
    /// Ends a status effect up to this level. Without a name it ends all of them, and level -1 is any.
    Cure { status: Option<String>, level: i32 },
    /// Chance, level, time and strengths, as attacks have them.
    Afflict { status: String, numbers: Vec<f32> },
    /// Stat, whether the number is a percentage, and the number. So many of the same can work at once.
    Change { changes: Vec<(String, bool, f32)>, ms: f32, most: u8 },
    /// So much of all health comes back or is lost.
    Gamble { percent: f32 },
    /// The weapon gets one of the four elements.
    Enchant { ms: f32 },
    /// Throws back every enemy around, or only those in the air.
    Blast { radius: f32, damage: f32, element: Element, flying: bool },
    SuperArmor { ms: f32 },
    Unbreakable { ms: f32 },
    /// Enemies do not see it.
    Hide { ms: f32 },
    /// Level -1 is the user's own.
    Summon { index: i32, level: i32, ms: f32, count: u32 },
    /// The same for a player character that the computer plays.
    Companion { index: i32, level: i32, ms: f32, count: u32 },
    /// A thrown object, the particle that says how it flies, and which of the throwing motions.
    /// Without a particle file it is laid down.
    Throw { object: i32, particle: String, motion: u8 },
}

#[derive(Debug, Clone, Default)]
pub struct Stackable {
    pub name: String,
    /// `waste`, `throw`, `material`, `quest`, `recipe` and so on.
    pub kind: String,
    pub grade: u32,
    pub rarity: u32,
    pub jobs: Vec<String>,
    pub min_level: u32,
    pub price: i64,
    pub value: i64,
    pub weight: f64,
    pub stack_limit: u32,
    /// Relative chance to appear as loot. Only some kinds have one.
    pub creation_rate: Option<u32>,
    pub icon: Option<(String, u32)>,
    pub field_image: Option<(String, u32)>,
    pub explain: String,
    pub flavor: String,
    pub move_wav: Option<String>,
    pub use_wav: Option<String>,
    pub cooldown_ms: f32,
    /// Items of one group wait together; group 0 is none.
    pub cooldown_group: i32,
    /// Each with whether the whole party gets it.
    pub effects: Vec<(Effect, bool)>,
    /// Other items that go with it, and how many.
    pub consumes: Vec<(i32, u32)>,
    /// What shops want for it besides gold.
    pub needs: Vec<(i32, u32)>,
    pub medals: u32,
    /// `free`, `trade`, `trade delete` or `sealing`.
    pub attach: String,
    /// What it does besides, and for how many days one can keep it, 0 being for good.
    pub service: Option<Service>,
    pub days: u32,
}

/// Item and count after item and count.
pub(crate) fn counted(tokens: &[Token]) -> Vec<(i32, u32)> {
    let numbers: Vec<i64> = tokens.iter().map_while(Token::as_i64).collect();
    numbers.as_chunks::<2>().0.iter().map(|[item, n]| (*item as i32, (*n).max(0) as u32)).collect()
}

impl Stackable {
    pub fn load(content: &Content, index: i32, file: &str) -> Result<Self> {
        let s = content.script(file)?;
        let int = |tag: &str| s.i64(tag).unwrap_or(0);
        let kind = s.get("stackable type").unwrap_or_default();
        let price = int("price");
        Ok(Self {
            name: content.tag_text(&s, "name"),
            kind: tag_name(&s, "stackable type").unwrap_or_default(),
            grade: int("grade").max(0) as u32,
            rarity: int("rarity").max(0) as u32,
            jobs: s.block("usable job").unwrap_or_default().iter().filter_map(name).collect(),
            min_level: int("minimum level").max(0) as u32,
            price,
            value: s.i64("value").unwrap_or(price),
            weight: s.f64("weight").unwrap_or(0.0),
            stack_limit: s.i64("stack limit").unwrap_or(1000).max(1) as u32,
            creation_rate: s.i64("creation rate").map(|n| n.max(0) as u32),
            icon: image(&s, "icon"),
            field_image: image(&s, "field image"),
            explain: content.tag_text(&s, "explain"),
            flavor: content.tag_text(&s, "flavor text"),
            move_wav: s.str("move wav").map(str::to_owned),
            use_wav: s.str("use wav").map(str::to_owned),
            cooldown_ms: int("cool time").max(0) as f32,
            cooldown_group: int("cooltime group") as i32,
            effects: match file.rsplit('/').next() {
                // The original does these in code; their descriptions say what.
                Some("hands_remy.stk") => vec![(restore(false), false), (restore(true), false)],
                Some("ade_mana.stk") => vec![(restore(true), false)],
                _ => {
                    let coded = service::coded_effects(index);
                    let written = || effects(&s, kind.get(1).and_then(Token::as_i64).unwrap_or(1));
                    if coded.is_empty() { written() } else { coded }
                }
            },
            consumes: counted(s.block("consume item").or_else(|| s.get("consume item")).unwrap_or_default()),
            needs: counted(s.get("need material").unwrap_or_default()),
            medals: int("medal").max(0) as u32,
            attach: tag_name(&s, "attach type").unwrap_or_default(),
            service: Service::read(content, index, &s),
            days: int("usable period").max(0) as u32,
        })
    }
}

/// 30% of all health or mana at once.
fn restore(mana: bool) -> Effect {
    Effect::Recover { mana, percent: true, amount: 30.0, ms: 0.0 }
}

/// Values after a tag, whether or not it has a closing one.
fn values<'a>(s: &'a Script, tag: &str) -> Vec<&'a [Token]> {
    let blocks: Vec<_> = s.blocks(tag).collect();
    if blocks.is_empty() { s.all(tag).collect() } else { blocks }
}

fn effects(s: &Script, weight: i64) -> Vec<(Effect, bool)> {
    let number = |t: Option<&Token>| t.and_then(Token::as_f64).unwrap_or(0.0) as f32;
    let party = |t: &[Token]| t.iter().filter_map(name).any(|w| w == "party");
    let mut out = Vec::new();
    for (tag, mana) in [("hp recovery", false), ("mp recovery", true)] {
        for t in values(s, tag) {
            let (percent, amount, ms) = (t.first().and_then(Token::as_str) == Some("%"), number(t.get(1)), number(t.get(2)));
            out.push((Effect::Recover { mana, percent, amount, ms }, party(t)));
        }
    }
    for tag in ["active status recovery", "except status recovery"] {
        for t in values(s, tag) {
            let status = t.first().and_then(name).filter(|n| n != "all");
            out.push((Effect::Cure { status, level: number(t.get(1)) as i32 }, party(t)));
        }
    }
    for t in values(s, "my status") {
        // Written as chance, time, level and strengths.
        let mut numbers: Vec<f32> = t.iter().skip(1).map_while(Token::as_f64).map(|n| n as f32).collect();
        if numbers.len() > 2 {
            numbers.swap(1, 2);
        }
        out.extend(t.first().and_then(name).map(|status| (Effect::Afflict { status, numbers }, false)));
    }
    let change = |t: &[Token]| match t {
        [how, amount, stat] => Some((name(stat)?, how.as_str()? == "%", amount.as_f64()? as f32)),
        _ => None,
    };
    let changes: Vec<_> = values(s, "stat change").into_iter().flat_map(|t| t.chunks(3)).filter_map(change).collect();
    if !changes.is_empty() {
        let t = s.get("stat change duration").unwrap_or_default();
        out.push((Effect::Change { changes, ms: number(t.first()), most: 1 }, party(t)));
    }
    for t in values(s, "buff") {
        let ms = number(t.get(1));
        match t.first().and_then(name).as_deref() {
            Some("superarmor") => out.push((Effect::SuperArmor { ms }, party(t))),
            Some("unbreakable") => out.push((Effect::Unbreakable { ms }, party(t))),
            _ => {}
        }
    }
    for t in values(s, "summon apc") {
        for t in t.chunks_exact(5) {
            let [index, level, ms, count] = [0, 1, 3, 4].map(|i| number(t.get(i)));
            out.push((Effect::Companion { index: index as i32, level: level as i32, ms, count: count as u32 }, false));
        }
    }
    for t in values(s, "monster summons") {
        for t in t.chunks_exact(5) {
            let [index, level, ms, count] = [0, 1, 3, 4].map(|i| number(t.get(i)));
            out.push((Effect::Summon { index: index as i32, level: level as i32, ms, count: count as u32 }, false));
        }
    }
    if tag_name(s, "stackable type").as_deref() == Some("throw") {
        let object = s.get("int data").and_then(|t| t.first()?.as_i64()).filter(|n| *n > 0);
        let particle = s.get("string data").and_then(|t| t.first()?.as_str());
        if let Some((object, particle)) = object.zip(particle) {
            let particle = dfo_formats::normalize_path(particle);
            out.push((Effect::Throw { object: object as i32, particle, motion: weight.clamp(1, 4) as u8 }, false));
        }
    }
    // Mines and seeds are laid down at one's feet.
    if tag_name(s, "stackable type").as_deref() == Some("set") {
        if let Some(object) = s.get("int data").and_then(|t| t.first()?.as_i64()).filter(|n| *n > 0) {
            out.push((Effect::Throw { object: object as i32, particle: String::new(), motion: 1 }, false));
        }
    }
    out
}

/// The shelves of a shop, seven places wide.
#[derive(Debug, Clone, Default)]
pub struct Shop {
    /// `weapon shop` or `etc shop`.
    pub kind: String,
    pub npc: i32,
    /// `None` leaves a gap.
    pub shelf: Vec<Option<i32>>,
}

impl Shop {
    pub fn load(content: &Content, file: &str) -> Result<Self> {
        let s = content.script(file)?;
        let shelf = s.block("sell item").or_else(|| s.get("sell item")).unwrap_or_default();
        Ok(Self {
            kind: tag_name(&s, "type").unwrap_or_default(),
            npc: s.i64("npc").unwrap_or(0) as i32,
            shelf: shelf.iter().filter_map(Token::as_i64).map(|n| (n >= 0).then_some(n as i32)).collect(),
        })
    }

    /// Shop number to file.
    pub fn list(content: &Content) -> Result<List> {
        content.list("itemshop/itemshop.usa.lst")
    }
}

/// How prices are worked out.
#[derive(Debug, Clone)]
pub struct Prices {
    /// Parts in a thousand of an item's value that shops pay: in town, and in a dungeon.
    pub sell: [i64; 2],
    /// By upgrade level, beginning at 1.
    pub repair: Vec<f64>,
    /// Most gold a character of each level can carry, beginning at level 0.
    pub gold_limit: Vec<i64>,
    /// Parts in a thousand: how often a blow wears down a weapon, armour and a gun.
    pub wear: [f32; 3],
    /// Skills wear things down this much less.
    pub skill_wear: f32,
}

impl Prices {
    pub fn load(content: &Content) -> Result<Self> {
        let table = content.script("equipment/pricetable.tbl")?;
        let rates: Vec<i64> = table.tokens.iter().filter_map(Token::as_i64).take(2).collect();
        let sell = rates.try_into().ok().context("pricetable.tbl begins with the rates")?;
        let parameters = content.script("etc/etcparameter.etc")?;
        let wear = parameters.numbers("durability decrease rate").context("[durability decrease rate]")?;
        let limits = content.script("etc/goldlimitbylevel.etc")?;
        let limits = limits.numbers("gold limit from level").context("[gold limit from level]")?;
        Ok(Self {
            sell,
            repair: content.script("etc/upgrade.etc")?.numbers("repair cost rate by upgrade level").unwrap_or_default(),
            gold_limit: limits.as_chunks::<2>().0.iter().map(|[_, gold]| *gold as i64).collect(),
            wear: std::array::from_fn(|i| wear.get(i).copied().unwrap_or(0.0) as f32),
            skill_wear: parameters.f64("skill durability decrease rate").unwrap_or(1.0) as f32,
        })
    }

    /// What a shop pays for one.
    pub fn sells_for(&self, value: i64, dungeon: bool) -> i64 {
        value * self.sell[usize::from(dungeon)] / 1000
    }

    /// The gold it takes to make `wear` points of durability good again.
    pub fn repair(&self, grade: u32, repair_price: i64, durability: u32, wear: u32, upgrade: u8) -> i64 {
        let full = (i64::from(grade) + 5) * repair_price / 10;
        let rate = usize::from(upgrade).checked_sub(1).and_then(|i| self.repair.get(i)).copied().unwrap_or(1.0);
        (full as f64 * 0.1 / f64::from(durability.max(1)) * f64::from(wear) * rate) as i64
    }

    /// What a shop pays for one of these, which is less the more it is worn down.
    pub fn offer(&self, goods: &Goods, wear: u32, dungeon: bool) -> i64 {
        let whole = self.sells_for(goods.value(), dungeon);
        match goods {
            Goods::Equipment(e) if e.durability > 0 => {
                whole * i64::from(e.durability.saturating_sub(wear)) / i64::from(e.durability)
            }
            _ => whole,
        }
    }

    /// What it costs to make this piece whole again.
    pub fn mend(&self, goods: &Goods, wear: u32, upgrade: u8) -> i64 {
        let Goods::Equipment(e) = goods else { return 0 };
        self.repair(e.grade, e.repair_price, e.durability, wear, upgrade)
    }

    pub fn gold_limit(&self, level: u32) -> i64 {
        self.gold_limit.get(level as usize).or(self.gold_limit.last()).copied().unwrap_or(i64::MAX)
    }
}
