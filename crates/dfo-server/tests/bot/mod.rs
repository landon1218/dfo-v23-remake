//! Somebody who plays by themselves, for the tests.
#![allow(dead_code)]

use dfo_data::{Content, Map};
use dfo_protocol::*;
use dfo_server::{
    Config,
    game::{Game, Incoming},
    net::Server,
    start,
};
use dfo_sim::{Control, Event, Ground, Id, Library, Press, State};
use std::{
    cell::RefCell,
    collections::{BTreeMap, VecDeque},
    net::TcpStream,
    path::PathBuf,
    sync::{Arc, mpsc::Receiver},
    time::Instant,
};

pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub fn client() -> PathBuf {
    std::env::var_os("DFO_CLIENT").map_or_else(|| root().join("client/game"), PathBuf::from)
}

/// A server on a free port with an empty database of its own.
pub fn server(name: &str) -> (Server, PathBuf) {
    server_with(name, |_| ())
}

/// The same, but `fill` may put something into the database first.
pub fn server_with(name: &str, fill: impl FnOnce(&dfo_server::db::Db)) -> (Server, PathBuf) {
    server_over(name, vec![], fill)
}

/// With changed game files besides.
pub fn server_over(name: &str, more: Vec<PathBuf>, fill: impl FnOnce(&dfo_server::db::Db)) -> (Server, PathBuf) {
    let database = std::env::temp_dir().join(format!("dfo-test-{name}-{}.sqlite", std::process::id()));
    for end in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{end}", database.display()));
    }
    fill(&dfo_server::db::Db::open(&database).unwrap());
    let config = || Config {
        address: "127.0.0.1:0".into(),
        client: client(),
        content: [root().join("content")].into_iter().chain(more.clone()).collect(),
        database: database.clone(),
        fatigue: false,
    };
    (start(config()).unwrap(), database)
}

/// How a bot reaches the game: over a connection, or with the game in its own hands, which is as fast as it gets.
pub enum Wire {
    Far(TcpStream, Instant),
    Near { game: Box<Game>, queue: Receiver<Arc<[u8]>>, ticks: u64, accounts: VecDeque<i64> },
}

impl Wire {
    const ME: u64 = 1;

    /// A game of one's own, already logged in to the only account there is.
    pub fn near(content: Arc<Content>, save: &str, seed: u32) -> Self {
        Self::near_with(content, &[save.to_owned()], seed)
    }

    /// The same with an account for each of these, logged in to the first.
    pub fn near_with(content: Arc<Content>, saves: &[String], seed: u32) -> Self {
        let db = dfo_server::db::Db::in_memory().unwrap();
        let accounts: VecDeque<i64> = (0..).zip(saves).map(|(i, save)| {
            let account = db.register(&format!("robot{i}"), "hunter22").unwrap();
            let mut save: dfo_server::db::Save = serde_json::from_str(save).unwrap();
            if i > 0 {
                save.name += &i.to_string();
            }
            db.create(account, &save).unwrap();
            account
        }).collect();
        let library = Library::new(content).unwrap();
        let game = Box::new(Game::new(library, db, Default::default(), seed).unwrap());
        let (_, queue) = std::sync::mpsc::sync_channel(0);
        let mut wire = Self::Near { game, queue, ticks: 0, accounts };
        assert!(wire.log_in());
        wire
    }

    /// Come back as whoever is next, if there is anybody left.
    fn log_in(&mut self) -> bool {
        let Self::Near { game, queue, accounts, .. } = self else { return false };
        let Some(account) = accounts.pop_front() else { return false };
        let (out, answers) = std::sync::mpsc::sync_channel(1 << 16);
        game.handle(Incoming::Left(Self::ME));
        game.handle(Incoming::Joined(Self::ME, out));
        game.handle(Incoming::LoggedIn(Self::ME, account));
        *queue = answers;
        true
    }

    fn send(&mut self, message: ToServer) {
        match self {
            Self::Far(stream, _) => send(stream, &message).unwrap(),
            Self::Near { game, .. } => game.handle(Incoming::Said(Self::ME, message)),
        }
    }

    fn receive(&mut self) -> ToClient {
        match self {
            Self::Far(stream, _) => receive(stream).unwrap(),
            Self::Near { game, queue, ticks, .. } => loop {
                if let Ok(bytes) = queue.try_recv() {
                    return receive(&mut &bytes[..]).unwrap();
                }
                game.tick();
                *ticks += 1;
            },
        }
    }

    /// Time as the game sees it.
    pub fn seconds(&self) -> f32 {
        match self {
            Self::Far(_, since) => since.elapsed().as_secs_f32(),
            Self::Near { ticks, .. } => *ticks as f32 * dfo_sim::TICK,
        }
    }
}

/// Between two places where one could stand.
const STEP: [f32; 2] = [4.0, 2.0];

/// About how far one walks between two snapshots.
const PACE: [f32; 2] = [1.7, 1.3];

/// How much room a player takes to either side.
const REACH: [f32; 2] = [20.0, 5.0];

/// Where things stand and how far they reach.
type Blocks = Vec<([f32; 2], [f32; 2])>;

/// What stands in the way, where one can stand then, and how many steps it is from there to somewhere.
/// Last comes whether one was walking straight at it.
type Plan = (Blocks, Vec<bool>, usize, Vec<u32>, bool);

/// How to get somewhere.
pub enum Way {
    Straight,
    By(i8, i8),
    Shut,
}

/// What one enemy did while the bot was there.
#[derive(Default)]
pub struct Seen {
    pub what: String,
    /// Seconds within reach of the bot.
    pub near: f32,
    pub hits: usize,
}

/// Every enemy met, and how often the bot fell.
#[derive(Default)]
pub struct Watch(pub BTreeMap<Id, Seen>, pub usize);

