//! Duels between players, one against one or party against party. The arenas, the time, the ranks and the tables that
//! make all equal are the original's. What a duel is worth is not in its files and is ours: see [`Game::settle`].

use super::*;
use anyhow::ensure;
use dfo_data::Maze;
use dfo_protocol::{DuelEnd, Standing};

/// Ours: how long the picture of both sides stays. Then come the three numbers of
/// `common/etc/animation/pvpstartcount.ani`; with its "Fight!!" it begins.
const COUNTDOWN_MS: u32 = 1500 + 3480;
/// Ours: how long one sees the result before everyone goes back.
const RESULT_MS: u32 = 6000;
/// Ours: how many victories over equals take one to the next rank, and how many defeats cost what one victory gives.
const VICTORIES_PER_RANK: i64 = 5;
const DEFEATS_PER_VICTORY: i64 = 4;
/// Ours: Victory Points for the winners and the others.
const MEDALS: [u32; 2] = [10, 3];

pub(super) struct Duel {
    /// Everyone who still fights, with their side and rank.
    fighters: BTreeMap<Id, (u8, u8)>,
    begins: u64,
    ends: u64,
    /// When all go home, once it is decided.
    home: Option<u64>,
}

impl Duel {
    pub(super) fn fighting(&self, tick: u64) -> bool {
        self.home.is_none() && tick >= self.begins
    }

    /// The rank of the other side, on average.
    fn against(&self, side: u8) -> f32 {
        let others: Vec<f32> = self.fighters.values().filter(|(s, _)| *s != side).map(|(_, r)| f32::from(*r)).collect();
        others.iter().sum::<f32>() / others.len().max(1) as f32
    }
}

fn ticks(ms: u32) -> u64 {
    u64::from(ms) * u64::from(TICKS_PER_SECOND) / 1000
}

impl Game {
    pub(super) fn standing_of(&self, save: &Save) -> Standing {
        let rank = self.duels.rank(save.duel_points);
        Standing {
            rank,
            points: save.duel_points,
            span: self.duels.span(rank),
            won: save.duels[0],
            lost: save.duels[1],
        }
    }

    pub(super) fn duel_of(&self, conn: Conn) -> Option<&Duel> {
        let Where::Run(run, _) = self.playing(conn).ok()?.at else { return None };
        self.runs.get(&run)?.duel.as_ref()
    }

    pub(super) fn challenge(&mut self, conn: Conn, name: &str) -> Result<()> {
        let other = self.find_player(name).with_context(|| format!("{name} is not in the game."))?;
        ensure!(other != conn, "You cannot fight yourself.");
        let (at, from) = (self.playing(conn)?.at, self.playing(conn)?.save.name.clone());
        ensure!(matches!(at, Where::Town(..)) && self.playing(other)?.at == at, "{name} is not here.");
        let blocked = self.playing(other)?.save.blocked.iter().any(|b| b.eq_ignore_ascii_case(&from));
        ensure!(!blocked, "{name} does not want to fight.");
        self.playing_mut(other)?.challenged_by = Some(conn);
        self.send(other, &ToClient::Challenged { from });
        self.notice(conn, format!("You challenged {name}."));
        Ok(())
    }

    pub(super) fn answer_challenge(&mut self, conn: Conn, from: &str, accept: bool) -> Result<()> {
        let asked = self.playing_mut(conn)?.challenged_by.take().context("Nobody challenged you.")?;
        let theirs = self.playing(asked).map(|p| p.save.name.clone()).unwrap_or_default();
        ensure!(theirs.eq_ignore_ascii_case(from), "They no longer want to fight.");
        if !accept {
            let name = self.playing(conn)?.save.name.clone();
            self.notice(asked, format!("{name} does not want to fight."));
            return Ok(());
        }
        let at = self.playing(conn)?.at;
        ensure!(matches!(at, Where::Town(..)) && self.playing(asked)?.at == at, "{from} is not here.");
        self.begin_duel([asked, conn])
    }

