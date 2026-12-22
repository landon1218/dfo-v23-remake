//! The whole game world. One thread owns it: connections hand it messages, and
//! `tick` moves every room forward one step.

mod ending;
mod forge;
mod party;
mod quest;
mod trade;

use crate::{
    bag::{Bag, Store},
    db::{Db, Save},
    rules::{LootTable, ServerRules, kill_exp},
};
use anyhow::{Context, Result, bail};
use dfo_data::{
    Character, Dungeon, Inside, Map, MapIndex, Npc, Prices, Quest, QuestRules, Scraps, Shop, Skill, Target, Town, Upgrades,
    WorldMap,
};
use dfo_protocol::{
    ActorCard, ActorFrame, CharacterCard, CharacterStats, Drop, DungeonChoice, Item, Look, Loot, Place, PlaceKind,
    STARTING_NX, Sheet, ToClient, ToServer, encode,
};
use dfo_sim::{
    Actor, Body, CHARACTERS, Control, Event, Ground, Id, Library, MONSTERS, Press, Room, Sort, TICKS_PER_SECOND, Tally,
    rules::Rng,
};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    sync::{Arc, RwLock, mpsc::SyncSender},
};

pub type Conn = u64;
pub type Outbox = SyncSender<Arc<[u8]>>;

pub enum Incoming {
    Joined(Conn, Outbox),
    /// The connection's own thread has checked the password.
    LoggedIn(Conn, i64),
    Said(Conn, ToServer),
    Left(Conn),
}

const MAX_LEVEL: u32 = 70;
const MAX_CHARACTERS: usize = 12;
/// The town script says new characters start in town 1.
const FIRST_TOWN: (i32, i32) = (1, 0);
const SNAPSHOT_TICKS: u64 = 1;
const PARTY_SYNC_TICKS: u64 = 15;
const SAVE_TICKS: u64 = 30 * TICKS_PER_SECOND as u64;
/// How near counts as touching a door, across and in depth.
const DOOR_REACH: [f32; 2] = [45.0, 35.0];
const PICK_REACH: [f32; 2] = [45.0, 25.0];
/// The highest rank of monster.
const BOSS: usize = 3;
/// The weapon the original gives each class at the start.
const FIRST_WEAPONS: [i32; 6] = [27900, 29000, 31000, 33900, 35000, 31000];
/// Ours: the original's number is not in the client.
const SKILL_POINTS_PER_LEVEL: u32 = 30;

struct Session {
    out: Outbox,
    account: Option<i64>,
    play: Option<Play>,
}

struct Play {
    character: i64,
    save: Save,
    level: u32,
    me: Id,
    at: Where,
    at_gate: bool,
    party: Option<u32>,
    /// What was used lately, and the tick from which it can be used again.
    cooling: Vec<(trade::Cooling, u64)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Where {
    Town(i32, i32),
    /// A dungeon run and the room within it.
    Run(u32, [usize; 2]),
}

struct Scene {
    map_path: String,
    map: Arc<Map>,
    room: Room,
    players: BTreeMap<Id, Conn>,
    cards: BTreeMap<Id, ActorCard>,
    /// Monsters still worth something, by rank: 0 normal to 3 boss.
    ranks: BTreeMap<Id, usize>,
    drops: Vec<Drop>,
    /// Where things stand that may have something in them.
    crates: BTreeMap<Id, [f32; 2]>,
    /// What the map says is inside of others.
    inside: BTreeMap<Id, ([f32; 2], Vec<Inside>)>,
    /// No enemies left.
    open: bool,
}

struct Run {
    index: i32,
    dungeon: Arc<Dungeon>,
    difficulty: u8,
    maze: usize,
    /// Mazes list several places for the boss; each run uses one of them.
    boss: [usize; 2],
    maps: HashMap<[usize; 2], String>,
    started: u64,
    cleared: bool,
    tally: Tally,
    gains: BTreeMap<Id, Gains>,
    /// Cards turned over, by row and place.
    turned: BTreeMap<(bool, u8), Id>,
}

/// What one player got out of a run.
#[derive(Default)]
struct Gains {
    exp: i64,
    found: Vec<i32>,
    tokens: u32,
}

impl Run {
    fn gains(&mut self, player: Id) -> &mut Gains {
        self.gains.entry(player).or_default()
    }
}

impl Run {
    fn doors(&self, [x, y]: [usize; 2]) -> u8 {
        self.dungeon.mazes[self.maze].door(x, y)
    }

    fn is_boss(&self, cell: [usize; 2]) -> bool {
        self.boss == cell
    }
}

/// The sides of a room in the order maps list their gates.
const LEFT: usize = 0;
const RIGHT: usize = 1;
const UP: usize = 2;
const DOWN: usize = 3;
/// Door bit, step to the next room, and the side one comes out on.
const SIDES: [(u8, [isize; 2], usize); 4] = [
    (dfo_data::LEFT, [-1, 0], RIGHT),
    (dfo_data::RIGHT, [1, 0], LEFT),
    (dfo_data::UP, [0, -1], DOWN),
    (dfo_data::DOWN, [0, 1], UP),
];

pub struct Game {
    library: Arc<Library>,
    db: Db,
    rules: ServerRules,
    maps: MapIndex,
    loot: Arc<RwLock<LootTable>>,
    towns: BTreeMap<i32, Town>,
    dungeons: BTreeMap<i32, Arc<Dungeon>>,
    /// World map to the dungeons on it.
    /// Dungeons, and the quest that reveals each.
    world_maps: BTreeMap<i32, Vec<(i32, Option<i32>)>>,
    store: Arc<Store>,
    shops: BTreeMap<i32, Shop>,
    /// Who keeps which shops.
    keepers: BTreeMap<i32, Vec<i32>>,
    /// What else people do for one, by their number; without spaces.
    roles: BTreeMap<i32, Vec<String>>,
    prices: Prices,
    upgrades: Upgrades,
    scraps: Scraps,
    quests: BTreeMap<i32, Arc<Quest>>,
    quest_rules: QuestRules,
    /// Rooms that quests are about, by number.
    quest_rooms: BTreeMap<i32, String>,
    spoils: HashMap<i32, Arc<trade::Spoils>>,
    sessions: BTreeMap<Conn, Session>,
    scenes: BTreeMap<Where, Scene>,
    runs: BTreeMap<u32, Run>,
    parties: BTreeMap<u32, party::Party>,
    rng: Rng,
    last_id: u32,
    tick: u64,
}

impl Game {
    pub fn new(library: Library, db: Db, loot: Arc<RwLock<LootTable>>, seed: u32) -> Result<Self> {
        let content = library.content.clone();
        let present = |list: &str| -> Result<Vec<(i32, String)>> {
            Ok(content.list(list)?.into_iter().filter(|(_, p)| content.exists(p)).collect())
        };
        let mut towns = BTreeMap::new();
        for (index, path) in present("town/town.usa.lst")? {
            towns.insert(index, Town::load(&content, &path)?);
        }
        let mut dungeons = BTreeMap::new();
        for (index, path) in present("dungeon/dungeon.usa.lst")? {
            dungeons.insert(index, Arc::new(Dungeon::load(&content, &path)?));
        }
        let mut shops = BTreeMap::new();
        for (index, path) in present("itemshop/itemshop.usa.lst")? {
            shops.insert(index, Shop::load(&content, &path)?);
        }
        let (mut keepers, mut helpers) = (BTreeMap::new(), BTreeMap::new());
        for (index, path) in present("npc/npc.usa.lst")? {
            let roles = Npc::load(&content, index, &path)?.roles;
            let roles: Vec<_> = roles.into_iter().map(|(role, shop)| (role.replace(' ', ""), shop)).collect();
            keepers.insert(index, roles.iter().filter(|(role, _)| role == "itemshop").map(|(_, shop)| *shop).collect());
            helpers.insert(index, roles.into_iter().map(|(role, _)| role).collect());
        }
        let store = Arc::new(Store::new(content.clone())?);
        let known: Vec<i32> = dungeons.keys().copied().collect();
        let quests = quest::load(&content, &known, |item| store.get(item).is_ok())?;
        let mut world_maps = BTreeMap::new();
        for (index, path) in present("worldmap/worldmap.usa.lst")? {
            world_maps.insert(index, quest::secrets(&quests, WorldMap::load(&content, &path)?.dungeons));
        }
        Ok(Self {
            quest_rules: QuestRules::load(&content)?,
            quest_rooms: quest::rooms(&quests, &content.list("map/map.usa.lst")?),
            quests,
            store,
            shops,
            keepers,
            roles: helpers,
            prices: Prices::load(&content)?,
            upgrades: Upgrades::load(&content)?,
            scraps: Scraps::load(&content)?,
            spoils: HashMap::new(),
            rules: ServerRules::load(&content)?,
            maps: MapIndex::load(&content)?,
            sessions: BTreeMap::new(),
            scenes: BTreeMap::new(),
            runs: BTreeMap::new(),
            parties: BTreeMap::new(),
            rng: Rng(seed),
            last_id: 0,
            tick: 0,
            library: Arc::new(library),
            db,
            loot,
            towns,
            dungeons,
            world_maps,
        })
    }

