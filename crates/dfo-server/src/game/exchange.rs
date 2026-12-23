//! What players give each other: things across a table, letters, and words nobody else hears.

use super::{Conn, Game, Where, services::now};
use crate::db::Post;
use anyhow::{Context, Result, bail, ensure};
use dfo_data::Goods;
use dfo_protocol::{Item, Letter, Offer, STORAGE, ToClient, Trade, TradeStep};

/// Most different things on one side of the table.
const TABLE: usize = 12;
/// Ours: what it costs to send a letter, and to send something with it.
const STAMP: i64 = 100;
const PARCEL: i64 = 500;

/// Two people at a table, by connection.
#[derive(Debug, Default)]
pub(super) struct Table {
    sides: [Conn; 2],
    offers: [Offer; 2],
}

impl Game {
    pub(super) fn find_player(&self, name: &str) -> Option<Conn> {
        let is = |p: &super::Play| p.save.name.eq_ignore_ascii_case(name.trim());
        self.sessions.iter().find(|(_, s)| s.play.as_ref().is_some_and(is)).map(|(conn, _)| *conn)
    }

    fn name_of(&self, conn: Conn) -> String {
        self.playing(conn).map(|p| p.save.name.clone()).unwrap_or_default()
    }

    /// Whether this may change hands at all.
    fn may_go(&self, item: &Item) -> Result<()> {
        let goods = self.store.get(item.index)?;
        let attach = match &goods {
            Goods::Equipment(e) => &e.attach,
            Goods::Stackable(s) => &s.attach,
        };
        let bound = attach.starts_with("trade") || attach == "sealing" && item.open;
        ensure!(!bound && item.until == 0 && goods.tab() != dfo_data::Tab::Quest, "{} cannot be traded.", goods.name());
        Ok(())
    }

    // ---- across a table ----

    pub(super) fn trade(&mut self, conn: Conn, step: TradeStep) -> Result<()> {
        match step {
            TradeStep::Ask { name } => self.ask_trade(conn, &name),
            TradeStep::Answer { from, accept } => self.answer_trade(conn, &from, accept),
            TradeStep::Offer { items, gold } => self.offer(conn, &items, gold),
            TradeStep::Lock => {
                let (at, side) = self.table_of(conn)?;
                self.tables[at].offers[side].locked = true;
                self.show_table(at);
                Ok(())
            }
            TradeStep::Agree => {
                let (at, side) = self.table_of(conn)?;
                let table = &mut self.tables[at];
                ensure!(table.offers.iter().all(|o| o.locked), "Both of you have to lock your offers first.");
                table.offers[side].agreed = true;
                if table.offers.iter().all(|o| o.agreed) {
                    return self.close_deal(at);
                }
                self.show_table(at);
                Ok(())
            }
            TradeStep::Cancel => {
                self.leave_table(conn);
                Ok(())
            }
        }
    }

    fn ask_trade(&mut self, conn: Conn, name: &str) -> Result<()> {
        let other = self.find_player(name).with_context(|| format!("{name} is not in the game."))?;
        ensure!(other != conn, "You cannot trade with yourself.");
        let (at, from) = (self.playing(conn)?.at, self.name_of(conn));
        ensure!(matches!(at, Where::Town(..)) && self.playing(other)?.at == at, "{name} is not here.");
        ensure!(self.table_of(conn).is_err() && self.table_of(other).is_err(), "One of you is trading already.");
        let blocked = self.playing(other)?.save.blocked.iter().any(|b| b.eq_ignore_ascii_case(&from));
        ensure!(!blocked, "{name} does not want to trade.");
        self.playing_mut(other)?.asked_by = Some(conn);
        self.send(other, &ToClient::TradeAsked { from });
        self.notice(conn, format!("You asked {name} to trade."));
        Ok(())
    }

    fn answer_trade(&mut self, conn: Conn, from: &str, accept: bool) -> Result<()> {
        let asked = self.playing_mut(conn)?.asked_by.take().context("Nobody asked you to trade.")?;
        ensure!(self.name_of(asked).eq_ignore_ascii_case(from), "They no longer want to trade.");
        if !accept {
            self.notice(asked, format!("{} does not want to trade.", self.name_of(conn)));
            return Ok(());
        }
        ensure!(self.playing(asked)?.at == self.playing(conn)?.at, "{from} is not here.");
        ensure!(self.table_of(conn).is_err() && self.table_of(asked).is_err(), "One of you is trading already.");
        self.tables.push(Table { sides: [asked, conn], offers: Default::default() });
        self.show_table(self.tables.len() - 1);
        Ok(())
    }