    /// Whoever leads a party brings along those who are in the same place, unless it is the other's party too.
    fn side(&self, leader: Conn, other: Conn) -> Vec<Conn> {
        let party = self.playing(leader).ok().and_then(|p| self.parties.get(&p.party?));
        let at = self.playing(leader).ok().map(|p| p.at);
        match party.filter(|p| p.leader == leader && !p.members.contains(&other)) {
            Some(p) => p.members.iter().copied().filter(|&c| self.playing(c).ok().map(|p| p.at) == at).collect(),
            None => vec![leader],
        }
    }

    fn begin_duel(&mut self, leaders: [Conn; 2]) -> Result<()> {
        let sides = [self.side(leaders[0], leaders[1]), self.side(leaders[1], leaders[0])];
        let many = sides[0].len() + sides[1].len();
        for conn in sides.iter().flatten() {
            self.leave_table(*conn);
        }
        let fits = |a: &&dfo_data::Arena| (a.players[0]..=a.players[1]).contains(&many);
        let arenas: Vec<_> = self.duels.arenas.iter().filter(fits).cloned().collect();
        ensure!(!arenas.is_empty(), "There is no arena for {many} fighters.");
        let arena = &arenas[self.rng.below(arenas.len() as u32) as usize];

        let (run, cell) = (self.fresh_id(), [0, 0]);
        let mut scene = self.scene(arena.map.clone(), 0, 1)?;
        scene.room.equality = Some(self.duels.equality.clone());
        let mut fighters = BTreeMap::new();
        for (side, conns) in (0u8..).zip(&sides) {
            for play in conns.iter().filter_map(|c| self.playing(*c).ok()) {
                fighters.insert(play.me, (side, self.duels.rank(play.save.duel_points)));
            }
        }
        let begins = self.tick + ticks(COUNTDOWN_MS);
        let duel = Duel { begins, ends: begins + ticks(self.duels.ms as u32), home: None, fighters };
        let cards = duel.fighters.iter().map(|(id, (side, _))| (*id, *side)).collect();
        let kind = PlaceKind::Duel { sides: cards, wait_ms: COUNTDOWN_MS, ms: self.duels.ms as u32 };
        // One room with no way out of it but the end.
        let maze = Maze { size: [1, 1], doors: vec![0], starts: vec![cell], bosses: vec![cell], ..Maze::default() };
        let dungeon = Dungeon { mazes: vec![maze], ..Dungeon::default() };
        let new = Run {
            index: 0,
            dungeon: Arc::new(dungeon),
            difficulty: 0,
            maze: 0,
            boss: cell,
            maps: HashMap::new(),
            started: self.tick,
            cleared: false,
            tally: Tally::default(),
            gains: BTreeMap::new(),
            turned: BTreeMap::new(),
            duel: Some(duel),
            hell: None,
            plan: super::layout::Plan::default(),
            said: Default::default(),
        };
        self.runs.insert(run, new);
        let at = Where::Run(run, cell);
        self.scenes.insert(at, scene);

        for (side, conns) in sides.iter().enumerate() {
            let [x, y, w, h] = arena.sides[side];
            for (n, &conn) in conns.iter().enumerate() {
                let Ok((from, me, job)) = self.playing(conn).map(|p| (p.at, p.me, p.save.job)) else { continue };
                let awakening = self.class(job).map(|c| c.awakening()).unwrap_or_default();
                let Some(mut actor) = self.take_out(from, me) else { continue };
                let Some(scene) = self.scenes.get(&at) else { continue };
                let row = (n as f32 + 0.5) / conns.len() as f32;
                let aim = [x + w * 0.5, y + h * row];
                let spot = free_spot(&scene.room.ground, &scene.map, actor.body.reach, aim);
                (actor.pos, actor.left) = ([spot[0], spot[1], 0.0], side == 1);
                actor.revive(1.0);
                (actor.team, actor.control) = (CHARACTERS + side as u8, Control::default());
                self.put_in(conn, at, actor, kind.clone());
                let waits = self.duels.waits;
                if let Some(actor) = self.actor(conn) {
                    actor.climb(100.0, waits, &awakening);
                }
                self.send_sheet(conn);
                self.tidy(from);
            }
        }
        Ok(())
    }