    /// Ids are unique across every room, so a player keeps theirs when moving.
    fn fresh_id(&mut self) -> u32 {
        self.last_id += 1;
        self.last_id
    }

    // ---- messages ----

    fn send(&self, conn: Conn, message: &ToClient) {
        if let (Some(session), Ok(bytes)) = (self.sessions.get(&conn), encode(message)) {
            let _ = session.out.try_send(bytes.into());
        }
    }

    fn broadcast(&self, at: Where, message: &ToClient) {
        let (Some(scene), Ok(bytes)) = (self.scenes.get(&at), encode(message)) else { return };
        let bytes: Arc<[u8]> = bytes.into();
        for session in scene.players.values().filter_map(|c| self.sessions.get(c)) {
            let _ = session.out.try_send(bytes.clone());
        }
    }

    fn notice(&self, conn: Conn, text: String) {
        self.send(conn, &ToClient::Notice { text });
    }

    pub fn handle(&mut self, incoming: Incoming) {
        let (conn, result) = match incoming {
            Incoming::Joined(conn, out) => {
                self.sessions.insert(conn, Session { out, account: None, play: None });
                return;
            }
            Incoming::Left(conn) => {
                self.stop_playing(conn);
                self.sessions.remove(&conn);
                return;
            }
            Incoming::LoggedIn(conn, account) => (conn, self.logged_in(conn, account)),
            Incoming::Said(conn, message) => (conn, self.said(conn, message)),
        };
        if let Err(e) = result {
            self.send(conn, &ToClient::Refused { reason: format!("{e:#}") });
        }
    }

    fn said(&mut self, conn: Conn, message: ToServer) -> Result<()> {
        let Some(session) = self.sessions.get(&conn) else { return Ok(()) };
        let account = session.account.context("Log in first.")?;
        let playing = session.play.is_some();
        match message {
            // The connection's thread deals with these.
            ToServer::Hello { .. } | ToServer::Register { .. } | ToServer::Login { .. } => Ok(()),
            ToServer::CreateCharacter { .. } | ToServer::DeleteCharacter { .. } | ToServer::Play { .. } if playing => {
                bail!("Leave the game first.")
            }
            ToServer::CreateCharacter { name, job } => self.create(conn, account, name, job),
            ToServer::DeleteCharacter { id } => {
                self.db.delete(account, id)?;
                self.list_characters(conn, account)
            }
            ToServer::Play { id } => self.play(conn, account, id),
            _ if !playing => bail!("Choose a character first."),
            ToServer::Control(control) => {
                self.control(conn, control);
                Ok(())
            }
            ToServer::EnterDungeon { dungeon, difficulty } => self.enter_dungeon(conn, dungeon, difficulty),
            ToServer::LeaveDungeon => self.leave_dungeon(conn),
            ToServer::PickCard { paid, place } => self.pick_card(conn, paid, place),
            ToServer::GoOn { again } => self.go_on(conn, again),
            ToServer::Revive => self.revive(conn),
            ToServer::LearnSkill { skill } => self.learn(conn, skill),
            ToServer::ResetSkills => self.reset_skills(conn),
            ToServer::BuyNx { items } => self.buy_nx(conn, items),
            ToServer::Equip { place } => self.equip(conn, place),
            ToServer::Move { from, to, count } => self.shift(conn, from, to, count),
            ToServer::Sort { first } => self.sort(conn, first),
            ToServer::Discard { place, count } => self.discard(conn, place, count),
            ToServer::Use { place } => self.use_item(conn, place),
            ToServer::Buy { shop, shelf, count } => self.buy(conn, shop, shelf, count),
            ToServer::Sell { place, count } => self.sell(conn, place, count),
            ToServer::Repair(what) => self.repair(conn, &what),
            ToServer::Reinforce { place } => self.reinforce(conn, place),
            ToServer::Dismantle { place } => self.dismantle(conn, place),
            ToServer::Stow { place } => self.stow(conn, place),
            ToServer::GrowSafe => self.grow_safe(conn),
            ToServer::Talk { npc } => self.talk(conn, npc),
            ToServer::AcceptQuest { quest } => self.accept_quest(conn, quest),
            ToServer::FinishQuest { quest, choice } => self.finish_quest(conn, quest, choice),
            ToServer::AbandonQuest { quest } => self.abandon_quest(conn, quest),
            ToServer::Unequip { slot } => self.unequip(conn, &slot),
            ToServer::Say { text } => {
                let text: String = text.trim().chars().filter(|c| !c.is_control()).take(200).collect();
                let play = self.playing(conn)?;
                if !text.is_empty() {
                    self.broadcast(play.at, &ToClient::Said { from: play.save.name.clone(), text });
                }
                Ok(())
            }
            ToServer::ListPlayers => self.list_players(conn),
            ToServer::CreateParty { title } => self.create_party(conn, title),
            ToServer::JoinParty { party } => self.join_party(conn, party),
            ToServer::InviteParty { target } => self.invite_party(conn, target),
            ToServer::RespondInvite { party, accept } => self.respond_invite(conn, party, accept),
            ToServer::LeaveParty => self.leave_party(conn),
            ToServer::KickParty { member } => self.kick_party(conn, member),
            ToServer::SayParty { text } => self.say_party(conn, text),
            ToServer::ListFriends => self.list_friends(conn),
            ToServer::AddFriend { name } => self.add_friend(conn, name),
            ToServer::RemoveFriend { name } => self.remove_friend(conn, name),
            ToServer::BlockPlayer { name } => self.block_player(conn, name),
            ToServer::UnblockPlayer { name } => self.unblock_player(conn, name),
            ToServer::Leave => {
                self.stop_playing(conn);
                self.list_characters(conn, account)
            }
        }
    }

    // ---- accounts and characters ----

    fn logged_in(&mut self, conn: Conn, account: i64) -> Result<()> {
        // A second login takes over, so a crashed client never locks anyone out.
        let others = self.sessions.iter().filter(|(c, s)| **c != conn && s.account == Some(account));
        for old in others.map(|(c, _)| *c).collect::<Vec<_>>() {
            self.send(old, &ToClient::Refused { reason: "This account logged in somewhere else.".into() });
            self.stop_playing(old);
            self.sessions.remove(&old);
        }
        self.stop_playing(conn);
        let Some(session) = self.sessions.get_mut(&conn) else { return Ok(()) };
        session.account = Some(account);
        self.send(conn, &ToClient::Welcome);
        self.list_characters(conn, account)
    }

