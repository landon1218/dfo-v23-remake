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
pub const VERSION: u32 = 21;
pub const PORT: u16 = 7050;
/// Starting NX granted to every character.
pub const STARTING_NX: u32 = 2_000;
/// Virtual NX Shop bundle/service item IDs.
pub const NX_TOKEN_10: i32 = -1001;
pub const NX_TOKEN_30: i32 = -1002;
pub const NX_SKILL_RESET: i32 = -1003;
pub const NX_SAFE_UPGRADE: i32 = -1004;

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
    /// In Hell Mode if `hell`, which not all dungeons have.
    EnterDungeon { dungeon: i32, difficulty: u8, hell: bool },
    LeaveDungeon,
    /// Turn over one of the cards at the end of a dungeon, by its place in its row.
    PickCard { paid: bool, place: u8 },
    /// After a dungeon: into the same one again, or back to the gate for another.
    GoOn { again: bool },
    /// Into the clearing where beginners learn to fight.
    Tutorial,
    /// Whoever sleeps there wakes up.
    Wake,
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
    /// Use what lies at `place` on a piece of gear.
    UseOn { place: u16, on: u16 },
    /// Make so many of what the recipe at this place says.
    Craft { place: u16, count: u32 },
    /// Have somebody make what a recipe of theirs says.
    Produce { recipe: i32, count: u32 },
    /// As an Enchanter, use the scroll at one place on the gear at another.
    Enchant { scroll: u16, on: u16 },
    /// Put two pieces of clothing into the cube at `place`.
    Compose { place: u16, pair: [u16; 2], option: u8 },
    /// One piece of clothing for a token.
    DrawAvatar { place: u16 },
    /// Say it to everybody, by what lies at this place.
    Shout { place: u16, text: String },
    /// Have weakness taken away for gold.
    Recover,
    /// To another town, by whoever takes people there.
    Travel { town: i32 },
    /// Let the creature show what it can do, from where the client has it.
    Creature { over: bool, pos: [f32; 2] },
    NameCreature { name: String },
    Trade(TradeStep),
    /// Ask someone in the same place to fight, with one's party if one leads it.
    Challenge { name: String },
    AnswerChallenge { from: String, accept: bool },
    /// Duel rooms and the tournament.
    Arena(ArenaStep),
    Guild(GuildStep),
    ReadMail,
    SendMail { to: String, text: String, gold: i64, place: u16, count: u32 },
    /// Take what came with a letter, or throw the letter away.
    TakeMail { letter: i64 },
    BurnMail { letter: i64 },
    Whisper { to: String, text: String },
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
    /// What came out of a pot, box or recipe.
    Opened { item: i32, got: Vec<Item> },
    Shouted { from: String, text: String },
    /// An owl has brought the safe, until one moves away.
    SafeHere,
    Whispered { from: String, to: String, text: String },
    Trade(Option<Trade>),
    /// Somebody asks to trade.
    TradeAsked { from: String },
    /// Somebody wants to fight.
    Challenged { from: String },
    DuelOver(DuelEnd),
    /// Who fights, who is out and how long it takes, whenever that changes.
    DuelGoes(DuelState),
    /// The duel rooms there are and the tournament, to whoever looks at them.
    Arenas { rooms: Vec<RoomCard>, cup: Cup },
    /// The room one is in, whenever something about it changes.
    Room(Option<DuelRoom>),
    RoomSaid { from: String, text: String },
    /// Somebody asks one into their room.
    RoomInvite { from: String, room: u32, name: String },
    /// One's guild, whenever something about it changes.
    Guild(Option<Guild>),
    GuildInvite { from: String, guild: String },
    GuildSaid { from: String, text: String },
    /// Another guild declares war on one's own.
    WarDeclared { from: String, guild: String },
    Mail(Vec<Letter>),
    /// Someone's creature says something, or gives its cry as well.
    CreatureSays { id: Id, text: String, cries: bool },
    /// Until `by` is gone, it stands for this one's creature.
    CreatureActs { id: Id, by: Id },
    /// It runs over there and comes back.
    CreatureGoes { id: Id, to: [f32; 2] },
    /// On a floor of a tower: somebody there, or whoever keeps it, says something.
    FloorSays { by: Option<Id>, text: String },
    /// You are beaten, and have so long to get up again with a Token.
    Down(Down),
    /// It goes up where somebody stands.
    Fireworks { pos: [f32; 3], ani: String, sound: String },
    /// Whoever kept the door to the boss shut is beaten.
    BossDoorOpens,
    /// The words with this place in the quest's list are said to you.
    QuestSays { quest: i32, said: u8 },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TradeStep {
    Ask { name: String },
    Answer { from: String, accept: bool },
    /// Places in the bag and how many, and gold. Whatever was agreed on before is void.
    Offer { items: Vec<(u16, u32)>, gold: i64 },
    /// Nothing more to add.
    Lock,
    /// Once both have locked it.
    Agree,
    Cancel,
}

