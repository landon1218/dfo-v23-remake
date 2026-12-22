//! Items: wearing, moving, using, buying, selling, repairing, wearing out and dropping them.

use super::{BOSS, Conn, Game, Where};
use crate::db::Save;
use anyhow::{Context, Result, bail, ensure};
use dfo_data::{Effect, Equipment, Goods, Monster, Tab};
use dfo_protocol::{
    Item, Loot, NX_SAFE_UPGRADE, NX_SKILL_RESET, NX_TOKEN_10, NX_TOKEN_30, NxPurchase, Repair, SAFES, STORAGE,
    ToClient, nx_item_price, nx_virtual_price, places,
};
use dfo_sim::{Event, State, TICKS_PER_SECOND};
use std::sync::Arc;

/// The shop of whoever comes after a boss.
const DUNGEON_SHOP: i32 = 1000;
const NO_SHOP: &str = "There is no such shop here.";
const GUNNERS: [i32; 2] = [2, 5];
/// Ours: everyone has at least this many tokens each day.
const DAILY_TOKENS: u32 = 5;

/// What a kind of monster leaves behind besides the usual. Chances are out of 10000.
#[derive(Debug, Default)]
pub(super) struct Spoils {
    own: Vec<(i32, i32)>,
    champion: Vec<(i32, i32)>,
    /// By difficulty.
    lone: Vec<(i32, [i32; 4])>,
}

/// What has to cool down before it can be used again: a group of items, or one of no group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Cooling {
    Group(i32),
    Item(i32),
}

fn counted(name: &str, count: u32) -> String {
    if count == 1 { name.to_owned() } else { format!("{count} {name}") }
}

/// Days change at midnight of universal time.
pub(super) fn today() -> u64 {
    std::time::UNIX_EPOCH.elapsed().map_or(0, |t| t.as_secs() / 86_400)
}

pub(super) fn daily_tokens(save: &mut Save) {
    let day = today();
    if save.token_day != day {
        (save.token_day, save.tokens) = (day, save.tokens.max(DAILY_TOKENS));
    }
}

impl Game {
    // ---- the bag ----

    /// Put something into the bag, or let it wait for room.
    pub(super) fn give(&mut self, conn: Conn, item: Item) -> Result<()> {
        let store = self.store.clone();
        self.playing_mut(conn)?.save.bag.add(&store, item)
    }

    /// How much of this they carry; item 0 is gold.
    pub(super) fn have(&self, conn: Conn, item: i32) -> u32 {
        let Ok(play) = self.playing(conn) else { return 0 };
        if item == 0 { play.save.gold.clamp(0, u32::MAX.into()) as u32 } else { play.save.bag.count(item) }
    }

    pub(super) fn earn(&mut self, conn: Conn, gold: i64) {
        let Ok(level) = self.playing(conn).map(|p| p.level) else { return };
        let most = self.prices.gold_limit(level);
        if let Ok(play) = self.playing_mut(conn) {
            // Nobody loses what they have because a limit came down.
            play.save.gold = (play.save.gold + gold).min(most.max(play.save.gold));
        }
    }

    /// Carried, and the most before it is too much, in grams.
    pub(super) fn load(&self, conn: Conn) -> Result<[f64; 2]> {
        let play = self.playing(conn)?;
        let worn: f64 = play.save.worn.values().filter_map(|i| Some(self.store.get(i.index).ok()?.weight())).sum();
        let actor = self.scenes.get(&play.at).and_then(|s| s.room.actors.get(&play.me));
        let most = actor.map_or(f64::INFINITY, |a| a.stats.carries.into());
        Ok([play.save.bag.weight(&self.store) + worn, most])
    }

    /// Whether this can be taken along; the error is for the player.
    pub(super) fn can_carry(&self, conn: Conn, goods: &Goods, index: i32, count: u32) -> Result<()> {
        let room = self.playing(conn)?.save.bag.room(&self.store, index)?;
        ensure!(room >= count, "Your bag is full.");
        let [now, most] = self.load(conn)?;
        let over = now + goods.weight() * f64::from(count) - most;
        ensure!(over <= 0.0, "Your Inventory Weight exceeds the limit by {:.3}kg.", over / 1000.0);
        Ok(())
    }

