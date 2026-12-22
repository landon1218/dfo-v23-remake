//! What the client and server say to each other, and how it is framed on a TCP
//! stream: a little-endian u32 length, then one postcard-encoded message.

use dfo_data::Tab;
use dfo_sim::{Control, Event, Id, Motion, Rank, State};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    io::{self, Read, Write},
    ops::Range,
    net::{TcpStream, ToSocketAddrs},
    time::Duration,
};

/// Raise this whenever a message changes shape.
pub const VERSION: u32 = 13;
pub const PORT: u16 = 7050;
/// Starting NX granted to every character.
pub const STARTING_NX: u32 = 2_000;
/// Virtual NX Shop bundle/service item IDs.
pub const NX_TOKEN_10: i32 = -1001;
pub const NX_TOKEN_30: i32 = -1002;
pub const NX_SKILL_RESET: i32 = -1003;
pub const NX_SAFE_UPGRADE: i32 = -1004;

/// Consumables come in sets of so many.
pub const NX_SET: u32 = 10;

/// NX cost for virtual shop bundles/services.
pub fn nx_virtual_price(item: i32) -> Option<u32> {
    match item {
        NX_TOKEN_10 => Some(150),
        NX_TOKEN_30 => Some(400),
        NX_SKILL_RESET => Some(100),
        NX_SAFE_UPGRADE => Some(250),
        _ => None,
    }
}

/// Deterministic NX cost for avatars, creatures, and cash consumables.
pub fn nx_item_price(tab: Tab, rarity: u32) -> u32 {
    match tab {
        Tab::Avatar => match rarity {
            0 => 150,
            1 => 200,
            2 => 250,
            3 => 350,
            _ => 500,
        },
        Tab::Creature => match rarity {
            0..=1 => 300,
            2 => 450,
            _ => 600,
        },
        _ => match rarity {
            0..=1 => 5,
            2 => 10,
            _ => 15,
        },
    }
}
const MAX_MESSAGE: usize = 1 << 20;
/// How long a server may take to answer a new connection.
const WAIT: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ToServer {
    /// Must come first.
    Hello { version: u32 },
    Register { name: String, password: String },
    Login { name: String, password: String },
    CreateCharacter { name: String, job: i32 },
    DeleteCharacter { id: i64 },
    Play { id: i64 },
    Control(Control),
    EnterDungeon { dungeon: i32, difficulty: u8 },
    LeaveDungeon,
    /// Turn over one of the cards at the end of a dungeon, by its place in its row.
    PickCard { paid: bool, place: u8 },
    /// After a dungeon: into the same one again, or back to the gate for another.
    GoOn { again: bool },
    Revive,
    /// Spend skill points on the next level of a skill.
    LearnSkill { skill: u16 },
    /// Reset learned skills and refund SP.
    ResetSkills,
    /// Purchase items/avatars/bundles with NX from the Item Shop.
    BuyNx { items: Vec<NxPurchase> },
    /// Put on what lies in this place of the bag.
    Equip { place: u16 },
    Unequip { slot: String },
    /// Move some of a stack, or swap two things.
    Move { from: u16, to: u16, count: u32 },
    /// Tidy up the tab that begins at this place.
    Sort { first: u16 },
    Discard { place: u16, count: u32 },
    Use { place: u16 },
    /// What stands at `shelf` in a shop, counted from its first place.
    Buy { shop: i32, shelf: u16, count: u32 },
    Sell { place: u16, count: u32 },
    Repair(Repair),
    /// Try to bring this piece one level up.
    Reinforce { place: u16 },
    Dismantle { place: u16 },
    /// From the bag into the safe, or the other way round, wherever there is room.
    Stow { place: u16 },
    GrowSafe,
    /// Some quests only want one to meet somebody.
    Talk { npc: i32 },
    /// From, or to, whoever stands in this part of town.
    AcceptQuest { quest: i32 },
    /// `choice` is the place of what one wants among the rewards to choose from.
    FinishQuest { quest: i32, choice: u8 },
    AbandonQuest { quest: i32 },
    Say { text: String },
    /// Multiplayer: list online players and open parties.
    ListPlayers,
    CreateParty { title: String },
    JoinParty { party: u32 },
    InviteParty { target: String },
    RespondInvite { party: u32, accept: bool },
    LeaveParty,
    KickParty { member: Id },
    SayParty { text: String },
    /// Friends & block list.
    ListFriends,
    AddFriend { name: String },
    RemoveFriend { name: String },
    BlockPlayer { name: String },
    UnblockPlayer { name: String },
    /// Back to the character list.
    Leave,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ToClient {
    Hello { version: u32 },
    /// The last request failed; the text is for the player.
    Refused { reason: String },
    /// Logged in; nothing else changes until a character is chosen.
    Welcome,
    Characters(Vec<CharacterCard>),
    /// A new place. Everything known about the last one is void.
    Place(Place),
    Appear(ActorCard),
    Vanish { id: Id },
    Snapshot { tick: u64, actors: Vec<ActorFrame> },
    Events(Vec<Event>),
    /// This player's own sheet, whenever it changes.
    Sheet(Sheet),
    /// Standing at a dungeon gate: these can be entered.
    Gate(Vec<DungeonChoice>),
    /// All enemies in the room are down; its doors are open.
    DoorsOpen,
    Drop(Drop),
    DropTaken { id: Id, by: Id },
    /// How the party is doing in this dungeon so far.
    Score(Score),
    DungeonCleared(Ending),
    CardTurned { paid: bool, place: u8, by: Id, prize: Prize },
    Said { from: String, text: String },
    PartySaid { from: String, text: String },
    OnlinePlayers { players: Vec<OnlinePlayer>, parties: Vec<PartySummary> },
    PartyState(Option<PartyInfo>),
    PartyInvite { party: u32, from: String, title: String },
    Friends { friends: Vec<FriendInfo>, blocked: Vec<String> },
    /// A line in the player's own log: experience, loot, level up.
    Notice { text: String },
    /// Whenever one of these lists changes.
    Quests(QuestBook),
    /// This player used an item; it and its group can be used again after this time.
    Used { item: i32, ms: f32 },
    Forged(Forged),
}

/// What became of a piece of gear.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Forged {
    pub item: i32,
    /// The level it has now, or had when it broke.
    pub upgrade: u8,
    pub how: Forging,
    /// What was left of it: items and how many.
    pub parts: Vec<(i32, u32)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Forging {
    Raised,
    /// It did not work but is no worse.
    Kept,
    Fell,
    Broke,
    Dismantled,
}

/// Something in a bag, worn or lying in storage: one piece or a stack.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub index: i32,
    pub count: u32,
    /// Points of durability lost.
    pub wear: u32,
    pub upgrade: u8,
}

