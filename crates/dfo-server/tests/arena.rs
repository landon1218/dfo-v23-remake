//! Duel rooms with all their ways to fight, sparring partners, tournaments and wars of guilds, in one game that runs as
//! fast as it can.

mod bot;

use dfo_data::Content;
use dfo_protocol::*;
use dfo_server::{
    db::{Db, Save},
    game::{
        Game, Incoming,
        guild::{Fellow, Fellowship},
    },
};
use dfo_sim::{Control, Id, Library, Press, State};
use std::{
    collections::BTreeMap,
    sync::{
        Arc,
        mpsc::{Receiver, sync_channel},
    },
};

#[derive(Default)]
struct Player {
    name: String,
    place: Option<Place>,
    actors: BTreeMap<Id, ActorFrame>,
    known: BTreeMap<Id, ActorCard>,
    sheet: Sheet,
    room: Option<DuelRoom>,
    rooms: Vec<RoomCard>,
    cup: Cup,
    state: Option<DuelState>,
    /// The most that was seen at once of those who had to come back, and all fates there were.
    fates: Vec<Fate>,
    ends: Vec<DuelEnd>,
    notices: Vec<String>,
    refused: Vec<String>,
    said: Vec<String>,
    invited: Option<u32>,
    guild: Option<Guild>,
    war: Option<String>,
    /// Where one last was, for how long, and how long to walk around whatever stands there.
    held: ([f32; 3], u32, u32),
}

impl Player {
    fn hear(&mut self, message: ToClient) {
        match message {
            ToClient::Place(p) => {
                self.place = Some(p);
                (self.actors, self.known) = Default::default();
            }
            ToClient::Appear(card) => drop(self.known.insert(card.id, card)),
            ToClient::Snapshot { actors, .. } => self.actors = actors.into_iter().map(|a| (a.id, a)).collect(),
            ToClient::Sheet(sheet) => self.sheet = sheet,
            ToClient::Room(room) => self.room = room,
            ToClient::Arenas { rooms, cup } => (self.rooms, self.cup) = (rooms, cup),
            ToClient::DuelGoes(state) => {
                for f in &state.fighters {
                    if !self.fates.contains(&f.how) {
                        self.fates.push(f.how);
                    }
                }
                self.state = Some(state);
            }
            ToClient::DuelOver(end) => self.ends.push(end),
            ToClient::Notice { text } => self.notices.push(text),
            ToClient::Refused { reason } => self.refused.push(reason),
            ToClient::RoomSaid { from, text } => self.said.push(format!("{from}: {text}")),
            ToClient::RoomInvite { room, .. } => self.invited = Some(room),
            ToClient::Guild(guild) => self.guild = guild,
            ToClient::WarDeclared { guild, .. } => self.war = Some(guild),
            _ => {}
        }
    }

    fn dueling(&self) -> bool {
        self.place.as_ref().is_some_and(|p| matches!(p.kind, PlaceKind::Duel { .. }))
    }

    fn me(&self) -> Option<ActorFrame> {
        self.actors.get(&self.place.as_ref()?.you).copied()
    }

    /// Go to whoever of the others is closest and hit them.
    fn attack(&self) -> Control {
        let (Some(me), Some(state)) = (self.me(), self.state.as_ref()) else { return Control::default() };
        let mine = state.fighters.iter().find(|f| f.id == me.id).map(|f| f.side);
        let foes = state.fighters.iter().filter(|f| f.how == Fate::Fights && Some(f.side) != mine);
        let far = |f: &ActorFrame| (f.pos[0] - me.pos[0]).abs() + (f.pos[1] - me.pos[1]).abs() * 2.0;
        let foe = foes.filter_map(|f| self.actors.get(&f.id)).filter(|f| f.state != State::Dead);
        let Some(foe) = foe.min_by(|a, b| far(a).total_cmp(&far(b))) else { return Control::default() };
        let away = [foe.pos[0] - me.pos[0], foe.pos[1] - me.pos[1]];
        if away[0].abs() < 60.0 && away[1].abs() < 10.0 && (me.left == (away[0] < 0.0) || away[0].abs() < 10.0) {
            return Control { presses: vec![Press::Attack], ..Control::default() };
        }
        let step = |d: f32, near: f32| if d.abs() <= near { 0 } else { d.signum() as i8 };
        let near = if away[0].abs() < 60.0 && me.left == (away[0] < 0.0) { 60.0 } else { 0.0 };
        Control { x: step(away[0], near), y: step(away[1], 4.0), ..Control::default() }
    }
}

