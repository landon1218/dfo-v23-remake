//! The Enchanter at work.

use super::{Conn, Game};
use anyhow::{Context, Result, ensure};
use dfo_data::{Equipment, Goods, Service, Tab};
use dfo_protocol::{Forged, Forging, ToClient, places};

/// The only craft there is besides fighting.
pub(super) const ENCHANTER: u8 = 1;

impl Game {
    /// Use a scroll on a piece of gear. All it takes is gone either way, and the gear is never harmed: that is ours.
    pub(super) fn enchant(&mut self, conn: Conn, scroll: u16, on: u16) -> Result<()> {
        let save = &self.playing(conn)?.save;
        let (paper, item) = (save.bag.items.get(&scroll).copied(), save.bag.items.get(&on).copied());
        let paper = paper.context("There is nothing there.")?;
        let item = item.context("There is nothing there.")?;
        let Goods::Stackable(goods) = self.store.get(paper.index)? else { anyhow::bail!("That is not a scroll.") };
        let Some(Service::Enchant { card, needs, level }) = goods.service.clone() else {
            anyhow::bail!("That is not a scroll.")
        };
        ensure!(save.craft == ENCHANTER, "Only an Enchantment Specialist can use this.");
        let mine = self.enchanting.level(save.craft_exp);
        ensure!(mine >= level, "It requires Magical Enhancement Level {level} or higher.");
        ensure!(places(Tab::Equipment).contains(&on), "Only equipment items can be enchanted.");
        let gear = self.store.equipment(item.index)?;
        let Goods::Stackable(of) = self.store.get(card)? else { anyhow::bail!("There is no such card.") };
        let Some(Service::Card { slots, .. }) = &of.service else { anyhow::bail!("There is no such card.") };
        ensure!(slots.contains(&gear.slot), "This enchantment is not for that kind of equipment.");
        ensure!(item.card != card, "It already has this enchantment.");
        for (need, count) in &needs {
            ensure!(save.bag.count(*need) >= *count, "You do not have enough materials.");
        }
        let (class, learned, grow) = (self.class(save.job)?.job.clone(), save.craft_exp, save.grow_type);
        let chance = self.enchanting.chance(learned, &gear, of.rarity, &class, grow);
        ensure!(chance > 0.0, "Your Magical Enhancement is not good enough for an item of this level.");

        let works = self.rng.percent(chance);
        let now = self.enchanting.learn(learned, chance, works, &class, grow);
        let after = self.enchanting.level(now);
        let save = &mut self.playing_mut(conn)?.save;
        for (need, count) in needs {
            save.bag.spend(need, count);
        }
        save.bag.take(scroll, 1)?;
        if works && let Some(item) = save.bag.items.get_mut(&on) {
            item.card = card;
        }
        save.craft_exp = now;
        let how = if works { Forging::Enchanted } else { Forging::CardLost };
        let forged = Forged { item: item.index, upgrade: item.upgrade, how, parts: Vec::new() };
        self.send(conn, &ToClient::Forged(forged));
        if after > mine {
            self.notice(conn, format!("Your Magical Enhancement has reached level {after}!"));
        }
        self.send_sheet(conn);
        Ok(())
    }

    /// What the card in a piece adds to it.
    pub(super) fn set_card(&self, piece: &mut Equipment, card: i32) {
        if card == 0 {
            return;
        }
        let Ok(Goods::Stackable(s)) = self.store.get(card) else { return };
        if let Some(Service::Card { stats, element, .. }) = &s.service {
            piece.stats.add_scaled(stats, 1.0);
            if *element != dfo_data::Element::None {
                piece.element = *element;
            }
        }
    }

    pub(super) fn learn_craft(&mut self, conn: Conn, craft: i32) -> Result<()> {
        let save = &mut self.playing_mut(conn)?.save;
        if save.craft == 0 {
            (save.craft, save.craft_exp) = (craft.clamp(0, 255) as u8, 0);
            self.notice(conn, "You are now an Enchantment Specialist! Sharan sells the scrolls you need.".into());
        }
        Ok(())
    }
}