    /// Which table one sits at, and on which side.
    fn table_of(&self, conn: Conn) -> Result<(usize, usize)> {
        let mut seats = self.tables.iter().enumerate();
        let seat = seats.find_map(|(at, t)| Some((at, t.sides.iter().position(|c| *c == conn)?)));
        seat.context("You are not trading.")
    }

    fn show_table(&self, at: usize) {
        let Some(table) = self.tables.get(at) else { return };
        for side in 0..2 {
            let trade = Trade {
                with: self.name_of(table.sides[1 - side]),
                mine: table.offers[side].clone(),
                theirs: table.offers[1 - side].clone(),
            };
            self.send(table.sides[side], &ToClient::Trade(Some(trade)));
        }
    }

    fn offer(&mut self, conn: Conn, items: &[(u16, u32)], gold: i64) -> Result<()> {
        let (at, side) = self.table_of(conn)?;
        ensure!(!self.tables[at].offers[side].locked, "You have locked your offer.");
        ensure!(items.len() <= TABLE, "That is too much for one trade.");
        let save = &self.playing(conn)?.save;
        ensure!((0..=save.gold).contains(&gold), "You do not have that much Gold.");
        let mut offered: Vec<(u16, Item)> = Vec::new();
        for &(place, count) in items {
            ensure!(!STORAGE.contains(&place) && offered.iter().all(|(p, _)| *p != place), "There is nothing there.");
            let there = save.bag.items.get(&place).context("There is nothing there.")?;
            ensure!((1..=there.count).contains(&count), "There are not that many.");
            self.may_go(there)?;
            offered.push((place, Item { count, ..*there }));
        }
        let table = &mut self.tables[at];
        table.offers[side] = Offer { items: offered, gold, locked: false, agreed: false };
        // Whatever the other one agreed to has changed.
        (table.offers[1 - side].locked, table.offers[1 - side].agreed) = (false, false);
        self.show_table(at);
        Ok(())
    }

    /// Hand everything over, or nothing.
    fn close_deal(&mut self, at: usize) -> Result<()> {
        let table = self.tables.remove(at);
        let done = self.swap(&table);
        for conn in table.sides {
            self.send(conn, &ToClient::Trade(None));
            match &done {
                Ok(()) => self.notice(conn, "The trade is complete.".into()),
                Err(e) => self.send(conn, &ToClient::Refused { reason: format!("{e:#}") }),
            }
            self.send_sheet(conn);
        }
        Ok(())
    }

    fn swap(&mut self, table: &Table) -> Result<()> {
        // Work on copies, so that nothing is lost or doubled if any of it fails.
        let store = self.store.clone();
        let mut saves = Vec::new();
        for (side, conn) in table.sides.iter().enumerate() {
            let (mine, theirs) = (&table.offers[side], &table.offers[1 - side]);
            let play = self.playing(*conn)?;
            let (mut bag, limit) = (play.save.bag.clone(), self.prices.gold_limit(play.level));
            for (place, item) in &mine.items {
                let taken = bag.take(*place, item.count)?;
                ensure!(taken == *item, "What {} offered is no longer there.", play.save.name);
            }
            for (_, item) in &theirs.items {
                ensure!(bag.room(&store, item.index)? >= item.count, "{}'s bag is full.", play.save.name);
                bag.add(&store, *item)?;
            }
            let gold = play.save.gold - mine.gold;
            ensure!(gold >= 0, "{} does not have that much Gold.", play.save.name);
            ensure!(theirs.gold == 0 || gold + theirs.gold <= limit, "{} cannot carry that much Gold.", play.save.name);
            saves.push((*conn, bag, gold + theirs.gold));
        }
        for (conn, bag, gold) in saves {
            let save = &mut self.playing_mut(conn)?.save;
            (save.bag, save.gold) = (bag, gold);
        }
        // Both or neither, should the server stop right now.
        table.sides.iter().filter_map(|c| self.playing(*c).ok()).for_each(|p| self.store(p));
        Ok(())
    }

    /// One gets up, so the trade is off.
    pub(super) fn leave_table(&mut self, conn: Conn) {
        let Ok((at, _)) = self.table_of(conn) else { return };
        for other in self.tables.remove(at).sides {
            self.send(other, &ToClient::Trade(None));
            self.notice(other, "The trade was cancelled.".into());
        }
    }

    // ---- letters ----