    /// From the ground. Returns what to tell the player.
    pub(super) fn take_up(&mut self, conn: Conn, what: Loot) -> Result<String> {
        match what {
            Loot::Gold(gold) => {
                let play = self.playing(conn)?;
                ensure!(play.save.gold < self.prices.gold_limit(play.level), "You cannot carry more gold.");
                self.earn(conn, gold);
                Ok(format!("Picked up {gold} gold."))
            }
            Loot::Item(index) => {
                let goods = self.store.get(index)?;
                self.can_carry(conn, &goods, index, 1)?;
                self.give(conn, Item::new(index, 1))?;
                Ok(format!("Picked up {}.", goods.name()))
            }
        }
    }

    pub(super) fn equip(&mut self, conn: Conn, place: u16) -> Result<()> {
        ensure!(!STORAGE.contains(&place), "There is nothing there.");
        let play = self.playing(conn)?;
        let item = *play.save.bag.items.get(&place).context("There is nothing there.")?;
        let (level, job) = (play.level, play.save.job);
        let e = self.store.equipment(item.index)?;
        ensure!(e.min_level <= level, "{} needs level {}.", e.name, e.min_level);
        let suits = Goods::Equipment(e.clone()).suits(&self.class(job)?.job);
        ensure!(suits, "Your class cannot use {}.", e.name);
        let learned = |skill| play.save.skills.get(&skill).is_some_and(|&level| level > 0);
        ensure!(e.required_skill.is_none_or(learned), "You have not learned the skill needed to use {}.", e.name);
        // A creature leaves its egg when one takes it along.
        let hatched = e.becomes.filter(|_| e.slot == "creature" && e.sub_type == 1);
        let item = Item { index: hatched.unwrap_or(item.index), ..item };
        let save = &mut self.playing_mut(conn)?.save;
        save.bag.items.remove(&place);
        if let Some(old) = save.worn.insert(e.slot.clone(), item) {
            save.bag.items.insert(place, old);
        }
        self.refresh(conn, false)
    }

    pub(super) fn unequip(&mut self, conn: Conn, slot: &str) -> Result<()> {
        let save = &self.playing(conn)?.save;
        let item = *save.worn.get(slot).context("Nothing is worn there.")?;
        ensure!(save.bag.room(&self.store, item.index)? > 0, "Your bag is full.");
        self.playing_mut(conn)?.save.worn.remove(slot);
        self.give(conn, item)?;
        self.refresh(conn, false)
    }

    pub(super) fn shift(&mut self, conn: Conn, from: u16, to: u16, count: u32) -> Result<()> {
        if STORAGE.contains(&from) || STORAGE.contains(&to) {
            let size = self.safe(conn)?;
            let item = *self.playing(conn)?.save.bag.items.get(&from).context("There is nothing there.")?;
            ensure!(!STORAGE.contains(&to) || to < STORAGE.start + size, "It cannot lie there.");
            if !STORAGE.contains(&from) {
                self.safe_holds(conn, item.index, count)?;
            } else if !STORAGE.contains(&to) {
                let [now, most] = self.load(conn)?;
                let over = now + self.store.get(item.index)?.weight() * f64::from(count) - most;
                ensure!(over <= 0.0, "Your Inventory Weight exceeds the limit by {:.3}kg.", over / 1000.0);
            }
        }
        let store = self.store.clone();
        self.playing_mut(conn)?.save.bag.shift(&store, from, to, count)?;
        self.send_sheet(conn);
        Ok(())
    }

    pub(super) fn sort(&mut self, conn: Conn, first: u16) -> Result<()> {
        if STORAGE.contains(&first) {
            self.safe(conn)?;
        }
        let store = self.store.clone();
        self.playing_mut(conn)?.save.bag.sort(&store, first)?;
        self.send_sheet(conn);
        Ok(())
    }

    pub(super) fn discard(&mut self, conn: Conn, place: u16, count: u32) -> Result<()> {
        ensure!(!STORAGE.contains(&place), "The storage is closed.");
        let gone = self.playing_mut(conn)?.save.bag.take(place, count)?;
        self.notice(conn, format!("Threw away {}.", counted(&self.store.name(gone.index), gone.count)));
        self.send_sheet(conn);
        Ok(())
    }

    // ---- using things ----

