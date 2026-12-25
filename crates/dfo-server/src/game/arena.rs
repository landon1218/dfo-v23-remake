//! Duel rooms, in which players meet before they fight, and the tournament. The ways to fight, the arenas, the
//! sparring partners and the eight places of a room are the original's. It had channels of their own for this and
//! kept its tournaments on its server: that one can look for a room from any town, and how a tournament goes, is ours.

use super::{
    duel::{Contest, Who, ticks},
    *,
};
use anyhow::ensure;
use dfo_protocol::{ArenaStep, Badge, CUP, Cup, DuelMode, Entrant, ROOM_SEATS, RoomCard, Seat, WATCHES};

/// Ours: how long one waits for the first round of a tournament, and for each after it.
const FIRST_ROUND_MS: u32 = 5000;
const NEXT_ROUND_MS: u32 = 12_000;
/// Ours: how long the result of a tournament can be seen.
const KEPT_MS: u32 = 120_000;
/// Ours: Victory Points for the winner of a tournament, for whoever lost the last fight, and for the others.
const PRIZES: [u32; 3] = [30, 15, 5];

struct Sitting {
    who: Who,
    side: u8,
    ready: bool,
}

pub(super) struct DuelRoom {
    name: String,
    password: String,
    mode: DuelMode,
    map: i32,
    /// Whether sparring partners fight.
    spar: bool,
    seats: Vec<Sitting>,
    run: Option<u32>,
    war: Option<[i64; 2]>,
}

impl DuelRoom {
    fn players(&self) -> impl Iterator<Item = Conn> {
        self.seats.iter().filter_map(|s| if let Who::Player(conn) = s.who { Some(conn) } else { None })
    }

    fn master(&self) -> Option<Conn> {
        self.players().next()
    }

    fn sitting(&mut self, conn: Conn) -> Option<&mut Sitting> {
        self.seats.iter_mut().find(|s| s.who == Who::Player(conn))
    }

    /// The side with the fewest.
    fn emptiest(&self) -> u8 {
        let many = |side: u8| self.seats.iter().filter(|s| s.side == side).count();
        (0..self.mode.sides().min(2)).min_by_key(|side| many(*side)).unwrap_or(0)
    }
}

/// One who takes part in the tournament. What they look like is kept, in case they leave.
struct Entry {
    who: Who,
    card: Entrant,
}

struct Match {
    pair: [u8; 2],
    winner: Option<u8>,
}

#[derive(Default)]
pub(super) struct Tournament {
    entries: Vec<Entry>,
    rounds: Vec<Vec<u8>>,
    matches: Vec<Match>,
    going: bool,
    /// When the next round begins, or when it is forgotten after its end.
    next: Option<u64>,
}

impl Game {
    pub(super) fn arena(&mut self, conn: Conn, step: ArenaStep) -> Result<()> {
        match step {
            ArenaStep::Look => self.send_arenas(conn),
            ArenaStep::Open { name, mode, password } => self.open_room(conn, &name, mode, password, None)?,
            ArenaStep::Join { room, password } => self.join_room(conn, room, &password)?,
            ArenaStep::Leave => self.leave_room(conn),
            ArenaStep::EnterCup => self.enter_cup(conn)?,
            ArenaStep::LeaveCup => {
                ensure!(!self.cup.going, "The tournament has already begun.");
                self.leave_cup(conn);
                self.send_arenas(conn);
            }
            ArenaStep::StartCup => self.start_cup(conn)?,
            _ => self.in_room(conn, step)?,
        }
        Ok(())
    }

    // ---- rooms ----

    fn my_room(&self, conn: Conn) -> Result<u32> {
        let id = self.playing(conn)?.room.context("You are not in a duel room.")?;
        ensure!(self.rooms.contains_key(&id), "That room is closed.");
        Ok(id)
    }

    fn fighting(&self, room: &DuelRoom) -> bool {
        room.run.is_some_and(|run| self.runs.contains_key(&run))
    }