    fn list_characters(&self, conn: Conn, account: i64) -> Result<()> {
        let card = |(id, save): (i64, Save)| CharacterCard {
            id,
            job: save.job,
            grow_type: save.grow_type,
            level: self.level(save.exp),
            worn: save.worn.values().map(|i| i.index).collect(),
            name: save.name,
        };
        let cards = self.db.characters(account)?.into_iter().map(card).collect();
        self.send(conn, &ToClient::Characters(cards));
        Ok(())
    }

    fn class(&self, job: i32) -> Result<Character> {
        let path = self.library.characters.get(&job).context("There is no such class.")?;
        Character::load(&self.library.content, path)
    }

    fn create(&mut self, conn: Conn, account: i64, name: String, job: i32) -> Result<()> {
        if self.db.characters(account)?.len() >= MAX_CHARACTERS {
            bail!("You already have {MAX_CHARACTERS} characters.");
        }
        let class = self.class(job)?;
        let base = class.growth.first().map(|g| g.skills.as_slice()).unwrap_or_default();
        let skills = class.initial_skills.iter().chain(base).map(|&(s, level)| (s as u16, level as u8)).collect();
        let weapon = FIRST_WEAPONS.get(job as usize).filter(|w| self.store.list.equipment.contains_key(w));
        let save = Save {
            name,
            job,
            grow_type: 0,
            awakened: false,
            exp: 0,
            gold: 0,
            town: FIRST_TOWN.0,
            area: FIRST_TOWN.1,
            worn: weapon.map(|&w| ("weapon".into(), Item::new(w, 1))).into_iter().collect(),
            bag: Bag::default(),
            tokens: 0,
            token_day: 0,
            medals: 0,
            safe: 0,
            skills,
            skill_points: 0,
            cleared: BTreeMap::new(),
            records: BTreeMap::new(),
            quests: BTreeMap::new(),
            quests_done: BTreeSet::new(),
            quest_days: BTreeMap::new(),
            nx: STARTING_NX,
            nx_seeded: true,
            friends: Vec::new(),
            blocked: Vec::new(),
        };
        self.db.create(account, &save)?;
        self.list_characters(conn, account)
    }

    fn level(&self, exp: i64) -> u32 {
        self.library.tables.level_for(exp).min(MAX_LEVEL)
    }

    fn body(&self, save: &Save) -> Result<Arc<Body>> {
        let worn = self.sound_gear(save)?;
        Ok(Arc::new(self.library.player(save.job, save.grow_type.into(), self.level(save.exp), &worn)?))
    }

    fn give_skills(&self, actor: &mut Actor, save: &Save) -> Result<()> {
        actor.skills = Arc::new(self.library.learn_with(&actor.body.name, &save.skills, &actor.body.gear)?);
        Ok(())
    }

    fn play(&mut self, conn: Conn, account: i64, id: i64) -> Result<()> {
        let mine = self.db.characters(account)?.into_iter().find(|(c, _)| *c == id);
        let (character, mut save) = mine.context("That character is not yours.")?;
        trade::daily_tokens(&mut save);
        if !save.nx_seeded {
            save.nx = save.nx.max(STARTING_NX);
            save.nx_seeded = true;
        }
        let me = self.fresh_id();
        let saved = (save.town, save.area);
        let town = if self.town_map(saved).is_ok() { saved } else { FIRST_TOWN };
        let mut actor = Actor::new(me, CHARACTERS, self.body(&save)?, [0.0; 3]);
        self.give_skills(&mut actor, &save)?;
        let (level, at) = (self.level(save.exp), Where::Town(town.0, town.1));
        self.ready_town(town)?;
        if let Some(session) = self.sessions.get_mut(&conn) {
            session.play = Some(Play { character, save, level, me, at, at_gate: false, party: None, cooling: Vec::new() });
        }
        self.arrive_in_town(conn, actor, town, None);
        self.send_sheet(conn);
        self.send_quests(conn);
        self.send_friends(conn);
        Ok(())
    }

    fn playing(&self, conn: Conn) -> Result<&Play> {
        self.sessions.get(&conn).and_then(|s| s.play.as_ref()).context("You are not in the game.")
    }

    fn playing_mut(&mut self, conn: Conn) -> Result<&mut Play> {
        self.sessions.get_mut(&conn).and_then(|s| s.play.as_mut()).context("You are not in the game.")
    }

    fn actor(&mut self, conn: Conn) -> Option<&mut Actor> {
        let play = self.sessions.get(&conn)?.play.as_ref()?;
        self.scenes.get_mut(&play.at)?.room.actors.get_mut(&play.me)
    }

    fn stop_playing(&mut self, conn: Conn) {
        self.take_free_card(conn);
        self.leave_party_quiet(conn);
        let Some(play) = self.sessions.get_mut(&conn).and_then(|s| s.play.take()) else { return };
        self.store(&play);
        self.take_out(play.at, play.me);
        self.tidy(play.at);
    }

    fn store(&self, play: &Play) {
        if let Err(e) = self.db.store(play.character, &play.save) {
            eprintln!("could not save {}: {e:#}", play.save.name);
        }
    }

    pub fn save_all(&self) {
        self.sessions.values().filter_map(|s| s.play.as_ref()).for_each(|p| self.store(p));
    }

    fn send_sheet(&mut self, conn: Conn) {
        let store = self.store.clone();
        if let Ok(play) = self.playing_mut(conn) {
            play.save.bag.settle(&store);
        }
        let Ok(weight) = self.load(conn) else { return };
        let Ok(play) = self.playing(conn) else { return };
        let Some(actor) = self.scenes.get(&play.at).and_then(|s| s.room.actors.get(&play.me)) else { return };
        let total = |level: u32| {
            level.checked_sub(1).and_then(|i| self.library.tables.exp.get(i as usize)).copied().unwrap_or(0)
        };
        let save = &play.save;
        let st = &actor.stats;
        let sheet = Sheet {
            grow_type: save.grow_type,
            level: play.level,
            exp: save.exp,
            exp_from: total(play.level - 1),
            exp_to: total(play.level),
            gold: save.gold,
            mp: actor.mp,
            hp_max: st.hp_max,
            mp_max: st.mp_max,
            stats: CharacterStats {
                strength: st.strength,
                intelligence: st.intelligence,
                vitality: st.vitality,
                spirit: st.spirit,
                physical_attack: [st.physical_attack.0, st.physical_attack.1],
                magical_attack: [st.magical_attack.0, st.magical_attack.1],
                physical_defense: st.physical_defense,
                magical_defense: st.magical_defense,
                physical_critical: st.physical_critical,
                magical_critical: st.magical_critical,
                attack_speed: st.attack_speed,
                move_speed: st.move_speed,
                cast_speed: st.cast_speed,
                hit_rate: st.hit_rate,
                evasion: st.evasion,
                hit_recovery: st.hit_recovery,
                jump_power: st.jump_power,
                resistance: st.resistance,
            },
            bag: save.bag.items.iter().map(|(place, item)| (*place, *item)).collect(),
            waiting: save.bag.waiting.len() as u32,
            weight,
            tokens: save.tokens,
            nx: save.nx,
            medals: save.medals,
            safe: save.safe,
            worn: save.worn.iter().map(|(slot, item)| (slot.clone(), *item)).collect(),
            skills: save.skills.iter().map(|(s, l)| (*s, *l)).collect(),
            skill_points: save.skill_points,
            quests: self.quest_states(conn),
        };
        self.send(conn, &ToClient::Sheet(sheet));
    }

