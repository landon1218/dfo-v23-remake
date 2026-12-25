//! What items do besides changing a fighter: recipes, pots, scrolls, contracts and the like, and the
//! people who do such things for one.

use super::{Conn, Game, Play, Where, trade::today};
use anyhow::{Context, Result, bail, ensure};
use dfo_data::{
    CANDLE, CONTRACT_LEVELS, Contract, ContractKind, Draw, Equipment, Goods, Prize, Service, Skill, Stackable, Tab,
};
use dfo_protocol::{Item, ORDINARY, SAFES, STORAGE, ToClient, places};
use std::sync::Arc;

const NOTHING: &str = "There is nothing there.";
const NOBODY: &str = "Nobody here does that.";
/// How far one can go before an owl flies off with the safe, or before a disguise falls off.
const NEAR: f32 = 30.0;
/// What the thirty-day contracts bring on top.
const MORE_TOKENS: u32 = 2;
const MORE_WEIGHT: f64 = 1.5;
const CANDLES_BACK: f32 = 10.0;
/// Ours: the original never says how much it is, only that there is a reward for reaching a level.
const LEVEL_GOLD: i64 = 1000;
/// Ours, as neither is in the client: how long one is weak, and what is left of one's strength.
const WEAK_SECONDS: u64 = 180;
const WEAK_SHARE: f64 = 0.7;
/// Each room entered takes one, in worlds where days are limited.
pub(super) const FATIGUE: u32 = 156;
const RESET_HOUR: u64 = 6;

/// Where a thing comes from decides how good it can be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Source {
    /// Bought or given: just as it is written.
    Plain,
    Found,
    Pot,
    Made,
}

pub(super) fn now() -> u64 {
    std::time::UNIX_EPOCH.elapsed().map_or(0, |t| t.as_secs())
}

/// The day by which fatigue counts, which begins in the morning.
fn worn_day() -> u64 {
    (now().saturating_sub(RESET_HOUR * 3600)) / 86_400
}

impl Play {
    pub(super) fn has(&self, kind: ContractKind) -> bool {
        self.contracts.get(&kind).is_some_and(|until| *until > now())
    }

    /// By how much a contract raises the level that counts for something.
    pub(super) fn beyond(&self, kind: Option<ContractKind>) -> u32 {
        if kind.is_some_and(|k| self.has(k)) { CONTRACT_LEVELS } else { 0 }
    }

    pub(super) fn more_weight(&self) -> f64 {
        if self.has(ContractKind::Perks) { MORE_WEIGHT } else { 1.0 }
    }

    pub(super) fn more_tokens(&self) -> u32 {
        if self.has(ContractKind::Perks) { MORE_TOKENS } else { 0 }
    }

    /// How many places the safe has.
    pub(super) fn safe_size(&self) -> u16 {
        let step = SAFES[usize::from(self.save.safe).min(SAFES.len() - 1)].0;
        step.max(self.save.safe_places)
    }

    pub(super) fn weak_ms(&self) -> f32 {
        self.save.weak_until.saturating_sub(now()) as f32 * 1000.0
    }

    pub(super) fn tired(&self) -> u32 {
        if self.save.tired_day == worn_day() { self.save.tired } else { 0 }
    }
}

impl Game {
    /// A thing as it comes into the world.
    pub(super) fn fresh(&mut self, index: i32, count: u32, source: Source) -> Item {
        let mut item = Item::new(index, count);
        let Ok(goods) = self.store.get(index) else { return item };
        match &goods {
            Goods::Stackable(s) if s.days > 0 => item.until = (now() + u64::from(s.days) * 86_400) as u32,
            Goods::Equipment(e) if matches!(goods.tab(), Tab::Equipment) && source != Source::Plain => {
                if e.slot != "title name" {
                    item.quality = self.rng.below(101) as u8;
                }
                if source == Source::Found {
                    item.ability = self.amplify.find(e, |limit| self.rng.below(limit));
                } else if self.upgrades.next(e, 0).is_some() {
                    item.upgrade = self.lucky.roll(source == Source::Pot, |limit| self.rng.below(limit));
                }
            }
            _ => {}
        }
        item
    }

