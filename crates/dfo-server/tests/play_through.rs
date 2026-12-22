//! A bot plays the game over a real connection: new account, town, dungeon, boss, and back.

use dfo_data::{Content, Map};
use dfo_protocol::*;
use dfo_server::{Config, net::Server, start};
use dfo_sim::{Control, Event, Ground, Id, Library, Press, State};
use std::{
    collections::{BTreeMap, VecDeque},
    net::TcpStream,
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn client() -> PathBuf {
    std::env::var_os("DFO_CLIENT").map_or_else(|| root().join("client/game"), PathBuf::from)
}

/// A server on a free port with an empty database of its own.
fn server(name: &str) -> (Server, PathBuf) {
    server_with(name, |_| ())
}

/// The same, but `fill` may put something into the database first.
fn server_with(name: &str, fill: impl FnOnce(&dfo_server::db::Db)) -> (Server, PathBuf) {
    let database = std::env::temp_dir().join(format!("dfo-test-{name}-{}.sqlite", std::process::id()));
    for end in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{end}", database.display()));
    }
    fill(&dfo_server::db::Db::open(&database).unwrap());
    let config = || Config {
        address: "127.0.0.1:0".into(),
        client: client(),
        content: vec![root().join("content")],
        database: database.clone(),
    };
    (start(config()).unwrap(), database)
}

struct Bot {
    stream: TcpStream,
    content: Arc<Content>,
    library: Library,
    map: Option<Map>,
    ground: Option<Ground>,
    place: Option<Place>,
    open: bool,
    known: BTreeMap<Id, ActorCard>,
    actors: BTreeMap<Id, ActorFrame>,
    drops: BTreeMap<Id, Drop>,
    sheet: Sheet,
    characters: Vec<CharacterCard>,
    gate: Vec<DungeonChoice>,
    score: Option<Score>,
    cleared: Option<Ending>,
    cards: BTreeMap<(bool, u8), Prize>,
    refused: Vec<String>,
    said: Vec<String>,
    notices: Vec<String>,
    used: Vec<(i32, f32)>,
    hurt: usize,
    dealt: usize,
    rooms: Vec<String>,
    quests: QuestBook,
    forged: Vec<Forged>,
}

impl Bot {
    fn new(server: &Server) -> Self {
        let content = Arc::new(Content::open(client(), vec![root().join("content")]).unwrap());
        Self {
            stream: connect(server.address).unwrap(),
            library: Library::new(content.clone()).unwrap(),
            content,
            map: None,
            ground: None,
            place: None,
            open: false,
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
            forged: Vec::new(),
        }
    }

    fn send(&mut self, message: ToServer) {
        send(&mut self.stream, &message).unwrap();
    }

    fn me(&self) -> Option<ActorFrame> {
        self.actors.get(&self.place.as_ref()?.you).copied()
    }

    /// Take in one message.
    fn hear(&mut self) -> ToClient {
        let message: ToClient = receive(&mut self.stream).unwrap();
        let you = self.place.as_ref().map(|p| p.you);
        match message.clone() {
            ToClient::Characters(c) => self.characters = c,
            ToClient::Place(p) => {
                let map = Map::load(&self.content, &p.map).unwrap();
                self.ground = Ground::load(&self.content, &map).ok();
                self.map = Some(map);
                self.open = matches!(p.kind, PlaceKind::Dungeon { open: true, .. });
                self.rooms.push(p.map.clone());
                self.place = Some(p);
                self.known.clear();
                self.actors.clear();
                self.drops.clear();
            }
            ToClient::Appear(card) => drop(self.known.insert(card.id, card)),
            ToClient::Vanish { id } => drop(self.known.remove(&id)),
            ToClient::Snapshot { actors, .. } => self.actors = actors.into_iter().map(|a| (a.id, a)).collect(),
            ToClient::Events(events) => {
                for event in events {
                    if let Event::Hit { to, by, .. } = event {
                        self.hurt += usize::from(Some(to) == you);
                        self.dealt += usize::from(Some(by) == you);
                    }
                }
            }
            ToClient::Sheet(sheet) => self.sheet = sheet,
            ToClient::Gate(choices) => self.gate = choices,
            ToClient::DoorsOpen => self.open = true,
            ToClient::Drop(d) => drop(self.drops.insert(d.id, d)),
            ToClient::DropTaken { id, .. } => drop(self.drops.remove(&id)),
            ToClient::Score(score) => self.score = Some(score),
            ToClient::DungeonCleared(ending) => self.cleared = Some(ending),
            ToClient::CardTurned { paid, place, prize, .. } => drop(self.cards.insert((paid, place), prize)),
            ToClient::Refused { reason } => self.refused.push(reason),
            ToClient::Said { from, text } => self.said.push(format!("{from}: {text}")),
            ToClient::Notice { text } => self.notices.push(text),
            ToClient::Used { item, ms } => self.used.push((item, ms)),
            ToClient::Forged(what) => self.forged.push(what),
            ToClient::Quests(book) => self.quests = book,
            ToClient::PartySaid { from, text } => self.said.push(format!("[Party] {from}: {text}")),
            ToClient::OnlinePlayers { .. }
            | ToClient::PartyState(_)
            | ToClient::PartyInvite { .. }
            | ToClient::Friends { .. } => {}
            ToClient::Hello { .. } | ToClient::Welcome => {}
        }
        message
    }