    pub(super) fn open_room(&mut self, conn: Conn, name: &str, mode: DuelMode, password: String, war: Option<[i64; 2]>) -> Result<()> {
        ensure!(matches!(self.playing(conn)?.at, Where::Town(..)), "You can only do that in town.");
        self.leave_room(conn);
        let own = format!("{}'s Room", self.playing(conn)?.save.name);
        let name: String = name.trim().chars().filter(|c| !c.is_control()).take(24).collect();
        let name = if name.is_empty() { own } else { self.rules.manners.clean(&name) };
        let id = self.fresh_id();
        let mine = self.my_guild(conn).ok().map(|g| g.0);
        let side = war.and_then(|g| g.iter().position(|g| Some(*g) == mine)).unwrap_or(0) as u8;
        let first = Sitting { who: Who::Player(conn), side, ready: true };
        let password = password.trim().chars().take(12).collect();
        let room = DuelRoom { name, password, mode, map: 0, spar: true, seats: vec![first], run: None, war };
        self.rooms.insert(id, room);
        self.playing_mut(conn)?.room = Some(id);
        self.room_changed(id);
        Ok(())
    }

    pub(super) fn join_room(&mut self, conn: Conn, id: u32, password: &str) -> Result<()> {
        let play = self.playing(conn)?;
        ensure!(matches!(play.at, Where::Town(..)), "You can only do that in town.");
        let (asked, before, guild) = (play.room_invite == Some(id), play.room, self.my_guild(conn).ok().map(|g| g.0));
        if before == Some(id) {
            return Ok(());
        }
        let room = self.rooms.get(&id).context("That room is closed.")?;
        ensure!(room.password.is_empty() || asked || room.password == password.trim(), "That is not the password.");
        ensure!(room.seats.len() < ROOM_SEATS, "That room is full.");
        // In a war one fights for one's guild.
        let side = match room.war {
            Some(guilds) => {
                let side = guilds.iter().position(|g| Some(*g) == guild);
                side.context("Only members of the two guilds can come in here.")? as u8
            }
            None => room.emptiest(),
        };
        self.leave_room(conn);
        let room = self.rooms.get_mut(&id).context("That room is closed.")?;
        room.seats.push(Sitting { who: Who::Player(conn), side, ready: false });
        let play = self.playing_mut(conn)?;
        (play.room, play.room_invite) = (Some(id), None);
        self.room_changed(id);
        Ok(())
    }

    pub(super) fn leave_room(&mut self, conn: Conn) {
        let Some(id) = self.playing_mut(conn).ok().and_then(|p| p.room.take()) else { return };
        self.send(conn, &ToClient::Room(None));
        let Some(room) = self.rooms.get_mut(&id) else { return };
        room.seats.retain(|s| s.who != Who::Player(conn));
        match room.master() {
            None => {
                self.rooms.remove(&id);
            }
            Some(master) => {
                room.sitting(master).into_iter().for_each(|s| s.ready = true);
                self.room_changed(id);
            }
        }
    }