/// One trade as one of the two sees it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Trade {
    pub with: String,
    pub mine: Offer,
    pub theirs: Offer,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Offer {
    /// Where it lies in its owner's bag.
    pub items: Vec<(u16, Item)>,
    pub gold: i64,
    pub locked: bool,
    pub agreed: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Letter {
    pub id: i64,
    pub from: String,
    pub text: String,
    pub gold: i64,
    pub item: Option<Item>,
    /// Unix time.
    pub sent: u64,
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
    /// A monster card went into it, or was lost in the attempt.
    Enchanted,
    CardLost,
}

/// Something in a bag, worn or lying in storage: one piece or a stack.
///
/// Some of it only means something for gear, clothing or creatures.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub index: i32,
    pub count: u32,
    /// Points of durability lost.
    pub wear: u32,
    pub upgrade: u8,
    /// How good its numbers are, from 0 for the lowest it can have to 100.
    #[serde(default = "ordinary")]
    pub quality: u8,
    /// Which ability it was found with, counted from 1.
    #[serde(default)]
    pub ability: u8,
    /// Which of the abilities one can choose from, counted from 1.
    #[serde(default)]
    pub option: u8,
    /// Which of the ways to buy it gave it its sockets, counted from 1, and the emblems in them.
    #[serde(default)]
    pub plan: u8,
    #[serde(default)]
    pub emblems: [u16; 2],
    /// Somebody has worn it, so its seal is broken.
    #[serde(default)]
    pub open: bool,
    /// How often it was sealed again.
    #[serde(default)]
    pub sealed: u8,
    /// When it is gone, in Unix time. 0 is never.
    #[serde(default)]
    pub until: u32,
    /// What a creature has learned, and how well fed it is, from 0 to 100.
    #[serde(default)]
    pub exp: u32,
    #[serde(default = "full")]
    pub food: u8,
    /// When it was put away to rest, in Unix time, or 0 while it is along.
    #[serde(default)]
    pub resting: u32,
    /// The monster card an Enchanter has put into it, by its number as an item.
    #[serde(default)]
    pub card: i32,
}

/// What titles always are, and what everything was before pieces differed.
pub const ORDINARY: u8 = 50;

fn ordinary() -> u8 {
    ORDINARY
}

fn full() -> u8 {
    100
}

impl Item {
    pub fn new(index: i32, count: u32) -> Self {
        Self {
            index,
            count,
            wear: 0,
            upgrade: 0,
            quality: ORDINARY,
            ability: 0,
            option: 0,
            plan: 0,
            emblems: [0; 2],
            open: false,
            sealed: 0,
            until: 0,
            exp: 0,
            food: 100,
            resting: 0,
            card: 0,
        }
    }

    /// Whether both can lie in one stack.
    pub fn stacks_with(&self, other: &Self) -> bool {
        self.index == other.index && self.until == other.until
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
    /// `boss` is the cell of the boss room, `cell` the one entered. While it is `barred`, the way to the boss stays shut.
    Dungeon {
        dungeon: i32,
        difficulty: u8,
        maze: u8,
        cell: [u8; 2],
        doors: u8,
        boss: [u8; 2],
        open: bool,
        hell: bool,
        barred: bool,
    },
    /// Players fight each other, each side against all others. It begins after `wait_ms` and is over `ms` later.
    Duel { mode: DuelMode, sides: Vec<(Id, u8)>, wait_ms: u32, ms: u32 },
}

/// The ways to fight each other, by the names of the original's pictures.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum DuelMode {
    /// Everyone for themselves.
    Brawl,
    #[default]
    Team,
    /// Two sides, of which one fights at a time. Whoever falls is followed by the next.
    Elimination,
    /// Everyone for themselves, and nobody stays down: who has struck down the most wins.
    Deathmatch,
    TeamDeathmatch,
}

impl DuelMode {
    pub const ALL: [Self; 5] = [Self::Brawl, Self::Team, Self::Elimination, Self::Deathmatch, Self::TeamDeathmatch];

    pub fn everyone_alone(self) -> bool {
        matches!(self, Self::Brawl | Self::Deathmatch)
    }