    // ---- moving between places ----

    /// Map, kind and extra numbers of a part of town.
    fn town_map(&self, (town, area): (i32, i32)) -> Result<(&str, &str, &[i32])> {
        let t = self.towns.get(&town).with_context(|| format!("There is no town {town}."))?;
        let a = t.areas.iter().find(|a| a.index == area).with_context(|| format!("Town {town} has no area {area}."))?;
        Ok((&a.map, &a.kind, &a.numbers))
    }

    /// `difficulty` and `level` are for what the room itself makes.
    fn scene(&self, map_path: String, difficulty: u8, level: u32) -> Result<Scene> {
        let map = Map::load(&self.library.content, &map_path).with_context(|| map_path.clone())?;
        let ground = Ground::load(&self.library.content, &map)?;
        let seed = self.tick as u32 ^ self.last_id.wrapping_mul(0x9e37_79b9);
        let mut room = Room::new(ground, seed).with_library(self.library.clone(), difficulty.into());
        let (mut crates, mut inside) = (BTreeMap::new(), BTreeMap::new());
        for o in &map.objects {
            match self.library.object(o.index, level) {
                // The client draws these itself.
                Ok(body) if body.object.as_ref().is_some_and(|o| o.is_scenery()) => {}
                Ok(body) => {
                    let id = room.place(o.index, level, o.pos)?;
                    if body.object.as_ref().is_some_and(|o| o.breakable) {
                        crates.insert(id, [o.pos[0], o.pos[1]]);
                    }
                    if !o.inside.is_empty() {
                        inside.insert(id, ([o.pos[0], o.pos[1]], o.inside.clone()));
                    }
                }
                Err(e) => eprintln!("object {} in {map_path}: {e:#}", o.index),
            }
        }
        let cards = room.actors.values().map(|a| (a.id, card_of(a, 0))).collect();
        Ok(Scene {
            room,
            map: Arc::new(map),
            map_path,
            players: BTreeMap::new(),
            cards,
            ranks: BTreeMap::new(),
            drops: Vec::new(),
            crates,
            inside,
            open: true,
        })
    }

    fn ready_town(&mut self, to: (i32, i32)) -> Result<()> {
        let at = Where::Town(to.0, to.1);
        if !self.scenes.contains_key(&at) {
            let map = self.town_map(to)?.0.to_owned();
            let scene = self.scene(map, 0, 1)?;
            self.scenes.insert(at, scene);
        }
        Ok(())
    }

    /// Call [`Self::ready_town`] first. `from` is the part of town one walked out of.
    fn arrive_in_town(&mut self, conn: Conn, mut actor: Actor, to: (i32, i32), from: Option<(i32, i32)>) {
        let at = Where::Town(to.0, to.1);
        let Some(scene) = self.scenes.get(&at) else { return };
        // Come in beside whatever leads back there; without one, beside the dungeon gate or in the middle.
        let door = scene.map.move_areas.iter().find(|a| a.to == from).map(|a| a.rect);
        let whole = [0.0, 0.0, scene.room.ground.width(), 300.0];
        let [x, y, w, h] = door.or(scene.map.walk_rects.first().copied()).unwrap_or(whole);
        let aim = [x + w / 2.0, y + h / 2.0];
        let spot = free_spot(&scene.room.ground, &scene.map, actor.body.reach, aim);
        actor.pos = [spot[0], spot[1], 0.0];
        actor.left = door.is_some() && spot[0] < aim[0];
        if actor.alive() {
            actor.stand();
        }
        if let Ok(play) = self.playing_mut(conn) {
            (play.save.town, play.save.area, play.at_gate) = (to.0, to.1, false);
        }
        self.put_in(conn, at, actor, PlaceKind::Town { town: to.0, area: to.1 });
    }

    /// Add a player to an existing scene and tell everyone in it.
    fn put_in(&mut self, conn: Conn, at: Where, actor: Actor, kind: PlaceKind) {
        let hp_max = actor.body.stats.hp_max;
        let Ok(play) = self.playing_mut(conn) else { return };
        play.at = at;
        let (me, card) = (play.me, player_card(play, hp_max));
        let Some(scene) = self.scenes.get_mut(&at) else { return };
        scene.room.add(actor);
        scene.players.insert(me, conn);
        scene.cards.insert(me, card.clone());
        let scene = &self.scenes[&at];
        self.send(conn, &ToClient::Place(Place { map: scene.map_path.clone(), you: me, kind }));
        // The dead stay gone for whoever comes in later.
        for (_, card) in scene.cards.iter().filter(|(id, _)| scene.room.actors.contains_key(id)) {
            self.send(conn, &ToClient::Appear(card.clone()));
        }
        for drop in &scene.drops {
            self.send(conn, &ToClient::Drop(drop.clone()));
        }
        for other in scene.players.values().filter(|c| **c != conn) {
            self.send(*other, &ToClient::Appear(card.clone()));
        }
    }

    fn take_out(&mut self, at: Where, id: Id) -> Option<Actor> {
        let scene = self.scenes.get_mut(&at)?;
        let actor = scene.room.remove(id);
        scene.players.remove(&id);
        scene.cards.remove(&id);
        self.broadcast(at, &ToClient::Vanish { id });
        actor
    }

    /// Forget a place everyone has left: a part of town, or a whole dungeon run.
    fn tidy(&mut self, at: Where) {
        match at {
            Where::Town(..) => {
                if self.scenes.get(&at).is_some_and(|s| s.players.is_empty()) {
                    self.scenes.remove(&at);
                }
            }
            Where::Run(run, _) => {
                let of_run = |w: &Where| matches!(w, Where::Run(r, _) if *r == run);
                if self.scenes.iter().all(|(w, s)| !of_run(w) || s.players.is_empty()) {
                    self.scenes.retain(|w, _| !of_run(w));
                    self.runs.remove(&run);
                }
            }
        }
    }

    fn choices(&self, conn: Conn) -> Result<Vec<DungeonChoice>> {
        let play = self.playing(conn)?;
        // Whoever is in a dungeon came from this gate.
        let (_, kind, numbers) = self.town_map((play.save.town, play.save.area))?;
        if kind != "dungeon gate" {
            bail!("There is no dungeon gate here.");
        }
        let listed = numbers.iter().filter_map(|w| self.world_maps.get(w)).flatten();
        let mut shown = BTreeSet::new();
        let choice = |(index, secret): &(i32, Option<i32>)| {
            if secret.is_some_and(|quest| !self.knows_of(&play.save, quest)) || !shown.insert(*index) {
                return None;
            }
            let d = self.dungeons.get(index)?;
            let cleared = play.save.cleared.get(index).copied();
            let open = cleared.map_or(0, |beaten| (beaten + 1).min(3));
            let difficulty = (play.level >= d.min_level).then_some(open);
            Some(DungeonChoice { index: *index, name: d.name.clone(), min_level: d.min_level, difficulty, cleared })
        };
        Ok(listed.filter_map(choice).collect())
    }