    /// Whether it is decided, and whether everyone has seen that.
    pub(super) fn check_duel(&mut self, at: Where, run: u32) {
        let (Some(scene), Some(duel)) = (self.scenes.get(&at), self.runs.get(&run).and_then(|r| r.duel.as_ref())) else {
            return;
        };
        if let Some(home) = duel.home {
            if self.tick >= home {
                for conn in scene.players.values().copied().collect::<Vec<_>>() {
                    if let Err(e) = self.leave_dungeon(conn) {
                        eprintln!("home from a duel: {e:#}");
                    }
                }
            }
            return;
        }
        // The share of their health that each side has left. Whoever went away has none.
        let mut left = [(0.0, 0.0f32); 2];
        for (id, (side, _)) in &duel.fighters {
            let share = scene.room.actors.get(id).map_or(0.0, |a| (a.hp / a.stats.hp_max.max(1.0)).max(0.0));
            let sum = &mut left[usize::from(*side)];
            *sum = (sum.0 + share, sum.1 + 1.0);
        }
        let [ours, theirs] = left.map(|(sum, many)| sum / many.max(1.0));
        let winner = match (ours > 0.0, theirs > 0.0) {
            (true, true) if self.tick < duel.ends => return,
            // Ours: once the time is up, whoever has more health left wins.
            _ if (ours - theirs).abs() < 0.001 => None,
            _ => Some(u8::from(theirs > ours)),
        };
        self.settle(at, run, winner);
    }

    /// Give everyone their due.
    fn settle(&mut self, at: Where, run: u32, winner: Option<u8>) {
        let players = self.scenes.get(&at).map(|s| s.players.clone()).unwrap_or_default();
        for (id, conn) in players {
            self.book(run, id, conn, winner);
            self.send_sheet(conn);
        }
        let home = self.tick + ticks(RESULT_MS);
        if let Some(duel) = self.runs.get_mut(&run).and_then(|r| r.duel.as_mut()) {
            duel.home = Some(home);
        }
    }

    /// Whoever beats those above them gains more, and whoever loses to those below loses more.
    fn book(&mut self, run: u32, id: Id, conn: Conn, winner: Option<u8>) {
        let Some(duel) = self.runs.get(&run).and_then(|r| r.duel.as_ref()) else { return };
        let Some(&(side, rank)) = duel.fighters.get(&id) else { return };
        let above = duel.against(side) - f32::from(rank);
        let [from, to] = self.duels.span(rank);
        let one = (to - from).max(1) as f32 / VICTORIES_PER_RANK as f32;
        let (points, medals) = match winner {
            Some(w) if w == side => (one * (1.0 + above * 0.1).clamp(0.5, 2.0), MEDALS[0]),
            Some(_) => (-one / DEFEATS_PER_VICTORY as f32 * (1.0 - above * 0.1).clamp(0.5, 2.0), MEDALS[1]),
            None => (0.0, MEDALS[1]),
        };
        let Ok(play) = self.playing_mut(conn) else { return };
        let before = play.save.duel_points;
        play.save.duel_points = (before + points as i64).max(0);
        play.save.medals += medals;
        match winner {
            Some(w) if w == side => play.save.duels[0] += 1,
            Some(_) => play.save.duels[1] += 1,
            None => {}
        }
        let now = play.save.duel_points;
        let ranks = [before, now].map(|p| self.duels.rank(p));
        self.send(conn, &ToClient::DuelOver(DuelEnd { winner, points: now - before, medals, ranks }));
    }

    /// Whoever goes away before it is decided has lost.
    pub(super) fn forfeit(&mut self, conn: Conn) {
        let Ok((Where::Run(run, _), me)) = self.playing(conn).map(|p| (p.at, p.me)) else { return };
        let Some(duel) = self.runs.get(&run).and_then(|r| r.duel.as_ref()).filter(|d| d.home.is_none()) else { return };
        if let Some((side, _)) = duel.fighters.get(&me) {
            let other = 1 - side;
            self.book(run, me, conn, Some(other));
        }
    }
}