    /// Act on every snapshot until `done`, or fail.
    fn until(&mut self, what: &str, seconds: u64, done: impl Fn(&Self) -> bool, mut act: impl FnMut(&Self) -> Control) {
        let end = Instant::now() + Duration::from_secs(seconds);
        // Where it last was, for how many snapshots, and how long to walk around something still.
        let (mut last, mut still, mut aside, mut way) = ([0.0; 3], 0, 0, 1);
        while !done(self) {
            if Instant::now() >= end {
                let others = self.actors.values().map(|a| (self.known.get(&a.id).map(|c| &c.look), a.pos, a.state, a.hp));
                let others: Vec<_> = others.collect();
                panic!("gave up: {what}; at {:?} {:?}\n{others:#?}\n{:?}", self.place, self.me(), self.drops);
            }
            if let ToClient::Snapshot { .. } = self.hear() {
                if self.me().is_some_and(|me| me.state == State::Dead) {
                    self.send(ToServer::Revive);
                }
                let mut control = act(self);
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
                self.send(ToServer::Control(control));
            }
        }
    }

    /// Where to walk first when something stands between here and there.
    fn around(&self, from: [f32; 2], to: [f32; 2]) -> Option<[f32; 2]> {
        const REACH: [f32; 2] = [20.0, 5.0];
        const STEP: [f32; 2] = [6.0, 3.0];
        let ground = self.ground.as_ref()?;
        let solid = |a: &ActorFrame| {
            let Look::Object { index } = self.known.get(&a.id)?.look else { return None };
            let body = self.library.object(index, 1).ok()?;
            let blocks = body.object.as_ref()?.pass == dfo_data::Pass::Nobody;
            blocks.then_some(([a.pos[0], a.pos[1]], body.reach))
        };
        let blocks: Vec<_> = self.actors.values().filter_map(solid).collect();
        let free = |at: [f32; 2]| {
            let hit = |(pos, r): &([f32; 2], [f32; 2])| (0..2).all(|i| (at[i] - pos[i]).abs() < r[i] + REACH[i]);
            ground.fits(at, REACH, false) && !blocks.iter().any(hit)
        };
        // One walks both ways at once, then what is left of the longer one.
        let straight = |to: [f32; 2]| {
            let mut at = from;
            while at != to {
                (0..2).for_each(|i| at[i] += (to[i] - at[i]).clamp(-3.0, 3.0));
                if !free(at) {
                    return false;
                }
            }
            true
        };
        if blocks.is_empty() || straight(to) {
            return None;
        }
        let size = [(ground.width() / STEP[0]) as usize + 1, (ground.depth() / STEP[1]) as usize + 1];
        let at = |c: usize| [(c % size[0]) as f32 * STEP[0], (c / size[0]) as f32 * STEP[1]];
        let open: Vec<bool> = (0..size[0] * size[1]).map(|c| free(at(c))).collect();
        let nearest = |p: [f32; 2]| {
            let far = |c: &usize| ((at(*c)[0] - p[0]).hypot(at(*c)[1] - p[1]) * 10.0) as i32;
            (0..open.len()).filter(|c| open[*c]).min_by_key(far)
        };
        let (start, goal) = (nearest(from)?, nearest(to)?);
        let mut next = vec![usize::MAX; open.len()];
        let mut queue = VecDeque::from([goal]);
        next[goal] = goal;
        while let Some(c) = queue.pop_front().filter(|c| *c != start) {
            let (x, y) = (c % size[0], c / size[0]);
            let sides = [(x > 0, -1), (x + 1 < size[0], 1), (y > 0, -(size[0] as isize)), (y + 1 < size[1], size[0] as isize)];
            for n in sides.into_iter().filter(|s| s.0).map(|s| c.wrapping_add_signed(s.1)) {
                if open[n] && next[n] == usize::MAX {
                    next[n] = c;
                    queue.push_back(n);
                }
            }
        }
        if next[start] == usize::MAX {
            return None;
        }
        let path = std::iter::successors(Some(start), |c| Some(next[*c]).filter(|n| n != c)).take(open.len());
        Some(path.map(at).take_while(|p| straight(*p)).last().unwrap_or(at(start)))
    }

    fn toward(&self, x: f32, y: f32, close: [f32; 2]) -> Control {
        let Some(me) = self.me() else { return Control::default() };
        if (x - me.pos[0]).abs() > close[0] || (y - me.pos[1]).abs() > close[1] {
            if let Some(to) = self.around([me.pos[0], me.pos[1]], [x, y]) {
                let way = |i: usize| if (to[i] - me.pos[i]).abs() < 1.0 { 0 } else { (to[i] - me.pos[i]).signum() as i8 };
                return Control { x: way(0), y: way(1), ..Control::default() };
            }
        }
        let way = |d: f32, close: f32| if d.abs() <= close { 0 } else { d.signum() as i8 };
        let (dx, dy) = (x - me.pos[0], y - me.pos[1]);
        Control { x: way(dx, close[0]), y: way(dy, close[1]), run: dx.abs() > 80.0, ..Control::default() }
    }