    fn enter_dungeon(&mut self, conn: Conn, index: i32, difficulty: u8) -> Result<()> {
        if let Where::Run(run, _) = self.playing(conn)?.at
            && self.runs.get(&run).is_some_and(|r| !r.cleared)
        {
            bail!("Finish this dungeon first.");
        }
        let party_id = self.playing(conn)?.party;
        let members: Vec<Conn> = match party_id {
            Some(pid) => {
                let party = self.parties.get(&pid).context("Party not found.")?;
                if party.leader != conn {
                    bail!("Only the party leader can choose a dungeon.");
                }
                party.members.clone()
            }
            None => vec![conn],
        };
        let choice = self.choices(conn)?.into_iter().find(|c| c.index == index);
        let choice = choice.context("That dungeon is not reached from here.")?;
        match choice.difficulty {
            None => bail!("{} needs level {}.", choice.name, choice.min_level),
            Some(open) if difficulty > open => bail!("Clear the difficulty before that one first."),
            Some(_) => {}
        }
        for &member in &members {
            let Ok(play) = self.playing(member) else { continue };
            if play.level < choice.min_level {
                bail!("{} needs level {} to enter {}.", play.save.name, choice.min_level, choice.name);
            }
            if let Where::Run(run, _) = play.at
                && self.runs.get(&run).is_some_and(|r| !r.cleared)
            {
                bail!("{} is still inside another dungeon.", play.save.name);
            }
        }
        let dungeon = self.dungeons[&index].clone();
        let maze = self.rng.below(dungeon.mazes.len().max(1) as u32) as usize;
        let one_of = |cells: &[[usize; 2]], rng: &mut Rng| {
            let pick = cells.get(rng.below(cells.len().max(1) as u32) as usize);
            pick.copied().with_context(|| format!("{} is not finished yet.", choice.name))
        };
        let rooms = dungeon.mazes.get(maze).cloned().unwrap_or_default();
        let (start, boss) = (one_of(&rooms.starts, &mut self.rng)?, one_of(&rooms.bosses, &mut self.rng)?);
        let run = self.fresh_id();
        let new = Run {
            index,
            dungeon,
            difficulty,
            maze,
            boss,
            maps: HashMap::new(),
            started: self.tick,
            cleared: false,
            tally: Tally::default(),
            gains: BTreeMap::new(),
            turned: BTreeMap::new(),
        };
        self.runs.insert(run, new);
        if let Err(e) = self.open_cell(run, start) {
            self.tidy(Where::Run(run, start));
            return Err(e);
        }
        let mut departed = Vec::new();
        for &member in &members {
            self.take_free_card(member);
            let Ok(play) = self.playing(member) else { continue };
            let (from, me) = (play.at, play.me);
            departed.push(from);
            if let Some(mut actor) = self.take_out(from, me) {
                if !actor.alive() {
                    actor.revive(1.0);
                }
                self.arrive_in_cell(member, run, start, None, actor);
            }
        }
        for from in departed {
            self.tidy(from);
        }
        if let Some(pid) = party_id {
            self.broadcast_party(pid);
        }
        Ok(())
    }

    /// Choose a map for this room and fill it with monsters, once per run.
    fn open_cell(&mut self, run: u32, cell: [usize; 2]) -> Result<()> {
        let at = Where::Run(run, cell);
        if self.scenes.contains_key(&at) {
            return Ok(());
        }
        let r = self.runs.get(&run).context("That dungeon is over.")?;
        let (dungeon, difficulty) = (r.dungeon.clone(), r.difficulty);
        let rooms = self.maps.rooms(r.index, r.doors(cell), r.is_boss(cell));
        // Do not show the same map twice while there are others.
        let unused: Vec<&str> = rooms.iter().copied().filter(|m| !r.maps.values().any(|used| used == m)).collect();
        let from = if unused.is_empty() { rooms } else { unused };
        let map = from.get(self.rng.below(from.len().max(1) as u32) as usize);
        let map = (*map.with_context(|| format!("{} has no map for room {cell:?}", dungeon.name))?).to_owned();
        let ordinary = !r.is_boss(cell) && !r.maps.is_empty();
        let map = if ordinary { self.quest_map(run).unwrap_or(map) } else { map };

        let mut scene = self.scene(map.clone(), difficulty, dungeon.basis_level)?;
        for m in &scene.map.clone().monsters {
            let level = if m.relative_level { dungeon.basis_level as i32 + m.level } else { m.level }.max(1) as u32;
            let body = match self.library.monster(m.index, level, difficulty.into()) {
                Ok(body) => body,
                Err(e) => {
                    eprintln!("monster {} in {map}: {e:#}", m.index);
                    continue;
                }
            };
            let id = self.fresh_id();
            let rank = ["normal", "champion", "super champion", "boss"].iter().position(|r| *r == m.rank).unwrap_or(0);
            let mut actor = Actor::new(id, MONSTERS, body, [m.pos[0], m.pos[1], 0.0]);
            actor.left = true;
            actor.rank = rank as u8;
            scene.cards.insert(id, card_of(&actor, rank));
            scene.ranks.insert(id, rank);
            scene.room.add(actor);
        }
        scene.open = scene.room.enemies_left(CHARACTERS) == 0;
        let monsters = scene.ranks.len() as u32;
        self.scenes.insert(at, scene);
        if let Some(r) = self.runs.get_mut(&run) {
            r.maps.insert(cell, map);
            r.tally.monsters += monsters;
        }
        Ok(())
    }

    /// `by` is the side of this room one comes in on.
    fn arrive_in_cell(&mut self, conn: Conn, run: u32, cell: [usize; 2], by: Option<usize>, mut actor: Actor) {
        let at = Where::Run(run, cell);
        let (Some(scene), Some(r)) = (self.scenes.get(&at), self.runs.get(&run)) else { return };
        let gate = by.and_then(|side| Some((side, scene.map.gates?[side])));
        // Far enough inside not to walk straight out again.
        let aim = match gate {
            Some((LEFT, [x, y])) => [x + 80.0, y],
            Some((RIGHT, [x, y])) => [x - 80.0, y],
            Some((UP, [x, y])) => [x, y + 60.0],
            Some((_, [x, y])) => [x, y - 60.0],
            None => scene
                .map
                .start_area
                .map(|[x, y, w, h]| [x + w * 0.5, y + h * 0.5])
                .unwrap_or([100.0, 250.0]),
        };
        let spot = free_spot(&scene.room.ground, &scene.map, actor.body.reach, aim);
        actor.pos = [spot[0], spot[1], 0.0];
        actor.left = by == Some(RIGHT);
        if actor.alive() {
            actor.stand();
        }
        let kind = PlaceKind::Dungeon {
            dungeon: r.index,
            difficulty: r.difficulty,
            maze: r.maze as u8,
            cell: cell.map(|c| c as u8),
            doors: r.doors(cell),
            boss: r.boss.map(|c| c as u8),
            open: scene.open,
        };
        self.put_in(conn, at, actor, kind);
        self.send_score(conn, run);
    }

    fn leave_dungeon(&mut self, conn: Conn) -> Result<()> {
        let play = self.playing(conn)?;
        let (at, me, town) = (play.at, play.me, (play.save.town, play.save.area));
        if matches!(at, Where::Town(..)) {
            bail!("You are not in a dungeon.");
        }
        self.take_free_card(conn);
        self.ready_town(town)?;
        if let Some(mut actor) = self.take_out(at, me) {
            actor.revive(1.0);
            self.arrive_in_town(conn, actor, town, None);
        }
        self.tidy(at);
        self.send_sheet(conn);
        Ok(())
    }

    // ---- what players do ----

    fn control(&mut self, conn: Conn, mut control: Control) {
        let Ok(play) = self.playing(conn) else { return };
        let (at, me) = (play.at, play.me);
        let town = matches!(at, Where::Town(..));
        // No fighting in town.
        control.presses.retain(|p| !town || *p == Press::Jump);
        if control.presses.contains(&Press::Attack) && self.pick_up(conn, at, me) {
            control.presses.retain(|p| *p != Press::Attack);
        }
        control.held.retain(|_| !town);
        control.held.truncate(8);
        let bag = self.playing(conn).map(|p| p.save.bag.clone()).unwrap_or_default();
        let Some(actor) = self.actor(conn) else { return };
        for press in &control.presses {
            let Press::Skill(skill) = press else { continue };
            let Some((item, _)) = actor.skills.get(skill).and_then(|l| l.costs()) else { continue };
            actor.pockets.insert(item, bag.count(item));
        }
        // Several messages can arrive between two ticks; none of their presses may get lost.
        let mut presses = std::mem::take(&mut actor.control.presses);
        presses.append(&mut control.presses);
        presses.truncate(8);
        let (x, y) = (control.x.signum(), control.y.signum());
        actor.control = Control { x, y, run: control.run, presses, held: control.held, backwards: false };
    }