    /// What one can do once one is in a room.
    fn in_room(&mut self, conn: Conn, step: ArenaStep) -> Result<()> {
        let id = self.my_room(conn)?;
        let partners = self.duels.partners.len();
        let maps: Vec<(i32, bool)> = self.duels.arenas.iter().map(|a| (a.number, a.deathmatch)).collect();
        let busy = self.fighting(&self.rooms[&id]);
        let room = self.rooms.get_mut(&id).context("That room is closed.")?;
        let master = room.master() == Some(conn);
        let talks = matches!(step, ArenaStep::Say { .. });
        ensure!(talks || !busy, "Wait until the duel is over.");
        let only_master = "Only the Room Master can do that.";
        // Whatever changes the terms, the others have to agree again.
        let mut anew = false;
        match step {
            ArenaStep::Mode { mode } => {
                ensure!(master, only_master);
                ensure!(room.war.is_none() || !mode.everyone_alone(), "Guilds fight side by side.");
                if mode.returns() != room.mode.returns() {
                    room.map = 0;
                }
                room.mode = mode;
                for s in &mut room.seats {
                    if s.side != WATCHES && s.side >= mode.sides() {
                        s.side = 0;
                    }
                }
                anew = true;
            }
            ArenaStep::Map { map } => {
                ensure!(master, only_master);
                ensure!(map == 0 || maps.contains(&(map, room.mode.returns())), "One cannot fight there like that.");
                room.map = map;
                anew = true;
            }
            ArenaStep::Side { seat, side } => {
                let (war, sides) = (room.war.is_some(), room.mode.sides());
                let s = room.seats.get_mut(usize::from(seat)).context("Nobody sits there.")?;
                let own = s.who == Who::Player(conn);
                ensure!(own || master, only_master);
                ensure!(side == WATCHES || side < sides, "There is no such side.");
                ensure!(!war || side == WATCHES || own, "In a war everyone fights for their guild.");
                ensure!(side != WATCHES || matches!(s.who, Who::Player(_)), "Sparring partners are here to fight.");
                let guilds = room.war;
                let mine = self.my_guild(conn).ok().map(|g| g.0);
                let of = guilds.and_then(|g| g.iter().position(|g| Some(*g) == mine)).map(|s| s as u8);
                let room = self.rooms.get_mut(&id).context("That room is closed.")?;
                room.seats[usize::from(seat)].side = if side == WATCHES { side } else { of.unwrap_or(side) };
            }
            ArenaStep::Ready { ready } => {
                if !master && let Some(s) = room.sitting(conn) {
                    s.ready = ready;
                }
            }
            ArenaStep::Invite { name } => {
                let title = room.name.clone();
                let other = self.find_player(&name).with_context(|| format!("{name} is not online."))?;
                let from = self.playing(conn)?.save.name.clone();
                let them = self.playing(other)?;
                ensure!(other != conn && them.room != Some(id), "They are already here.");
                let blocked = them.save.blocked.iter().any(|b| b.eq_ignore_ascii_case(&from));
                ensure!(!blocked, "{name} is not accepting invitations from you.");
                let theirs = them.save.name.clone();
                self.playing_mut(other)?.room_invite = Some(id);
                self.send(other, &ToClient::RoomInvite { from, room: id, name: title });
                self.notice(conn, format!("Invited {theirs} to the duel room."));
                return Ok(());
            }
            ArenaStep::Partner { which, side } => {
                ensure!(master, only_master);
                ensure!(room.war.is_none(), "A war is between the members of the guilds.");
                ensure!(usize::from(which) < partners, "There is no such sparring partner.");
                ensure!(room.seats.len() < ROOM_SEATS, "The room is full.");
                let side = if side < room.mode.sides() { side } else { room.emptiest() };
                room.seats.push(Sitting { who: Who::Partner(which), side, ready: true });
            }
            ArenaStep::Spar { fight } => {
                ensure!(master, only_master);
                room.spar = fight;
            }
            ArenaStep::Dismiss { seat } => {
                ensure!(master, only_master);
                let s = room.seats.get(usize::from(seat)).context("Nobody sits there.")?;
                match s.who {
                    Who::Partner(_) => {
                        room.seats.remove(usize::from(seat));
                    }
                    Who::Player(them) => {
                        ensure!(them != conn, "Leave the room instead.");
                        self.notice(them, "The Room Master has asked you to leave the duel room.".into());
                        self.leave_room(them);
                        return Ok(());
                    }
                }
            }
            ArenaStep::Start => {
                ensure!(master, only_master);
                return self.start_room(id);
            }
            ArenaStep::Say { text } => {
                let text: String = text.trim().chars().filter(|c| !c.is_control()).take(200).collect();
                let everyone: Vec<Conn> = room.players().collect();
                if !text.is_empty() {
                    let (from, text) = (self.playing(conn)?.save.name.clone(), self.rules.manners.clean(&text));
                    let said = ToClient::RoomSaid { from, text };
                    everyone.into_iter().for_each(|c| self.send(c, &said));
                }
                return Ok(());
            }
            _ => bail!("That is not done in a duel room."),
        }
        if anew && let Some(room) = self.rooms.get_mut(&id) {
            for s in room.seats.iter_mut().filter(|s| matches!(s.who, Who::Player(c) if c != conn)) {
                s.ready = false;
            }
        }
        self.room_changed(id);
        Ok(())
    }