    /// Something to be used, with what lies there.
    fn tool(&self, conn: Conn, place: u16) -> Result<(Item, Arc<Stackable>)> {
        ensure!(!STORAGE.contains(&place), NOTHING);
        let play = self.playing(conn)?;
        let item = *play.save.bag.items.get(&place).context(NOTHING)?;
        let Goods::Stackable(s) = self.store.get(item.index)? else { bail!("That cannot be used like this.") };
        ensure!(s.min_level <= play.level, "{} needs level {}.", s.name, s.min_level);
        Ok((item, s))
    }

    fn use_up(&mut self, conn: Conn, place: u16, kind: &str) -> Result<()> {
        if !kind.starts_with("unlimited") {
            self.playing_mut(conn)?.save.bag.take(place, 1)?;
        }
        Ok(())
    }

    /// Whether everything that may come out of it finds room.
    fn has_room(&self, conn: Conn, draws: &[Draw]) -> Result<()> {
        let bag = &self.playing(conn)?.save.bag;
        for draw in draws {
            let mut tabs: Vec<Tab> = Vec::new();
            for prize in &draw.rows {
                let Ok(goods) = self.store.get(prize.item) else { continue };
                if !tabs.contains(&goods.tab()) {
                    tabs.push(goods.tab());
                }
            }
            for tab in tabs {
                let free = places(tab).filter(|p| !bag.items.contains_key(p)).count();
                ensure!(free >= draw.times as usize, "Your bag is full.");
            }
        }
        Ok(())
    }

    /// Use an item that does something of its own.
    pub(super) fn serve(&mut self, conn: Conn, place: u16) -> Result<()> {
        let (item, s) = self.tool(conn, place)?;
        let service = s.service.clone().context("This item is not consumable; you cannot use this item.")?;
        let town = matches!(self.playing(conn)?.at, Where::Town(..));
        match service {
            Service::Open { draws, pot } => return self.open_box(conn, place, item.index, &draws, pot),
            Service::Craft { .. } => return self.craft(conn, place, 1),
            Service::Compose => bail!("Choose two pieces of clothing to put into it."),
            Service::Shout => bail!("Write what you want to say."),
            ref other if other.wants_target() => bail!("Choose what to use it on."),
            Service::ForgetSkills => self.reset_skills(conn)?,
            Service::SkillPoints(points) => {
                self.playing_mut(conn)?.save.skill_points += points;
                self.notice(conn, format!("You received {points} skill points."));
            }
            Service::Experience(exp) => self.gain_exp(conn, exp),
            Service::Grow { stats, amount } => {
                let grown = &mut self.playing_mut(conn)?.save.grown;
                stats.iter().for_each(|stat| *grown.entry((*stat).to_owned()).or_default() += f64::from(amount));
                self.refresh(conn, false)?;
            }
            Service::Safe { least, more } => {
                let play = self.playing_mut(conn)?;
                let (size, most) = (play.safe_size(), SAFES[SAFES.len() - 1].0);
                let new = (size + more).max(least).min(most);
                ensure!(new > size, "Your safe is larger than that already.");
                play.save.safe_places = new;
                self.notice(conn, format!("Your safe has {new} places now."));
            }
            Service::Owl => {
                let spot = self.actor(conn).map(|a| [a.pos[0], a.pos[1]]).context("You are not in the game.")?;
                let play = self.playing_mut(conn)?;
                play.owl = Some((play.at, spot));
                self.send(conn, &ToClient::SafeHere);
            }
            Service::Token => self.playing_mut(conn)?.save.tokens += 1,
            Service::Contract(contract) => self.sign(conn, &contract, &s.name)?,
            Service::Money(nx) => self.award_nx(conn, nx, &s.name),
            Service::Learning { ms, .. } => {
                let save = &mut self.playing_mut(conn)?.save;
                ensure!(save.learning_until <= now(), "You learn faster already.");
                save.learning_until = now() + (ms / 1000.0) as u64;
            }
            Service::Fatigue(points) => {
                ensure!(self.fatigue, "Nobody gets tired in this world; you do not need this item.");
                let play = self.playing_mut(conn)?;
                (play.save.tired, play.save.tired_day) = (play.tired().saturating_sub(points), worn_day());
            }
            Service::Fireworks { ani, sound } => {
                ensure!(town, "That only works in town.");
                let pos = self.actor(conn).map(|a| a.pos).context("You are not in the game.")?;
                self.broadcast(self.playing(conn)?.at, &ToClient::Fireworks { pos, ani, sound });
            }
            Service::Disguise { npc, ms } => {
                ensure!(town, "That only works in town.");
                let spot = self.actor(conn).map(|a| [a.pos[0], a.pos[1]]).context("You are not in the game.")?;
                self.playing_mut(conn)?.disguise = Some((npc, now() + (ms / 1000.0) as u64, spot));
                self.refresh(conn, false)?;
            }
            _ => bail!("You cannot use this item."),
        }
        self.use_up(conn, place, &s.kind)?;
        self.send(conn, &ToClient::Used { item: item.index, ms: s.cooldown_ms });
        self.send_sheet(conn);
        Ok(())
    }