    pub(super) fn use_item(&mut self, conn: Conn, place: u16) -> Result<()> {
        ensure!(!STORAGE.contains(&place), "There is nothing there.");
        let play = self.playing(conn)?;
        let index = play.save.bag.items.get(&place).context("There is nothing there.")?.index;
        let (level, at, me, job) = (play.level, play.at, play.me, play.save.job);
        let goods = self.store.get(index)?;
        let Goods::Stackable(item) = &goods else { return self.equip(conn, place) };
        ensure!(!item.effects.is_empty(), "This item is not consumable; you cannot use this item.");
        ensure!(item.min_level <= level, "{} needs level {}.", item.name, item.min_level);
        ensure!(goods.suits(&self.class(job)?.job), "Your class cannot use {}.", item.name);
        let fights = item.effects.iter().any(|(e, _)| matches!(e, Effect::Throw { .. } | Effect::Summon { .. }));
        ensure!(!fights || matches!(at, Where::Run(..)), "That only works in a dungeon.");
        for &(other, count) in &item.consumes {
            let have = self.playing(conn)?.save.bag.count(other);
            ensure!(have >= count, "You do not have enough {}s; you cannot use this item.", self.store.name(other));
        }
        let key = if item.cooldown_group > 0 { Cooling::Group(item.cooldown_group) } else { Cooling::Item(index) };
        let now = self.tick;
        let play = self.playing_mut(conn)?;
        play.cooling.retain(|(_, until)| *until > now);
        // Its button shows why, so neither of these needs words.
        if play.cooling.iter().any(|(k, _)| *k == key) {
            return Ok(());
        }
        let scene = self.scenes.get_mut(&at).context("You are not in the game.")?;
        if !scene.room.use_item(me, &item.effects) {
            return Ok(());
        }
        let play = self.playing_mut(conn)?;
        if !item.kind.starts_with("unlimited") {
            play.save.bag.take(place, 1)?;
        }
        for &(other, count) in &item.consumes {
            play.save.bag.spend(other, count);
        }
        let ticks = (item.cooldown_ms / 1000.0 * TICKS_PER_SECOND as f32) as u64;
        play.cooling.push((key, now + ticks));
        self.send(conn, &ToClient::Used { item: index, ms: item.cooldown_ms });
        self.send_sheet(conn);
        Ok(())
    }

    pub(super) fn revive(&mut self, conn: Conn) -> Result<()> {
        if self.actor(conn).context("You are not in the game.")?.alive() {
            bail!("You are not down.");
        }
        let play = self.playing_mut(conn)?;
        ensure!(play.save.tokens > 0, "No more Tokens are available.");
        play.save.tokens -= 1;
        let (at, me, text) = (play.at, play.me, format!("{} has used a Token.", play.save.name));
        if let Where::Run(run, _) = at
            && let Some(run) = self.runs.get_mut(&run)
        {
            run.gains(me).tokens += 1;
        }
        if let Some(scene) = self.scenes.get_mut(&at) {
            scene.room.revive(me, 1.0);
        }
        self.broadcast(at, &ToClient::Notice { text });
        self.send_sheet(conn);
        Ok(())
    }

    // ---- shops ----

    fn at_shop(&self, conn: Conn, shop: i32) -> Result<()> {
        let at = self.playing(conn)?.at;
        let open = match at {
            Where::Run(run, _) => shop == DUNGEON_SHOP && self.runs.get(&run).is_some_and(|r| r.cleared),
            Where::Town(..) => {
                let npcs = self.scenes.get(&at).map_or(&[][..], |s| s.map.npcs.as_slice());
                npcs.iter().filter_map(|(npc, ..)| self.keepers.get(npc)).any(|shops| shops.contains(&shop))
            }
        };
        ensure!(open, NO_SHOP);
        Ok(())
    }

    /// Any shop will do to sell and repair. Returns whether it is the one in dungeons.
    fn at_any_shop(&self, conn: Conn) -> Result<bool> {
        let dungeon = matches!(self.playing(conn)?.at, Where::Run(..));
        ensure!(self.shops.keys().any(|shop| self.at_shop(conn, *shop).is_ok()), NO_SHOP);
        Ok(dungeon)
    }