    /// The attack key takes what lies underfoot instead of striking.
    fn pick_up(&mut self, conn: Conn, at: Where, me: Id) -> bool {
        let Some(scene) = self.scenes.get(&at) else { return false };
        let Some(actor) = scene.room.actors.get(&me).filter(|a| a.state.is_free()) else { return false };
        let near = |d: &Drop| (0..2).all(|i| (d.pos[i] - actor.pos[i]).abs() <= PICK_REACH[i]);
        let mine = |d: &Drop| d.owner.is_none_or(|owner| owner == me);
        let Some((i, drop)) = scene.drops.iter().enumerate().find(|(_, d)| near(d) && mine(d)).map(|(i, d)| (i, d.clone())) else {
            return false;
        };
        let mates: Vec<Conn> = scene.players.values().copied().collect();
        if let Loot::Gold(amount) = drop.what
            && mates.len() > 1
        {
            let share = (amount / mates.len() as i64).max(1);
            if let Some(scene) = self.scenes.get_mut(&at) {
                scene.drops.remove(i);
            }
            self.broadcast(at, &ToClient::DropTaken { id: drop.id, by: me });
            for mate in mates {
                if let Ok(text) = self.take_up(mate, Loot::Gold(share)) {
                    self.notice(mate, text);
                    self.send_sheet(mate);
                }
            }
            return true;
        }
        let text = match self.take_up(conn, drop.what) {
            Ok(text) => text,
            Err(e) => {
                self.notice(conn, e.to_string());
                return false;
            }
        };
        if let Some(scene) = self.scenes.get_mut(&at) {
            scene.drops.remove(i);
        }
        if let (Where::Run(run, _), Loot::Item(item)) = (at, drop.what)
            && let Some(run) = self.runs.get_mut(&run)
        {
            run.gains(me).found.push(item);
        }
        self.broadcast(at, &ToClient::DropTaken { id: drop.id, by: me });
        self.notice(conn, text);
        self.send_sheet(conn);
        true
    }

    fn learn(&mut self, conn: Conn, skill: u16) -> Result<()> {
        let play = self.playing(conn)?;
        let (save, level) = (&play.save, play.level);
        let list = self.library.skill_list(&self.class(save.job)?.job)?;
        let file = list.get(&i32::from(skill)).context("Your class has no such skill.")?;
        let info = Skill::load(&self.library.content, file)?;
        let known = |s: u16| u32::from(save.skills.get(&s).copied().unwrap_or(0));
        let have = known(skill);
        if !info.jobs.is_empty() && !info.jobs.contains(&save.grow_type.into()) {
            bail!("Your class cannot learn {}.", info.name);
        }
        let most = info.max_level_by_job.get(usize::from(save.grow_type)).copied().unwrap_or(info.max_level);
        if have >= most.min(info.max_level) {
            bail!("{} is at its highest level.", info.name);
        }
        let needs = info.required_level + info.required_level_step * have;
        if level < needs {
            bail!("{} needs level {needs}.", info.name);
        }
        if let Some(&(before, req_lvl)) = info.required_skills.iter().find(|&&(before, lvl)| known(before as u16) < lvl as u32) {
            let req_name = list
                .get(&before)
                .and_then(|f| Skill::load(&self.library.content, f).ok())
                .map(|s| s.name)
                .unwrap_or_else(|| format!("skill #{before}"));
            bail!("{} requires {} Lv.{}.", info.name, req_name, req_lvl);
        }
        if save.skill_points < info.cost {
            bail!("{} costs {} skill points.", info.name, info.cost);
        }
        let play = self.playing_mut(conn)?;
        play.save.skill_points -= info.cost;
        play.save.skills.insert(skill, have as u8 + 1);
        self.refresh(conn, false)
    }

    pub(super) fn reset_skills(&mut self, conn: Conn) -> Result<()> {
        let play = self.playing(conn)?;
        let (job, grow_type, awakened, current) =
            (play.save.job, play.save.grow_type, play.save.awakened, play.save.skills.clone());
        let class = self.class(job)?;
        let list = self.library.skill_list(&class.job)?;
        let mut baseline: BTreeMap<u16, u8> = BTreeMap::new();
        let mut grant = |s: i32, l: i32| {
            let id = s as u16;
            let lvl = l.max(1) as u8;
            baseline.entry(id).and_modify(|cur| *cur = (*cur).max(lvl)).or_insert(lvl);
        };
        for &(s, l) in &class.initial_skills {
            grant(s, l);
        }
        if let Some(base) = class.growth.first() {
            for &(s, l) in &base.skills {
                grant(s, l);
            }
        }
        if grow_type > 0
            && let Some(sub) = class.growth.get(usize::from(grow_type))
        {
            for &(s, l) in &sub.skills {
                grant(s, l);
            }
        }
        if awakened && grow_type > 0
            && let Some(awk) = class.awakening_skills.get(usize::from(grow_type - 1))
        {
            for &(s, l) in awk {
                grant(s, l);
            }
        }
        let mut refund: u32 = 0;
        let mut removed_any = false;
        for (&skill_id, &cur_lvl) in &current {
            let base_lvl = baseline.get(&skill_id).copied().unwrap_or(0);
            if cur_lvl > base_lvl {
                removed_any = true;
                let cost = list
                    .get(&i32::from(skill_id))
                    .and_then(|f| Skill::load(&self.library.content, f).ok())
                    .map_or(0, |s| s.cost);
                refund += cost * u32::from(cur_lvl - base_lvl);
            }
        }
        if !removed_any {
            bail!("You have no learned skills to reset.");
        }
        let play = self.playing_mut(conn)?;
        play.save.skills = baseline;
        play.save.skill_points += refund;
        self.notice(conn, format!("Skills reset! Refunded {refund} SP."));
        self.refresh(conn, false)
    }

    pub(super) fn award_nx(&mut self, conn: Conn, amount: u32, reason: &str) {
        if amount == 0 {
            return;
        }
        if let Ok(play) = self.playing_mut(conn) {
            play.save.nx = play.save.nx.saturating_add(amount);
        }
        self.notice(conn, format!("+{amount} NX earned ({reason})!"));
    }

    /// Rebuild the fighter after its level, gear or skills changed.
    fn refresh(&mut self, conn: Conn, heal: bool) -> Result<()> {
        let play = self.playing(conn)?;
        let (save, at, me) = (play.save.clone(), play.at, play.me);
        let body = self.body(&save)?;
        let Some(mut actor) = self.scenes.get_mut(&at).and_then(|s| s.room.actors.remove(&me)) else { return Ok(()) };
        actor.set_body(body);
        if heal && actor.alive() {
            (actor.hp, actor.mp) = (actor.body.stats.hp_max, actor.body.stats.mp_max);
        }
        self.give_skills(&mut actor, &save)?;
        let card = player_card(self.playing(conn)?, actor.body.stats.hp_max);
        if let Some(scene) = self.scenes.get_mut(&at) {
            scene.room.actors.insert(me, actor);
            scene.room.apply_passives(me);
            scene.cards.insert(me, card.clone());
        }
        self.broadcast(at, &ToClient::Appear(card));
        self.send_sheet(conn);
        Ok(())
    }

