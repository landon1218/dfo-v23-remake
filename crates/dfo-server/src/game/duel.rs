//! Duels between players: one against one, party against party, or whatever a duel room or a tournament asks for. The
//! arenas, the times, the ranks and the tables that make all equal are the original's. What a duel is worth is not in
//! its files and is ours: see [`Game::settle`].

use super::*;
use anyhow::ensure;
use dfo_data::{Arena, Maze};
use dfo_protocol::{DuelEnd, DuelMode, DuelState, Fate, Fights, Standing, WATCHES};

/// Ours: how long the picture of both sides stays. Then come the three numbers of
/// `common/etc/animation/pvpstartcount.ani`; with its "Fight!!" it begins.
const COUNTDOWN_MS: u32 = 1500 + 3480;
/// Ours: how long one sees the result before everyone goes back.
const RESULT_MS: u32 = 6000;
/// Ours: how long after a bout of a relay the next one comes in, and how long one stays down in a deathmatch.
const NEXT_MS: u32 = 3000;
const DOWN_MS: u32 = 4000;
/// Ours: nobody can strike those who have just come back.
const SPARED_MS: f32 = 2000.0;
/// Ours: how many one has to strike down to win a deathmatch before its time is up. Teams need so many for each member.
const GOAL: u32 = 10;
const TEAM_GOAL: u32 = 5;
/// Ours: how many victories over equals take one to the next rank, and how many defeats cost what one victory gives.
const VICTORIES_PER_RANK: i64 = 5;
const DEFEATS_PER_VICTORY: i64 = 4;
/// Ours: Victory Points for the winners and the others.
const MEDALS: [u32; 2] = [10, 3];
/// Whoever runs away has lost to somebody, whoever that is.
const SOMEBODY: u8 = u8::MAX;
/// Ours: how well sparring partners play, as in a dungeon of this difficulty.
const PARTNERS_PLAY: usize = 2;

/// Somebody who can take part.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Who {
    Player(Conn),
    /// A sparring partner, by their place in the list.
    Partner(u8),
}

/// What is to be fought out.
pub(super) struct Contest {
    pub mode: DuelMode,
    /// Where, or 0 for anywhere that fits.
    pub map: i32,
    pub sides: Vec<(Who, u8)>,
    pub watchers: Vec<Conn>,
    /// Whether sparring partners fight at all.
    pub spar: bool,
    /// The match of the tournament that this is.
    pub cup: Option<usize>,
    /// The two guilds that settle something, side 0 and side 1.
    pub war: Option<[i64; 2]>,
}

impl Contest {
    pub fn new(mode: DuelMode, sides: Vec<(Who, u8)>) -> Self {
        Self { mode, map: 0, sides, watchers: Vec::new(), spar: true, cup: None, war: None }
    }
}

struct Fighter {
    name: String,
    side: u8,
    rank: u8,
    fate: Fate,
    /// The tick at which it comes back.
    back: u64,
    felled: u32,
    fell: u32,
    partner: bool,
}

pub(super) struct Duel {
    mode: DuelMode,
    arena: Arena,
    /// Everyone who takes part, in the order in which they take turns.
    fighters: Vec<(Id, Fighter)>,
    begins: u64,
    ends: u64,
    /// Of a relay: how long a bout takes, and when the next one comes in.
    bout: u64,
    next: Option<u64>,
    goal: u32,
    /// Points and rank are at stake. They are not where sparring partners take part.
    counts: bool,
    cup: Option<usize>,
    war: Option<[i64; 2]>,
    /// When all go home, once it is decided.
    home: Option<u64>,
}

/// What somebody in an arena may do right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Allowed {
    Nothing,
    /// Those who watch go where they like, unseen.
    Walking,
    Everything,
}

impl Duel {
    pub(super) fn allows(&self, id: Id, tick: u64) -> Allowed {
        match self.fighter(id) {
            None => Allowed::Walking,
            Some(f) if matches!(f.fate, Fate::Waits | Fate::Out) => Allowed::Walking,
            Some(f) if f.fate == Fate::Fights && self.home.is_none() && tick >= self.begins && self.next.is_none() => {
                Allowed::Everything
            }
            Some(_) => Allowed::Nothing,
        }
    }