pub struct Bot {
    /// For those who want to know how the enemies did.
    pub watch: Option<Box<Watch>>,
    /// What stood in this room when last looked at, and which spots were free then: around everything, and through
    /// what can be broken.
    plans: RefCell<[Plan; 8]>,
    /// Where it last got on, and for how long it has tried since.
    held_up: ([f32; 2], u32),
    /// Which way it walks off from there and for how many snapshots, and how often it had to in this room.
    strays: ([i8; 2], u32, u32),
    pub wire: Wire,
    pub content: Arc<Content>,
    pub library: Library,
    pub map: Option<Map>,
    pub ground: Option<Ground>,
    pub place: Option<Place>,
    pub open: bool,
    /// Look at every other room before that of the boss.
    pub thorough: bool,
    /// Go straight to the boss, by the plan of the rooms that everybody can see.
    pub plan: Option<dfo_data::Dungeon>,
    /// Where to go before that: somebody waits there who is to come along, or it is the room to win.
    pub friend_at: Option<[usize; 2]>,
    /// Things to break besides fighting.
    pub breaks: Vec<i32>,
    /// The way to the boss is shut.
    pub barred: bool,
    pub known: BTreeMap<Id, ActorCard>,
    pub actors: BTreeMap<Id, ActorFrame>,
    pub drops: BTreeMap<Id, Drop>,
    pub sheet: Sheet,
    pub characters: Vec<CharacterCard>,
    pub gate: Vec<DungeonChoice>,
    pub score: Option<Score>,
    pub cleared: Option<Ending>,
    pub cards: BTreeMap<(bool, u8), Prize>,
    pub refused: Vec<String>,
    pub said: Vec<String>,
    pub notices: Vec<String>,
    pub used: Vec<(i32, f32)>,
    pub hurt: usize,
    pub dealt: usize,
    pub rooms: Vec<String>,
    pub quests: QuestBook,
    /// What was said in dungeons about quests, and all letters.
    pub overheard: Vec<(i32, u8)>,
    pub mail: Vec<Letter>,
    pub forged: Vec<Forged>,
    /// What one's creature said and showed.
    pub chatter: Vec<(String, bool)>,
    pub performers: Vec<Id>,
    pub by_creatures: usize,
    /// Who spoke in a tower, and what was said.
    pub tower: Vec<(Option<Id>, String)>,
    pub challengers: Vec<String>,
    pub duels: Vec<DuelEnd>,
    /// It uses no Tokens, and what it heard when it was beaten.
    pub stays_down: bool,
    pub down: Option<Down>,
}

impl Bot {
    pub fn new(server: &Server) -> Self {
        let content = Arc::new(Content::open(client(), vec![root().join("content")]).unwrap());
        Self::over(Wire::Far(connect(server.address).unwrap(), Instant::now()), content)
    }

    pub fn over(wire: Wire, content: Arc<Content>) -> Self {
        let library = Library::new(content.clone()).unwrap();
        Self::with(wire, content, library)
    }

    /// The next one with an account of their own in the same game.
    pub fn next(self) -> Option<Self> {
        let Self { mut wire, content, library, .. } = self;
        wire.log_in().then(|| Self::with(wire, content, library))
    }

    fn with(wire: Wire, content: Arc<Content>, library: Library) -> Self {
        Self {
            wire,
            watch: None,
            plans: Default::default(),
            held_up: ([0.0; 2], 0),
            strays: ([0; 2], 0, 0),
            stays_down: false,
            down: None,
            library,
            content,
            map: None,
            ground: None,
            place: None,
            open: false,
            barred: false,
            thorough: false,
            plan: None,
            friend_at: None,
            breaks: Vec::new(),
            known: BTreeMap::new(),
            actors: BTreeMap::new(),
            drops: BTreeMap::new(),
            sheet: Sheet::default(),
            characters: Vec::new(),
            gate: Vec::new(),
            score: None,
            cleared: None,
            cards: BTreeMap::new(),
            refused: Vec::new(),
            said: Vec::new(),
            notices: Vec::new(),
            used: Vec::new(),
            hurt: 0,
            dealt: 0,
            rooms: Vec::new(),
            quests: QuestBook::default(),
            overheard: Vec::new(),
            mail: Vec::new(),
            forged: Vec::new(),
            chatter: Vec::new(),
            performers: Vec::new(),
            by_creatures: 0,
            tower: Vec::new(),
            challengers: Vec::new(),
            duels: Vec::new(),
        }
    }

    pub fn send(&mut self, message: ToServer) {
        self.wire.send(message);
    }

    pub fn me(&self) -> Option<ActorFrame> {
        self.actors.get(&self.place.as_ref()?.you).copied()
    }

    /// Take in one message.
    pub fn hear(&mut self) -> ToClient {
        let message: ToClient = self.wire.receive();
        let you = self.place.as_ref().map(|p| p.you);
        match message.clone() {
            ToClient::Characters(c) => self.characters = c,
            ToClient::Place(p) => {
                let mut map = Map::load(&self.content, &p.map).unwrap();
                self.ground = Ground::load(&self.content, &map).ok();
                map.gates = map.gates.zip(self.ground.as_ref()).map(|(gates, ground)| dfo_sim::doorsteps(ground, gates));
                self.map = Some(map);
                self.plans = Default::default();
                self.open = matches!(p.kind, PlaceKind::Dungeon { open: true, .. });
                self.barred = matches!(p.kind, PlaceKind::Dungeon { barred: true, .. });
                self.rooms.push(p.map.clone());
                if std::env::var_os("SHOW").is_some() {
                    let me = self.me().map(|me| me.pos.map(|p| p as i32));
                    let gates = Map::load(&self.content, &p.map).ok().and_then(|m| m.gates);
                    eprintln!("{:.1} s: from {me:?} to {} {:?}, doors at {gates:?}", self.wire.seconds(), p.map, p.kind);
                }
                self.place = Some(p);
                self.strays = ([0; 2], 0, 0);
                self.known.clear();
                self.actors.clear();
                self.drops.clear();
            }
            ToClient::Appear(card) => drop(self.known.insert(card.id, card)),
            ToClient::Vanish { id } => drop(self.known.remove(&id)),
            ToClient::Snapshot { actors, .. } => self.actors = actors.into_iter().map(|a| (a.id, a)).collect(),
            ToClient::Events(events) => {
                for event in events {
                    if let Event::Hit { to, by, thrown, .. } = event {
                        self.hurt += usize::from(Some(to) == you);
                        if let Some(seen) = self.watch.as_mut().filter(|_| Some(to) == you).and_then(|w| w.0.get_mut(&by)) {
                            seen.hits += 1;
                        }
                        self.dealt += usize::from(Some(by) == you);
                        self.by_creatures += usize::from(Some(by) == you && thrown);
                    }
                }
            }
            ToClient::Sheet(sheet) => self.sheet = sheet,
            ToClient::Gate(choices) => self.gate = choices,
            ToClient::DoorsOpen => self.open = true,
            ToClient::BossDoorOpens => self.barred = false,
            ToClient::Drop(d) => drop(self.drops.insert(d.id, d)),
            ToClient::DropTaken { id, .. } => drop(self.drops.remove(&id)),
            ToClient::Score(score) => self.score = Some(score),
            ToClient::DungeonCleared(ending) => self.cleared = Some(ending),
            ToClient::CardTurned { paid, place, prize, .. } => drop(self.cards.insert((paid, place), prize)),
            ToClient::Refused { reason } => {
                if std::env::var_os("SHOW").is_some() {
                    eprintln!("refused: {reason}");
                }
                self.refused.push(reason);
            }
            ToClient::Said { from, text } => self.said.push(format!("{from}: {text}")),
            ToClient::Notice { text } => self.notices.push(text),
            ToClient::Used { item, ms } => self.used.push((item, ms)),
            ToClient::Forged(what) => self.forged.push(what),
            ToClient::Quests(book) => self.quests = book,
            ToClient::QuestSays { quest, said } => self.overheard.push((quest, said)),
            ToClient::Mail(ref mail) => self.mail = mail.clone(),
            ToClient::CreatureSays { text, cries, .. } => self.chatter.push((text, cries)),
            ToClient::CreatureActs { by, .. } => self.performers.push(by),
            ToClient::FloorSays { by, text } => self.tower.push((by, text)),
            ToClient::PartySaid { from, text } => self.said.push(format!("[Party] {from}: {text}")),
            ToClient::OnlinePlayers { .. }
            | ToClient::PartyState(_)
            | ToClient::PartyInvite { .. }
            | ToClient::Friends { .. }
            | ToClient::Opened { .. }
            | ToClient::Shouted { .. }
            | ToClient::SafeHere
            | ToClient::Whispered { .. }
            | ToClient::Trade(_)
            | ToClient::TradeAsked { .. }
            | ToClient::CreatureGoes { .. }
            | ToClient::Guild(_)
            | ToClient::GuildInvite { .. }
            | ToClient::GuildSaid { .. }
            | ToClient::WarDeclared { .. }
            | ToClient::DuelGoes(_)
            | ToClient::Arenas { .. }
            | ToClient::Room(_)
            | ToClient::RoomSaid { .. }
            | ToClient::RoomInvite { .. }
            | ToClient::Fireworks { .. } => {}
            ToClient::Down(down) => self.down = Some(down),
            ToClient::Challenged { ref from } => self.challengers.push(from.clone()),
            ToClient::DuelOver(end) => self.duels.push(end),
            ToClient::Hello { .. } | ToClient::Welcome => {}
        }
        message
    }