    // ---- pots, boxes and recipes ----

    fn open_box(&mut self, conn: Conn, place: u16, index: i32, draws: &[Draw], pot: bool) -> Result<()> {
        self.has_room(conn, draws)?;
        self.playing_mut(conn)?.save.bag.take(place, 1)?;
        let mut got = Vec::new();
        for draw in draws {
            let mut rows: Vec<Prize> = draw.rows.iter().filter(|r| self.store.get(r.item).is_ok()).copied().collect();
            for _ in 0..draw.times {
                let mut at = self.rng.below(rows.iter().map(|r| r.weight).sum());
                let hit = rows.iter().position(|r| {
                    let hit = at < r.weight;
                    at = at.saturating_sub(r.weight);
                    hit
                });
                let Some(row) = hit.map(|i| rows.remove(i)) else { break };
                let mut item = self.fresh(row.item, row.count, if pot { Source::Pot } else { Source::Plain });
                if row.days > 0 {
                    item.until = (now() + u64::from(row.days) * 86_400) as u32;
                }
                self.dress(&mut item, row.option);
                got.push(item);
            }
        }
        for item in &got {
            self.give(conn, *item)?;
            if pot {
                self.announce(conn, index, item);
            }
        }
        self.send(conn, &ToClient::Opened { item: index, got });
        self.send_sheet(conn);
        Ok(())
    }

    /// Clothing out of a box has one of its abilities.
    fn dress(&mut self, item: &mut Item, option: Option<u8>) {
        let Ok(e) = self.store.equipment(item.index) else { return };
        if !e.choices.is_empty() {
            let any = self.rng.below(e.choices.len() as u32) as u8;
            item.option = 1 + option.filter(|o| usize::from(*o) < e.choices.len()).unwrap_or(any);
        }
    }

    /// Everybody hears of what is rare.
    fn announce(&self, conn: Conn, pot: i32, item: &Item) {
        let (Ok(goods), Ok(play)) = (self.store.get(item.index), self.playing(conn)) else { return };
        let high = item.upgrade > 0 && item.upgrade >= self.lucky.notice_upgrade;
        if goods.rarity() < self.lucky.notice_rarity && !high {
            return;
        }
        let plus = if item.upgrade > 0 { format!("+{} ", item.upgrade) } else { String::new() };
        let text = format!("{} obtained {plus}{} from {}.", play.save.name, goods.name(), self.store.name(pot));
        self.sessions.keys().for_each(|all| self.notice(*all, text.clone()));
    }

    /// `recipe` is used up only when it is one's own.
    pub(super) fn craft(&mut self, conn: Conn, place: u16, count: u32) -> Result<()> {
        let (item, s) = self.tool(conn, place)?;
        let Some(Service::Craft { needs, makes }) = &s.service else { bail!("That is not a recipe.") };
        ensure!((1..=item.count).contains(&count), "There are not that many.");
        let made = self.make(conn, needs, *makes, count)?;
        self.playing_mut(conn)?.save.bag.take(place, count)?;
        self.send(conn, &ToClient::Opened { item: item.index, got: made });
        self.send_sheet(conn);
        Ok(())
    }

