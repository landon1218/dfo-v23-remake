//! Those who work on one's things: the one who reinforces gear, those who take it apart, and the safe.

use super::{Conn, Game, Where};
use anyhow::{Context, Result, ensure};
use dfo_data::{Equipment, Failure, Goods, Tab};
use dfo_protocol::{Forged, Forging, Item, SAFE_LOAD, SAFES, STORAGE, ToClient, places};
use std::sync::Arc;

/// Titles that cannot be taken apart (code 008feed0).
const WHOLE: std::ops::Range<i32> = 26070..26075;
const NOBODY: &str = "Nobody here does that.";

impl Game {
    /// Whether somebody with this role stands in this part of town.
    pub(super) fn served(&self, conn: Conn, role: &str, no: &'static str) -> Result<()> {
        let at = self.playing(conn)?.at;
        let here = self.scenes.get(&at).map_or(&[][..], |s| s.map.npcs.as_slice());
        let serves = |npc: &i32| self.roles.get(npc).is_some_and(|roles| roles.iter().any(|r| r == role));
        ensure!(matches!(at, Where::Town(..)) && here.iter().any(|(npc, ..)| serves(npc)), no);
        Ok(())
    }

    /// A piece of gear in the bag.
    fn piece(&self, conn: Conn, place: u16, no: &str) -> Result<(Item, Arc<Equipment>)> {
        let item = *self.playing(conn)?.save.bag.items.get(&place).context("There is nothing there.")?;
        ensure!(places(Tab::Equipment).contains(&place), "{no}");
        Ok((item, self.store.equipment(item.index)?))
    }

    pub(super) fn reinforce(&mut self, conn: Conn, place: u16) -> Result<()> {
        let (item, e) = self.piece(conn, place, "Only equipment items can be Reinforced.")?;
        // What was found with an ability of its own grows by another table, and somebody else knows how.
        let amplified = item.ability > 0;
        let expert = amplified && self.served(conn, "amplifyitem", NOBODY).is_ok();
        if !expert {
            self.served(conn, "upgradeitem", NOBODY)?;
        }
        ensure!(e.slot != "title name", "Titles cannot be reinforced.");
        let none = if item.upgrade > 0 { " any further" } else { "" };
        let attempt =
            if amplified { self.amplify.next(&e, item.upgrade) } else { self.upgrades.next(&e, item.upgrade) };
        let attempt = attempt.with_context(|| format!("This item cannot be reinforced{none}."))?;
        let save = &mut self.playing_mut(conn)?.save;
        ensure!(save.gold >= attempt.gold, "You do not have enough Gold.");
        ensure!(save.bag.count(attempt.material) >= attempt.count, "You do not have enough materials.");
        save.bag.spend(attempt.material, attempt.count);
        save.gold -= attempt.gold;
        let works = self.rng.percent(attempt.chance);
        let (level, how) = match attempt.failure {
            _ if works => (item.upgrade + 1, Forging::Raised),
            Failure::Breaks => (item.upgrade, Forging::Broke),
            Failure::Falls(by) if by > 0 && item.upgrade > 0 => (item.upgrade.saturating_sub(by), Forging::Fell),
            _ => (item.upgrade, Forging::Kept),
        };
        let parts = if how == Forging::Broke {
            self.take_apart(conn, place, &e)?
        } else {
            self.playing_mut(conn)?.save.bag.items.entry(place).and_modify(|i| i.upgrade = level);
            Vec::new()
        };
        self.send(conn, &ToClient::Forged(Forged { item: item.index, upgrade: level, how, parts }));
        self.send_sheet(conn);
        if item.upgrade + 1 >= self.upgrades.notice {
            let name = &self.playing(conn)?.save.name;
            let how = if works { "succeeded with" } else { "failed" };
            let text = format!("{name} has {how} the reinforcement: +{} {}.", item.upgrade + 1, e.name);
            self.sessions.keys().for_each(|all| self.notice(*all, text.clone()));
        }
        Ok(())
    }

    pub(super) fn dismantle(&mut self, conn: Conn, place: u16) -> Result<()> {
        self.served(conn, "disjointitem", NOBODY)?;
        let (item, e) = self.piece(conn, place, "Only equipment items can be disassembled.")?;
        ensure!(!WHOLE.contains(&item.index), "This item cannot be disassembled or deleted.");
        let parts = self.take_apart(conn, place, &e)?;
        let forged = Forged { item: item.index, upgrade: item.upgrade, how: Forging::Dismantled, parts };
        self.send(conn, &ToClient::Forged(forged));
        self.send_sheet(conn);
        Ok(())
    }

    /// What is left of it goes into the bag.
    fn take_apart(&mut self, conn: Conn, place: u16, e: &Arc<Equipment>) -> Result<Vec<(i32, u32)>> {
        let fetches = self.prices.offer(&Goods::Equipment(e.clone()), 0, false);
        let parts = self.scraps.yields(e, fetches, |limit| self.rng.below(limit));
        self.playing_mut(conn)?.save.bag.items.remove(&place);
        for &(index, count) in &parts {
            self.give(conn, Item::new(index, count))?;
        }
        Ok(parts)
    }

    // ---- the safe ----

    /// How many places it has, if it is here.
    pub(super) fn safe(&self, conn: Conn) -> Result<u16> {
        let play = self.playing(conn)?;
        if play.owl.is_none() {
            self.served(conn, "itemstorage", "Your safe is not here.")?;
        }
        Ok(play.safe_size())
    }

    /// Whether what one wants to put there is not too heavy.
    pub(super) fn safe_holds(&self, conn: Conn, index: i32, count: u32) -> Result<()> {
        let play = self.playing(conn)?;
        let (save, first) = (&play.save, play.safe_size() <= SAFES[0].0);
        let more = self.store.get(index)?.weight() * f64::from(count);
        let over = save.bag.stored_weight(&self.store) + more - SAFE_LOAD;
        ensure!(!first || over <= 0.0, "These items exceed your Max Safe Weight by {:.3}kg.", over / 1000.0);
        Ok(())
    }

    pub(super) fn stow(&mut self, conn: Conn, place: u16) -> Result<()> {
        let size = self.safe(conn)?;
        let item = *self.playing(conn)?.save.bag.items.get(&place).context("There is nothing there.")?;
        if STORAGE.contains(&place) {
            self.can_carry(conn, &self.store.get(item.index)?, item.index, item.count)?;
        } else {
            self.safe_holds(conn, item.index, item.count)?;
        }
        let store = self.store.clone();
        self.playing_mut(conn)?.save.bag.stow(&store, place, size)?;
        self.send_sheet(conn);
        Ok(())
    }

    pub(super) fn grow_safe(&mut self, conn: Conn) -> Result<()> {
        let size = self.safe(conn)?;
        let next = SAFES.iter().position(|(places, _)| *places > size).context("There is no larger safe.")?;
        let price = SAFES[next - 1].1;
        let save = &mut self.playing_mut(conn)?.save;
        ensure!(save.gold >= price, "You do not have enough Gold.");
        save.gold -= price;
        save.safe_places = SAFES[next].0;
        self.send_sheet(conn);
        Ok(())
    }
}