    /// Act on every snapshot until `done`, or fail.
    pub fn until(&mut self, what: &str, seconds: u64, done: impl Fn(&Self) -> bool, mut act: impl FnMut(&Self) -> Control) {
        let end = self.wire.seconds() + seconds as f32;
        // Where it last was, for how many snapshots, and how long to walk around something still.
        let (mut last, mut still, mut aside, mut way) = ([0.0; 3], 0, 0, 1);
        while !done(self) {
            if self.wire.seconds() >= end {
                panic!("gave up: {what}; {}", self.situation());
            }
            if let ToClient::Snapshot { .. } = self.hear() {
                self.look_around();
                if !self.stays_down && self.me().is_some_and(|me| me.state == State::Dead) {
                    if let Some(watch) = self.watch.as_mut() {
                        watch.1 += 1;
                    }
                    self.send(ToServer::Revive);
                }
                let mut control = act(self);
                if std::env::var_os("FRIENDS").is_some() && (self.wire.seconds() / dfo_sim::TICK) as u32 % 20 == 0 {
                    let friend = |a: &&ActorFrame| matches!(self.known.get(&a.id).map(|c| &c.look), Some(Look::Fighter { enemy: false, .. }));
                    let friends: Vec<_> = self.actors.values().filter(friend).map(|a| (a.pos.map(|p| p as i32), a.state, a.hp as i32)).collect();
                    eprintln!("{:.1} s: friends {friends:?} in {}", self.wire.seconds(), self.place.as_ref().map_or("", |p| &p.map));
                }
                let here = self.me().map_or([0.0; 3], |me| me.pos);
                let walking = (control.x, control.y) != (0, 0) && control.presses.is_empty();
                still = if walking && here == last { still + 1 } else { 0 };
                last = here;
                if still > 6 {
                    (still, aside, way) = (0, 25, -way);
                }
                if aside > 0 && walking {
                    aside -= 1;
                    if control.x != 0 { control.y = way } else { control.x = way }
                }
                let span = std::env::var("SHOW").ok().and_then(|v| v.split_once('-').map(|(a, b)| (a.parse::<f32>(), b.parse::<f32>())));
                if let Some((Ok(a), Ok(b))) = span
                    && (a..b).contains(&self.wire.seconds())
                {
                    eprintln!("{:.2} s: {:?} {} {} {:?}", self.wire.seconds(), self.me().map(|m| (m.pos, m.state)), control.x, control.y, control.presses);
                }
                if std::env::var("SHOW").is_ok_and(|v| v == "all") && (self.wire.seconds() / dfo_sim::TICK) as u32 % 40 == 0 {
                    let show = |a: &ActorFrame| (a.pos.map(|p| p as i32), a.state, a.hp as i32);
                    let foe = |a: &&ActorFrame| {
                        let card = self.known.get(&a.id);
                        a.state != State::Dead && card.is_some_and(|c| matches!(c.look, Look::Monster { .. } | Look::Fighter { enemy: true, .. }))
                    };
                    let far = |a: &&ActorFrame| (a.pos[0] - here[0]).hypot(a.pos[1] - here[1]) as i32;
                    let foe = self.actors.values().filter(foe).min_by_key(far);
                    let foe = foe.map(|f| (&self.known[&f.id].look, show(f)));
                    let me = self.me().as_ref().map(show);
                    eprintln!("{:.1} s: {me:?} {} {} {:?} {foe:?}", self.wire.seconds(), control.x, control.y, control.presses);
                }
                let control = self.hop(control);
                self.send(ToServer::Control(control));
            }
        }
    }

    /// Whoever was thrown in among things too low to stop a leap jumps out again. So does one who cannot decide between two
    /// places and turns around at every step. Then it goes on in that direction, each time further, to come from elsewhere.
    fn hop(&mut self, control: Control) -> Control {
        let Some(me) = self.me() else { return control };
        let walks = matches!(me.state, State::Walk | State::Run) && (control.x, control.y) != (0, 0);
        let (from, times) = self.held_up;
        let near = (me.pos[0] - from[0]).hypot(me.pos[1] - from[1]) < 12.0;
        let leaping = me.state == State::Jump || me.state == State::JumpReady;
        // Another way each time.
        let [x, y] = [[1, 0], [-1, 0], [1, 1], [-1, -1], [1, -1], [-1, 1]][((times / 150 + self.strays.2) % 6) as usize];
        if times > 150 && !near {
            self.strays = ([x, y], 30 * (self.strays.2 + 1).min(8), self.strays.2 + 1);
        }
        if self.strays.1 > 0 {
            let ([x, y], left, times) = self.strays;
            self.strays = ([x, y], left - 1, times);
            self.held_up = ([me.pos[0], me.pos[1]], 0);
            return Control { x, y, ..Control::default() };
        }
        self.held_up = match (near, walks) {
            (true, true) => (from, times + 1),
            (true, false) => (from, times),
            _ => ([me.pos[0], me.pos[1]], 0),
        };
        if times > 150 && (leaping || walks) {
            let presses = if walks { vec![Press::Jump] } else { Vec::new() };
            return Control { x, y, presses, ..Control::default() };
        }
        control
    }