    /// Fight whatever is nearest, collect what it leaves, then take the door used least.
    fn fight(&self, used: &[([u8; 2], usize)]) -> Control {
        let Some(me) = self.me() else { return Control::default() };
        let you = self.place.as_ref().unwrap().you;
        let far = |p: [f32; 2]| (p[0] - me.pos[0]).hypot(p[1] - me.pos[1]);
        let monster = |id: &u32| matches!(self.known.get(id).map(|c| &c.look), Some(Look::Monster { .. }));
        let foes = self.actors.values().filter(|a| a.id != you && a.state != State::Dead && monster(&a.id));
        if let Some(foe) = foes.min_by(|a, b| far([a.pos[0], a.pos[1]]).total_cmp(&far([b.pos[0], b.pos[1]]))) {
            let side = if me.pos[0] < foe.pos[0] { -55.0 } else { 55.0 };
            let (dx, dy) = (foe.pos[0] - me.pos[0], foe.pos[1] - me.pos[1]);
            if dx.abs() < 75.0 && dy.abs() < 12.0 {
                let presses = if dx.abs() < 70.0 { vec![Press::Skill(46), Press::Attack] } else { vec![Press::Attack] };
                return Control { x: dx.signum() as i8, presses, ..Control::default() };
            }
            return self.toward(foe.pos[0] + side, foe.pos[1], [10.0, 6.0]);
        }
        if let Some(d) = self.drops.values().next() {
            let mut control = self.toward(d.pos[0], d.pos[1], [25.0, 12.0]);
            if (control.x, control.y) == (0, 0) {
                control.presses.push(Press::Attack);
            }
            return control;
        }
        let PlaceKind::Dungeon { cell, .. } = self.place.as_ref().unwrap().kind else { return Control::default() };
        let times = |s: &usize| used.iter().filter(|u| **u == (cell, *s)).count();
        let side = self.doors().into_iter().min_by_key(times);
        let Some([x, y]) = side.and_then(|s| Some(self.map.as_ref()?.gates?[s])) else { return Control::default() };
        self.toward(x, y, [20.0, 10.0])
    }

    /// Sides of this room with a door: left, right, up, down.
    fn doors(&self) -> Vec<usize> {
        let PlaceKind::Dungeon { doors, .. } = self.place.as_ref().unwrap().kind else { return vec![] };
        let bits = [dfo_data::LEFT, dfo_data::RIGHT, dfo_data::UP, dfo_data::DOWN];
        (0..4).filter(|&s| doors & bits[s] != 0).collect()
    }

    fn enter_the_game(&mut self) {
        while !matches!(self.hear(), ToClient::Characters(_)) {}
        if self.characters.is_empty() {
            self.send(ToServer::CreateCharacter { name: "Bot".into(), job: 0 });
            while !matches!(self.hear(), ToClient::Characters(_)) {}
        }
        let id = self.characters[0].id;
        self.send(ToServer::Play { id });
        self.until("appear in town", 20, |b| b.me().is_some() && b.sheet.level > 0, |_| Control::default());
    }

    fn walk_to_the_dungeon_gate(&mut self) {
        self.until("reach the gate area", 40, |b| b.place.as_ref().unwrap().map.contains("d_elvengard"), |b| {
            b.toward(1555.0, 260.0, [2.0, 8.0])
        });
        self.until("reach the dungeon gate", 30, |b| !b.gate.is_empty(), |b| b.toward(656.0, 250.0, [2.0, 8.0]));
    }

    fn enter(&mut self, dungeon: i32) {
        self.cleared = None;
        self.send(ToServer::EnterDungeon { dungeon, difficulty: 0 });
        self.until("enter the dungeon", 10, |b| matches!(b.place.as_ref().unwrap().kind, PlaceKind::Dungeon { .. }), |b| {
            assert!(b.refused.is_empty(), "{:?}", b.refused);
            Control::default()
        });
    }

    fn clear_the_dungeon(&mut self) {
        self.explore(|b| b.cleared.is_some());
    }

    /// Walk a path through the rooms, remembering doors used so a dead end is not revisited forever.
    fn explore(&mut self, done: impl Fn(&Self) -> bool) {
        let began = Instant::now();
        let mut used: Vec<([u8; 2], usize)> = Vec::new();
        while !done(self) {
            assert!(began.elapsed().as_secs() < 400, "rooms so far: {:?}", self.rooms);
            let here = self.place.clone().unwrap();
            let PlaceKind::Dungeon { cell, .. } = here.kind else { panic!("left the dungeon: {here:?}") };
            let known = used.clone();
            let over = |b: &Self| done(b) || b.place.as_ref() != Some(&here);
            self.until("finish a room", 120, over, |b| b.fight(&known));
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
            }
        }
    }

    fn leave_the_dungeon(&mut self) {
        self.gate.clear();
        self.send(ToServer::LeaveDungeon);
        self.until("be in town", 10, |b| matches!(b.place.as_ref().unwrap().kind, PlaceKind::Town { .. }), |_| {
            Control::default()
        });
    }

    /// Through a way out of this part of town; none is the dungeon gate.
    fn walk_to(&mut self, to: Option<(i32, i32)>) {
        let way = self.map.as_ref().unwrap().move_areas.iter().find(|a| a.to == to).map(|a| a.rect);
        let [x, y, w, h] = way.unwrap_or_else(|| panic!("no way to {to:?} from {:?}", self.place));
        let there = |b: &Self| match to {
            None => !b.gate.is_empty(),
            Some((town, area)) => b.place.as_ref().unwrap().kind == PlaceKind::Town { town, area },
        };
        self.until("walk there", 60, there, |b| b.toward(x + w / 2.0, y + h / 2.0, [4.0, 4.0]));
    }

    fn quest(&self, quest: i32) -> Option<&QuestState> {
        self.sheet.quests.iter().find(|q| q.quest == quest)
    }

    fn carries(&self, item: i32) -> u32 {
        self.sheet.bag.iter().filter(|(_, i)| i.index == item).map(|(_, i)| i.count).sum()
    }

    /// Ask for something that will be turned down, and say why.
    fn told_no(&mut self, message: ToServer) -> String {
        self.refused.clear();
        self.send(message);
        self.until("be refused", 5, |b| !b.refused.is_empty(), |_| Control::default());
        self.refused.remove(0)
    }
}