impl Item {
    pub fn new(index: i32, count: u32) -> Self {
        Self { index, count, wear: 0, upgrade: 0 }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Repair {
    Bag(u16),
    Worn(String),
    /// All that is worn.
    All,
}

/// Places in the bag are numbered as in the original: 3 to 8 are the quick slots, and
/// 32 places for each tab follow. What has a bag of its own there comes behind them here.
pub const QUICK: Range<u16> = 3..9;
pub const STORAGE: Range<u16> = 3000..3120;

/// The safes one can have, from the first on: how many places, and what the next one costs. The places
/// are the original's (code 00ca6e60). The prices are ours, as the original sold them for real money.
pub const SAFES: [(u16, i64); 8] = [
    (8, 20_000), (24, 40_000), (40, 80_000), (56, 160_000),
    (72, 320_000), (88, 500_000), (104, 500_000), (120, 0),
];
/// In grams. Only the first safe has a limit.
pub const SAFE_LOAD: f64 = 8000.0;

pub fn places(tab: Tab) -> Range<u16> {
    match tab {
        Tab::Equipment => 9..41,
        Tab::Use => 41..73,
        Tab::Material => 73..105,
        Tab::Quest => 105..137,
        Tab::Avatar => 1000..1105,
        Tab::Creature => 2000..2238,
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CharacterCard {
    pub id: i64,
    pub name: String,
    pub job: i32,
    pub grow_type: u8,
    pub level: u32,
    pub worn: Vec<i32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Place {
    /// Map script, from which the client draws the room.
    pub map: String,
    pub you: Id,
    pub kind: PlaceKind,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PlaceKind {
    Town { town: i32, area: i32 },
    /// `boss` is the cell of the boss room, `cell` the one entered.
    Dungeon { dungeon: i32, difficulty: u8, maze: u8, cell: [u8; 2], doors: u8, boss: [u8; 2], open: bool },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActorCard {
    pub id: Id,
    pub name: String,
    pub look: Look,
    pub level: u32,
    pub hp_max: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Look {
    Player { job: i32, worn: Vec<i32> },
    /// `rank` goes from 0 for an ordinary one to 3 for a boss.
    Monster { index: i32, rank: u8 },
    /// Thrown, left behind or part of the room.
    Object { index: i32 },
}

/// What an actor looks like this instant.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ActorFrame {
    pub id: Id,
    pub pos: [f32; 3],
    pub left: bool,
    pub state: State,
    pub motion: Motion,
    pub frame: u16,
    pub hp: f32,
    pub mp: f32,
    /// One bit for each entry of `Status::ALL`.
    pub statuses: u32,
    pub hidden: bool,
    /// Degrees its picture is turned by.
    pub tilt: f32,
    /// How much larger than its pictures.
    pub scale: f32,
}

/// Computed live stats sent with [`Sheet`] for the Character Info window.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CharacterStats {
    pub strength: f32,
    pub intelligence: f32,
    pub vitality: f32,
    pub spirit: f32,
    pub physical_attack: [f32; 2],
    pub magical_attack: [f32; 2],
    pub physical_defense: f32,
    pub magical_defense: f32,
    pub physical_critical: f32,
    pub magical_critical: f32,
    pub attack_speed: f32,
    pub move_speed: f32,
    pub cast_speed: f32,
    pub hit_rate: f32,
    pub evasion: f32,
    pub hit_recovery: f32,
    pub jump_power: f32,
    /// Fire, water, shadow (dark), light.
    pub resistance: [f32; 4],
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Sheet {
    pub grow_type: u8,
    pub level: u32,
    pub exp: i64,
    /// Total experience at which this level began and at which the next one does.
    pub exp_from: i64,
    pub exp_to: i64,
    pub gold: i64,
    pub mp: f32,
    pub hp_max: f32,
    pub mp_max: f32,
    pub stats: CharacterStats,
    /// Place and item.
    pub bag: Vec<(u16, Item)>,
    /// Slot name and item.
    pub worn: Vec<(String, Item)>,
    /// Things that wait for room in the bag.
    pub waiting: u32,
    /// Carried, and the most before it is too much, in grams.
    pub weight: [f64; 2],
    /// To get up again in a dungeon.
    pub tokens: u32,
    /// Cash shop currency (starts at 2,000, earned via playing).
    pub nx: u32,
    /// Victory points from fights between players.
    pub medals: u32,
    /// Which of `SAFES` one has.
    pub safe: u8,
    pub skills: Vec<(u16, u8)>,
    pub skill_points: u32,
    pub quests: Vec<QuestState>,
}

/// A quest one is on. Anyone can read in the game's files what it is about.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestState {
    pub quest: i32,
    /// How many of each thing it asks for.
    pub progress: Vec<u32>,
    /// All of it is done.
    pub ready: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestBook {
    /// These can be had now.
    pub offered: Vec<i32>,
    pub done: Vec<i32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DungeonChoice {
    pub index: i32,
    pub name: String,
    pub min_level: u32,
    /// Highest difficulty open to this character, 0 to 3, or `None` if the level is too low.
    pub difficulty: Option<u8>,
    /// Highest difficulty beaten by this character (0..=3), or `None` if never cleared.
    pub cleared: Option<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct NxPurchase {
    pub item: i32,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FriendInfo {
    pub name: String,
    pub online: bool,
    pub job: i32,
    pub grow_type: u8,
    pub level: u32,
    pub place: String,
    pub in_dungeon: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Drop {
    pub id: Id,
    pub pos: [f32; 2],
    pub what: Loot,
    /// Only this player sees it and can take it.
    pub owner: Option<Id>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Loot {
    Gold(i64),
    Item(i32),
}

/// Percentages as the original shows them.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Score {
    pub style: f32,
    pub technique: f32,
    /// Taken off for every blow received.
    pub loss: f32,
    pub total: f32,
    pub rank: Rank,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ending {
    pub seconds: u32,
    pub score: Score,
    /// Whether style, technique and blows taken are this character's best here.
    pub records: [bool; 3],
    /// Experience from the whole dungeon.
    pub exp: i64,
    /// What came on top: for the rank, the party, guild members in it, avatars, the creature,
    /// an event, a PC room and the channel.
    pub bonuses: [i64; 8],
    /// Picked up on the way.
    pub found: Vec<i32>,
    /// What turning over one of the gold cards costs.
    pub card_price: i64,
}

/// Cards in a row.
pub const CARDS: u8 = 4;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Prize {
    pub item: Option<(i32, u32)>,
    pub gold: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OnlinePlayer {
    pub id: Id,
    pub name: String,
    pub job: i32,
    pub grow_type: u8,
    pub level: u32,
    pub party: Option<u32>,
    pub place: String,
    pub in_dungeon: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PartySummary {
    pub id: u32,
    pub title: String,
    pub leader: String,
    pub members: u8,
    pub max_members: u8,
    pub in_dungeon: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PartyMember {
    pub id: Id,
    pub name: String,
    pub job: i32,
    pub grow_type: u8,
    pub level: u32,
    pub hp: f32,
    pub hp_max: f32,
    pub mp: f32,
    pub mp_max: f32,
    pub dead: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PartyInfo {
    pub id: u32,
    pub title: String,
    pub leader: Id,
    pub members: Vec<PartyMember>,
}

fn bad(e: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, e.to_string())
}

pub fn encode(message: &impl Serialize) -> io::Result<Vec<u8>> {
    let mut out = postcard::to_extend(message, vec![0; 4]).map_err(bad)?;
    let len = out.len() - 4;
    if len > MAX_MESSAGE {
        return Err(bad("message too long"));
    }
    out[..4].copy_from_slice(&(len as u32).to_le_bytes());
    Ok(out)
}

pub fn send(to: &mut impl Write, message: &impl Serialize) -> io::Result<()> {
    to.write_all(&encode(message)?)
}

/// Blocks until a whole message has arrived.
pub fn receive<T: DeserializeOwned>(from: &mut impl Read) -> io::Result<T> {
    let mut len = [0; 4];
    from.read_exact(&mut len)?;
    let len = u32::from_le_bytes(len) as usize;
    if len > MAX_MESSAGE {
        return Err(bad("message too long"));
    }
    let mut body = vec![0; len];
    from.read_exact(&mut body)?;
    postcard::from_bytes(&body).map_err(bad)
}

/// Connect and exchange versions.
pub fn connect(address: impl ToSocketAddrs) -> io::Result<TcpStream> {
    let mut error = bad("no such address");
    let mut reach = |to| TcpStream::connect_timeout(&to, WAIT).map_err(|e| error = e).ok();
    let found = address.to_socket_addrs()?.find_map(&mut reach);
    let Some(mut stream) = found else { return Err(error) };
    stream.set_nodelay(true)?;
    stream.set_read_timeout(Some(WAIT))?;
    send(&mut stream, &ToServer::Hello { version: VERSION })?;
    match receive(&mut stream)? {
        ToClient::Hello { version: VERSION } => {
            stream.set_read_timeout(None)?;
            Ok(stream)
        }
        ToClient::Hello { version } => Err(bad(format!("the server speaks version {version}, this is {VERSION}"))),
        other => Err(bad(format!("unexpected reply {other:?}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_survive_the_wire() {
        let sent = [
            ToServer::Login { name: "a".into(), password: "b".into() },
            ToServer::Control(Control { x: -1, y: 1, run: true, presses: vec![dfo_sim::Press::Skill(46)], ..Control::default() }),
        ];
        let mut wire = Vec::new();
        sent.iter().for_each(|m| send(&mut wire, m).unwrap());
        let mut wire = wire.as_slice();
        let got: [ToServer; 2] = std::array::from_fn(|_| receive(&mut wire).unwrap());
        assert_eq!(got, sent);
        assert!(wire.is_empty());
    }

    #[test]
    fn hostile_lengths_and_bytes_are_refused() {
        assert!(receive::<ToServer>(&mut &u32::MAX.to_le_bytes()[..]).is_err());
        assert!(receive::<ToServer>(&mut &[4, 0, 0, 0, 255, 255, 255, 255][..]).is_err());
    }
}