    /// Whether the fallen come back.
    pub fn returns(self) -> bool {
        matches!(self, Self::Deathmatch | Self::TeamDeathmatch)
    }

    /// How many sides there can be.
    pub fn sides(self) -> u8 {
        match self {
            Self::Brawl | Self::Deathmatch => ROOM_SEATS as u8,
            Self::Team => 3,
            Self::Elimination | Self::TeamDeathmatch => 2,
        }
    }
}

/// As many as the original's window has lines.
pub const ROOM_SEATS: usize = 8;
/// The side of those who only watch.
pub const WATCHES: u8 = 200;

/// Something one does about duel rooms.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ArenaStep {
    Look,
    /// Without a password anybody can come in.
    Open { name: String, mode: DuelMode, password: String },
    Join { room: u32, password: String },
    Leave,
    /// What only the master of the room decides: how one fights, and where. 0 is anywhere.
    Mode { mode: DuelMode },
    Map { map: i32 },
    /// Whose turn it is to fight on which side: of oneself, or of others and computer players if one is the master.
    Side { seat: u8, side: u8 },
    Ready { ready: bool },
    Invite { name: String },
    /// Take in one of the sparring partners, by their place in the list.
    Partner { which: u8, side: u8 },
    /// Whether sparring partners fight or only stand there.
    Spar { fight: bool },
    Dismiss { seat: u8 },
    Start,
    Say { text: String },
    /// Take part in the next tournament, or no longer.
    EnterCup,
    LeaveCup,
    /// Whoever came first says when it begins. Computer players take the places that are left.
    StartCup,
}

/// One room in the list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoomCard {
    pub id: u32,
    pub name: String,
    pub master: String,
    pub mode: DuelMode,
    pub map: i32,
    pub seats: u8,
    pub locked: bool,
    pub fighting: bool,
    /// The two guilds that settle something there.
    pub war: Option<[Badge; 2]>,
}

/// The room one is in.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DuelRoom {
    pub id: u32,
    pub name: String,
    pub mode: DuelMode,
    pub map: i32,
    pub locked: bool,
    pub fighting: bool,
    pub spar: bool,
    pub war: Option<[Badge; 2]>,
    /// The one who opened it comes first, unless they have left.
    pub seats: Vec<Seat>,
    /// Which one is oneself.
    pub you: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Seat {
    pub name: String,
    pub job: i32,
    pub grow_type: u8,
    pub level: u32,
    pub rank: u8,
    pub side: u8,
    pub ready: bool,
    /// The picture of a sparring partner, if it is one.
    pub partner: Option<u8>,
}

/// How a duel stands.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DuelState {
    /// Until time is up, not counting what is left of the countdown.
    pub left_ms: u32,
    pub fighters: Vec<Fights>,
    /// How many one has to strike down to win at once.
    pub goal: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Fights {
    pub id: Id,
    pub name: String,
    pub side: u8,
    pub how: Fate,
    /// Whom one has struck down, and how often one fell.
    pub felled: u32,
    pub fell: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Fate {
    Fights,
    /// Its turn comes later.
    Waits,
    Out,
    /// Comes back after so many ms.
    Returns(u32),
}

/// The tournament, before it, during it and after it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Cup {
    /// Those who take part, in the order in which they meet.
    pub entrants: Vec<Entrant>,
    /// Who came through each round, by their place among the entrants. The first list is everyone.
    pub rounds: Vec<Vec<u8>>,
    /// One takes part, and one can begin it.
    pub mine: bool,
    pub master: bool,
    pub going: bool,
    /// Until the next round begins.
    pub next_ms: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entrant {
    pub name: String,
    pub job: i32,
    pub level: u32,
    pub rank: u8,
    pub partner: Option<u8>,
}

/// The most who fit into a tournament.
pub const CUP: usize = 8;

/// How a duel went for one of those in it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DuelEnd {
    /// The side that won, if any did.
    pub winner: Option<u8>,
    /// What one gets for it, or loses.
    pub points: i64,
    pub medals: u32,
    /// The rank before and now, from 0 to 29, and up to 34 for those who are among the best of all.
    pub ranks: [u8; 2],
}

/// How long one may still use a Token, how many were used already, and how many may be where they are counted.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Down {
    pub ms: u32,
    pub used: u32,
    pub most: Option<u32>,
}