#[test]
fn a_new_player_clears_lorien_and_is_remembered() {
    let (server, database) = server("play");
    let mut bot = Bot::new(&server);
    bot.send(ToServer::Login { name: "robot".into(), password: "hunter22".into() });
    bot.hear();
    assert_eq!(bot.refused, ["Wrong account name or password."]);
    bot.send(ToServer::Register { name: "robot".into(), password: "hunter22".into() });
    bot.enter_the_game();
    assert_eq!(bot.place.as_ref().unwrap().kind, PlaceKind::Town { town: 1, area: 0 });
    assert_eq!((bot.sheet.level, bot.sheet.hp_max, bot.sheet.worn.len()), (1, 180.0, 1));

    bot.walk_to_the_dungeon_gate();
    println!("gate: {:?}", bot.gate);
    let lorien = bot.gate.iter().find(|d| d.index == 1).unwrap();
    assert_eq!(lorien.difficulty, Some(0));
    bot.send(ToServer::EnterDungeon { dungeon: 1, difficulty: 1 });
    bot.send(ToServer::EnterDungeon { dungeon: 1, difficulty: 0 });
    bot.until("enter Lorien", 10, |b| matches!(b.place.as_ref().unwrap().kind, PlaceKind::Dungeon { .. }), |_| {
        Control::default()
    });
    assert!(bot.refused.iter().any(|r| r.contains("difficulty before")), "{:?}", bot.refused);

    let began = Instant::now();
    bot.clear_the_dungeon();
    println!(
        "cleared in {:.0} s through {:?}; {} hits given, {} taken; {:?}",
        began.elapsed().as_secs_f32(),
        bot.rooms,
        bot.dealt,
        bot.hurt,
        bot.sheet
    );
    assert!(bot.dealt > 20 && bot.sheet.exp > 300, "{:?}", bot.sheet);

    // The score is the one last heard of, or better by a combo that was still going.
    let nothing = |_: &Bot| Control::default();
    let ending = bot.cleared.clone().unwrap();
    println!("{ending:?}");
    let heard = bot.score.unwrap();
    assert_eq!(heard.loss > 0.0, bot.hurt > 0, "{heard:?}");
    assert_eq!((ending.score.technique, ending.score.loss), (heard.technique, heard.loss));
    assert!(ending.score.total > 0.0 && ending.score.style >= heard.style, "{ending:?}");
    let price = ending.card_price;
    assert!(ending.records[2] && ending.exp > 0 && price == 100, "{ending:?}");
    bot.until("be paid for it", 5, |b| b.sheet.exp >= ending.exp, nothing);

    // One free card; a gold one only for those who can pay; no second one of either.
    let gold = bot.sheet.gold;
    bot.send(ToServer::PickCard { paid: false, place: 2 });
    bot.send(ToServer::PickCard { paid: false, place: 1 });
    bot.send(ToServer::PickCard { paid: true, place: 0 });
    bot.refused.clear();
    let answered = |b: &Bot| b.cards.len() + b.refused.len() == 3;
    bot.until("turn the cards over", 5, answered, nothing);
    println!("{:?} {:?}", bot.cards, bot.refused);
    let free = bot.cards[&(false, 2)];
    let paid = bot.cards.contains_key(&(true, 0));
    assert_eq!(paid, gold + free.gold >= price);
    bot.until("have the prize", 5, |b| b.sheet.gold == gold + free.gold - if paid { price } else { 0 }, nothing);
    assert!(free.gold > 0 && free.item.is_none_or(|(item, _)| bot.sheet.bag.iter().any(|(_, b)| b.index == item)));

    // Into the same dungeon again, then out.
    bot.send(ToServer::GoOn { again: true });
    let cell = |b: &Bot| match b.place.as_ref().unwrap().kind {
        PlaceKind::Dungeon { cell, boss, .. } => Some((cell, boss)),
        _ => None,
    };
    bot.until("start over", 10, |b| cell(b).is_some_and(|(cell, boss)| cell != boss), nothing);
    bot.refused.clear();
    bot.send(ToServer::GoOn { again: true });
    bot.until("be told to finish first", 5, |b| !b.refused.is_empty(), nothing);
    assert!(bot.refused[0].contains("Finish"), "{:?}", bot.refused);
    bot.send(ToServer::LeaveDungeon);
    bot.until("return to town", 10, |b| matches!(b.place.as_ref().unwrap().kind, PlaceKind::Town { .. }), |_| {
        Control::default()
    });
    assert_eq!(bot.place.as_ref().unwrap().kind, PlaceKind::Town { town: 1, area: 2 });
    let before = bot.sheet.clone();

    // A second player sees the first and hears them; then the first logs in again and nothing is lost.
    let mut other = Bot::new(&server);
    other.send(ToServer::Register { name: "other".into(), password: "hunter22".into() });
    while !matches!(other.hear(), ToClient::Characters(_)) {}
    other.send(ToServer::CreateCharacter { name: "bot".into(), job: 1 });
    other.hear();
    assert_eq!(other.refused, ["That character name is taken."]);
    other.send(ToServer::CreateCharacter { name: "Friend".into(), job: 1 });
    other.hear();
    let id = other.characters[0].id;
    other.send(ToServer::Play { id });
    other.until("appear", 20, |b| b.me().is_some(), |_| Control::default());
    let mut again = Bot::new(&server);
    again.send(ToServer::Login { name: "Robot".into(), password: "hunter22".into() });
    again.enter_the_game();
    assert_eq!(again.place.as_ref().unwrap().kind, PlaceKind::Town { town: 1, area: 2 });
    assert_eq!((again.sheet.exp, again.sheet.gold, &again.sheet.bag), (before.exp, before.gold, &before.bag));
    again.until("walk back to Elvengard", 30, |b| b.place.as_ref().unwrap().map.ends_with("elvengard/elvengard.map"), |b| {
        b.toward(5.0, 250.0, [2.0, 8.0])
    });
    again.until("see the friend", 5, |b| b.known.values().any(|c| c.name == "Friend"), |_| Control::default());
    other.send(ToServer::Say { text: " hello\u{7} ".into() });
    again.until("hear the friend", 5, |b| !b.said.is_empty(), |_| Control::default());
    assert_eq!(again.said, ["Friend: hello"]);

    server.stop();
    let saved = dfo_server::db::Db::open(&database).unwrap();
    let account = saved.login("robot", "hunter22").unwrap();
    let save = &saved.characters(account).unwrap()[0].1;
    assert_eq!((save.exp, save.cleared.get(&1)), (before.exp, Some(&0)));
}