    /// Where one is and with whom, for when it goes no further.
    pub fn situation(&self) -> String {
        let place = self.place.as_ref();
        let mut out = format!("in {}", place.map_or("nowhere", |p| &p.map));
        if let Some(PlaceKind::Dungeon { cell, boss, .. }) = place.map(|p| &p.kind) {
            out += &format!(" cell {cell:?} boss {boss:?} open {} barred {} doors {:?}", self.open, self.barred, self.doors());
        }
        if let Some(me) = self.me() {
            out += &format!("; me at {:?} {:?}", me.pos.map(|p| p as i32), me.state);
        }
        for a in self.actors.values() {
            let Some(card) = self.known.get(&a.id) else { continue };
            if !matches!(card.look, Look::Player { .. }) {
                out += &format!("\n    {:?} at {:?} {:?} hp {:.0}", card.look, a.pos.map(|p| p as i32), a.state, a.hp);
            }
        }
        for a in self.actors.values() {
            let Some(Look::Object { index }) = self.known.get(&a.id).map(|c| &c.look) else { continue };
            let Ok(body) = self.library.object(*index, 1) else { continue };
            let Some(object) = body.object.as_ref().filter(|o| o.pass != dfo_data::Pass::All) else { continue };
            if self.me().is_some_and(|me| (0..2).all(|i| (me.pos[i] - a.pos[i]).abs() < body.reach[i] + 60.0)) {
                let wear = object.wear.as_ref().map(|w| (w.stages, w.clears, w.hp));
                let [pos, reach] = [[a.pos[0], a.pos[1]], body.reach];
                out += &format!("\n    SOLID {index} at {pos:?} {:?} reach {reach:?} {:?} wear {wear:?} hp {}", a.state, object.pass, body.stats.hp_max);
            }
        }
        for d in self.drops.values() {
            out += &format!("\n    lying at {:?}: {:?}", d.pos.map(|p| p as i32), d.what);
        }
        out
    }

    /// Notes who is near.
    fn look_around(&mut self) {
        let (Some(me), Some(watch)) = (self.me(), self.watch.as_mut()) else { return };
        for a in self.actors.values().filter(|a| a.state != State::Dead) {
            let what = match self.known.get(&a.id).map(|c| &c.look) {
                Some(Look::Monster { index, .. }) => format!("monster {index}"),
                Some(Look::Fighter { job, enemy: true, .. }) => format!("fighter of class {job}"),
                _ => continue,
            };
            let seen = watch.0.entry(a.id).or_insert_with(|| Seen { what, ..Seen::default() });
            if (a.pos[0] - me.pos[0]).abs() < 150.0 && (a.pos[1] - me.pos[1]).abs() < 40.0 {
                seen.near += dfo_sim::TICK;
            }
        }
    }

    /// Things that nobody can walk through, how far they reach, and whether they can be broken.
    fn blocks(&self) -> Vec<([f32; 2], [f32; 2], bool)> {
        let solid = |a: &ActorFrame| {
            let Look::Object { index } = self.known.get(&a.id)?.look else { return None };
            let body = self.library.object(index, 1).ok()?;
            let object = body.object.as_ref()?;
            // Some leave nothing in the way once they are broken.
            let worn = if let State::Custom(n) = a.state { u32::from(n) + 1 } else { 0 };
            let cleared = object.wear.as_ref().is_some_and(|w| w.clears && worn >= w.stages[1]);
            // Gatekeepers that have opened, and cut sea grass.
            let opened = matches!((index, worn), (30397 | 30398, 1) | (258, 3));
            let mine = matches!(object.pass, dfo_data::Pass::All | dfo_data::Pass::Team(0));
            let blocks = a.pos[2] < 100.0 && !mine && !cleared && !opened;
            // Trees and pillars only lose something.
            let hp = object.wear.as_ref().map_or(object.hp_max, |w| (w.crumbles || w.clears).then_some(w.hp));
            blocks.then_some(([a.pos[0], a.pos[1]], body.reach, index == 258 || hp.is_some_and(|hp| hp < 90_000.0)))
        };
        self.actors.values().filter_map(solid).collect()
    }

    /// Whether there is room for somebody.
    fn stands(&self, at: [f32; 2]) -> bool {
        let hit = |(pos, r, _): &([f32; 2], [f32; 2], bool)| (0..2).all(|i| (at[i] - pos[i]).abs() < r[i] + REACH[i]);
        self.ground.as_ref().is_none_or(|g| g.fits(at, REACH, false)) && !self.blocks().iter().any(hit)
    }