/// Where one stands among those who fight each other.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Standing {
    pub rank: u8,
    pub points: i64,
    /// Where this rank begins, and the next.
    pub span: [i64; 2],
    pub won: u32,
    pub lost: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum GuildStep {
    /// Ask how it is doing.
    Look,
    Found { name: String, mark: u8 },
    Invite { name: String },
    Answer { accept: bool },
    Leave,
    Expel { name: String },
    /// From 0 for the master to 5 for a recruit.
    Rank { name: String, rank: u8 },
    /// What stands beside one's own name.
    Memo { text: String },
    Notice { text: String },
    Mark { mark: u8 },
    /// Pay for the next level.
    Grow,
    Learn { skill: u16 },
    Disband,
    Say { text: String },
    /// A letter to all of them.
    Write { text: String },
    /// Declare war on another guild, or answer one that has.
    War { guild: String },
    AnswerWar { accept: bool },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Guild {
    pub name: String,
    pub mark: u8,
    pub level: u32,
    pub exp: i64,
    /// Experience and gold for the next level; 0 at the highest.
    pub need: i64,
    pub price: i64,
    /// Unspent skill points.
    pub points: u32,
    /// How many members it has room for.
    pub fits: u32,
    pub notice: String,
    /// One's own.
    pub rank: u8,
    /// Gold for a letter to everyone.
    pub letter: i64,
    /// Wars against other guilds that were won and lost.
    pub wars: [u32; 2],
    pub members: Vec<GuildMember>,
    pub lessons: Vec<GuildLesson>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GuildMember {
    pub name: String,
    pub job: i32,
    pub grow_type: u8,
    pub level: u32,
    pub rank: u8,
    pub memo: String,
    /// Where they are, if they are playing.
    pub place: Option<String>,
    /// When they were last seen, as a Unix time.
    pub seen: u64,
}

/// A skill that the whole guild has.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GuildLesson {
    pub skill: u16,
    pub name: String,
    pub explain: String,
    pub icon: (String, u32),
    pub level: u8,
    pub most: u8,
    /// What it gives now, and at the next level.
    pub gives: [Vec<f32>; 2],
    pub points: u32,
    pub gold: i64,
    /// The level of the guild that the next one takes.
    pub required: u32,
}

/// What shows of a guild beside the names of its members.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Badge {
    pub guild: String,
    pub mark: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActorCard {
    pub id: Id,
    pub name: String,
    pub look: Look,
    pub level: u32,
    pub hp_max: f32,
    pub badge: Option<Badge>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Look {
    /// `grow_type` is the sub-class, and `shine` how far the weapon is reinforced.
    Player { job: i32, grow_type: u8, worn: Vec<i32>, shine: u8 },
    /// `rank` goes from 0 for an ordinary one to 3 for a boss.
    Monster { index: i32, rank: u8 },
    /// A player character that the computer plays, on whichever side. Ranks are those of monsters.
    Fighter { job: i32, grow_type: u8, worn: Vec<i32>, rank: u8, enemy: bool, shine: u8 },
    /// Thrown, left behind or part of the room.
    Object { index: i32 },
    /// A player who looks like somebody else for a while.
    Npc { index: i32 },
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
    pub job: i32,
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
    pub standing: Standing,
    /// How many places one's safe has.
    pub safe: u16,
    /// Kinds of contracts in the order of `ContractKind::ALL`, and when they end, in Unix time.
    pub contracts: Vec<(u8, u64)>,
    /// When it ends that dungeons teach one more.
    pub learning: u64,
    /// For how long one is still weak, in milliseconds, and what it costs to be cured.
    pub weak: (f32, i64),
    /// Left for today, and in all, where days are limited.
    pub fatigue: Option<[u32; 2]>,
    pub creature: Option<Pet>,
    pub skills: Vec<(u16, u8)>,
    pub skill_points: u32,
    pub quests: Vec<QuestState>,
    /// One's craft besides fighting, 1 for the Enchanter's, and how much one has learned of it.
    pub craft: (u8, u32),
}

/// The creature one has along.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Pet {
    pub name: String,
    pub level: u8,
    /// Experience at this level's beginning, now, and at its end.
    pub exp: [u32; 3],
    pub food: u8,
    /// Until it can use its skill and its greater one again, in milliseconds. None if it has not learned it.
    pub rest: [Option<f32>; 2],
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
    /// Whether Hell Mode is open to this character, or `None` if the dungeon has none.
    pub hell: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct NxPurchase {
    pub item: i32,
    pub count: u32,
    /// Of clothing: which of the ways to buy it, and which ability, counted from 1.
    pub plan: u8,
    pub option: u8,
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