#[test]
fn gear_death_revival_and_leaving_work() {
    let (server, _database) = server("actions");
    let mut bot = Bot::new(&server);
    bot.send(ToServer::Register { name: "robot".into(), password: "hunter22".into() });
    bot.enter_the_game();
    let nothing = |_: &Bot| Control::default();
    let you = bot.place.as_ref().unwrap().you;
    let worn = |b: &Bot| match &b.known[&you].look {
        Look::Player { worn, .. } => worn.clone(),
        other => panic!("{other:?}"),
    };

    // Take the weapon off and put it on again; everyone nearby is told.
    let (slot, weapon) = bot.sheet.worn[0].clone();
    let hp = bot.sheet.hp_max;
    bot.send(ToServer::Unequip { slot: slot.clone() });
    bot.until("take the weapon off", 5, |b| b.sheet.worn.is_empty() && worn(b).is_empty(), nothing);
    assert_eq!(bot.sheet.bag, [(9, weapon)]);
    bot.send(ToServer::Unequip { slot: slot.clone() });
    bot.send(ToServer::Equip { place: 7 });
    bot.send(ToServer::LearnSkill { skill: 46 });
    bot.until("be refused three times", 5, |b| b.refused.len() == 3, nothing);
    println!("{:?}", bot.refused);
    bot.send(ToServer::Equip { place: 9 });
    let on = |b: &Bot| b.sheet.worn == [(slot.clone(), weapon)] && worn(b) == [weapon.index];
    bot.until("put the weapon on", 5, on, nothing);
    assert!(bot.sheet.bag.is_empty() && bot.sheet.hp_max == hp);

    // Stand among the goblins until they win, then get up again.
    bot.walk_to_the_dungeon_gate();
    bot.send(ToServer::EnterDungeon { dungeon: 1, difficulty: 0 });
    let inside = |b: &Bot| matches!(b.place.as_ref().unwrap().kind, PlaceKind::Dungeon { .. });
    bot.until("enter Lorien", 10, inside, nothing);
    let enter = Instant::now();
    while bot.me().is_none_or(|me| me.state != State::Dead) {
        assert!(enter.elapsed().as_secs() < 240, "still alive: {:?}", bot.me());
        if let ToClient::Snapshot { .. } = bot.hear() {
            let foes = bot.actors.values().filter(|a| a.id != you && a.state != State::Dead);
            let control = foes.min_by_key(|f| (f.pos[0] - bot.me().unwrap().pos[0]).abs() as i32);
            let control = control.map(|f| bot.toward(f.pos[0], f.pos[1], [60.0, 10.0]));
            bot.send(ToServer::Control(control.unwrap_or_default()));
        }
    }
    println!("died after {:.0} s and {} hits", enter.elapsed().as_secs_f32(), bot.hurt);
    assert!(bot.me().unwrap().hp <= 0.0 && bot.hurt > 10);
    bot.until("get up again", 10, |b| b.me().is_some_and(|me| me.state != State::Dead), nothing);
    assert!(bot.me().unwrap().hp > hp * 0.8, "{:?}", bot.me());

    // Leave in the middle of a fight, go in again, and lose the connection there.
    bot.send(ToServer::LeaveDungeon);
    bot.until("leave", 10, |b| !inside(b), nothing);
    bot.gate.clear();
    bot.until("step away from the gate", 10, |b| b.me().is_some_and(|me| me.pos[0] < 560.0), |b| {
        b.toward(500.0, 250.0, [2.0, 8.0])
    });
    bot.until("reach the gate again", 10, |b| !b.gate.is_empty(), |b| b.toward(656.0, 250.0, [2.0, 8.0]));
    bot.send(ToServer::EnterDungeon { dungeon: 1, difficulty: 0 });
    bot.until("enter Lorien again", 10, inside, nothing);
    drop(bot);
    let mut again = Bot::new(&server);
    again.send(ToServer::Login { name: "robot".into(), password: "hunter22".into() });
    again.enter_the_game();
    assert!(!inside(&again), "{:?}", again.place);

    // Back to the list, and delete the character.
    again.send(ToServer::Leave);
    while !matches!(again.hear(), ToClient::Characters(_)) {}
    let id = again.characters[0].id;
    again.send(ToServer::DeleteCharacter { id });
    while !matches!(again.hear(), ToClient::Characters(_)) {}
    assert!(again.characters.is_empty());
    server.stop();
}