    fn fighter(&self, id: Id) -> Option<&Fighter> {
        self.fighters.iter().find(|(i, _)| *i == id).map(|(_, f)| f)
    }

    fn fighter_mut(&mut self, id: Id) -> Option<&mut Fighter> {
        self.fighters.iter_mut().find(|(i, _)| *i == id).map(|(_, f)| f)
    }

    /// The rank of all other sides, on average.
    fn against(&self, side: u8) -> f32 {
        let others: Vec<f32> = self.fighters.iter().filter(|(_, f)| f.side != side).map(|(_, f)| f32::from(f.rank)).collect();
        others.iter().sum::<f32>() / others.len().max(1) as f32
    }

    /// Sides that still have somebody who has not left or fallen for good.
    fn sides_left(&self) -> Vec<u8> {
        let mut sides: Vec<u8> = self.fighters.iter().filter(|(_, f)| f.fate != Fate::Out).map(|(_, f)| f.side).collect();
        sides.sort_unstable();
        sides.dedup();
        sides
    }

    fn felled_by(&self, side: u8) -> u32 {
        self.fighters.iter().filter(|(_, f)| f.side == side).map(|(_, f)| f.felled).sum()
    }

    fn state(&self, tick: u64) -> DuelState {
        let fighters = self.fighters.iter().map(|(id, f)| Fights {
            id: *id,
            name: f.name.clone(),
            side: f.side,
            how: match f.fate {
                Fate::Returns(_) => Fate::Returns(millis(f.back.saturating_sub(tick))),
                other => other,
            },
            felled: f.felled,
            fell: f.fell,
        });
        DuelState { left_ms: millis(self.ends.saturating_sub(tick.max(self.begins))), fighters: fighters.collect(), goal: self.goal }
    }
}

pub(super) fn ticks(ms: u32) -> u64 {
    u64::from(ms) * u64::from(TICKS_PER_SECOND) / 1000
}

fn millis(ticks: u64) -> u32 {
    (ticks * 1000 / u64::from(TICKS_PER_SECOND)) as u32
}

/// The side with the most, unless two have the same.
fn first(mut sums: Vec<(u8, f32)>) -> Option<u8> {
    sums.sort_by(|a, b| b.1.total_cmp(&a.1));
    match &sums[..] {
        [] => None,
        [(side, _)] => Some(*side),
        [a, b, ..] => (a.1 - b.1 > 0.001).then_some(a.0),
    }
}

impl Game {
    /// The rank by one's points, or among the best the title by one's place.
    pub(super) fn rank_of(&self, play: &Play) -> u8 {
        let points = play.save.duel_points;
        let better = self.ladder.iter().filter(|(who, theirs)| **who != play.character && **theirs > points).count();
        self.duels.title(points, better)
    }

    /// Those with the highest ranks lose points every day.
    pub(super) fn fade(&mut self, conn: Conn, days: u64) {
        let Ok(play) = self.playing(conn) else { return };
        let points = play.save.duel_points;
        let left = self.duels.faded(points, days);
        if left < points {
            self.set_duel_points(conn, left);
            self.notice(conn, format!("{} Duel Points have faded since you were last here.", points - left));
        }
    }

    fn set_duel_points(&mut self, conn: Conn, points: i64) {
        let contended = self.duels.contended();
        let Ok(play) = self.playing_mut(conn) else { return };
        play.save.duel_points = points;
        let who = play.character;
        if points >= contended {
            self.ladder.insert(who, points);
        } else {
            self.ladder.remove(&who);
        }
    }