    fn start_room(&mut self, id: u32) -> Result<()> {
        let room = self.rooms.get(&id).context("That room is closed.")?;
        let watches = |s: &&Sitting| s.side == WATCHES;
        ensure!(room.seats.iter().all(|s| s.ready || s.side == WATCHES), "Not everyone is ready.");
        let watchers = room.seats.iter().filter(watches).filter_map(|s| match s.who {
            Who::Player(conn) => Some(conn),
            Who::Partner(_) => None,
        });
        let alone = room.mode.everyone_alone();
        let fights = room.seats.iter().filter(|s| s.side != WATCHES);
        let sides: Vec<(Who, u8)> =
            fights.enumerate().map(|(n, s)| (s.who, if alone { n as u8 } else { s.side })).collect();
        ensure!(sides.iter().any(|(_, side)| *side != sides[0].1), "There has to be somebody to fight against.");
        let contest = Contest {
            map: room.map,
            watchers: watchers.collect(),
            spar: room.spar,
            war: room.war,
            ..Contest::new(room.mode, sides)
        };
        for conn in room.players() {
            let play = self.playing(conn)?;
            ensure!(matches!(play.at, Where::Town(..)), "{} is not in town.", play.save.name);
        }
        let run = self.begin_duel(contest)?;
        if let Some(room) = self.rooms.get_mut(&id) {
            room.run = Some(run);
            let master = room.master();
            for s in &mut room.seats {
                s.ready = matches!(s.who, Who::Partner(_)) || Some(s.who) == master.map(Who::Player);
            }
        }
        self.room_changed(id);
        Ok(())
    }

    fn badge_of(&self, guild: i64) -> Badge {
        let guild = self.guilds.get(&guild);
        Badge { guild: guild.map_or_else(|| "?".into(), |g| g.name.clone()), mark: guild.map_or(0, |g| g.mark) }
    }

    fn seat(&self, s: &Sitting) -> Option<Seat> {
        let (side, ready) = (s.side, s.ready);
        Some(match s.who {
            Who::Player(conn) => {
                let p = self.playing(conn).ok()?;
                Seat {
                    name: p.save.name.clone(),
                    job: p.save.job,
                    grow_type: p.save.grow_type,
                    level: p.level,
                    rank: self.rank_of(p),
                    side,
                    ready,
                    partner: None,
                }
            }
            Who::Partner(which) => {
                let body = self.partner(which)?;
                let who = &body.role.as_ref()?.who;
                Seat {
                    name: who.name.trim().to_owned(),
                    job: who.job,
                    grow_type: who.grow_type as u8,
                    level: who.level,
                    rank: 0,
                    side,
                    ready,
                    partner: Some(self.duels.partners.get(usize::from(which))?.0 as u8),
                }
            }
        })
    }

    fn room_card(&self, id: u32, room: &DuelRoom) -> dfo_protocol::DuelRoom {
        dfo_protocol::DuelRoom {
            id,
            name: room.name.clone(),
            mode: room.mode,
            map: room.map,
            locked: !room.password.is_empty(),
            fighting: self.fighting(room),
            spar: room.spar,
            war: room.war.map(|g| g.map(|g| self.badge_of(g))),
            seats: room.seats.iter().filter_map(|s| self.seat(s)).collect(),
            you: 0,
        }
    }

    /// Tell everyone in it what it looks like now.
    fn room_changed(&self, id: u32) {
        let Some(room) = self.rooms.get(&id) else { return };
        let card = self.room_card(id, room);
        for (n, s) in room.seats.iter().enumerate() {
            if let Who::Player(conn) = s.who {
                self.send(conn, &ToClient::Room(Some(dfo_protocol::DuelRoom { you: n as u8, ..card.clone() })));
            }
        }
    }

    /// Some duel is over.
    pub(super) fn rooms_changed(&self) {
        self.rooms.keys().for_each(|id| self.room_changed(*id));
    }