struct Table {
    game: Game,
    queues: Vec<Receiver<Arc<[u8]>>>,
    players: Vec<Player>,
    ticks: u64,
}

const HERO: usize = 0;

impl Table {
    /// Everyone in the same part of town: name, experience and weapon.
    fn new(people: &[(&str, i64, i32)], fill: impl FnOnce(&Db, &[i64])) -> Option<Self> {
        if !bot::client().join("Script.pvf").exists() {
            eprintln!("skipped: no original client");
            return None;
        }
        let db = Db::in_memory().unwrap();
        let mut accounts = Vec::new();
        let mut characters = Vec::new();
        for (name, exp, weapon) in people {
            let account = db.register(name, "hunter22").unwrap();
            let save = format!(
                r#"{{"name":"{name}","job":0,"exp":{exp},"town":1,"area":0,"nx_seeded":true,"gold":100000,
                "worn":{{"weapon":{{"index":{weapon},"count":1,"wear":0,"upgrade":10}}}}}}"#
            );
            characters.push(db.create(account, &serde_json::from_str::<Save>(&save).unwrap()).unwrap());
            accounts.push(account);
        }
        fill(&db, &characters);
        let content = Arc::new(Content::open(bot::client(), vec![bot::root().join("content")]).unwrap());
        let game = Game::new(Library::new(content).unwrap(), db, Default::default(), 7).unwrap();
        let mut table = Self { game, queues: Vec::new(), players: Vec::new(), ticks: 0 };
        for (n, account) in accounts.into_iter().enumerate() {
            let (out, answers) = sync_channel(1 << 18);
            table.game.handle(Incoming::Joined(n as u64, out));
            table.game.handle(Incoming::LoggedIn(n as u64, account));
            table.queues.push(answers);
            table.players.push(Player { name: people[n].0.into(), ..Player::default() });
            table.say(n, ToServer::Play { id: characters[n] });
        }
        table.until("everyone is in town", 5.0, |t| t.players.iter().all(|p| p.me().is_some()));
        Some(table)
    }

    fn say(&mut self, who: usize, message: ToServer) {
        self.game.handle(Incoming::Said(who as u64, message));
        self.listen();
    }

    fn step(&mut self, who: usize, step: ArenaStep) {
        let before = self.players[who].refused.len();
        self.say(who, ToServer::Arena(step.clone()));
        assert_eq!(self.players[who].refused.len(), before, "{step:?}: {:?}", self.players[who].refused.last());
    }

    fn refused(&mut self, who: usize, step: ArenaStep) -> String {
        let before = self.players[who].refused.len();
        self.say(who, ToServer::Arena(step.clone()));
        assert!(self.players[who].refused.len() > before, "{step:?} was allowed");
        self.players[who].refused.last().unwrap().clone()
    }

    fn listen(&mut self) {
        for (queue, player) in self.queues.iter().zip(&mut self.players) {
            while let Ok(bytes) = queue.try_recv() {
                player.hear(receive(&mut &bytes[..]).unwrap());
            }
        }
    }

    fn tick(&mut self) {
        self.game.tick();
        self.ticks += 1;
        self.listen();
    }

    fn until(&mut self, what: &str, seconds: f32, done: impl Fn(&Self) -> bool) {
        self.fight(what, seconds, &[], done);
    }

    /// These attack all the while.
    fn fight(&mut self, what: &str, seconds: f32, who: &[usize], done: impl Fn(&Self) -> bool) {
        let end = self.ticks + (seconds * 60.0) as u64;
        while !done(self) {
            if self.ticks > end {
                for p in &self.players {
                    println!("{}: {:?}\n{:?}\n{:?} {:?}", p.name, p.state, p.me(), p.notices, p.refused);
                }
                panic!("never came: {what}");
            }
            self.tick();
            for &n in who {
                let mut control = self.players[n].attack();
                let at = self.players[n].me().map_or([0.0; 3], |me| me.pos);
                let (last, still, aside) = &mut self.players[n].held;
                let walks = control.presses.is_empty() && (control.x, control.y) != (0, 0);
                *still = if walks && at == *last { *still + 1 } else { 0 };
                *last = at;
                if *still > 10 {
                    (*still, *aside) = (0, 80);
                }
                if *aside > 0 && walks {
                    *aside -= 1;
                    // Now up and now down, and back again on the way there.
                    let way = if self.ticks / 400 % 2 == 0 { 1 } else { -1 };
                    if *aside > 40 { (control.x, control.y) = (way, 0) } else { (control.x, control.y) = (0, control.y) }
                }
                self.game.handle(Incoming::Said(n as u64, ToServer::Control(control)));
            }
        }
    }

    fn state(&self, who: usize) -> &DuelState {
        self.players[who].state.as_ref().expect("a duel")
    }

    fn home(&mut self) {
        self.until("everyone is home", 12.0, |t| t.players.iter().all(|p| !p.dueling() && p.me().is_some()));
    }

    fn begun(&mut self) {
        self.until("they are there", 1.0, |t| t.players[HERO].dueling() && t.players[HERO].me().is_some());
        self.until("it begins", 6.0, |t| {
            let wait = match t.players[HERO].place.as_ref().unwrap().kind {
                PlaceKind::Duel { ms, .. } => ms,
                _ => 0,
            };
            t.players[HERO].state.as_ref().is_some_and(|s| s.left_ms <= wait)
        });
    }
}