    pub(super) fn produce(&mut self, conn: Conn, recipe: i32, count: u32) -> Result<()> {
        self.served(conn, "productitem", NOBODY)?;
        let sold = self.makers.iter().any(|shop| self.shops.get(shop).is_some_and(|s| s.shelf.contains(&Some(recipe))));
        ensure!(sold, "Nobody here can make that.");
        ensure!((1..=100).contains(&count), "You cannot have that many made at once.");
        let Goods::Stackable(s) = self.store.get(recipe)? else { bail!("That is not a recipe.") };
        let Some(Service::Craft { needs, makes }) = &s.service else { bail!("That is not a recipe.") };
        let made = self.make(conn, needs, *makes, count)?;
        self.send(conn, &ToClient::Opened { item: recipe, got: made });
        self.send_sheet(conn);
        Ok(())
    }

    fn make(&mut self, conn: Conn, needs: &[(i32, u32)], (index, each): (i32, u32), count: u32) -> Result<Vec<Item>> {
        let goods = self.store.get(index)?;
        for &(item, n) in needs {
            let missing = i64::from(n) * i64::from(count) - i64::from(self.have(conn, item));
            let name = if item == 0 { "Gold".to_owned() } else { self.store.name(item) };
            ensure!(missing <= 0, "You need {missing} more {name}.");
        }
        let total = each.max(1).checked_mul(count).context("You cannot make that many at once.")?;
        ensure!(self.playing(conn)?.save.bag.room(&self.store, index)? >= total, "Your bag is full.");
        let save = &mut self.playing_mut(conn)?.save;
        for &(item, n) in needs {
            if item == 0 {
                save.gold -= i64::from(n) * i64::from(count);
            } else {
                save.bag.spend(item, n * count);
            }
        }
        let single = matches!(goods, Goods::Equipment(_));
        let mut made = Vec::new();
        for _ in 0..if single { total } else { 1 } {
            let item = self.fresh(index, if single { 1 } else { total }, Source::Made);
            self.give(conn, item)?;
            made.push(item);
        }
        Ok(made)
    }

    // ---- on other things ----

    pub(super) fn use_on(&mut self, conn: Conn, place: u16, on: u16) -> Result<()> {
        let (tool, s) = self.tool(conn, place)?;
        ensure!(!STORAGE.contains(&on), NOTHING);
        let target = *self.playing(conn)?.save.bag.items.get(&on).context(NOTHING)?;
        let e = self.store.equipment(target.index)?;
        let mut new = target;
        let mut price = 1;
        match s.service.as_ref().context("You cannot use this item.")? {
            Service::Reseal => {
                ensure!(e.attach == "sealing" && target.open, "{} is not an unsealed item.", e.name);
                price = self.reseal.candles(e.grade, e.rarity, target.sealed);
                (new.open, new.sealed) = (false, target.sealed.saturating_add(1));
            }
            Service::Reroll => {
                ensure!(places(Tab::Equipment).contains(&on), "Only equipment items can be placed into it.");
                new.quality = if e.slot == "title name" { ORDINARY } else { self.rng.below(101) as u8 };
            }
            Service::Amplify { ability, again } => {
                ensure!(places(Tab::Equipment).contains(&on) && self.amplify.suits(&e), "{} cannot be amplified.", e.name);
                ensure!(*again || target.ability == 0, "{} has an ability already.", e.name);
                ensure!(!*again || target.ability != 0, "{} has no ability yet.", e.name);
                ensure!(target.ability != *ability, "{} has that ability already.", e.name);
                new.ability = *ability;
            }
            Service::Purify => {
                ensure!(target.ability != 0, "There is nothing to purify on {}.", e.name);
                price = self.amplify.purify.1;
                new.ability = 0;
            }
            Service::Emblem { sockets, .. } => {
                let plan = usize::from(target.plan).checked_sub(1).and_then(|i| e.plans.get(i));
                let holes = plan.map(|p| p.sockets.as_slice()).unwrap_or_default();
                let free = holes.iter().take(2).enumerate().find(|(i, letter)| {
                    target.emblems[*i] == 0 && sockets.contains(letter)
                });
                let (hole, _) = free.with_context(|| format!("{} has no free socket for this emblem.", e.name))?;
                new.emblems[hole] = u16::try_from(tool.index).context("That emblem does not fit.")?;
            }
            _ => bail!("You cannot use this item on something else."),
        }
        let have = self.playing(conn)?.save.bag.count(tool.index);
        ensure!(have >= price, "You need {} more {}.", price - have.min(price), s.name);
        let back = tool.index == CANDLE && self.playing(conn)?.has(ContractKind::Perks);
        let save = &mut self.playing_mut(conn)?.save;
        if !s.kind.starts_with("unlimited") {
            save.bag.spend(tool.index, price);
        }
        save.bag.items.insert(on, new);
        if back {
            let some = (price as f32 * CANDLES_BACK / 100.0) as u32;
            if some > 0 {
                self.give(conn, Item::new(CANDLE, some))?;
            }
        }
        self.notice(conn, format!("Used {} on {}.", s.name, e.name));
        self.send(conn, &ToClient::Opened { item: tool.index, got: vec![new] });
        self.send_sheet(conn);
        Ok(())
    }

