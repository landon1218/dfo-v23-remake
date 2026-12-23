//! The score of a dungeon run, and what there is for finishing it.

use super::{Conn, Game, MONSTERS, Where, services::{Source, now}};
use crate::rules::{Group, kill_exp};
use anyhow::{Context, Result, bail, ensure};
use dfo_protocol::{CARDS, Ending, Prize, Score, ToClient};
use dfo_sim::{Event, Id, Rank, TICKS_PER_SECOND, Tally, Who};

fn score(tally: &Tally) -> Score {
    Score {
        style: tally.style(),
        technique: tally.technique(),
        loss: tally.loss(),
        total: tally.total(),
        rank: tally.rank(),
    }
}

impl Game {
    /// `more` is how many monsters have just turned up.
    pub(super) fn count_score(&mut self, at: Where, more: u32, events: &[Event]) {
        let Where::Run(run, _) = at else { return };
        let (Some(scene), Some(r)) = (self.scenes.get(&at), self.runs.get_mut(&run)) else { return };
        if r.cleared {
            return;
        }
        let who = |id: Id| match scene.room.actors.get(&id) {
            _ if scene.players.contains_key(&id) => Who::Player,
            Some(a) if a.team == MONSTERS && a.by_computer() => Who::Monster,
            _ => Who::Other,
        };
        r.tally.monsters += more;
        if r.tally.step(events, who) || more > 0 {
            let score = score(&r.tally);
            self.broadcast(at, &ToClient::Score(score));
        }
    }

    pub(super) fn send_score(&self, conn: Conn, run: u32) {
        if let Some(r) = self.runs.get(&run) {
            self.send(conn, &ToClient::Score(score(&r.tally)));
        }
    }

    pub(super) fn finish_run(&mut self, at: Where, run: u32) {
        let (Some(scene), Some(r)) = (self.scenes.get(&at), self.runs.get_mut(&run)) else { return };
        let players: Vec<(Id, Conn)> = scene.players.iter().map(|(id, conn)| (*id, *conn)).collect();
        r.cleared = true;
        r.tally.finish();
        let (index, hard, level, min_level, d_name, score) = (
            r.index,
            r.difficulty,
            r.dungeon.basis_level,
            r.dungeon.min_level,
            r.dungeon.name.clone(),
            score(&r.tally),
        );
        let dungeon_tier_level = level.max(min_level);
        let seconds = ((self.tick - r.started) / u64::from(TICKS_PER_SECOND)) as u32;
        self.quest_clear(at, run, seconds, &score);
        let party = players.len();
        for (id, conn) in players {
            // Ours: finishing is worth ten kills.
            let own = self.playing(conn).map_or(level, |p| p.level);
            let worth = self.runs.get(&run).map_or(level, |r| r.level_for(own));
            let base = kill_exp(&self.library.tables, worth) * 10.0;
            let (alone, together) = (self.rules.exp(base, hard.into(), 1), self.rules.exp(base, hard.into(), party));
            let Some(gains) = self.runs.get_mut(&run).map(|r| std::mem::take(r.gains(id))) else { return };
            let exp = gains.exp + alone;
            let rank = (exp as f32 * self.rules.rank_bonus(score.rank)) as i64;
            // A potion doubles what the dungeon as a whole is worth.
            let event = if self.playing(conn).is_ok_and(|p| p.save.learning_until > now()) { together } else { 0 };
            let mut records = [false; 3];
            let mut player_level = u32::MAX;
            if let Ok(play) = self.playing_mut(conn) {
                player_level = play.level;
                // The original's tips say which rank opens Master's Road and King's Road.
                let needed = [Rank::F, Rank::B, Rank::S].get(usize::from(hard));
                let open = play.save.open_to(index);
                let next = if hard == open && needed.is_some_and(|r| score.rank >= *r) { open + 1 } else { open };
                play.save.opened.insert(index, next);
                let best = play.save.cleared.entry(index).or_insert(hard);
                *best = hard.max(*best);
                let best = play.save.records.entry(format!("{index}/{hard}")).or_insert([0.0, 0.0, f32::MAX]);
                records = [score.style > best[0], score.technique > best[1], score.loss < best[2]];
                *best = [best[0].max(score.style), best[1].max(score.technique), best[2].min(score.loss)];
            }
            if dungeon_tier_level >= player_level {
                let nx_reward = [100u32, 150, 200, 250][usize::from(hard).min(3)];
                self.award_nx(conn, nx_reward, &format!("Cleared {d_name}"));
            }
            self.send(conn, &ToClient::DungeonCleared(Ending {
                seconds,
                score,
                records,
                exp,
                bonuses: [rank, together - alone, 0, 0, 0, event, 0, 0],
                found: gains.found,
                card_price: self.rules.cards.price(worth),
            }));
            self.gain_exp(conn, together + rank + event);
        }
    }