const STRONG: (&str, i64, i32) = ("Hero", 90_000_000, 27071);
const WEAK: (&str, i64, i32) = ("Rival", 1_000_000, 27900);
const OTHER: (&str, i64, i32) = ("Third", 20_000_000, 27071);

fn open(mode: DuelMode) -> ArenaStep {
    ArenaStep::Open { name: String::new(), mode, password: String::new() }
}

#[test]
fn a_room_is_opened_joined_and_fought_in() {
    let Some(mut t) = Table::new(&[STRONG, WEAK, OTHER], |_, _| ()) else { return };
    t.step(HERO, ArenaStep::Open { name: "  Come here ".into(), mode: DuelMode::Team, password: "abc".into() });
    let room = t.players[HERO].room.clone().unwrap();
    assert_eq!((room.name.as_str(), room.seats.len(), room.locked), ("Come here", 1, true));
    t.step(1, ArenaStep::Look);
    let card = t.players[1].rooms[0].clone();
    assert_eq!((card.master.as_str(), card.seats, card.locked, card.fighting), ("Hero", 1, true, false));
    let no = t.refused(1, ArenaStep::Join { room: room.id, password: "xyz".into() });
    assert!(no.contains("password"), "{no}");
    t.step(1, ArenaStep::Join { room: room.id, password: "abc".into() });
    // Whoever was asked needs none.
    t.step(HERO, ArenaStep::Invite { name: "Third".into() });
    assert_eq!(t.players[2].invited, Some(room.id));
    t.step(2, ArenaStep::Join { room: room.id, password: String::new() });
    let room = t.players[2].room.clone().unwrap();
    assert_eq!((room.seats.iter().map(|s| s.side).collect::<Vec<_>>(), room.you), (vec![0, 1, 0], 2));
    t.step(2, ArenaStep::Say { text: "Hello".into() });
    assert_eq!(t.players[HERO].said, ["Third: Hello"]);
    t.step(2, ArenaStep::Side { seat: 2, side: WATCHES });
    assert!(t.refused(1, ArenaStep::Start).contains("Room Master"));
    assert!(t.refused(HERO, ArenaStep::Start).contains("ready"));
    assert!(t.refused(1, ArenaStep::Dismiss { seat: 2 }).contains("Room Master"));
    t.step(1, ArenaStep::Ready { ready: true });
    t.step(HERO, ArenaStep::Map { map: 50036 });
    assert!(!t.players[HERO].room.as_ref().unwrap().seats[1].ready, "they have to agree again");
    t.step(1, ArenaStep::Ready { ready: true });
    t.step(HERO, ArenaStep::Start);
    assert!(t.players[HERO].room.as_ref().unwrap().fighting);
    t.begun();
    let PlaceKind::Duel { mode, sides, ms, .. } = t.players[2].place.clone().unwrap().kind else { unreachable!() };
    assert_eq!((mode, ms, sides.len()), (DuelMode::Team, 180_000, 3));
    assert_eq!(sides.iter().filter(|(_, side)| *side == WATCHES).count(), 1);
    // The one who watches can walk but not strike, and nobody sees them.
    let watcher = t.players[2].place.as_ref().unwrap().you;
    assert!(t.players[HERO].actors[&watcher].hidden);
    assert_eq!(t.state(2).fighters.len(), 2);
    t.fight("somebody wins", 190.0, &[HERO], |t| t.players.iter().all(|p| !p.ends.is_empty()));
    let ends: Vec<DuelEnd> = t.players.iter().map(|p| p.ends[0]).collect();
    println!("{ends:?} after {} s", t.ticks / 60);
    assert_eq!((ends[0].winner, ends[2].points, ends[2].medals), (Some(0), 0, 0));
    assert!(ends[0].points > 0 && ends[1].points <= 0);
    t.home();
    let room = t.players[HERO].room.clone().unwrap();
    assert!(!room.fighting && room.seats.len() == 3 && !room.seats[1].ready);
    assert_eq!((t.players[HERO].sheet.standing.won, t.players[1].sheet.standing.lost), (1, 1));
    // The next one is master once the first has gone.
    t.step(HERO, ArenaStep::Leave);
    assert!(t.players[HERO].room.is_none());
    t.step(1, ArenaStep::Dismiss { seat: 1 });
    assert!(t.players[2].room.is_none());
    t.step(1, ArenaStep::Leave);
    t.step(1, ArenaStep::Look);
    assert!(t.players[1].rooms.is_empty());
}