/// Linus keeps shop 2 in Elvengard, next to where new players appear.
#[test]
fn shopping_repairing_and_drinking() {
    const POTION: i32 = 1001;
    const LINUS: i32 = 2;
    let (server, _database) = server_with("trade", |db| {
        let account = db.register("robot", "hunter22").unwrap();
        let save = r#"{"name":"Rich","job":0,"exp":100000,"town":1,"area":0,"gold":5000,
            "worn":{"weapon":{"index":27900,"count":1,"wear":10,"upgrade":0}},"bag":[[1001,30],[27900,1],[3171,4]]}"#;
        db.create(account, &serde_json::from_str(save).unwrap()).unwrap();
    });
    let mut bot = Bot::new(&server);
    bot.send(ToServer::Login { name: "robot".into(), password: "hunter22".into() });
    bot.enter_the_game();
    let nothing = |_: &Bot| Control::default();
    let at = |b: &Bot, place: u16| b.sheet.bag.iter().find(|(p, _)| *p == place).map(|(_, i)| (i.index, i.count));
    // An old save's bag is sorted into its tabs.
    assert_eq!([41, 9, 73].map(|p| at(&bot, p)), [Some((POTION, 30)), Some((27900, 1)), Some((3171, 4))]);
    assert_eq!((bot.sheet.tokens, bot.sheet.waiting, bot.sheet.gold), (5, 0, 5000));
    println!("weight {:?}", bot.sheet.weight);
    assert!(bot.sheet.weight[0] > 0.0 && bot.sheet.weight[1] >= 40_000.0);

    // Put potions on a quick slot and drink one; another has to wait.
    bot.send(ToServer::Move { from: 41, to: 3, count: 10 });
    bot.send(ToServer::Use { place: 3 });
    bot.send(ToServer::Use { place: 3 });
    bot.until("drink one", 5, |b| at(b, 3) == Some((POTION, 9)), nothing);
    assert_eq!((at(&bot, 41), bot.used.len(), bot.used[0].0), (Some((POTION, 20)), 1, POTION));
    bot.send(ToServer::Use { place: 73 });
    bot.until("not eat cubes", 5, |b| !b.refused.is_empty(), nothing);
    assert!(bot.refused.remove(0).contains("not consumable"));

    // Nobody here keeps shop 3.
    bot.send(ToServer::Buy { shop: 3, shelf: 0, count: 1 });
    bot.until("be refused", 5, |b| !b.refused.is_empty(), nothing);
    assert!(bot.refused.remove(0).contains("no such shop"));

    let shop = dfo_data::Shop::load(&bot.content, &dfo_data::Shop::list(&bot.content).unwrap()[&LINUS]).unwrap();
    let list = dfo_data::GoodsList::load(&bot.content).unwrap();
    let price = |i: i32| list.read(&bot.content, i).unwrap().price();
    let shelf = shop.shelf.iter().position(|i| i.is_some_and(|i| (1..2000).contains(&price(i)))).unwrap();
    let index = shop.shelf[shelf].unwrap();
    let price = price(index);
    println!("buying {index} for {price}");
    bot.send(ToServer::Buy { shop: LINUS, shelf: shelf as u16, count: 1 });
    bot.until("buy it", 5, |b| b.sheet.gold == 5000 - price, nothing);
    let place = bot.sheet.bag.iter().find(|(p, i)| i.index == index && *p != 9).unwrap().0;
    bot.send(ToServer::Sell { place, count: 1 });
    bot.until("sell it", 5, |b| b.sheet.gold > 5000 - price, nothing);
    let gold = bot.sheet.gold;
    println!("{:?}", bot.notices);
    assert!(gold < 5000 - price / 2, "shops pay less than they take");

    bot.send(ToServer::Repair(Repair::All));
    bot.until("repair it", 5, |b| b.sheet.worn[0].1.wear == 0, nothing);
    println!("{:?}", bot.notices);
    assert!(bot.sheet.gold <= gold);
    bot.send(ToServer::Repair(Repair::All));
    bot.send(ToServer::Discard { place: 9, count: 1 });
    bot.until("throw the other sword away", 5, |b| at(b, 9).is_none(), nothing);
    assert_eq!(bot.refused, ["There are no items available for repair."]);
    server.stop();
}