    pub(super) fn compose(&mut self, conn: Conn, place: u16, pair: [u16; 2], option: u8) -> Result<()> {
        let (tool, s) = self.tool(conn, place)?;
        ensure!(matches!(s.service, Some(Service::Compose)), "You cannot use this item.");
        ensure!(pair[0] != pair[1], "It takes two pieces of clothing.");
        let play = self.playing(conn)?;
        let job = self.class(play.save.job)?.job;
        let mut pieces: Vec<(Item, Arc<Equipment>)> = Vec::new();
        for at in pair {
            ensure!(places(Tab::Avatar).contains(&at), "Only clothing goes into it.");
            let item = *play.save.bag.items.get(&at).context(NOTHING)?;
            ensure!(item.until == 0, "Clothing for some days only cannot be put into it.");
            pieces.push((item, self.store.equipment(item.index)?));
        }
        ensure!(pieces[0].1.slot == pieces[1].1.slot, "Both have to be of the same type.");
        let better = pieces.iter().filter(|(_, e)| e.grade >= 2).count() as u32;
        let drawn = self.composer.draw(&job, &pieces[0].1.slot, better, |limit| self.rng.below(limit));
        let index = drawn.context("Nothing can be made of these.")?;
        let e = self.store.equipment(index)?;
        let mut new = Item::new(index, 1);
        self.dress(&mut new, option.checked_sub(1));
        // What comes out has sockets, if there is a kind of it that does.
        new.plan = e.plans.iter().position(|p| !p.sockets.is_empty()).map_or(0, |i| i as u8 + 1);
        let bag = &mut self.playing_mut(conn)?.save.bag;
        for at in pair {
            bag.take(at, 1)?;
        }
        bag.take(place, 1)?;
        self.give(conn, new)?;
        self.send(conn, &ToClient::Opened { item: tool.index, got: vec![new] });
        self.send_sheet(conn);
        Ok(())
    }

    pub(super) fn draw_avatar(&mut self, conn: Conn, place: u16) -> Result<()> {
        self.served(conn, "avagacha", "This can only be used at the Avatar Bazaar.")?;
        let (tool, _) = self.tool(conn, place)?;
        ensure!(AVATAR_TOKENS.contains(&tool.index), "An Avatar Token is needed for that.");
        let job = self.class(self.playing(conn)?.save.job)?.job;
        let index = self.composer.any(&job, |limit| self.rng.below(limit)).context("There is nothing for your class.")?;
        ensure!(self.playing(conn)?.save.bag.room(&self.store, index)? > 0, "Your bag is full.");
        let mut new = Item::new(index, 1);
        self.dress(&mut new, None);
        self.playing_mut(conn)?.save.bag.take(place, 1)?;
        self.give(conn, new)?;
        self.send(conn, &ToClient::Opened { item: tool.index, got: vec![new] });
        self.send_sheet(conn);
        Ok(())
    }