    pub(super) fn buy(&mut self, conn: Conn, shop: i32, shelf: u16, count: u32) -> Result<()> {
        self.at_shop(conn, shop)?;
        let sold = self.shops.get(&shop).and_then(|s| *s.shelf.get(usize::from(shelf))?);
        let index = sold.context("There is nothing on that shelf.")?;
        let goods = self.store.get(index)?;
        ensure!((1..=goods.stack_limit().min(1000)).contains(&count), "You cannot buy that many at once.");
        let many = i64::from(count);
        let price = goods.price() * many;
        let costs = price > 0 || goods.medals() > 0 || !goods.needs().is_empty();
        ensure!(costs, "{} is not for sale.", goods.name());
        self.can_carry(conn, &goods, index, count)?;
        let save = &self.playing(conn)?.save;
        ensure!(save.gold >= price, "You need {} more Gold.", price - save.gold);
        ensure!(i64::from(save.medals) >= i64::from(goods.medals()) * many, "You do not have enough Victory Points.");
        for &(other, each) in goods.needs() {
            let missing = i64::from(each) * many - i64::from(save.bag.count(other));
            ensure!(missing <= 0, "You need {} more.", counted(&self.store.name(other), missing.max(0) as u32));
        }
        let save = &mut self.playing_mut(conn)?.save;
        save.gold -= price;
        save.medals -= goods.medals() * count;
        for &(other, each) in goods.needs() {
            save.bag.spend(other, each * count);
        }
        self.give(conn, Item::new(index, count))?;
        self.notice(conn, format!("Bought {} for {price} gold.", counted(goods.name(), count)));
        self.send_sheet(conn);
        Ok(())
    }

    pub(super) fn buy_nx(&mut self, conn: Conn, orders: Vec<NxPurchase>) -> Result<()> {
        ensure!(!orders.is_empty() && orders.len() <= 20, "Select between 1 and 20 items to purchase.");
        let mut total_cost: u32 = 0;
        let mut safe_upgrades: usize = 0;
        let mut skill_resets: u32 = 0;
        let mut needed_slots: [u32; 6] = [0; 6];
        let tab_idx = |t: Tab| match t {
            Tab::Equipment => 0,
            Tab::Use => 1,
            Tab::Material => 2,
            Tab::Quest => 3,
            Tab::Avatar => 4,
            Tab::Creature => 5,
        };
        let mut validated: Vec<(NxPurchase, Option<Goods>)> = Vec::with_capacity(orders.len());
        let save_snap = self.playing(conn)?.save.clone();
        for order in orders {
            ensure!((1..=99).contains(&order.count), "Invalid quantity.");
            if let Some(unit) = nx_virtual_price(order.item) {
                if order.item == NX_SKILL_RESET {
                    ensure!(order.count == 1 && skill_resets == 0, "Only one Skill Reset can be used per checkout.");
                    skill_resets += 1;
                } else if order.item == NX_SAFE_UPGRADE {
                    safe_upgrades += order.count as usize;
                    ensure!(
                        usize::from(save_snap.safe) + safe_upgrades < SAFES.len(),
                        "Your safe is already at maximum size."
                    );
                }
                total_cost = total_cost.checked_add(unit * order.count).context("Total NX overflow.")?;
                validated.push((order, None));
            } else {
                let goods = self.store.get(order.item)?;
                let tab = goods.tab();
                let eligible = matches!(tab, Tab::Avatar | Tab::Creature)
                    || matches!(&goods, Goods::Stackable(s) if !s.effects.is_empty());
                ensure!(eligible, "{} is not available in the NX Item Shop.", goods.name());
                let count = if matches!(goods, Goods::Equipment(_)) { 1 } else { order.count };
                ensure!(count <= goods.stack_limit().min(99), "You cannot buy that many at once.");
                let idx = tab_idx(tab);
                needed_slots[idx] += if matches!(goods, Goods::Equipment(_)) { 1 } else { 1 };
                let room = save_snap.bag.room(&self.store, order.item)?;
                ensure!(room >= needed_slots[idx], "Not enough free slots in your inventory.");
                let unit = nx_item_price(tab, goods.rarity());
                total_cost = total_cost.checked_add(unit * count).context("Total NX overflow.")?;
                validated.push((NxPurchase { item: order.item, count }, Some(goods)));
            }
        }
        ensure!(save_snap.nx >= total_cost, "You need {} more NX.", total_cost - save_snap.nx);
        if skill_resets > 0 {
            // Reset skills first so if there is nothing to reset, no NX is deducted.
            self.reset_skills(conn)?;
        }
        self.playing_mut(conn)?.save.nx -= total_cost;
        let mut bought_count: u32 = 0;
        for (order, goods) in validated {
            bought_count += order.count;
            match order.item {
                NX_TOKEN_10 => self.playing_mut(conn)?.save.tokens += 10 * order.count,
                NX_TOKEN_30 => self.playing_mut(conn)?.save.tokens += 30 * order.count,
                NX_SKILL_RESET => {}
                NX_SAFE_UPGRADE => {
                    let save = &mut self.playing_mut(conn)?.save;
                    save.safe = (usize::from(save.safe) + order.count as usize).min(SAFES.len() - 1) as u8;
                }
                _ => {
                    if goods.is_some() {
                        self.give(conn, Item::new(order.item, order.count))?;
                    }
                }
            }
        }
        if let Ok(play) = self.playing(conn) {
            self.store(play);
        }
        self.notice(conn, format!("NX Shop: Purchased {bought_count} item(s) for {total_cost} NX!"));
        self.send_sheet(conn);
        Ok(())
    }