    fn send_arenas(&self, conn: Conn) {
        let card = |(id, r): (&u32, &DuelRoom)| RoomCard {
            id: *id,
            name: r.name.clone(),
            master: r.master().and_then(|c| self.playing(c).ok()).map(|p| p.save.name.clone()).unwrap_or_default(),
            mode: r.mode,
            map: r.map,
            seats: r.seats.len() as u8,
            locked: !r.password.is_empty(),
            fighting: self.fighting(r),
            war: r.war.map(|g| g.map(|g| self.badge_of(g))),
        };
        let rooms = self.rooms.iter().map(card).collect();
        self.send(conn, &ToClient::Arenas { rooms, cup: self.cup_card(conn) });
    }

    // ---- the tournament ----

    fn cup_card(&self, conn: Conn) -> Cup {
        let cup = &self.cup;
        let first = cup.entries.iter().find_map(|e| if let Who::Player(c) = e.who { Some(c) } else { None });
        let left = cup.next.filter(|_| cup.going).map_or(0, |next| next.saturating_sub(self.tick));
        Cup {
            entrants: cup.entries.iter().map(|e| e.card.clone()).collect(),
            rounds: cup.rounds.clone(),
            mine: cup.entries.iter().any(|e| e.who == Who::Player(conn)),
            master: first == Some(conn),
            going: cup.going,
            next_ms: (left * 1000 / u64::from(TICKS_PER_SECOND)) as u32,
        }
    }

    /// Whoever takes part sees how it goes.
    fn tell_cup(&self) {
        for entry in &self.cup.entries {
            if let Who::Player(conn) = entry.who {
                self.send_arenas(conn);
            }
        }
    }

    fn cup_says(&self, text: &str) {
        for entry in &self.cup.entries {
            if let Who::Player(conn) = entry.who {
                self.notice(conn, text.to_owned());
            }
        }
    }

    fn enter_cup(&mut self, conn: Conn) -> Result<()> {
        ensure!(matches!(self.playing(conn)?.at, Where::Town(..)), "You can only do that in town.");
        ensure!(!self.cup.going, "The tournament has already begun.");
        if !self.cup.rounds.is_empty() {
            // The last one is over and done with.
            self.cup = Tournament::default();
        }
        ensure!(self.cup.entries.len() < CUP, "There is no room left in this tournament.");
        if !self.cup.entries.iter().any(|e| e.who == Who::Player(conn)) {
            let p = self.playing(conn)?;
            let card = Entrant {
                name: p.save.name.clone(),
                job: p.save.job,
                level: p.level,
                rank: self.rank_of(p),
                partner: None,
            };
            self.cup.entries.push(Entry { who: Who::Player(conn), card });
        }
        self.tell_cup();
        Ok(())
    }

    /// Before it begins one simply does not take part. After that one's place stays, and whoever meets it has won.
    pub(super) fn leave_cup(&mut self, conn: Conn) {
        if !self.cup.entries.iter().any(|e| e.who == Who::Player(conn)) {
            return;
        }
        if self.cup.rounds.is_empty() {
            self.cup.entries.retain(|e| e.who != Who::Player(conn));
        } else if let Some(e) = self.cup.entries.iter_mut().find(|e| e.who == Who::Player(conn)) {
            // Nobody has this number.
            e.who = Who::Player(Conn::MAX);
        }
        self.tell_cup();
    }

    fn start_cup(&mut self, conn: Conn) -> Result<()> {
        ensure!(!self.cup.going && self.cup.rounds.is_empty(), "The tournament has already begun.");
        ensure!(self.cup_card(conn).master, "Whoever entered first begins the tournament.");
        // Four or eight. Sparring partners take the places that are left, each only once.
        let many = if self.cup.entries.len() <= CUP / 2 { CUP / 2 } else { CUP };
        let mut partners: Vec<u8> = (0..self.duels.partners.len() as u8).collect();
        while self.cup.entries.len() < many && !partners.is_empty() {
            let which = partners.swap_remove(self.rng.below(partners.len() as u32) as usize);
            let Some(seat) = self.seat(&Sitting { who: Who::Partner(which), side: 0, ready: true }) else { continue };
            let card = Entrant { name: seat.name, job: seat.job, level: seat.level, rank: 0, partner: seat.partner };
            self.cup.entries.push(Entry { who: Who::Partner(which), card });
        }
        ensure!(self.cup.entries.len() == many, "There are not enough fighters for a tournament.");
        for i in (1..many).rev() {
            let j = self.rng.below(i as u32 + 1) as usize;
            self.cup.entries.swap(i, j);
        }
        self.cup.rounds = vec![(0..many as u8).collect()];
        (self.cup.going, self.cup.next) = (true, Some(self.tick + ticks(FIRST_ROUND_MS)));
        self.cup_says("The tournament begins. Stay in town until your fight.");
        self.tell_cup();
        Ok(())
    }