    pub(super) fn shout(&mut self, conn: Conn, place: u16, text: &str) -> Result<()> {
        let (tool, s) = self.tool(conn, place)?;
        ensure!(matches!(s.service, Some(Service::Shout)), "You cannot use this item.");
        let text: String = text.trim().chars().filter(|c| !c.is_control()).take(100).collect();
        ensure!(!text.is_empty(), "Write what you want to say.");
        let text = self.rules.manners.clean(&text);
        let from = self.playing(conn)?.save.name.clone();
        self.use_up(conn, place, &s.kind)?;
        self.send(conn, &ToClient::Used { item: tool.index, ms: s.cooldown_ms });
        let message = ToClient::Shouted { from: from.clone(), text };
        for (other, session) in &self.sessions {
            let blocked = session.play.as_ref().is_none_or(|p| p.save.blocked.iter().any(|b| b.eq_ignore_ascii_case(&from)));
            if !blocked {
                self.send(*other, &message);
            }
        }
        self.send_sheet(conn);
        Ok(())
    }

    // ---- contracts and other things that end ----

    fn sign(&mut self, conn: Conn, contract: &Contract, name: &str) -> Result<()> {
        let account = self.sessions.get(&conn).and_then(|s| s.account).context("Log in first.")?;
        for kind in &contract.kinds {
            let held = self.playing(conn)?.contracts.get(kind).copied().unwrap_or(0);
            let until = held.max(now()) + u64::from(contract.days) * 86_400;
            self.db.sign(account, kind.name(), until)?;
            self.playing_mut(conn)?.contracts.insert(*kind, until);
        }
        if let Some((item, count)) = contract.gift {
            self.give(conn, Item::new(item, count))?;
        }
        if contract.kinds.contains(&ContractKind::Perks) {
            self.playing_mut(conn)?.save.tokens += MORE_TOKENS;
        }
        self.notice(conn, format!("{name} is valid for {} more days.", contract.days));
        Ok(())
    }

    /// What reaching a level brings with one of the longer contracts.
    pub(super) fn level_gold(&mut self, conn: Conn, level: u32) {
        if self.playing(conn).is_ok_and(|p| p.has(ContractKind::Perks)) {
            let gold = i64::from(level) * LEVEL_GOLD;
            self.earn(conn, gold);
            self.notice(conn, format!("Your contract brought you {gold} gold."));
        }
    }

    /// Take away whatever has come to its end.
    pub(super) fn expire(&mut self, conn: Conn) -> Result<()> {
        let time = now();
        let over = |i: &Item| i.until != 0 && u64::from(i.until) <= time;
        let play = self.playing_mut(conn)?;
        let mut gone: Vec<i32> = Vec::new();
        play.save.bag.items.retain(|_, i| !over(i) || { gone.push(i.index); false });
        play.save.bag.waiting.retain(|i| !over(i));
        let mut changed = false;
        play.save.worn.retain(|_, i| !over(i) || { gone.push(i.index); changed = true; false });
        let weak = play.save.weak_until;
        if weak != 0 && weak <= time {
            play.save.weak_until = 0;
            changed = true;
        }
        let ended: Vec<ContractKind> = play.contracts.iter().filter(|(_, t)| **t <= time).map(|(k, _)| *k).collect();
        for kind in &ended {
            play.contracts.remove(kind);
        }
        for index in &gone {
            self.notice(conn, format!("{} has expired.", self.store.name(*index)));
        }
        if !ended.is_empty() {
            self.notice(conn, "A contract has expired.".into());
        }
        // Checked each time one comes in as well, because it may have ended on another character.
        changed |= self.within_limits(conn)?;
        if changed {
            self.refresh(conn, false)?;
        } else if !gone.is_empty() || !ended.is_empty() {
            self.send_sheet(conn);
        }
        Ok(())
    }