    pub(super) fn sell(&mut self, conn: Conn, place: u16, count: u32) -> Result<()> {
        let dungeon = self.at_any_shop(conn)?;
        ensure!(!STORAGE.contains(&place), "There is nothing there.");
        let item = *self.playing(conn)?.save.bag.items.get(&place).context("There is nothing there.")?;
        let goods = self.store.get(item.index)?;
        let quest = places(Tab::Quest).contains(&place);
        ensure!(goods.value() > 0 && !quest, "{} cannot be sold.", goods.name());
        self.playing_mut(conn)?.save.bag.take(place, count)?;
        let gold = self.prices.offer(&goods, item.wear, dungeon) * i64::from(count);
        self.earn(conn, gold);
        self.notice(conn, format!("Sold {} for {gold} gold.", counted(goods.name(), count)));
        self.send_sheet(conn);
        Ok(())
    }

    pub(super) fn repair(&mut self, conn: Conn, what: &Repair) -> Result<()> {
        self.at_any_shop(conn)?;
        let save = &mut self.playing_mut(conn)?.save;
        let mut worn: Vec<&mut Item> = match what {
            Repair::Bag(place) => save.bag.items.get_mut(place).into_iter().collect(),
            Repair::Worn(slot) => save.worn.get_mut(slot).into_iter().collect(),
            Repair::All => save.worn.values_mut().collect(),
        };
        worn.retain(|i| i.wear > 0);
        ensure!(!worn.is_empty(), "There are no items available for repair.");
        // Work on copies until it is paid for.
        let before: Vec<Item> = worn.iter().map(|i| **i).collect();
        let mut price = 0;
        for item in &before {
            price += self.prices.mend(&self.store.get(item.index)?, item.wear, item.upgrade);
        }
        let save = &mut self.playing_mut(conn)?.save;
        ensure!(save.gold >= price, "You need {} more Gold.", price - save.gold);
        save.gold -= price;
        match what {
            Repair::Bag(place) => save.bag.items.get_mut(place).into_iter().for_each(|i| i.wear = 0),
            Repair::Worn(slot) => save.worn.get_mut(slot).into_iter().for_each(|i| i.wear = 0),
            Repair::All => save.worn.values_mut().for_each(|i| i.wear = 0),
        }
        self.notice(conn, format!("Repaired for {price} gold."));
        self.refresh(conn, false)
    }

    // ---- wearing out ----