#[test]
fn reinforcing_dismantling_and_the_safe() {
    const SWORD: i32 = 27900;
    const COKE: i32 = 3171;
    const POTION: i32 = 1001;
    let (server, _database) = server_with("forge", |db| {
        let account = db.register("robot", "hunter22").unwrap();
        for (name, town, area) in [("AtKiri", 2, 0), ("AtRothon", 2, 1), ("AtSafe", 1, 1)] {
            let save = format!(
                r#"{{"name":"{name}","job":0,"exp":100000,"town":{town},"area":{area},"gold":5000000,
                "bag":[[{SWORD},1],[{SWORD},1],[{COKE},1000],[{COKE},1000],[{POTION},30]]}}"#
            );
            db.create(account, &serde_json::from_str(&save).unwrap()).unwrap();
        }
    });
    let nothing = |_: &Bot| Control::default();
    let at = |b: &Bot, place: u16| b.sheet.bag.iter().find(|(p, _)| *p == place).map(|(_, i)| (i.index, i.count));
    let begin = |who: &str| {
        let mut bot = Bot::new(&server);
        bot.send(ToServer::Login { name: "robot".into(), password: "hunter22".into() });
        bot.until("log in", 5, |b| b.characters.len() == 3, nothing);
        let id = bot.characters.iter().find(|c| c.name == who).unwrap().id;
        bot.send(ToServer::Play { id });
        bot.until("enter the game", 10, |b| b.me().is_some() && b.sheet.level > 0, nothing);
        bot
    };

    // The first levels always work and make the sword stronger.
    let mut kiri = begin("AtKiri");
    let attack = |b: &Bot| b.sheet.bag.iter().find(|(p, _)| *p == 9).map(|(_, i)| i.upgrade);
    for level in 1..=4 {
        let (gold, cokes) = (kiri.sheet.gold, kiri.carries(COKE));
        kiri.send(ToServer::Reinforce { place: 9 });
        kiri.until("reinforce it", 5, |b| b.forged.len() == level && attack(b) == Some(level as u8), nothing);
        assert_eq!(kiri.forged[level - 1].how, Forging::Raised);
        println!("+{level} for {} gold and {} cokes", gold - kiri.sheet.gold, cokes - kiri.carries(COKE));
        assert!(kiri.sheet.gold < gold && kiri.carries(COKE) < cokes);
    }
    let mut seen = std::collections::BTreeSet::new();
    while at(&kiri, 9).is_some() {
        let tries = kiri.forged.len();
        assert!(tries < 500, "it never breaks: {seen:?}");
        let before = attack(&kiri).unwrap();
        kiri.send(ToServer::Reinforce { place: 9 });
        kiri.until("reinforce it", 5, |b| b.forged.len() > tries, nothing);
        let got = kiri.forged.last().unwrap().clone();
        let now = if got.how == Forging::Broke { None } else { Some(got.upgrade) };
        kiri.until("get the sheet", 5, |b| attack(b) == now, nothing);
        match got.how {
            Forging::Raised => assert_eq!(got.upgrade, before + 1),
            Forging::Kept => assert_eq!(got.upgrade, before),
            Forging::Fell => assert!(got.upgrade < before),
            Forging::Broke => assert!(before >= 7 && !got.parts.is_empty(), "{got:?}"),
            Forging::Dismantled => panic!("{got:?}"),
        }
        seen.insert(format!("{:?}", got.how));
    }
    println!("after {} tries: {seen:?}, {:?}", kiri.forged.len(), kiri.forged.last());
    for (message, no) in [
        (ToServer::Reinforce { place: 73 }, "Only equipment items can be Reinforced."),
        (ToServer::Reinforce { place: 9 }, "There is nothing there."),
        (ToServer::Dismantle { place: 10 }, "Nobody here does that."),
        (ToServer::Stow { place: 10 }, "Your safe is not here."),
        (ToServer::Move { from: 10, to: 3000, count: 1 }, "Your safe is not here."),
    ] {
        assert_eq!(kiri.told_no(message), no);
    }
    kiri.send(ToServer::Leave);

    let mut rothon = begin("AtRothon");
    rothon.send(ToServer::Dismantle { place: 9 });
    rothon.until("take it apart", 5, |b| at(b, 9).is_none(), nothing);
    let parts = rothon.forged[0].parts.clone();
    println!("a sword is {parts:?}");
    assert!(parts.iter().all(|(item, count)| rothon.carries(*item) >= *count));
    rothon.send(ToServer::Leave);

    let mut safe = begin("AtSafe");
    safe.send(ToServer::Stow { place: 9 });
    safe.send(ToServer::Move { from: 41, to: 3007, count: 10 });
    safe.until("put them in", 5, |b| at(b, 3007).is_some(), nothing);
    assert_eq!([9, 3000, 41, 3007].map(|p| at(&safe, p)), [None, Some((SWORD, 1)), Some((POTION, 20)), Some((POTION, 10))]);
    assert_eq!(safe.told_no(ToServer::Move { from: 41, to: 3008, count: 1 }), "It cannot lie there.");
    let gold = safe.sheet.gold;
    safe.send(ToServer::GrowSafe);
    safe.until("get a larger one", 5, |b| b.sheet.safe == 1, nothing);
    assert_eq!(gold - safe.sheet.gold, 20_000);
    safe.send(ToServer::Move { from: 41, to: 3008, count: 1 });
    safe.send(ToServer::Sort { first: 3000 });
    safe.until("tidy it", 5, |b| at(b, 3001).is_some() && at(b, 3007).is_none(), nothing);
    safe.send(ToServer::Stow { place: 3000 });
    safe.send(ToServer::Stow { place: 3001 });
    safe.until("take all out", 5, |b| b.sheet.bag.iter().all(|(p, _)| *p < 3000), nothing);
    assert_eq!(safe.carries(POTION), 30);
    server.stop();
}