    pub(super) fn standing_of(&self, play: &Play) -> Standing {
        let save = &play.save;
        Standing {
            rank: self.rank_of(play),
            points: save.duel_points,
            // There is nothing left to rise to for those whose points fade.
            span: if self.duels.fades(save.duel_points) {
                [save.duel_points; 2]
            } else {
                self.duels.span(self.duels.rank(save.duel_points))
            },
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
        let sides = [(0, self.side(asked, conn)), (1, self.side(conn, asked))];
        let all = sides.into_iter().flat_map(|(side, conns)| conns.into_iter().map(move |c| (Who::Player(c), side)));
        self.begin_duel(Contest::new(DuelMode::Team, all.collect())).map(|_| ())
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

    /// The arenas for so many fighters.
    pub(super) fn arenas_for(&self, mode: DuelMode, many: usize) -> impl Iterator<Item = &Arena> {
        let fits = move |a: &&Arena| a.deathmatch == mode.returns() && (a.players[0]..=a.players[1]).contains(&many);
        self.duels.arenas.iter().filter(fits)
    }

    /// They take a while to read, and so many files of the original's that it is better done before one meets them.
    pub fn load_partners(&self) {
        let (library, all) = (self.library.clone(), self.duels.partners.clone());
        std::thread::spawn(move || {
            for (_, index) in all {
                if let Err(e) = library.fighter(index, None, PARTNERS_PLAY) {
                    eprintln!("sparring partner {index}: {e:#}");
                }
            }
        });
    }

    /// One of the sparring partners, by their place in the list.
    pub(super) fn partner(&self, which: u8) -> Option<Arc<Body>> {
        let (_, index) = self.duels.partners.get(usize::from(which))?;
        self.library.fighter(*index, None, PARTNERS_PLAY).inspect_err(|e| eprintln!("sparring partner {index}: {e:#}")).ok()
    }

    /// Take everyone to an arena. The number of the run comes back.
    pub(super) fn begin_duel(&mut self, contest: Contest) -> Result<u32> {
        let Contest { mode, map, sides, watchers, spar, cup, war } = contest;
        let many = sides.len();
        let players = || sides.iter().filter_map(|(who, _)| if let Who::Player(c) = who { Some(*c) } else { None });
        for conn in players().chain(watchers.iter().copied()).collect::<Vec<_>>() {
            ensure!(matches!(self.playing(conn)?.at, Where::Town(..)), "Somebody is not in town.");
            self.leave_table(conn);
        }
        let arenas: Vec<Arena> = self
            .arenas_for(mode, many)
            .filter(|a| (map == 0 || a.number == map) && (cup.is_none() || a.tournament))
            .cloned()
            .collect();
        ensure!(!arenas.is_empty(), "There is no arena for {many} fighters.");
        let arena = arenas[self.rng.below(arenas.len() as u32) as usize].clone();

        let (run, cell) = (self.fresh_id(), [0, 0]);
        let at = Where::Run(run, cell);
        let mut scene = self.scene(arena.map.clone(), 0, 1)?;
        scene.room.equality = Some(self.duels.equality.clone());
        // Sparring partners wait for the start as well.
        scene.room.asleep = true;
        let mut fighters = Vec::new();
        let mut partners = Vec::new();
        for (who, side) in &sides {
            let (id, name, rank) = match who {
                Who::Player(conn) => {
                    let p = self.playing(*conn)?;
                    (p.me, p.save.name.clone(), self.rank_of(p))
                }
                Who::Partner(which) => {
                    let body = self.partner(*which).context("There is no such sparring partner.")?;
                    let name = body.role.as_ref().map_or(&body.name, |r| &r.who.name).trim().to_owned();
                    let id = self.fresh_id();
                    partners.push((id, body, *side));
                    (id, name, 0)
                }
            };
            // In a relay only the first of each side fights.
            let later = mode == DuelMode::Elimination && fighters.iter().any(|(_, f): &(Id, Fighter)| f.side == *side);
            let fate = if later { Fate::Waits } else { Fate::Fights };
            let partner = matches!(who, Who::Partner(_));
            fighters.push((id, Fighter { name, side: *side, rank, fate, back: 0, felled: 0, fell: 0, partner }));
        }
        let begins = self.tick + ticks(COUNTDOWN_MS);
        let ms = match mode {
            DuelMode::Elimination => self.duels.relay_ms,
            _ if mode.returns() => self.duels.deathmatch_ms,
            _ if cup.is_some() => self.duels.tournament_ms,
            _ => self.duels.ms,
        } as u32;
        let largest = |side: u8| fighters.iter().filter(|(_, f)| f.side == side).count() as u32;
        let goal = match mode {
            DuelMode::Deathmatch => GOAL,
            DuelMode::TeamDeathmatch => (TEAM_GOAL * largest(0).max(largest(1))).max(GOAL),
            _ => 0,
        };
        let watching = watchers.iter().filter_map(|c| Some((self.playing(*c).ok()?.me, WATCHES)));
        let cards = fighters.iter().map(|(id, f)| (*id, f.side)).chain(watching).collect();
        let kind = PlaceKind::Duel { mode, sides: cards, wait_ms: COUNTDOWN_MS, ms };
        let counts = partners.is_empty();
        let duel = Duel {
            mode,
            arena,
            fighters,
            begins,
            ends: begins + ticks(ms),
            bout: ticks(ms),
            next: None,
            goal,
            counts,
            cup,
            war,
            home: None,
        };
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
        for (id, body, side) in partners {
            let mut actor = Actor::new(id, CHARACTERS + side, body, [0.0; 3]);
            actor.idle = !spar;
            scene.enter(actor, 0);
        }
        self.scenes.insert(at, scene);

        for conn in players().chain(watchers).collect::<Vec<_>>() {
            let Ok((from, me, job)) = self.playing(conn).map(|p| (p.at, p.me, p.save.job)) else { continue };
            let awakening = self.class(job).map(|c| c.awakening()).unwrap_or_default();
            let Some(actor) = self.take_out(from, me) else { continue };
            self.put_in(conn, at, actor, kind.clone());
            let waits = self.duels.waits;
            // Those who only watch have no use for it.
            let lost = self.playing(conn).map_or(0, |p| p.save.duels_lost_running);
            let comfort = self.duels.comfort(lost).filter(|_| counts);
            if let Some(actor) = self.actor(conn) {
                actor.revive(1.0);
                actor.set_comfort(comfort);
                actor.climb(100.0, waits, &awakening);
            }
            self.tidy(from);
        }
        let everyone: Vec<Id> = self.scenes[&at].room.actors.values().filter(|a| a.sort() == Sort::Player).map(|a| a.id).collect();
        for id in everyone {
            self.take_place(at, run, id);
        }
        for conn in self.scenes[&at].players.values().copied().collect::<Vec<_>>() {
            self.send_sheet(conn);
        }
        self.tell_state(at, run);
        Ok(run)
    }

    /// Go where one belongs: to one's own side to fight, or unseen beside it.
    fn take_place(&mut self, at: Where, run: u32, id: Id) {
        let Some(duel) = self.runs.get(&run).and_then(|r| r.duel.as_ref()) else { return };
        let (mode, arena) = (duel.mode, duel.arena.clone());
        let (side, fate) = duel.fighter(id).map_or((WATCHES, Fate::Waits), |f| (f.side, f.fate));
        let mates: Vec<Id> = duel.fighters.iter().filter(|(_, f)| f.side == side || mode.everyone_alone()).map(|(i, _)| *i).collect();
        let (n, many) = (mates.iter().position(|m| *m == id).unwrap_or(0) as f32, mates.len().max(1) as f32);
        let returns = matches!(fate, Fate::Returns(_));
        let [x, y, w, h] = match side {
            0 | 1 if !mode.everyone_alone() && !returns => arena.sides[usize::from(side)],
            _ => arena.all,
        };
        let share = if returns {
            [self.rng.between(0.1, 0.9), self.rng.between(0.2, 0.8)]
        } else if mode.everyone_alone() {
            // Along the arena, now nearer and now farther away.
            [(n + 0.5) / many, if n as usize % 2 == 0 { 0.3 } else { 0.7 }]
        } else if mode == DuelMode::Elimination {
            [0.5, 0.5]
        } else {
            [0.5, (n + 0.5) / many]
        };
        let aim = [x + w * share[0], y + h * share[1]];
        let Some(scene) = self.scenes.get_mut(&at) else { return };
        let middle = arena.all[0] + arena.all[2] / 2.0;
        let Some(reach) = scene.room.actors.get(&id).map(|a| a.body.reach) else { return };
        let spot = free_spot(&scene.room.ground, &scene.map, reach, aim);
        let Some(actor) = scene.room.actors.get_mut(&id) else { return };
        let waits = fate == Fate::Waits;
        actor.begin_anew(spot, spot[0] > middle);
        if waits {
            actor.step_aside();
        } else {
            actor.team = CHARACTERS + side;
            if returns {
                actor.invincible_ms = SPARED_MS;
            }
        }
    }

    fn tell_state(&self, at: Where, run: u32) {
        if let Some(duel) = self.runs.get(&run).and_then(|r| r.duel.as_ref()) {
            self.broadcast(at, &ToClient::DuelGoes(duel.state(self.tick)));
        }
    }

    /// Somebody fell.
    pub(super) fn felled(&mut self, at: Where, run: u32, id: Id, by: Id) {
        let mut culprit = by;
        // What one has summoned fights for its master.
        if let Some(scene) = self.scenes.get(&at) {
            while let Some(master) = scene.room.actors.get(&culprit).and_then(|a| a.master) {
                culprit = master;
            }
        }
        let back = self.tick + ticks(DOWN_MS);
        let Some(duel) = self.runs.get_mut(&run).and_then(|r| r.duel.as_mut()).filter(|d| d.home.is_none()) else { return };
        let returns = duel.mode.returns();
        let Some(f) = duel.fighter_mut(id) else { return };
        f.fell += 1;
        f.back = back;
        f.fate = if returns { Fate::Returns(DOWN_MS) } else { Fate::Out };
        let side = f.side;
        if let Some(them) = duel.fighter_mut(culprit).filter(|f| f.side != side) {
            them.felled += 1;
        }
        self.tell_state(at, run);
    }

    /// The next move of a duel: somebody comes in or back, or it is decided.
    pub(super) fn check_duel(&mut self, at: Where, run: u32) {
        let tick = self.tick;
        let (Some(scene), Some(duel)) =
            (self.scenes.get_mut(&at), self.runs.get_mut(&run).and_then(|r| r.duel.as_mut()))
        else {
            return;
        };
        if let Some(home) = duel.home {
            if tick >= home {
                for conn in scene.players.values().copied().collect::<Vec<_>>() {
                    if let Err(e) = self.leave_dungeon(conn) {
                        eprintln!("home from a duel: {e:#}");
                    }
                }
                self.rooms_changed();
            }
            return;
        }
        if tick < duel.begins {
            return;
        }
        scene.room.asleep = duel.next.is_some();
        // Whoever went away or lost all health without a blow is out as well.
        let mut fell = Vec::new();
        for (id, f) in &mut duel.fighters {
            let gone = scene.room.actors.get(id).is_none_or(|a| !a.alive());
            if f.fate == Fate::Fights && gone {
                fell.push(*id);
            }
        }
        for id in fell {
            self.felled(at, run, id, id);
        }
        self.watch_on(at, run);
        let due = |f: &Fighter| matches!(f.fate, Fate::Returns(_)) && tick >= f.back;
        let Some(duel) = self.runs.get(&run).and_then(|r| r.duel.as_ref()) else { return };
        let back: Vec<Id> = duel.fighters.iter().filter(|(_, f)| due(f)).map(|(id, _)| *id).collect();
        for id in &back {
            self.take_place(at, run, *id);
            if let Some(f) = self.runs.get_mut(&run).and_then(|r| r.duel.as_mut()).and_then(|d| d.fighter_mut(*id)) {
                f.fate = Fate::Fights;
            }
        }
        if !back.is_empty() {
            self.tell_state(at, run);
        }
        let Some(verdict) = self.verdict(at, run) else { return };
        self.settle(at, run, verdict);
    }

    /// Whoever is out gets up after a while to watch the others.
    fn watch_on(&mut self, at: Where, run: u32) {
        let tick = self.tick;
        let Some(duel) = self.runs.get(&run).and_then(|r| r.duel.as_ref()) else { return };
        let out = duel.fighters.iter().filter(|(_, f)| f.fate == Fate::Out && !f.partner && tick >= f.back);
        let ids: Vec<Id> = out.map(|(id, _)| *id).collect();
        let Some(scene) = self.scenes.get_mut(&at) else { return };
        for id in ids {
            if let Some(a) = scene.room.actors.get_mut(&id).filter(|a| !a.alive()) {
                a.begin_anew([a.pos[0], a.pos[1]], a.left);
                a.step_aside();
            }
        }
    }

    /// The share of their health that those of a side have left who fight now, on average.
    fn health(&self, at: Where, duel: &Duel, side: u8) -> f32 {
        let Some(scene) = self.scenes.get(&at) else { return 0.0 };
        let mine = duel.fighters.iter().filter(|(_, f)| f.side == side && f.fate != Fate::Waits);
        // Of a relay only the bout counts that goes on.
        let mine = mine.filter(|(_, f)| duel.mode != DuelMode::Elimination || f.fate == Fate::Fights);
        let share = |id: &Id| scene.room.actors.get(id).map_or(0.0, |a| (a.hp / a.stats.hp_max.max(1.0)).max(0.0));
        // Those who are out only watch, however well they feel.
        let mine = mine.map(|(id, f)| if f.fate == Fate::Out { 0.0 } else { share(id) });
        let (sum, many) = mine.fold((0.0, 0.0f32), |(sum, many), share| (sum + share, many + 1.0));
        sum / many.max(1.0)
    }

    /// Who has won, if it is decided: a side, or nobody.
    fn verdict(&mut self, at: Where, run: u32) -> Option<Option<u8>> {
        let duel = self.runs.get(&run)?.duel.as_ref()?;
        let sides = duel.sides_left();
        let over = self.tick >= duel.ends;
        let health = |sides: &[u8]| first(sides.iter().map(|s| (*s, self.health(at, duel, *s))).collect());
        match duel.mode {
            _ if sides.len() < 2 => Some(sides.first().copied()),
            DuelMode::Elimination => {
                self.relay(at, run);
                None
            }
            mode if mode.returns() => {
                let done = |side: &&u8| duel.felled_by(**side) >= duel.goal;
                if let Some(side) = sides.iter().find(done) {
                    return Some(Some(*side));
                }
                over.then(|| first(sides.iter().map(|s| (*s, duel.felled_by(*s) as f32)).collect()))
            }
            // Ours: once the time is up, whoever has more health left wins.
            _ => over.then(|| health(&sides)),
        }
    }

    /// One bout after the other. Whoever wins stays, with the health that is left.
    fn relay(&mut self, at: Where, run: u32) {
        let tick = self.tick;
        let Some(duel) = self.runs.get(&run).and_then(|r| r.duel.as_ref()) else { return };
        let up = |side: u8| duel.fighters.iter().find(|(_, f)| f.side == side && f.fate == Fate::Fights).map(|(id, _)| *id);
        let now = [up(0), up(1)];
        let shares = [0, 1].map(|side| self.health(at, duel, side));
        let next = duel.next;
        match (now, next) {
            ([Some(a), Some(b)], None) if tick >= duel.ends => {
                // Time is up: whoever has less health left is out, or both.
                let out = [(a, shares[0] <= shares[1] + 0.001), (b, shares[1] <= shares[0] + 0.001)];
                for (id, _) in out.into_iter().filter(|(_, out)| *out) {
                    if let Some(actor) = self.scenes.get_mut(&at).and_then(|s| s.room.actors.get_mut(&id)) {
                        actor.step_aside();
                    }
                    self.felled(at, run, id, id);
                }
            }
            ([Some(_), Some(_)], None) => {}
            (_, None) => {
                if let Some(duel) = self.runs.get_mut(&run).and_then(|r| r.duel.as_mut()) {
                    duel.next = Some(tick + ticks(NEXT_MS));
                }
            }
            (_, Some(then)) if tick >= then => {
                let Some(duel) = self.runs.get_mut(&run).and_then(|r| r.duel.as_mut()) else { return };
                (duel.next, duel.ends) = (None, tick + duel.bout);
                let mut come = Vec::new();
                for side in [0, 1].into_iter().filter(|side| now[usize::from(*side)].is_none()) {
                    if let Some((id, f)) = duel.fighters.iter_mut().find(|(_, f)| f.side == side && f.fate == Fate::Waits) {
                        f.fate = Fate::Fights;
                        come.push(*id);
                    }
                }
                come.into_iter().for_each(|id| self.take_place(at, run, id));
                self.tell_state(at, run);
            }
            _ => {}
        }
    }

    /// Give everyone their due.
    fn settle(&mut self, at: Where, run: u32, winner: Option<u8>) {
        let players = self.scenes.get(&at).map(|s| s.players.clone()).unwrap_or_default();
        for (id, conn) in players {
            self.book(run, id, conn, winner);
            self.send_sheet(conn);
        }
        let home = self.tick + ticks(RESULT_MS);
        let Some(duel) = self.runs.get_mut(&run).and_then(|r| r.duel.as_mut()) else { return };
        duel.home = Some(home);
        let (cup, war) = (duel.cup, duel.war);
        if let Some(scene) = self.scenes.get_mut(&at) {
            scene.room.asleep = true;
        }
        if let Some(of) = cup {
            self.cup_decided(of, winner);
        }
        if let Some(guilds) = war {
            self.war_decided(guilds, winner);
        }
    }

    /// Whoever beats those above them gains more, and whoever loses to those below loses more.
    fn book(&mut self, run: u32, id: Id, conn: Conn, winner: Option<u8>) {
        let Some(duel) = self.runs.get(&run).and_then(|r| r.duel.as_ref()) else { return };
        let Some(&Fighter { side, rank, .. }) = duel.fighter(id) else {
            // They only watched.
            let end = DuelEnd { winner, points: 0, medals: 0, ranks: [0; 2] };
            return self.send(conn, &ToClient::DuelOver(end));
        };
        let counts = duel.counts;
        let above = duel.against(side) - f32::from(rank);
        let points = self.playing(conn).map_or(0, |p| p.save.duel_points);
        let [from, to] = self.duels.span(self.duels.rank(points));
        let one = (to - from).max(1) as f32 / VICTORIES_PER_RANK as f32;
        let (points, medals) = match winner {
            _ if !counts => (0.0, 0),
            Some(w) if w == side => (one * (1.0 + above * 0.1).clamp(0.5, 2.0), MEDALS[0]),
            Some(_) => (-one / DEFEATS_PER_VICTORY as f32 * (1.0 - above * 0.1).clamp(0.5, 2.0), MEDALS[1]),
            None => (0.0, MEDALS[1]),
        };
        let Ok(play) = self.playing_mut(conn) else { return };
        let before = play.save.duel_points;
        play.save.medals += medals;
        match winner {
            Some(w) if counts => {
                play.save.duels[usize::from(w != side)] += 1;
                play.save.duels_lost_running = if w == side { 0 } else { play.save.duels_lost_running.saturating_add(1) };
            }
            _ => {}
        }
        let now = (before + points as i64).max(0);
        self.set_duel_points(conn, now);
        let ranks = [rank, self.playing(conn).map_or(rank, |p| self.rank_of(p))];
        self.send(conn, &ToClient::DuelOver(DuelEnd { winner, points: now - before, medals, ranks }));
    }

    /// Whoever goes away before it is decided has lost.
    pub(super) fn forfeit(&mut self, conn: Conn) {
        let Ok((at @ Where::Run(run, _), me)) = self.playing(conn).map(|p| (p.at, p.me)) else { return };
        let Some(duel) = self.runs.get(&run).and_then(|r| r.duel.as_ref()).filter(|d| d.home.is_none()) else { return };
        if duel.fighter(me).is_none() {
            return;
        }
        self.book(run, me, conn, Some(SOMEBODY));
        let Some(duel) = self.runs.get_mut(&run).and_then(|r| r.duel.as_mut()) else { return };
        if let Some(f) = duel.fighter_mut(me) {
            f.fate = Fate::Out;
        }
        // Nobody may be left to see who won.
        let sides = duel.sides_left();
        let people = duel.fighters.iter().any(|(_, f)| f.fate != Fate::Out && !f.partner);
        if sides.len() < 2 || !people {
            // This one has been told already.
            let kept = self.scenes.get_mut(&at).and_then(|s| s.players.remove(&me));
            self.settle(at, run, sides.first().copied());
            if let (Some(scene), Some(conn)) = (self.scenes.get_mut(&at), kept) {
                scene.players.insert(me, conn);
            }
        }
        self.tell_state(at, run);
    }
}