    /// Things nobody steps on who can help it.
    fn traps(&self) -> impl Iterator<Item = ([f32; 2], [f32; 2])> + '_ {
        self.actors.values().filter_map(|a| match self.known.get(&a.id)?.look {
            Look::Object { index: 1014 | 8107 } => Some(([a.pos[0], a.pos[1]], [18.0, 14.0])),
            Look::Object { index: 1023 } => Some(([a.pos[0], a.pos[1]], [109.0, 21.0])),
            Look::Object { index: 1034 } => Some(([a.pos[0], a.pos[1]], [68.0, 70.0])),
            _ => None,
        })
    }

    /// Where to walk first when something stands between here and there. What can be broken is `through` or in the way.
    pub fn around(&self, from: [f32; 2], to: [f32; 2], through: bool) -> Way {
        // Some lie right before a door, and in some one stands already.
        let inside = |at: [f32; 2], (pos, r): ([f32; 2], [f32; 2])| (0..2).all(|i| (at[i] - pos[i]).abs() < r[i] + REACH[i] + STEP[i]);
        let careful = self.traps().next().is_some() && !self.traps().any(|t| inside(from, t) || inside(to, t));
        // The last way squeezes along the wall.
        let ways = [(careful, false), (false, false), (false, true)].into_iter().skip(usize::from(!careful));
        let mut ways = ways.map(|(careful, tight)| self.way(from, to, through, careful, tight));
        ways.find(|way| !matches!(way, Way::Shut)).unwrap_or(Way::Shut)
    }

    fn way(&self, from: [f32; 2], to: [f32; 2], through: bool, careful: bool, tight: bool) -> Way {
        let Some(ground) = self.ground.as_ref() else { return Way::Straight };
        let blocks = self.blocks().into_iter().filter(|b| !(through && b.2)).map(|(pos, reach, _)| (pos, reach));
        let mut blocks: Vec<_> = blocks.collect();
        blocks.extend(self.traps().filter(|_| careful));
        // Doors that lead elsewhere are to be kept away from.
        let gates = self.map.as_ref().and_then(|m| m.gates).unwrap_or_default();
        let elsewhere = |gate: &[f32; 2]| (0..2).any(|i| (gate[i] - to[i]).abs() > [45.0, 35.0][i]);
        let kept = |side: usize| [0, 1].map(|i| dfo_sim::DOOR_REACH[side / 2][i] + 2.0 - REACH[i]);
        let doors = self.doors().into_iter().map(|side| (gates[side], kept(side)));
        blocks.extend(doors.filter(|(gate, _)| elsewhere(gate)));
        let roomy = |at: [f32; 2], more: [f32; 2]| {
            let hit = |(pos, r): &([f32; 2], [f32; 2])| (0..2).all(|i| (at[i] - pos[i]).abs() < r[i] + REACH[i] + more[i]);
            ground.fits(at, [REACH[0] + more[0], REACH[1] + more[1]], false) && !blocks.iter().any(hit)
        };
        // One walks both ways at once, then what is left of the longer one.
        let straight = |to: [f32; 2], more: [f32; 2]| {
            let mut at = from;
            while at != to {
                (0..2).for_each(|i| at[i] += (to[i] - at[i]).clamp(-PACE[i], PACE[i]));
                if !roomy(at, more) {
                    return false;
                }
            }
            true
        };
        let mut plans = self.plans.borrow_mut();
        let plan = &mut plans[usize::from(through) + 2 * usize::from(careful) + 4 * usize::from(tight)];
        // To set out like this takes some room, or a step later there might be none.
        plan.4 = straight(to, if plan.4 { [0.0; 2] } else { [2.0; 2] });
        if plan.4 {
            return Way::Straight;
        }
        let size = [(ground.width() / STEP[0]) as usize + 1, (ground.depth() / STEP[1]) as usize + 1];
        let at = |c: usize| [(c % size[0]) as f32 * STEP[0], (c / size[0]) as f32 * STEP[1]];
        if plan.0 != blocks {
            // Open is where one can stand anywhere nearer to it than to the next, so that no way between two is barred.
            // A gap narrower than one stride cannot be hit.
            let half = if tight { [1.5, 0.8] } else { STEP.map(|s| s / 2.0) };
            *plan = (blocks.clone(), (0..size[0] * size[1]).map(|c| roomy(at(c), half)).collect(), 0, Vec::new(), false);
        }
        let open = &plan.1;
        let nearest = |p: [f32; 2]| {
            let far = |c: &usize| ((at(*c)[0] - p[0]).hypot(at(*c)[1] - p[1]) * 10.0) as i32;
            (0..open.len()).filter(|c| open[*c]).min_by_key(far)
        };
        // The nearest may be behind a tree, so rather the nearest that one gets to.
        let around = |c: &usize| (0..2).all(|i| (at(*c)[i] - from[i]).abs() < STEP[i] * 8.0);
        let mut close: Vec<usize> = (0..open.len()).filter(|c| open[*c] && around(c)).collect();
        close.sort_by_key(|c| (at(*c)[0] - from[0]).hypot(at(*c)[1] - from[1]) as i32);
        let start = close.into_iter().find(|c| straight(at(*c), [0.0; 2])).or_else(|| nearest(from));
        let (Some(start), Some(goal)) = (start, nearest(to)) else { return Way::Shut };
        // As near as one gets, unless something can be broken.
        if start == goal {
            return if through { Way::Straight } else { Way::Shut };
        }
        // How many steps it is from everywhere.
        if plan.2 != goal || plan.3.is_empty() {
            let mut steps = vec![u32::MAX; open.len()];
            let mut queue = VecDeque::from([goal]);
            steps[goal] = 0;
            while let Some(c) = queue.pop_front() {
                let (x, y) = (c % size[0], c / size[0]);
                let sides = [(x > 0, -1), (x + 1 < size[0], 1), (y > 0, -(size[0] as isize)), (y + 1 < size[1], size[0] as isize)];
                for n in sides.into_iter().filter(|s| s.0).map(|s| c.wrapping_add_signed(s.1)) {
                    if open[n] && steps[n] == u32::MAX {
                        steps[n] = steps[c] + 1;
                        queue.push_back(n);
                    }
                }
            }
            (plan.2, plan.3) = (goal, steps);
        }
        let steps = &plan.3;
        if steps[start] == u32::MAX {
            return Way::Shut;
        }
        // Into the next cell that is nearer, or two at once if there is room; first out of whatever one stands in.
        let cell = [0, 1].map(|i| (from[i] / STEP[i]).round() as i32);
        let known = |x: i8, y: i8| {
            let c = [cell[0] + i32::from(x), cell[1] + i32::from(y)];
            let inside = (0..2).all(|i| (0..size[i] as i32).contains(&c[i]));
            inside.then(|| steps[c[1] as usize * size[0] + c[0] as usize]).filter(|n| *n != u32::MAX)
        };
        if std::env::var("DEEP").is_ok() && (self.wire.seconds() / dfo_sim::TICK) as u32 % 200 == 0 {
            eprintln!("deep: through {through} careful {careful} {from:?} start {:?} {} goal {:?}; now {:?}", at(start), steps[start], at(goal), known(0, 0));
            for y in -6..7 {
                eprintln!("{}", (-10..11).map(|x| known(x, y).map_or("   .".into(), |n| format!("{n:4}"))).collect::<String>());
            }
        }
        let Some(now) = known(0, 0) else {
            let [x, y] = [0, 1].map(|i| at(start)[i] - from[i]).map(|d| if d.abs() < 0.5 { 0 } else { d.signum() as i8 });
            return Way::By(x, y);
        };
        let aslant = |(x, y): (i8, i8)| known(x, 0).is_some() && known(0, y).is_some();
        let two = [(1, 1), (1, -1), (-1, 1), (-1, -1)].into_iter().filter(|w| aslant(*w));
        let one = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        let (x, y) = two.chain(one).filter(|w| known(w.0, w.1).is_some_and(|n| n < now)).min_by_key(|w| known(w.0, w.1)).unwrap_or((0, 0));
        Way::By(x, y)
    }

    pub fn toward(&self, x: f32, y: f32, close: [f32; 2]) -> Control {
        let Some(me) = self.me() else { return Control::default() };
        if (x - me.pos[0]).abs() > close[0] || (y - me.pos[1]).abs() > close[1] {
            let from = [me.pos[0], me.pos[1]];
            let mut way = self.around(from, [x, y], false);
            if std::env::var("SHOW").is_ok_and(|v| v == "way") && (self.wire.seconds() / dfo_sim::TICK) as u32 % 200 == 0 {
                let what = match &way { Way::Straight => "straight".into(), Way::Shut => "shut".into(), Way::By(x, y) => format!("{x} {y}") };
                eprintln!("{:.1} s: {from:?} to {:?}: {what}; blocks {:?}", self.wire.seconds(), [x, y], self.blocks());
            }
            if matches!(way, Way::Shut) {
                // Then through whatever can be broken.
                let near = |(pos, reach, breaks): &([f32; 2], [f32; 2], bool)| {
                    let off = [0, 1].map(|i| ((pos[i] - from[i]).abs() - reach[i]).max(0.0));
                    (*breaks && off[0] < 60.0 && off[1] < 14.0).then_some((off[0] + off[1] * 3.0, *pos, *reach))
                };
                let nearest = self.blocks().iter().filter_map(near).min_by(|a, b| a.0.total_cmp(&b.0));
                if let Some((_, [at, row], reach)) = nearest {
                    // From behind or before it no blow reaches it, so from beside it if one gets there.
                    let beside = [-1.0, 1.0].map(|side| [at + side * (reach[0] + REACH[0] + 8.0), row]);
                    let ways = beside.iter().filter(|s| (row - from[1]).abs() > reach[1].min(8.0) && self.stands(**s));
                    let mut ways = ways.map(|s| (s, self.around(from, *s, false))).filter(|(_, w)| !matches!(w, Way::Shut));
                    let ahead = |to: f32, now: f32| if (to - now).abs() < 2.0 { 0 } else { (to - now).signum() as i8 };
                    if let Some((spot, way)) = ways.next() {
                        let (x, y) = if let Way::By(x, y) = way { (x, y) } else { (ahead(spot[0], from[0]), ahead(spot[1], from[1])) };
                        return Control { x, y, ..Control::default() };
                    }
                    let x = if (at - from[0]).abs() < 4.0 { 0 } else { (at - from[0]).signum() as i8 };
                    return Control { x, presses: vec![Press::Attack], ..Control::default() };
                }
                way = self.around(from, [x, y], true);
            }
            if let Way::By(x, y) = way {
                return Control { x, y, ..Control::default() };
            }
        }
        let way = |d: f32, close: f32| if d.abs() <= close { 0 } else { d.signum() as i8 };
        let (dx, dy) = (x - me.pos[0], y - me.pos[1]);
        Control { x: way(dx, close[0]), y: way(dy, close[1]), run: dx.abs() > 80.0, ..Control::default() }
    }

    /// Fight whatever is nearest, collect what it leaves, then take the door used least.
    pub fn fight(&self, used: &[([u8; 2], usize)]) -> Control {
        let Some(me) = self.me() else { return Control::default() };
        let you = self.place.as_ref().unwrap().you;
        let far = |p: [f32; 2]| (p[0] - me.pos[0]).hypot(p[1] - me.pos[1]);
        let enemy = |look: &Look| match look {
            Look::Monster { .. } | Look::Fighter { enemy: true, .. } => true,
            Look::Object { index } => self.breaks.contains(index),
            _ => false,
        };
        let monster = |id: &u32| self.known.get(id).is_some_and(|c| enemy(&c.look));
        // Some doors have an egg or a pot right before them. Those of others are left alone, or one is in the next room.
        let gates = self.map.as_ref().and_then(|m| m.gates).unwrap_or_default();
        let door = self.next_door(used);
        let blocked: Vec<[f32; 2]> = door.into_iter().map(|side| gates[side]).collect();
        let before_door = |(pos, reach, breaks): &([f32; 2], [f32; 2], bool)| {
            *breaks && self.open && blocked.iter().any(|g| (pos[0] - g[0]).abs() < reach[0] + 25.0 && (pos[1] - g[1]).abs() < reach[1] + 15.0)
        };
        let in_the_way: Vec<[f32; 2]> = self.blocks().iter().filter(|b| before_door(b)).map(|b| b.0).collect();
        let foe = |a: &&ActorFrame| monster(&a.id) || in_the_way.contains(&[a.pos[0], a.pos[1]]);
        let foes = self.actors.values().filter(|a| a.id != you && a.state != State::Dead).filter(foe);
        if let Some(foe) = foes.min_by(|a, b| far([a.pos[0], a.pos[1]]).total_cmp(&far([b.pos[0], b.pos[1]]))) {
            // Things are struck from before them, since most stand at a wall.
            if let Some(Look::Object { index }) = self.known.get(&foe.id).map(|c| &c.look) {
                let body = self.library.object(*index, 1).ok();
                let reach = body.as_ref().map_or([0.0; 2], |body| body.reach);
                // How far to the front it can be struck. Piles of bones are wider than that, so they are struck from the side.
                let frames = body.iter().flat_map(|b| b.clips.values()).filter_map(|c| c.frames.first());
                let front = frames.flat_map(|f| &f.body).map(|b| b.pos[1] + b.size[1]).fold(0.0, f32::max);
                let [wide, deep] = [reach[0] + REACH[0] + 8.0, reach[1] + REACH[1] + 7.0];
                let spots = [[0.0, deep], [-wide, 0.0], [wide, 0.0], [0.0, -deep]].map(|d| [foe.pos[0] + d[0], foe.pos[1] + d[1]]);
                let struck = |s: &[f32; 2]| s[1] == foe.pos[1] || (s[1] - foe.pos[1]).abs() < front + 12.0;
                let open = |s: &[f32; 2]| struck(s) && self.stands(*s) && !matches!(self.around([me.pos[0], me.pos[1]], *s, false), Way::Shut);
                let [x, y] = spots.into_iter().find(open).unwrap_or(spots[0]);
                let control = self.toward(x, y, [12.0, 3.0]);
                let there = (control.x, control.y) == (0, 0);
                let ahead = (foe.pos[0] - me.pos[0]).signum() as i8;
                return if there { Control { x: ahead, presses: vec![Press::Attack], ..Control::default() } } else { control };
            }
            // On this side of it or, if something stands there, wherever there is room beside it.
            let near = if me.pos[0] < foe.pos[0] { -55.0 } else { 55.0 };
            let room = |dx: &f32| self.stands([foe.pos[0] + dx, foe.pos[1]]);
            let side = [near, -near, near * 0.6, -near * 0.6, 0.0].into_iter().find(room).unwrap_or(near);
            let (dx, dy) = (foe.pos[0] - me.pos[0], foe.pos[1] - me.pos[1]);
            // Those that hover are fought in the air.
            if foe.pos[2] > 70.0 && dx.abs() < 60.0 && dy.abs() < 12.0 {
                let presses = if me.pos[2] > 40.0 { vec![Press::Attack] } else { vec![Press::Jump] };
                return Control { x: dx.signum() as i8, presses, ..Control::default() };
            }
            if dx.abs() < 75.0 && dy.abs() < 9.0 {
                let presses = if dx.abs() < 70.0 { vec![Press::Skill(46), Press::Attack] } else { vec![Press::Attack] };
                return Control { x: dx.signum() as i8, presses, ..Control::default() };
            }
            // Not along its own row, where stones and arrows fly.
            let clear = |dy: &f32| self.stands([me.pos[0], foe.pos[1] + dy]) && self.stands([foe.pos[0] + side, foe.pos[1] + dy]);
            let beside = if dy > 0.0 { [-45.0, 45.0] } else { [45.0, -45.0] };
            let row = if dx.abs() > 130.0 { beside.into_iter().find(clear).unwrap_or(0.0) } else { 0.0 };
            // Those that stay where nobody can go are struck when they reach out: from as near as one gets.
            if !self.stands([foe.pos[0] + side, foe.pos[1]]) {
                let from = [me.pos[0], me.pos[1]];
                if matches!(self.around(from, [foe.pos[0] + side, foe.pos[1]], true), Way::Straight) {
                    let x = if me.left == (dx < 0.0) { 0 } else { dx.signum() as i8 };
                    return Control { x, presses: vec![Press::Skill(46), Press::Attack], ..Control::default() };
                }
                return self.toward(foe.pos[0] + side, foe.pos[1], [10.0, 6.0]);
            }
            let control = self.toward(foe.pos[0] + side, foe.pos[1] + row, [10.0, 6.0]);
            // Whoever was thrown behind wreckage is leapt after.
            if (control.x, control.y) == (0, 0) && control.presses.is_empty() {
                let presses = if me.state == State::Stand { vec![Press::Jump] } else { Vec::new() };
                return Control { x: dx.signum() as i8, y: dy.signum() as i8, presses, ..Control::default() };
            }
            return control;
        }
        // What lies in a doorway is left: whoever goes for it is in the next room.
        let in_door = |p: [f32; 2]| {
            self.doors().into_iter().any(|side| (0..2).all(|i| (gates[side][i] - p[i]).abs() <= dfo_sim::DOOR_REACH[side / 2][i]))
        };
        if let Some(d) = self.drops.values().find(|d| !in_door([d.pos[0], d.pos[1]])) {
            // What a trunk or a chest gave lies inside it, so stand as far off as the server lets one.
            // Between two rocks from another side.
            let beside = [[0.0, 0.0], [34.0, 0.0], [-34.0, 0.0], [0.0, 19.0], [0.0, -19.0], [34.0, 16.0], [-34.0, 16.0], [34.0, -16.0], [-34.0, -16.0]];
            let spots = beside.iter().map(|b| [d.pos[0] + b[0], d.pos[1] + b[1]]);
            let from = [me.pos[0], me.pos[1]];
            let open = |spot: &[f32; 2]| self.stands(*spot) && !matches!(self.around(from, *spot, false), Way::Shut);
            let mut control = match spots.enumerate().find(|(_, s)| open(s)) {
                Some((0, _)) | None => self.toward(d.pos[0], d.pos[1], [40.0, 20.0]),
                Some((_, [x, y])) => self.toward(x, y, [5.0, 4.0]),
            };
            if (control.x, control.y) == (0, 0) {
                control.presses.push(Press::Attack);
            }
            return control;
        }
        let Some([x, y]) = door.and_then(|s| Some(self.map.as_ref()?.gates?[s])) else { return Control::default() };
        self.toward(x, y, [20.0, 10.0])
    }

    /// The side of the door to take: straight to the boss if it knows the way, or else the one used least.
    fn next_door(&self, used: &[([u8; 2], usize)]) -> Option<usize> {
        let PlaceKind::Dungeon { cell, .. } = self.place.as_ref()?.kind else { return None };
        // The boss comes last if there is something else to do.
        let last = |s: &usize| if self.thorough && self.leads_to_boss(*s) { 3 } else { 0 };
        let times = |s: &usize| used.iter().filter(|u| **u == (cell, *s)).count() + last(s);
        self.straight_to_boss().or_else(|| self.ways().into_iter().min_by_key(times))
    }

    fn leads_to_boss(&self, side: usize) -> bool {
        let Some(PlaceKind::Dungeon { cell, boss, .. }) = self.place.as_ref().map(|p| &p.kind) else { return false };
        let (dx, dy) = [(-1, 0), (1, 0), (0, -1), (0, 1)][side];
        [i32::from(cell[0]) + dx, i32::from(cell[1]) + dy] == boss.map(i32::from)
    }

    /// The side of the door on the shortest way to the boss, if there is a plan; to a friend first.
    fn straight_to_boss(&self) -> Option<usize> {
        let Some(PlaceKind::Dungeon { cell, boss, maze, .. }) = self.place.as_ref().map(|p| &p.kind) else { return None };
        let maze = self.plan.as_ref()?.mazes.get(usize::from(*maze))?;
        let bits = [dfo_data::LEFT, dfo_data::RIGHT, dfo_data::UP, dfo_data::DOWN];
        let steps: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
        let along = self.known.values().any(|c| matches!(c.look, Look::Fighter { enemy: false, .. }));
        let goal = self.friend_at.filter(|at| !along && *at != cell.map(usize::from)).unwrap_or(boss.map(usize::from));
        let mut far = BTreeMap::from([(goal, 0)]);
        let mut queue = VecDeque::from([goal]);
        let next = |[x, y]: [usize; 2], side: usize| {
            let there = [x.checked_add_signed(steps[side].0)?, y.checked_add_signed(steps[side].1)?];
            (maze.door(x, y) & bits[side] != 0).then_some(there)
        };
        while let Some(at) = queue.pop_front() {
            for there in (0..4).filter_map(|side| next(at, side)) {
                if !far.contains_key(&there) {
                    far.insert(there, far[&at] + 1);
                    queue.push_back(there);
                }
            }
        }
        let here = cell.map(usize::from);
        (0..4).filter_map(|side| Some((*far.get(&next(here, side)?)?, side))).min().map(|(_, side)| side)
    }

    /// The doors one can go through now.
    pub fn ways(&self) -> Vec<usize> {
        self.doors().into_iter().filter(|side| !self.barred || !self.leads_to_boss(*side)).collect()
    }

    /// Sides of this room with a door: left, right, up, down.
    pub fn doors(&self) -> Vec<usize> {
        let Some(PlaceKind::Dungeon { doors, .. }) = self.place.as_ref().map(|p| &p.kind) else { return vec![] };
        let bits = [dfo_data::LEFT, dfo_data::RIGHT, dfo_data::UP, dfo_data::DOWN];
        (0..4).filter(|&s| doors & bits[s] != 0).collect()
    }

    pub fn enter_the_game(&mut self) {
        while !matches!(self.hear(), ToClient::Characters(_)) {
            assert!(self.refused.is_empty(), "{:?}", self.refused);
        }
        if self.characters.is_empty() {
            self.send(ToServer::CreateCharacter { name: "Bot".into(), job: 0 });
            while !matches!(self.hear(), ToClient::Characters(_)) {}
        }
        let id = self.characters[0].id;
        self.send(ToServer::Play { id });
        self.until("appear in town", 20, |b| b.me().is_some() && b.sheet.level > 0, |_| Control::default());
    }

    pub fn walk_to_the_dungeon_gate(&mut self) {
        self.until("reach the gate area", 40, |b| b.place.as_ref().unwrap().map.contains("d_elvengard"), |b| {
            b.toward(1555.0, 260.0, [2.0, 8.0])
        });
        self.until("reach the dungeon gate", 30, |b| !b.gate.is_empty(), |b| b.toward(656.0, 250.0, [2.0, 8.0]));
    }

    pub fn enter(&mut self, dungeon: i32) {
        self.enter_at(dungeon, 0);
    }

    pub fn enter_at(&mut self, dungeon: i32, difficulty: u8) {
        self.cleared = None;
        self.send(ToServer::EnterDungeon { dungeon, difficulty, hell: false });
        self.until("enter the dungeon", 10, |b| matches!(b.place.as_ref().unwrap().kind, PlaceKind::Dungeon { .. }), |b| {
            assert!(b.refused.is_empty(), "{:?}", b.refused);
            Control::default()
        });
    }

    pub fn clear_the_dungeon(&mut self) {
        self.explore(|b| b.cleared.is_some());
    }

    /// Walk a path through the rooms, remembering doors used so a dead end is not revisited forever.
    pub fn explore(&mut self, done: impl Fn(&Self) -> bool) {
        let began = self.wire.seconds();
        let mut used: Vec<([u8; 2], usize)> = Vec::new();
        while !done(self) {
            assert!(self.wire.seconds() - began < 1800.0, "too many rooms; {}", self.situation());
            let here = self.place.clone().unwrap();
            let PlaceKind::Dungeon { cell, .. } = here.kind else { panic!("left the dungeon: {here:?}") };
            let known = used.clone();
            let over = |b: &Self| done(b) || b.place.as_ref() != Some(&here);
            self.until("finish a room", 900, over, |b| b.fight(&known));
            if let PlaceKind::Dungeon { cell: next, .. } = self.place.as_ref().unwrap().kind {
                let (dx, dy) = (i32::from(next[0]) - i32::from(cell[0]), i32::from(next[1]) - i32::from(cell[1]));
                let side = match (dx, dy) {
                    (-1, _) => 0,
                    (1, _) => 1,
                    (_, -1) => 2,
                    _ => 3,
                };
                used.push((cell, side));
                // Going straight back is the last choice.
                used.push((next, [1, 0, 3, 2][side]));
                // Whoever or whatever was there has been seen to.
                self.friend_at = self.friend_at.filter(|at| *at != cell.map(usize::from));
            }
        }
    }

    pub fn leave_the_dungeon(&mut self) {
        self.gate.clear();
        self.send(ToServer::LeaveDungeon);
        self.until("be in town", 10, |b| matches!(b.place.as_ref().unwrap().kind, PlaceKind::Town { .. }), |_| {
            Control::default()
        });
    }

    /// Through a way out of this part of town; none is the dungeon gate.
    pub fn walk_to(&mut self, to: Option<(i32, i32)>) {
        let way = self.map.as_ref().unwrap().move_areas.iter().find(|a| a.to == to).map(|a| a.rect);
        let [x, y, w, h] = way.unwrap_or_else(|| panic!("no way to {to:?} from {:?}", self.place));
        let there = |b: &Self| match to {
            None => !b.gate.is_empty(),
            Some((town, area)) => b.place.as_ref().unwrap().kind == PlaceKind::Town { town, area },
        };
        self.until("walk there", 60, there, |b| b.toward(x + w / 2.0, y + h / 2.0, [4.0, 4.0]));
    }

    pub fn quest(&self, quest: i32) -> Option<&QuestState> {
        self.sheet.quests.iter().find(|q| q.quest == quest)
    }

    pub fn carries(&self, item: i32) -> u32 {
        self.sheet.bag.iter().filter(|(_, i)| i.index == item).map(|(_, i)| i.count).sum()
    }

    /// Ask for something that will be turned down, and say why.
    pub fn told_no(&mut self, message: ToServer) -> String {
        self.refused.clear();
        self.send(message);
        self.until("be refused", 5, |b| !b.refused.is_empty(), |_| Control::default());
        self.refused.remove(0)
    }
}