    // ---- time ----

    pub fn tick(&mut self) {
        self.tick += 1;
        let busy: Vec<Where> = self.scenes.iter().filter(|(_, s)| !s.players.is_empty()).map(|(w, _)| *w).collect();
        for at in busy {
            let Some(scene) = self.scenes.get_mut(&at) else { continue };
            scene.room.step();
            let events = std::mem::take(&mut scene.room.events);
            let gone = |id: &Id| events.iter().any(|e| matches!(e, Event::Gone { id: g } if g == id));
            let new = events.iter().filter_map(|e| if let Event::Arrived { id } = e { Some(*id) } else { None });
            // What came and went in one step was never there for anyone.
            let new: Vec<ActorCard> =
                new.filter(|id| !gone(id)).filter_map(|id| Some(card_of(scene.room.actors.get(&id)?, 0))).collect();
            scene.cards.extend(new.iter().map(|card| (card.id, card.clone())));
            let more = new.iter().filter(|card| matches!(card.look, Look::Monster { .. })).count() as u32;
            for card in new {
                self.broadcast(at, &ToClient::Appear(card));
            }
            if !events.is_empty() {
                self.broadcast(at, &ToClient::Events(events.clone()));
            }
            self.count_score(at, more, &events);
            self.wear_down(at, &events);
            for event in &events {
                match event {
                    Event::Died { id, .. } => self.died(at, *id),
                    Event::Opened { id, .. } => self.opened(at, *id),
                    Event::Gone { id } => self.gone(at, *id),
                    Event::Spent { id, item, count } => self.spent(at, *id, *item, *count),
                    _ => {}
                }
            }
            match at {
                Where::Town(town, area) => self.check_exits(at, (town, area)),
                Where::Run(run, cell) => {
                    self.check_cleared(at, run, cell);
                    self.check_doors(at, run, cell);
                }
            }
            if self.tick.is_multiple_of(SNAPSHOT_TICKS) {
                self.snapshot(at);
            }
        }
        if self.tick.is_multiple_of(PARTY_SYNC_TICKS) {
            self.sync_parties();
        }
        if self.tick.is_multiple_of(SAVE_TICKS) {
            self.save_all();
        }
    }

    fn snapshot(&self, at: Where) {
        let Some(scene) = self.scenes.get(&at) else { return };
        let frame = |a: &Actor| ActorFrame {
            id: a.id,
            pos: a.pos,
            left: a.left,
            state: a.state,
            motion: a.motion,
            frame: a.frame as u16,
            hp: a.hp,
            mp: a.mp,
            statuses: a.status_bits(),
            hidden: a.hidden_ms > 0.0,
            tilt: a.tilt(),
            scale: a.scale,
        };
        let actors = scene.room.actors.values().map(frame).collect();
        self.broadcast(at, &ToClient::Snapshot { tick: self.tick, actors });
    }

    /// A skill used something out of the bag.
    fn spent(&mut self, at: Where, id: Id, item: i32, count: u32) {
        let Some(conn) = self.scenes.get(&at).and_then(|s| s.players.get(&id)).copied() else { return };
        if let Ok(play) = self.playing_mut(conn)
            && play.save.bag.spend(item, count)
        {
            self.send_sheet(conn);
        }
    }

    /// A thing of the map gives away what is inside.
    fn opened(&mut self, at: Where, id: Id) {
        let (Some(scene), Where::Run(run, _)) = (self.scenes.get_mut(&at), at) else { return };
        let Some((pos, inside)) = scene.inside.remove(&id) else { return };
        let Some((dungeon, difficulty)) = self.runs.get(&run).map(|r| (r.dungeon.clone(), r.difficulty)) else { return };
        let mut found = Vec::new();
        for thing in inside {
            match thing {
                Inside::Items { list, own, any } => {
                    let rows = dungeon.hidden.iter().find(|(n, _)| *n == list).map_or(&[][..], |(_, rows)| rows);
                    for (item, chance) in (0..own).flat_map(|_| rows) {
                        if self.rng.percent(*chance as f32 / 100.0) && self.store.get(*item).is_ok() {
                            found.push(*item);
                        }
                    }
                    (0..any).for_each(|_| self.leave_loot(at, pos, None, dungeon.basis_level, 0));
                }
                Inside::Object { index, level, chance } if self.rng.percent(chance * 100.0) => {
                    let Some(scene) = self.scenes.get_mut(&at) else { return };
                    match scene.room.let_out(index, level, [pos[0], pos[1], 0.0]) {
                        Ok(id) => self.appears(at, id, 0),
                        Err(e) => eprintln!("object {index} out of another: {e:#}"),
                    }
                }
                Inside::Monster { index, level, chance } if self.rng.percent(chance * 100.0) => {
                    let body = match self.library.monster(index, level, difficulty.into()) {
                        Ok(body) => body,
                        Err(e) => {
                            eprintln!("monster {index} out of an object: {e:#}");
                            continue;
                        }
                    };
                    let id = self.fresh_id();
                    let Some(scene) = self.scenes.get_mut(&at) else { return };
                    scene.ranks.insert(id, 0);
                    scene.room.add(Actor::new(id, MONSTERS, body, [pos[0], pos[1], 0.0]));
                    if let Some(r) = self.runs.get_mut(&run) {
                        r.tally.monsters += 1;
                    }
                    self.appears(at, id, 0);
                }
                Inside::Object { .. } | Inside::Monster { .. } => {}
            }
        }
        for (i, item) in found.into_iter().enumerate() {
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            self.drop(at, [pos[0] + side * 20.0 * i.div_ceil(2) as f32, pos[1]], Loot::Item(item), None);
        }
    }

    /// Tell everyone about somebody who is new in the room.
    fn appears(&mut self, at: Where, id: Id, rank: usize) {
        let Some(scene) = self.scenes.get_mut(&at) else { return };
        let Some(card) = scene.room.actors.get(&id).map(|a| card_of(a, rank)) else { return };
        scene.cards.insert(id, card.clone());
        self.broadcast(at, &ToClient::Appear(card));
    }

    /// The room took something away.
    fn gone(&mut self, at: Where, id: Id) {
        let Some(scene) = self.scenes.get_mut(&at) else { return };
        scene.ranks.remove(&id);
        // Not all of them can say when they break, only that they are gone.
        self.opened(at, id);
        let Some(scene) = self.scenes.get_mut(&at) else { return };
        let broken = scene.crates.remove(&id);
        if let (Some(pos), Where::Run(run, _)) = (broken, at)
            && let Some(level) = self.runs.get(&run).map(|r| r.dungeon.basis_level)
        {
            self.leave_loot(at, pos, None, level, 0);
        }
        let Some(scene) = self.scenes.get_mut(&at) else { return };
        if scene.cards.remove(&id).is_some() {
            self.broadcast(at, &ToClient::Vanish { id });
        }
    }