    /// Begin a round once its time has come, and go on when all of it is decided.
    pub(super) fn run_cup(&mut self) {
        let due = self.cup.next.is_some_and(|next| self.tick >= next);
        if !self.cup.going {
            if due {
                self.cup = Tournament::default();
            }
            return;
        }
        if !due {
            return;
        }
        self.cup.next = None;
        let round = self.cup.rounds.last().cloned().unwrap_or_default();
        self.cup.matches = round.chunks_exact(2).map(|p| Match { pair: [p[0], p[1]], winner: None }).collect();
        for of in 0..self.cup.matches.len() {
            let pair = self.cup.matches[of].pair;
            let who = pair.map(|n| self.cup.entries[usize::from(n)].who);
            let here = who.map(|who| match who {
                Who::Player(c) => self.playing(c).is_ok_and(|p| matches!(p.at, Where::Town(..))),
                Who::Partner(_) => true,
            });
            let people = who.iter().any(|w| matches!(w, Who::Player(_)));
            if here == [true; 2] && people {
                let sides = vec![(who[0], 0), (who[1], 1)];
                match self.begin_duel(Contest { cup: Some(of), ..Contest::new(DuelMode::Team, sides) }) {
                    Ok(_) => continue,
                    Err(e) => eprintln!("a fight of the tournament: {e:#}"),
                }
            }
            // Whoever is not there has lost. What sparring partners do among themselves is left to chance.
            let lot = self.rng.below(2) as u8;
            let winner = match here {
                [true, false] => 0,
                [false, true] => 1,
                _ => lot,
            };
            self.cup_decided(of, Some(winner));
        }
    }

    /// A fight of the tournament is over. Without a winner the lot decides.
    pub(super) fn cup_decided(&mut self, of: usize, winner: Option<u8>) {
        let lot = self.rng.below(2) as u8;
        let Some(m) = self.cup.matches.get_mut(of).filter(|m| m.winner.is_none()) else { return };
        m.winner = Some(m.pair[usize::from(winner.unwrap_or(lot).min(1))]);
        let through: Option<Vec<u8>> = self.cup.matches.iter().map(|m| m.winner).collect();
        let Some(through) = through else { return self.tell_cup() };
        let last = through.len() == 1;
        self.cup.rounds.push(through);
        self.cup.matches.clear();
        if last {
            self.end_cup();
        } else {
            self.cup.next = Some(self.tick + ticks(NEXT_ROUND_MS));
            self.cup_says("This round of the tournament is over. The next one begins in a moment.");
        }
        self.tell_cup();
    }

    fn end_cup(&mut self) {
        let of = |back: usize| self.cup.rounds.iter().rev().nth(back).cloned().unwrap_or_default();
        let (first, finals) = (of(0), of(1));
        let name = first.first().map(|n| self.cup.entries[usize::from(*n)].card.name.clone()).unwrap_or_default();
        self.cup_says(&format!("{name} has won the tournament!"));
        let players = self.cup.entries.iter().enumerate().filter_map(|(n, e)| match e.who {
            Who::Player(conn) => Some((n as u8, conn)),
            Who::Partner(_) => None,
        });
        for (n, conn) in players.collect::<Vec<_>>() {
            let prize = PRIZES[if first.contains(&n) { 0 } else if finals.contains(&n) { 1 } else { 2 }];
            if let Ok(play) = self.playing_mut(conn) {
                play.save.medals += prize;
                self.notice(conn, format!("You receive {prize} Victory Points for the tournament."));
                self.send_sheet(conn);
            }
        }
        (self.cup.going, self.cup.next) = (false, Some(self.tick + ticks(KEPT_MS)));
    }
}