    /// Blows wear down the weapon of whoever strikes and the armour of whoever is struck.
    pub(super) fn wear_down(&mut self, at: Where, events: &[Event]) {
        let Some(scene) = self.scenes.get(&at) else { return };
        let mut blows: Vec<(Conn, bool, f32)> = Vec::new();
        for event in events {
            let Event::Hit { by, to, .. } = event else { continue };
            if let Some(conn) = scene.players.get(by) {
                let skill = matches!(scene.room.actors.get(by).map(|a| a.state), Some(State::Skill(..)));
                blows.push((*conn, true, if skill { self.prices.skill_wear } else { 1.0 }));
            }
            blows.extend(scene.players.get(to).map(|conn| (*conn, false, 1.0)));
        }
        for (conn, weapon, share) in blows {
            let Ok(play) = self.playing(conn) else { continue };
            let gun = GUNNERS.contains(&play.save.job);
            let kind = if !weapon { 1 } else { usize::from(gun) * 2 };
            let stats = self.actor(conn).map(|a| if weapon { a.stats.weapon_care } else { a.stats.armor_care });
            let care = 1.0 - stats.unwrap_or(0.0) / 100.0;
            if !self.rng.percent(self.prices.wear[kind] * share * care / 10.0) {
                continue;
            }
            let Ok(play) = self.playing(conn) else { continue };
            let wears = |(slot, item): (&String, &Item)| {
                let e = self.store.equipment(item.index).ok()?;
                let hit = (slot == "weapon") == weapon && item.wear < e.durability;
                hit.then(|| (slot.clone(), item.wear + 1 == e.durability, e.name.clone()))
            };
            let mut can: Vec<_> = play.save.worn.iter().filter_map(wears).collect();
            if can.is_empty() {
                continue;
            }
            let (slot, breaks, name) = can.swap_remove(self.rng.below(can.len() as u32) as usize);
            if let Ok(play) = self.playing_mut(conn) {
                play.save.worn.entry(slot).and_modify(|i| i.wear += 1);
            }
            if breaks {
                self.notice(conn, format!("{name} is worn out and of no use until it is repaired."));
                let _ = self.refresh(conn, false);
            } else {
                self.send_sheet(conn);
            }
        }
    }

    /// What is worn and not worn out.
    pub(super) fn sound_gear(&self, save: &Save) -> Result<Vec<Equipment>> {
        let mut sound = Vec::new();
        for item in save.worn.values() {
            let e = self.store.equipment(item.index)?;
            if e.durability == 0 || item.wear < e.durability {
                let mut piece = (*e).clone();
                self.upgrades.apply(&mut piece, item.upgrade);
                sound.push(piece);
            }
        }
        Ok(sound)
    }

    // ---- what falls to the ground ----

    fn spoils(&mut self, monster: i32) -> Arc<Spoils> {
        if let Some(known) = self.spoils.get(&monster) {
            return known.clone();
        }
        let file = self.library.monsters.get(&monster);
        let read = file.and_then(|f| Monster::load(&self.library.content, f).ok());
        let spoils = read.map(|m| Spoils { own: m.drops, champion: m.champion_drops, lone: m.lone_drops });
        let spoils = Arc::new(spoils.unwrap_or_default());
        self.spoils.insert(monster, spoils.clone());
        spoils
    }

    /// `monster` is its number, or `None` for a crate.
    pub(super) fn leave_loot(&mut self, at: Where, pos: [f32; 2], monster: Option<i32>, level: u32, rank: usize) {
        let Where::Run(run, _) = at else { return };
        let Some(difficulty) = self.runs.get(&run).map(|r| usize::from(r.difficulty)) else { return };
        let party = self.scenes.get(&at).map_or(1, |s| s.players.len());
        let table = if monster.is_some() { &self.rules.kills } else { &self.rules.crates };
        let (gold, items) = table.roll(level, rank, difficulty, party, &mut self.rng);
        let mut fallen = Vec::new();
        if gold {
            fallen.push(Loot::Gold(self.rules.gold(level, &mut self.rng)));
        }
        if let Ok(loot) = self.loot.read() {
            let rng = &mut self.rng;
            let found = items.into_iter().filter_map(|(group, levels, rarity)| loot.pick(group, levels, rarity, rng));
            fallen.extend(found.map(Loot::Item));
        }
        if let Some(monster) = monster {
            let spoils = self.spoils(monster);
            let champion = spoils.champion.iter().filter(|_| (1..BOSS).contains(&rank));
            let lone = spoils.lone.iter().map(|(item, chances)| (*item, chances[difficulty.min(3)]));
            for (item, chance) in spoils.own.iter().chain(champion).copied().chain(lone) {
                if self.rng.percent(chance as f32 / 100.0) && self.store.get(item).is_ok() {
                    fallen.push(Loot::Item(item));
                }
            }
        }
        for (i, what) in fallen.into_iter().enumerate() {
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            self.drop(at, [pos[0] + side * 20.0 * i.div_ceil(2) as f32, pos[1]], what, None);
        }
    }
}