    /// Gear and skills that only a contract allowed go back. Returns whether there were any.
    fn within_limits(&mut self, conn: Conn) -> Result<bool> {
        let play = self.playing(conn)?;
        let level = play.level;
        let too_high = |slot: &str, item: &Item| {
            let e = self.store.equipment(item.index).ok()?;
            (e.min_level > level + play.beyond(ContractKind::of_slot(slot))).then(|| slot.to_owned())
        };
        let slots: Vec<String> = play.save.worn.iter().filter_map(|(slot, item)| too_high(slot, item)).collect();
        let most = level + play.beyond(Some(ContractKind::Skill));
        let mut skills = Vec::new();
        if !play.has(ContractKind::Skill) && play.save.ahead {
            let list = self.library.skill_list(&self.class(play.save.job)?.job)?;
            for (&skill, &have) in &play.save.skills {
                let Some(file) = list.get(&i32::from(skill)) else { continue };
                let Ok(info) = Skill::load(&self.library.content, file) else { continue };
                let needs = |n: u32| info.required_level + info.required_level_step * (n - 1);
                let keeps = (1..=u32::from(have)).rev().find(|n| needs(*n) <= most).unwrap_or(0);
                if keeps < u32::from(have) {
                    skills.push((skill, keeps as u8, info.cost * (u32::from(have) - keeps)));
                }
            }
        }
        let ends = play.save.ahead && !play.has(ContractKind::Skill);
        for slot in &slots {
            if let Some(item) = self.playing_mut(conn)?.save.worn.remove(slot) {
                self.give(conn, item)?;
            }
        }
        let save = &mut self.playing_mut(conn)?.save;
        for &(skill, keeps, points) in &skills {
            if keeps == 0 {
                save.skills.remove(&skill);
            } else {
                save.skills.insert(skill, keeps);
            }
            save.skill_points += points;
        }
        save.ahead &= !ends;
        Ok(!slots.is_empty() || !skills.is_empty())
    }

    /// An owl flies off, and a disguise falls off, once one moves away.
    pub(super) fn watch_steps(&mut self, conn: Conn) {
        let Some(pos) = self.actor(conn).map(|a| [a.pos[0], a.pos[1]]) else { return };
        let left = |spot: [f32; 2]| (spot[0] - pos[0]).hypot(spot[1] - pos[1]) > NEAR;
        let Ok(play) = self.playing_mut(conn) else { return };
        if play.owl.is_some_and(|(at, spot)| at != play.at || left(spot)) {
            play.owl = None;
        }
        if play.disguise.is_some_and(|(_, until, spot)| until <= now() || left(spot)) {
            play.disguise = None;
            let _ = self.refresh(conn, false);
        }
    }

    // ---- people ----

    /// Shusia takes weakness away.
    pub(super) fn recover(&mut self, conn: Conn) -> Result<()> {
        self.served(conn, "recoverstamina", NOBODY)?;
        let price = self.cure_price(self.playing(conn)?.level);
        let save = &mut self.playing_mut(conn)?.save;
        ensure!(save.weak_until > now(), "You are not weak.");
        ensure!(save.gold >= price, "You need {} more Gold.", price - save.gold);
        save.gold -= price;
        save.weak_until = 0;
        self.refresh(conn, true)
    }

    pub(super) fn cure_price(&self, level: u32) -> i64 {
        self.cures.get(level.saturating_sub(1) as usize).copied().unwrap_or(0)
    }

    /// Whoever leaves a dungeon defeated is weak for a while.
    pub(super) fn weaken(&mut self, conn: Conn) {
        if let Ok(play) = self.playing_mut(conn) {
            play.save.weak_until = now() + WEAK_SECONDS;
        }
        let _ = self.refresh(conn, false);
        self.notice(conn, "You are weak from your defeat. It passes with time, or Shusia can help.".into());
    }

    /// Some towns are only open to those who fought their way there.
    pub(super) fn may_enter(&self, conn: Conn, town: i32) -> Result<()> {
        let needs = self.towns.get(&town).and_then(|t| t.required_dungeon).and_then(|d| Some((d, self.dungeons.get(&d)?)));
        if let Some((index, dungeon)) = needs {
            let cleared = self.playing(conn)?.save.cleared.contains_key(&index);
            ensure!(cleared, "You have to clear {} first.", dungeon.name);
        }
        Ok(())
    }