    pub(super) fn read_mail(&self, conn: Conn) -> Result<()> {
        let letter = |(id, post, sent): (i64, Post, u64)| Letter {
            id,
            from: post.from,
            text: post.text,
            gold: post.gold,
            item: post.item,
            sent,
        };
        let mail = self.db.mail(self.playing(conn)?.character)?.into_iter().map(letter).collect();
        self.send(conn, &ToClient::Mail(mail));
        Ok(())
    }

    /// Letters are written and read at the box in Seria's room.
    fn at_mailbox(&self, conn: Conn) -> Result<()> {
        self.served(conn, "postbox", "There is no mailbox here.")
    }

    pub(super) fn send_mail(
        &mut self,
        conn: Conn,
        to: &str,
        text: &str,
        gold: i64,
        (place, count): (u16, u32),
    ) -> Result<()> {
        self.at_mailbox(conn)?;
        let (character, name) = self.db.find(to.trim())?.with_context(|| format!("There is nobody called {to}."))?;
        let play = self.playing(conn)?;
        ensure!(character != play.character, "You cannot write to yourself.");
        let text: String = text.trim().chars().filter(|c| !c.is_control() || *c == '\n').take(400).collect();
        ensure!(gold >= 0, "You do not have that much Gold.");
        let item = if count > 0 {
            ensure!(!STORAGE.contains(&place), "There is nothing there.");
            let there = play.save.bag.items.get(&place).context("There is nothing there.")?;
            ensure!(count <= there.count, "There are not that many.");
            self.may_go(there)?;
            Some(Item { count, ..*there })
        } else {
            None
        };
        ensure!(item.is_some() || gold > 0 || !text.is_empty(), "There is nothing in this letter.");
        let price = if item.is_some() { STAMP + PARCEL } else { STAMP };
        ensure!(play.save.gold >= gold + price, "You need {price} Gold to send this.");
        let post = Post { from: play.save.name.clone(), text, gold, item };
        self.db.post(character, &post, now())?;
        let save = &mut self.playing_mut(conn)?.save;
        save.gold -= gold + price;
        if count > 0 {
            save.bag.take(place, count)?;
        }
        self.store(self.playing(conn)?);
        self.notice(conn, format!("Your letter to {name} is on its way."));
        self.send_sheet(conn);
        if let Some(other) = self.find_player(&name) {
            self.notice(other, format!("You have mail from {}.", post.from));
            self.read_mail(other)?;
        }
        Ok(())
    }

    pub(super) fn take_mail(&mut self, conn: Conn, letter: i64) -> Result<()> {
        self.at_mailbox(conn)?;
        let play = self.playing(conn)?;
        let (character, limit) = (play.character, self.prices.gold_limit(play.level));
        let found = self.db.mail(character)?.into_iter().find(|(id, ..)| *id == letter);
        let (_, post, _) = found.context("There is no such letter.")?;
        if post.item.is_none() && post.gold == 0 {
            bail!("There is nothing in this letter.");
        }
        ensure!(post.gold == 0 || play.save.gold + post.gold <= limit, "You cannot carry that much Gold.");
        if let Some(item) = &post.item {
            self.can_carry(conn, &self.store.get(item.index)?, item.index, item.count)?;
        }
        self.db.empty(character, letter)?;
        self.playing_mut(conn)?.save.gold += post.gold;
        if let Some(item) = post.item {
            self.give(conn, item)?;
        }
        self.store(self.playing(conn)?);
        self.send_sheet(conn);
        self.read_mail(conn)
    }

    pub(super) fn burn_mail(&mut self, conn: Conn, letter: i64) -> Result<()> {
        let character = self.playing(conn)?.character;
        let mail = self.db.mail(character)?;
        let (_, post, _) = mail.iter().find(|(id, ..)| *id == letter).context("There is no such letter.")?;
        ensure!(post.item.is_none() && post.gold == 0, "Take out what is in it first.");
        self.db.burn(character, letter)?;
        self.read_mail(conn)
    }

    // ---- words ----

    pub(super) fn whisper(&mut self, conn: Conn, to: &str, text: &str) -> Result<()> {
        let text: String = text.trim().chars().filter(|c| !c.is_control()).take(200).collect();
        ensure!(!text.is_empty(), "Write what you want to say.");
        let text = self.rules.manners.clean(&text);
        let other = self.find_player(to).with_context(|| format!("{to} is not in the game."))?;
        let from = self.name_of(conn);
        let blocked = self.playing(other)?.save.blocked.iter().any(|b| b.eq_ignore_ascii_case(&from));
        ensure!(!blocked, "{to} does not want to hear from you.");
        let message = ToClient::Whispered { from, to: self.name_of(other), text };
        self.send(conn, &message);
        if other != conn {
            self.send(other, &message);
        }
        Ok(())
    }
}