/// Each dungeon and the gate it is reached from.
pub fn gates(content: &Content) -> BTreeMap<i32, (i32, i32)> {
    let maps = content.list("worldmap/worldmap.usa.lst").unwrap();
    let mut gates = BTreeMap::new();
    for (town, path) in content.list("town/town.usa.lst").unwrap() {
        let Ok(place) = dfo_data::Town::load(content, &path) else { continue };
        for area in place.areas.iter().filter(|a| a.kind == "dungeon gate") {
            for map in area.numbers.iter().filter_map(|n| maps.get(n)) {
                for (dungeon, _) in dfo_data::WorldMap::load(content, map).unwrap().dungeons {
                    gates.entry(dungeon).or_insert((town, area.index));
                }
            }
        }
    }
    gates
}

pub const SWORD: i32 = 27105;

/// The same sword, only that it hits many times as hard: this is about the dungeons, not about being good at them.
pub fn sharpen(content: &Content, times: i32) -> PathBuf {
    let file = &content.list("equipment/equipment.usa.lst").unwrap()[&SWORD];
    let harder = |line: &str| match line.strip_prefix("[equipment physical attack] ") {
        Some(numbers) => numbers.split_whitespace().fold(String::from("[equipment physical attack]"), |line, n| {
            format!("{line} +{}", n.parse::<i32>().unwrap() * times)
        }),
        None => line.to_owned(),
    };
    let text = content.text(file).unwrap().lines().map(harder).collect::<Vec<_>>().join("\n");
    // Tests of one program run side by side, and each clears up after itself.
    static MADE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let made = MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let folder = std::env::temp_dir().join(format!("dfo-test-sword-{}-{made}", std::process::id()));
    std::fs::create_dir_all(folder.join(file).parent().unwrap()).unwrap();
    std::fs::write(folder.join(file), text).unwrap();
    folder
}