#[test]
fn those_who_fall_in_a_deathmatch_come_back() {
    let Some(mut t) = Table::new(&[STRONG], |_, _| ()) else { return };
    t.step(HERO, open(DuelMode::Deathmatch));
    assert!(t.refused(HERO, ArenaStep::Start).contains("somebody"));
    t.step(HERO, ArenaStep::Partner { which: 0, side: 1 });
    t.step(HERO, ArenaStep::Partner { which: 3, side: 2 });
    let seats = t.players[HERO].room.clone().unwrap().seats;
    println!("{:?}", seats.iter().map(|s| (&s.name, s.level, s.partner)).collect::<Vec<_>>());
    assert!(seats[1].partner.is_some() && seats[1].level > 0 && !seats[1].name.is_empty());
    t.step(HERO, ArenaStep::Start);
    t.begun();
    t.fight("somebody has fallen", 400.0, &[HERO], |t| t.state(HERO).fighters.iter().any(|f| f.fell > 0));
    println!("{:?} after {} s", t.state(HERO), t.ticks / 60);
    assert!(t.players[HERO].fates.iter().any(|f| matches!(f, Fate::Returns(_))));
    t.fight("all are back", 30.0, &[], |t| t.state(HERO).fighters.iter().all(|f| f.how == Fate::Fights) || t.players[HERO].ends.len() == 1);
    t.fight("it ends", 620.0, &[HERO], |t| !t.players[HERO].ends.is_empty());
    println!("{:?} {:?} after {} s", t.state(HERO), t.players[HERO].ends, t.ticks / 60);
    // Nothing is at stake with the computer's fighters.
    assert_eq!((t.players[HERO].ends[0].points, t.players[HERO].sheet.standing.won), (0, 0));
    t.home();
}