    pub(super) fn travel(&mut self, conn: Conn, town: i32) -> Result<()> {
        let play = self.playing(conn)?;
        let (at, me) = (play.at, play.me);
        let here = self.scenes.get(&at).map_or(&[][..], |s| s.map.npcs.as_slice());
        let goes = here.iter().any(|(npc, ..)| self.ferries.get(npc) == Some(&town));
        ensure!(matches!(at, Where::Town(..)) && goes, NOBODY);
        let t = self.towns.get(&town).context("There is no such town.")?;
        self.may_enter(conn, town)?;
        let to = (town, t.areas.first().context("There is no such town.")?.index);
        self.ready_town(to)?;
        if let Some(actor) = self.take_out(at, me) {
            self.arrive_in_town(conn, actor, to, None);
        }
        self.tidy(at);
        self.send_sheet(conn);
        Ok(())
    }

    // ---- days that end ----

    /// Each new room takes a little, where that is wanted.
    pub(super) fn tire(&mut self, conn: Conn) {
        if !self.fatigue {
            return;
        }
        if let Ok(play) = self.playing_mut(conn) {
            (play.save.tired, play.save.tired_day) = (play.tired() + 1, worn_day());
        }
        self.send_sheet(conn);
    }

    pub(super) fn awake(&self, conn: Conn) -> Result<()> {
        let play = self.playing(conn)?;
        ensure!(!self.fatigue || play.tired() < FATIGUE, "{} is too tired to enter a dungeon today.", play.save.name);
        Ok(())
    }

    /// What one has grown for good, and what weakness takes away, as one more piece to wear.
    pub(super) fn inborn(&self, save: &crate::db::Save) -> Option<Equipment> {
        let mut piece = Equipment { slot: "inborn".into(), ..Equipment::default() };
        piece.stats.0.extend(save.grown.iter().map(|(stat, n)| (stat.clone(), *n)));
        let (gifts, _) = self.guild_gifts(&save.name);
        for (stat, n) in FOUR.into_iter().zip(gifts).filter(|(_, n)| *n > 0.0) {
            *piece.stats.0.entry(stat.into()).or_default() += n;
        }
        if save.weak_until > now() {
            let level = self.level(save.exp);
            let class = self.class(save.job).ok()?.stats_at(level, save.grow_type.into());
            for stat in ["physical attack", "magical attack", "physical defense", "magical defense", "hp max", "mp max"] {
                *piece.stats.0.entry(stat.into()).or_default() -= class.get(stat) * (1.0 - WEAK_SHARE);
            }
        }
        (!piece.stats.0.is_empty()).then_some(piece)
    }

    /// What lies in clothing's sockets.
    pub(super) fn set_emblems(&self, piece: &mut Equipment, emblems: [u16; 2]) {
        for index in emblems.into_iter().filter(|i| *i > 0) {
            let Ok(Goods::Stackable(s)) = self.store.get(index.into()) else { continue };
            if let Some(Service::Emblem { stats, levels, .. }) = &s.service {
                piece.stats.add_scaled(stats, 1.0);
                piece.powers.levels.extend(levels.iter().cloned());
            }
        }
    }

    pub(super) fn tokens_of_day(&mut self, conn: Conn) {
        if let Ok(play) = self.playing_mut(conn)
            && play.save.token_day != today()
        {
            let days = if play.save.token_day == 0 { 0 } else { today().saturating_sub(play.save.token_day) };
            super::trade::daily_tokens(&mut play.save);
            play.save.tokens += play.more_tokens();
            self.fade(conn, days);
        }
    }
}

/// Strength, vitality, intelligence and spirit, as the original's files call them.
const FOUR: [&str; 4] = ["physical attack", "physical defense", "magical attack", "magical defense"];
const AVATAR_TOKENS: [i32; 2] = [202, 2_700_011];