    /// Pay for a monster of the dungeon. What others summon is worth nothing.
    fn died(&mut self, at: Where, id: Id) {
        let (Where::Run(run, _), Some(scene)) = (at, self.scenes.get_mut(&at)) else { return };
        let Some(dead) = scene.room.actors.get(&id) else { return };
        let (pos, level, index) = ([dead.pos[0], dead.pos[1]], dead.body.stats.level, dead.body.index);
        // Players and things have no rank.
        let Some(rank) = scene.ranks.remove(&id) else {
            if dead.sort() == Sort::Object {
                self.quest_kill(at, run, pos, Target::Object(index));
            }
            return;
        };
        // The rest give up once their last leader falls.
        if rank == BOSS && !scene.ranks.values().any(|r| *r == BOSS) {
            scene.room.fell_all(MONSTERS);
        }
        let players: Vec<(Id, Conn)> = scene.players.iter().map(|(id, conn)| (*id, *conn)).collect();
        let Some(r) = self.runs.get(&run) else { return };
        let (difficulty, party) = (usize::from(r.difficulty), players.len());
        self.leave_loot(at, pos, Some(index), level, rank);
        self.quest_kill(at, run, pos, Target::Monster(index));
        let worth = kill_exp(&self.library.tables, level);
        let exp = self.rules.exp(worth * [1.0, 2.0, 2.0, 5.0][rank], difficulty, party);
        for (id, conn) in players {
            let more = self.actor(conn).map_or(0.0, |a| a.stats.learning);
            let exp = (exp as f32 * (1.0 + more / 100.0)) as i64;
            if let Some(r) = self.runs.get_mut(&run) {
                r.gains(id).exp += exp;
            }
            self.gain_exp(conn, exp);
        }
    }

    /// Open the doors once no enemy is left, and finish the dungeon with its boss.
    fn check_cleared(&mut self, at: Where, run: u32, cell: [usize; 2]) {
        let Some(scene) = self.scenes.get_mut(&at) else { return };
        if scene.open || scene.room.enemies_left(CHARACTERS) > 0 {
            return;
        }
        scene.open = true;
        scene.room.open_gates();
        self.broadcast(at, &ToClient::DoorsOpen);
        self.quest_room(at);
        if self.runs.get(&run).is_some_and(|r| r.is_boss(cell) && !r.cleared) {
            self.finish_run(at, run);
        }
    }

    fn drop(&mut self, at: Where, pos: [f32; 2], what: Loot, owner: Option<Id>) {
        let id = self.fresh_id();
        let Some(scene) = self.scenes.get_mut(&at) else { return };
        let drop = Drop { id, pos, what, owner };
        scene.drops.push(drop.clone());
        self.broadcast(at, &ToClient::Drop(drop));
    }

    fn gain_exp(&mut self, conn: Conn, exp: i64) {
        let Ok(play) = self.playing_mut(conn) else { return };
        play.save.exp += exp;
        let (total, before) = (play.save.exp, play.level);
        let level = self.level(total);
        if level <= before {
            return self.send_sheet(conn);
        }
        if let Ok(play) = self.playing_mut(conn) {
            play.level = level;
            play.save.skill_points += SKILL_POINTS_PER_LEVEL * (level - before);
        }
        let gained_levels = level - before;
        self.notice(conn, format!("You reached level {level}!"));
        self.award_nx(conn, 150 * gained_levels, "Level Up");
        if let Err(e) = self.refresh(conn, true) {
            eprintln!("level up: {e:#}");
        }
        self.send_quests(conn);
    }

    /// Living players in a scene and where they stand.
    fn standing(&self, at: Where) -> Vec<(Id, Conn, [f32; 2])> {
        let Some(scene) = self.scenes.get(&at) else { return Vec::new() };
        let place = |(id, conn): (&Id, &Conn)| {
            let a = scene.room.actors.get(id).filter(|a| a.alive())?;
            Some((*id, *conn, [a.pos[0], a.pos[1]]))
        };
        scene.players.iter().filter_map(place).collect()
    }

    fn check_exits(&mut self, at: Where, here: (i32, i32)) {
        for (id, conn, [px, py]) in self.standing(at) {
            let Some(scene) = self.scenes.get(&at) else { return };
            let inside = |&[x, y, w, h]: &[f32; 4]| px >= x && px <= x + w && py >= y && py <= y + h;
            let exit = scene.map.move_areas.iter().find(|a| inside(&a.rect)).map(|a| a.to);
            let Ok(play) = self.playing_mut(conn) else { continue };
            let was_at_gate = std::mem::replace(&mut play.at_gate, exit == Some(None));
            match exit {
                Some(None) if !was_at_gate => {
                    if let Ok(choices) = self.choices(conn) {
                        self.send(conn, &ToClient::Gate(choices));
                    }
                }
                Some(Some(to)) if self.town_map(to).is_ok() => {
                    if let Err(e) = self.ready_town(to) {
                        eprintln!("town {to:?}: {e:#}");
                        continue;
                    }
                    if let Some(actor) = self.take_out(at, id) {
                        self.arrive_in_town(conn, actor, to, Some(here));
                    }
                    self.tidy(at);
                }
                _ => {}
            }
        }
    }

    fn check_doors(&mut self, at: Where, run: u32, cell: [usize; 2]) {
        let Some(scene) = self.scenes.get(&at).filter(|s| s.open) else { return };
        // Nobody wanders off once the boss is down.
        let Some(r) = self.runs.get(&run).filter(|r| !r.cleared) else { return };
        let Some(gates) = scene.map.gates else { return };
        let (doors, here) = (r.doors(cell), self.standing(at));
        let touched = SIDES.iter().zip(gates).find(|((bit, ..), gate)| {
            let near = |p: &[f32; 2]| (0..2).all(|i| (p[i] - gate[i]).abs() <= DOOR_REACH[i]);
            doors & bit != 0 && here.iter().any(|(.., p)| near(p))
        });
        let Some((&(_, [dx, dy], by), _)) = touched else { return };
        let (Some(x), Some(y)) = (cell[0].checked_add_signed(dx), cell[1].checked_add_signed(dy)) else { return };
        if let Err(e) = self.open_cell(run, [x, y]) {
            return eprintln!("next room: {e:#}");
        }
        // The whole party goes through together, the fallen included.
        let party: Vec<(Id, Conn)> =
            self.scenes.get(&at).map(|s| s.players.iter().map(|(i, c)| (*i, *c)).collect()).unwrap_or_default();
        for (id, conn) in party {
            if let Some(actor) = self.take_out(at, id) {
                self.arrive_in_cell(conn, run, [x, y], Some(by), actor);
            }
        }
    }
}

/// How monsters and objects are introduced.
fn card_of(a: &Actor, rank: usize) -> ActorCard {
    let index = a.body.index;
    let look = match a.sort() {
        Sort::Monster => Look::Monster { index, rank: rank as u8 },
        _ => Look::Object { index },
    };
    ActorCard { id: a.id, name: a.body.name.clone(), look, level: a.stats.level, hp_max: a.stats.hp_max }
}

fn player_card(play: &Play, hp_max: f32) -> ActorCard {
    let look = Look::Player { job: play.save.job, worn: play.save.worn.values().map(|i| i.index).collect() };
    ActorCard { id: play.me, name: play.save.name.clone(), look, level: play.level, hp_max }
}

/// The closest place to `aim` where a fighter fits and no exit triggers.
fn free_spot(ground: &Ground, map: &Map, reach: [f32; 2], aim: [f32; 2]) -> [f32; 2] {
    let at_exit = |p: &[f32; 2]| {
        map.move_areas.iter().any(|a| {
            let [x, y, w, h] = a.rect;
            p[0] >= x - 25.0 && p[0] <= x + w + 25.0 && p[1] >= y - 8.0 && p[1] <= y + h + 8.0
        })
    };
    let far = |p: &[f32; 2]| (p[0] - aim[0]).hypot(p[1] - aim[1]);
    let closest = |step: f32, count: i32| {
        (-count..=count)
            .flat_map(|i| (-count..=count).map(move |j| (i as f32 * step, j as f32 * step)))
            .map(|(x, y)| [aim[0] + x, aim[1] + y])
            .filter(|p| ground.fits(*p, reach, false) && !at_exit(p))
            .min_by(|a, b| far(a).total_cmp(&far(b)))
    };
    closest(8.0, 30)
        .or_else(|| closest(40.0, 60))
        .unwrap_or_else(|| ground.nearest_free(aim, reach))
}