#[test]
fn a_relay_sends_in_one_after_the_other() {
    let Some(mut t) = Table::new(&[STRONG, WEAK], |_, _| ()) else { return };
    t.step(HERO, open(DuelMode::Elimination));
    t.step(1, ArenaStep::Join { room: 0, password: String::new() }.with_room(t.players[HERO].room.as_ref().unwrap().id));
    t.step(1, ArenaStep::Side { seat: 1, side: 0 });
    t.step(HERO, ArenaStep::Partner { which: 0, side: 1 });
    t.step(HERO, ArenaStep::Partner { which: 1, side: 1 });
    t.step(HERO, ArenaStep::Partner { which: 2, side: 1 });
    t.step(1, ArenaStep::Ready { ready: true });
    t.step(HERO, ArenaStep::Start);
    t.begun();
    let fate = |t: &Table, n: usize| t.state(HERO).fighters[n].how;
    assert_eq!([0, 1, 2, 3, 4].map(|n| fate(&t, n)), [Fate::Fights, Fate::Waits, Fate::Fights, Fate::Waits, Fate::Waits]);
    let waiting = t.players[1].place.as_ref().unwrap().you;
    assert!(t.players[HERO].actors[&waiting].hidden);
    t.fight("the first one is out", 130.0, &[HERO, 1], |t| t.state(HERO).fighters.iter().any(|f| f.how == Fate::Out));
    println!("{:?} after {} s", t.state(HERO), t.ticks / 60);
    t.fight("the next one comes in", 5.0, &[], |t| {
        (0..2).all(|side| t.state(HERO).fighters.iter().any(|f| f.side == side && f.how == Fate::Fights))
    });
    t.fight("it ends", 700.0, &[HERO, 1], |t| t.players.iter().all(|p| !p.ends.is_empty()));
    println!("{:?} {:?} after {} s", t.state(HERO), t.players[HERO].ends, t.ticks / 60);
    let winner = t.players[HERO].ends[0].winner;
    if let Some(winner) = winner {
        assert!(t.state(HERO).fighters.iter().all(|f| f.side == winner || f.how == Fate::Out));
    }
    t.home();
}

trait WithRoom {
    fn with_room(self, id: u32) -> Self;
}

impl WithRoom for ArenaStep {
    fn with_room(self, id: u32) -> Self {
        match self {
            Self::Join { password, .. } => Self::Join { room: id, password },
            other => other,
        }
    }
}

#[test]
fn partners_can_stand_still_or_be_watched() {
    let Some(mut t) = Table::new(&[STRONG], |_, _| ()) else { return };
    t.step(HERO, open(DuelMode::Brawl));
    t.step(HERO, ArenaStep::Partner { which: 0, side: 1 });
    t.step(HERO, ArenaStep::Partner { which: 5, side: 2 });
    t.step(HERO, ArenaStep::Spar { fight: false });
    t.step(HERO, ArenaStep::Start);
    t.begun();
    let hp = t.players[HERO].me().unwrap().hp;
    let at = |t: &Table| t.state(HERO).fighters.iter().map(|f| t.players[HERO].actors[&f.id].pos).collect::<Vec<_>>();
    let before = at(&t);
    let end = t.ticks + 600;
    t.until("a while", 20.0, |t| t.ticks > end);
    assert_eq!((at(&t), t.players[HERO].me().unwrap().hp), (before, hp), "they stand still");
    t.fight("they fall", 300.0, &[HERO], |t| !t.players[HERO].ends.is_empty());
    println!("{:?} after {} s", t.state(HERO), t.ticks / 60);
    println!("{:?}", t.players[HERO].actors.values().map(|a| (a.id, a.pos, a.hp, a.state)).collect::<Vec<_>>());
    assert_eq!(t.players[HERO].ends[0].winner, Some(0));
    t.home();
    // Now they fight each other while one looks on.
    t.step(HERO, ArenaStep::Mode { mode: DuelMode::Team });
    t.step(HERO, ArenaStep::Side { seat: 1, side: 0 });
    t.step(HERO, ArenaStep::Side { seat: 2, side: 1 });
    t.step(HERO, ArenaStep::Side { seat: 0, side: WATCHES });
    t.step(HERO, ArenaStep::Spar { fight: true });
    t.step(HERO, ArenaStep::Start);
    t.begun();
    t.until("the end", 200.0, |t| t.players[HERO].ends.len() == 2);
    println!("{:?} {:?}", t.state(HERO), t.players[HERO].ends[1]);
    assert_eq!(t.players[HERO].me().unwrap().hp, t.players[HERO].sheet.hp_max, "nobody touches those who watch");
    t.home();
}