/// The first quests of the story: meet someone, clear a dungeon, hunt, and bring something back.
#[test]
fn the_first_quests_can_be_done() {
    let (server, database) = server_with("quests", |db| {
        let account = db.register("robot", "hunter22").unwrap();
        let save = r#"{"name":"Hero","job":0,"exp":12000,"town":1,"area":0,
            "worn":{"weapon":{"index":27900,"count":1,"wear":0,"upgrade":0}}}"#;
        db.create(account, &serde_json::from_str(save).unwrap()).unwrap();
    });
    let mut bot = Bot::new(&server);
    bot.send(ToServer::Login { name: "robot".into(), password: "hunter22".into() });
    bot.enter_the_game();
    let nothing = |_: &Bot| Control::default();
    let rules = dfo_data::QuestRules::load(&bot.content).unwrap();
    let files = dfo_data::quest_list(&bot.content).unwrap();
    let quest = |bot: &Bot, n: i32| dfo_data::Quest::load(&bot.content, &files[&n]).unwrap();

    bot.until("hear of quests", 5, |b| !b.quests.offered.is_empty(), nothing);
    println!("level {}, offered: {:?}", bot.sheet.level, bot.quests.offered);
    assert!(bot.quests.offered.contains(&101) && !bot.quests.offered.contains(&102));

    // Seria sends one to Linus, one part of town further.
    assert!(bot.told_no(ToServer::AcceptQuest { quest: 101 }).contains("not here"));
    assert!(bot.told_no(ToServer::AcceptQuest { quest: 102 }).contains("not available"));
    bot.walk_to(Some((1, 1)));
    assert!(bot.told_no(ToServer::AbandonQuest { quest: 101 }).contains("not on that quest"));
    bot.send(ToServer::AcceptQuest { quest: 101 });
    bot.until("be on it", 5, |b| !b.quests.offered.contains(&101), nothing);
    assert!(bot.quest(101).is_some_and(|q| q.ready));
    let (gold, exp, level) = (bot.sheet.gold, bot.sheet.exp, bot.sheet.level);
    let q = quest(&bot, 101);
    bot.walk_to(Some((1, 0)));
    bot.send(ToServer::FinishQuest { quest: 101, choice: 0 });
    bot.until("finish it", 5, |b| b.quests.done == [101], nothing);
    assert!(rules.gold(&q, level) > 0 && rules.exp(&q, level) > 0);
    assert_eq!((bot.sheet.gold, bot.sheet.exp), (gold + rules.gold(&q, level), exp + rules.exp(&q, level)));
    assert!(bot.quest(101).is_none() && bot.quests.offered.contains(&102) && !bot.quests.offered.contains(&101));

    // Clear Lorien for Linus.
    bot.send(ToServer::AcceptQuest { quest: 102 });
    bot.until("be on the next", 5, |b| b.quest(102).is_some(), nothing);
    assert!(bot.told_no(ToServer::FinishQuest { quest: 102, choice: 0 }).contains("not finished"));
    bot.walk_to_the_dungeon_gate();
    assert!(bot.gate.iter().all(|d| d.index != 1500), "the Vilmark dungeon is a secret: {:?}", bot.gate);
    assert!(bot.told_no(ToServer::FinishQuest { quest: 102, choice: 0 }).contains("not here"));
    bot.enter(1);
    bot.clear_the_dungeon();
    bot.until("have it count", 5, |b| b.quest(102).is_some_and(|q| q.ready), nothing);
    bot.leave_the_dungeon();
    bot.walk_to(Some((1, 0)));
    bot.send(ToServer::FinishQuest { quest: 102, choice: 0 });
    bot.until("finish the next", 5, |b| b.quests.done == [101, 102], nothing);
    assert_eq!(bot.carries(16400), 1, "{:?}", bot.sheet.bag);

    // Give one up and take it again, then hunt and search Lorien Hollow.
    bot.send(ToServer::AcceptQuest { quest: 103 });
    bot.send(ToServer::AcceptQuest { quest: 1014 });
    bot.until("be on two", 5, |b| b.sheet.quests.len() == 2, nothing);
    bot.send(ToServer::AbandonQuest { quest: 103 });
    bot.until("give one up", 5, |b| b.quests.offered.contains(&103), nothing);
    assert!(bot.quest(103).is_none());
    bot.send(ToServer::AcceptQuest { quest: 103 });
    bot.until("be on two again", 5, |b| b.sheet.quests.len() == 2, nothing);
    bot.walk_to_the_dungeon_gate();
    let mut runs = 0;
    while !bot.quest(103).unwrap().ready {
        runs += 1;
        assert!(runs < 5, "{:?}", bot.quest(103));
        if runs == 1 { bot.enter(2) } else { bot.cleared = None }
        bot.clear_the_dungeon();
        println!("run {runs}: {:?}, {} of 3087", bot.sheet.quests, bot.carries(3087));
        bot.until("be given what was there", 5, |b| b.carries(3087) == 1, nothing);
        if !bot.quest(103).unwrap().ready {
            let cell = |b: &Bot| b.place.clone();
            let before = cell(&bot);
            bot.send(ToServer::GoOn { again: true });
            bot.until("start over", 10, |b| cell(b) != before, nothing);
        }
    }
    bot.leave_the_dungeon();
    bot.walk_to(Some((1, 0)));
    assert!(bot.told_no(ToServer::FinishQuest { quest: 103, choice: 9 }).contains("select"));
    let wanted = quest(&bot, 103).choices[1].0;
    bot.send(ToServer::FinishQuest { quest: 103, choice: 1 });
    bot.walk_to(Some((1, 1)));
    bot.send(ToServer::FinishQuest { quest: 1014, choice: 0 });
    bot.until("finish both", 5, |b| b.quests.done.len() == 4, nothing);
    assert_eq!((bot.carries(wanted), bot.carries(1106) > 0, bot.carries(3087)), (1, true, 0), "{:?}", bot.sheet.bag);
    println!("{:?}", bot.notices);
    bot.hear();

    server.stop();
    let saved = dfo_server::db::Db::open(&database).unwrap();
    let account = saved.login("robot", "hunter22").unwrap();
    let save = &saved.characters(account).unwrap()[0].1;
    assert_eq!(save.quests_done.iter().copied().collect::<Vec<_>>(), [101, 102, 103, 1014]);
}

/// Monsters leave things that only those on a quest see.
#[test]
fn quest_items_are_found_on_monsters() {
    const VINE: i32 = 4170;
    let (server, _database) = server_with("finds", |db| {
        let account = db.register("robot", "hunter22").unwrap();
        let save = r#"{"name":"Hero","job":0,"exp":300000,"town":2,"area":6,"quests":{"502":[0]},"quests_done":[501],
            "worn":{"weapon":{"index":27900,"count":1,"wear":0,"upgrade":0}}}"#;
        db.create(account, &serde_json::from_str(save).unwrap()).unwrap();
    });
    let mut bot = Bot::new(&server);
    bot.send(ToServer::Login { name: "robot".into(), password: "hunter22".into() });
    bot.enter_the_game();
    assert_eq!(bot.quest(502).map(|q| (q.progress.clone(), q.ready)), Some((vec![0], false)));
    bot.walk_to(None);
    println!("gate: {:?}", bot.gate);
    assert!(bot.gate.iter().any(|d| d.index == 8 && d.difficulty.is_some()) && bot.gate.iter().all(|d| d.index != 9));
    bot.enter(4);
    bot.explore(|b| b.carries(VINE) > 1);
    println!("{:?}, carrying {}", bot.quest(502), bot.carries(VINE));
    assert!(bot.carries(VINE) > 0);
    assert_eq!(bot.quest(502).unwrap().progress, [bot.carries(VINE)]);
    server.stop();
}