    pub(super) fn pick_card(&mut self, conn: Conn, paid: bool, place: u8) -> Result<()> {
        let play = self.playing(conn)?;
        let (at, me, gold, own) = (play.at, play.me, play.save.gold, play.level);
        let Where::Run(run, _) = at else { bail!("There are no cards here.") };
        let party = self.scenes.get(&at).map_or(1, |s| s.players.len());
        let r = self.runs.get_mut(&run).filter(|r| r.cleared).context("There are no cards here yet.")?;
        ensure!(place < CARDS, "There is no such card.");
        ensure!(!r.turned.contains_key(&(paid, place)), "Somebody else took that card.");
        ensure!(!r.turned.iter().any(|((p, _), by)| *p == paid && *by == me), "You have taken a card already.");
        let (level, hard) = (r.level_for(own), usize::from(r.difficulty));
        let price = if paid { self.rules.cards.price(level) } else { 0 };
        ensure!(gold >= price, "That card costs {price} gold.");
        r.turned.insert((paid, place), me);

        let item = self.rules.cards.roll(paid, level, hard, &mut self.rng);
        let item = item.and_then(|(levels, rarity)| self.loot.read().ok()?.pick(Group::Equipment, levels, rarity, &mut self.rng));
        let one = self.rules.gold(level, &mut self.rng);
        let gold = if paid { 0 } else { self.rules.cards.gold(one, hard, party) };
        self.playing_mut(conn)?.save.gold -= price;
        self.earn(conn, gold);
        if let Some(item) = item {
            // Nothing is lost to a full bag: what does not fit waits.
            let item = self.fresh(item, 1, Source::Found);
            self.give(conn, item)?;
        }
        let prize = Prize { item: item.map(|item| (item, 1)), gold };
        self.broadcast(at, &ToClient::CardTurned { paid, place, by: me, prize });
        self.send_sheet(conn);
        Ok(())
    }

    /// Whoever leaves without choosing still gets a free card.
    pub(super) fn take_free_card(&mut self, conn: Conn) {
        let Ok(Where::Run(run, _)) = self.playing(conn).map(|p| p.at) else { return };
        let Some(r) = self.runs.get(&run).filter(|r| r.cleared) else { return };
        if let Some(place) = (0..CARDS).find(|place| !r.turned.contains_key(&(false, *place))) {
            // This is refused if they did choose.
            let _ = self.pick_card(conn, false, place);
        }
    }

    pub(super) fn go_on(&mut self, conn: Conn, again: bool) -> Result<()> {
        let Where::Run(run, _) = self.playing(conn)?.at else { bail!("You are not in a dungeon.") };
        let (index, difficulty, hell) = {
            let r = self.runs.get(&run).filter(|r| r.cleared).context("Finish this dungeon first.")?;
            (r.index, r.difficulty, r.hell.is_some())
        };
        if again {
            return self.enter_dungeon(conn, index, difficulty, hell);
        }
        let at = self.playing(conn)?.at;
        let mates: Vec<Conn> = self
            .playing(conn)?
            .party
            .and_then(|pid| self.parties.get(&pid))
            .filter(|p| p.leader == conn)
            .map(|p| p.members.iter().copied().filter(|&c| c != conn && self.playing(c).is_ok_and(|pl| pl.at == at)).collect())
            .unwrap_or_default();
        self.leave_dungeon(conn)?;
        for mate in mates {
            let _ = self.leave_dungeon(mate);
        }
        let choices = self.choices(conn)?;
        self.send(conn, &ToClient::Gate(choices));
        Ok(())
    }
}