#[test]
fn a_tournament_goes_to_the_last_one() {
    let Some(mut t) = Table::new(&[STRONG, OTHER], |_, _| ()) else { return };
    t.step(HERO, ArenaStep::EnterCup);
    t.step(1, ArenaStep::EnterCup);
    assert!(t.players[HERO].cup.master && !t.players[1].cup.master && t.players[1].cup.mine);
    assert!(t.refused(1, ArenaStep::StartCup).contains("first"));
    let medals = t.players[HERO].sheet.medals;
    t.step(HERO, ArenaStep::StartCup);
    let cup = t.players[HERO].cup.clone();
    assert_eq!((cup.entrants.len(), cup.rounds.len(), cup.going), (4, 1, true));
    println!("{:?}", cup.entrants.iter().map(|e| &e.name).collect::<Vec<_>>());
    assert!(t.refused(1, ArenaStep::LeaveCup).contains("begun"));
    t.fight("a champion", 1200.0, &[HERO, 1], |t| t.players.iter().all(|p| p.cup.rounds.len() == 3));
    let cup = t.players[1].cup.clone();
    println!("{:?} after {} s", cup.rounds, t.ticks / 60);
    assert_eq!(cup.rounds.iter().map(Vec::len).collect::<Vec<_>>(), [4, 2, 1]);
    assert!(!cup.going);
    assert!(t.players[HERO].notices.iter().any(|n| n.contains("has won the tournament")), "{:?}", t.players[HERO].notices);
    t.home();
    assert!(t.players[HERO].sheet.medals > medals);
    // One can enter the next one at once.
    t.step(HERO, ArenaStep::EnterCup);
    assert_eq!((t.players[HERO].cup.entrants.len(), t.players[HERO].cup.rounds.len()), (1, 0));
    t.step(HERO, ArenaStep::LeaveCup);
    assert!(!t.players[HERO].cup.mine);
}

#[test]
fn guilds_go_to_war() {
    let guild = |name: &str, character: i64, who: &str| {
        let fellow = |character, name: &str, rank| Fellow {
            character, name: name.into(), job: 0, grow_type: 0, level: 1, rank, memo: String::new(), seen: 0,
        };
        Fellowship {
            name: name.into(), mark: 5, level: 1, exp: 0, notice: String::new(), skills: [].into(),
            members: vec![fellow(character, who, 0)], wars: [0; 2],
        }
    };
    let made = Table::new(&[STRONG, WEAK, OTHER], |db, ids| {
        db.found_guild(&guild("Lions", ids[0], "Hero")).unwrap();
        db.found_guild(&guild("Mice", ids[1], "Rival")).unwrap();
    });
    let Some(mut t) = made else { return };
    t.say(HERO, ToServer::Guild(GuildStep::War { guild: "mice".into() }));
    assert_eq!(t.players[1].war.as_deref(), Some("Lions"));
    t.say(1, ToServer::Guild(GuildStep::AnswerWar { accept: true }));
    let room = t.players[1].room.clone().expect("a room for it");
    assert_eq!(room.war.clone().map(|w| w.map(|b| b.guild)), Some(["Lions".into(), "Mice".into()]));
    assert_eq!(room.seats[0].side, 1);
    let no = t.refused(2, ArenaStep::Join { room: room.id, password: String::new() });
    assert!(no.contains("two guilds"), "{no}");
    t.step(HERO, ArenaStep::Join { room: room.id, password: String::new() });
    assert_eq!(t.players[HERO].room.as_ref().unwrap().seats[1].side, 0);
    assert!(t.refused(1, ArenaStep::Partner { which: 0, side: 0 }).contains("members"));
    assert!(t.refused(1, ArenaStep::Side { seat: 1, side: 1 }).contains("guild"));
    t.step(HERO, ArenaStep::Ready { ready: true });
    t.step(1, ArenaStep::Start);
    t.begun();
    t.fight("the war is won", 190.0, &[HERO], |t| !t.players[HERO].ends.is_empty());
    t.until("the guilds know", 5.0, |t| t.players[HERO].guild.as_ref().is_some_and(|g| g.wars != [0; 2]));
    let [lions, mice] = [0, 1].map(|n| t.players[n].guild.clone().unwrap());
    println!("{:?} {} {:?}", lions.wars, lions.exp, mice.wars);
    assert_eq!((lions.wars, mice.wars), ([1, 0], [0, 1]));
    assert!(lions.exp > 0 && mice.exp == 0);
    t.home();
}
