//! Duel rooms, the tournament, how a duel stands, and the wars of guilds, as the windows want them.

use super::DfoGame;
use dfo_protocol::{ArenaStep, Badge, Cup, DuelMode, DuelRoom, DuelState, Entrant, Fate, GuildStep, RoomCard, Seat, ToServer};
use godot::prelude::*;

pub(super) fn mode_number(mode: DuelMode) -> i32 {
    DuelMode::ALL.iter().position(|m| *m == mode).map_or(0, |n| n as i32)
}

fn mode_of(number: i32) -> DuelMode {
    usize::try_from(number).ok().and_then(|n| DuelMode::ALL.get(n)).copied().unwrap_or_default()
}

fn badge(b: &Badge) -> VarDictionary {
    vdict! { "guild" => &GString::from(&b.guild), "mark" => b.mark }
}

fn war_info(war: Option<&[Badge; 2]>) -> Array<VarDictionary> {
    war.into_iter().flatten().map(badge).collect()
}

fn seat_info(s: &Seat) -> VarDictionary {
    vdict! {
        "name" => &GString::from(&s.name), "job" => s.job, "grow_type" => s.grow_type, "level" => s.level,
        "rank" => s.rank, "side" => s.side, "ready" => s.ready, "partner" => s.partner.map_or(-1, i32::from),
    }
}

/// The room one is in, or nothing.
pub(super) fn room_info(room: Option<&DuelRoom>) -> VarDictionary {
    let Some(r) = room else { return VarDictionary::new() };
    vdict! {
        "id" => r.id, "name" => &GString::from(&r.name), "mode" => mode_number(r.mode), "map" => r.map,
        "locked" => r.locked, "fighting" => r.fighting, "spar" => r.spar, "war" => &war_info(r.war.as_ref()),
        "seats" => &r.seats.iter().map(seat_info).collect::<Array<VarDictionary>>(), "you" => r.you,
        "sides" => r.mode.sides(), "alone" => r.mode.everyone_alone(),
    }
}

pub(super) fn room_card(r: &RoomCard) -> VarDictionary {
    vdict! {
        "id" => r.id, "name" => &GString::from(&r.name), "master" => &GString::from(&r.master),
        "mode" => mode_number(r.mode), "map" => r.map, "seats" => r.seats, "locked" => r.locked,
        "fighting" => r.fighting, "war" => &war_info(r.war.as_ref()),
    }
}

fn entrant_info(e: &Entrant) -> VarDictionary {
    vdict! {
        "name" => &GString::from(&e.name), "job" => e.job, "level" => e.level, "rank" => e.rank,
        "partner" => e.partner.map_or(-1, i32::from),
    }
}

pub(super) fn cup_info(c: &Cup) -> VarDictionary {
    let rounds = c.rounds.iter().map(|r| r.iter().map(|n| i32::from(*n)).collect::<PackedInt32Array>());
    vdict! {
        "entrants" => &c.entrants.iter().map(entrant_info).collect::<Array<VarDictionary>>(),
        "rounds" => &rounds.collect::<Array<PackedInt32Array>>(),
        "mine" => c.mine, "master" => c.master, "going" => c.going, "next" => c.next_ms,
    }
}

/// How a duel stands: of each fighter whether it `fights`, `waits`, is `out` or `returns`, and then after how long.
pub(super) fn state_info(s: &DuelState) -> VarDictionary {
    let fighters = s.fighters.iter().map(|f| {
        let (how, back) = match f.how {
            Fate::Fights => ("fights", 0),
            Fate::Waits => ("waits", 0),
            Fate::Out => ("out", 0),
            Fate::Returns(ms) => ("returns", ms),
        };
        vdict! {
            "id" => f.id, "name" => &GString::from(&f.name), "side" => f.side, "how" => how, "back" => back,
            "felled" => f.felled, "fell" => f.fell,
        }
    });
    vdict! { "left" => s.left_ms, "goal" => s.goal, "fighters" => &fighters.collect::<Array<VarDictionary>>() }
}

impl DfoGame {
    fn arena(&mut self, step: ArenaStep) {
        self.tell(&ToServer::Arena(step));
    }
}

#[godot_api(secondary)]
impl DfoGame {
    /// Where one can fight in a mode: number, how many fit, and its large and small picture.
    #[func]
    fn battlefields(&self, mode: i32) -> Array<VarDictionary> {
        let Some(assets) = &self.assets else { return Array::new() };
        let fits = |a: &&dfo_data::Arena| a.deathmatch == mode_of(mode).returns();
        let one = |a: &dfo_data::Arena| {
            vdict! {
                "map" => a.number, "least" => a.players[0] as i32, "most" => a.players[1] as i32,
                "large" => a.pictures[0], "small" => a.pictures[1],
            }
        };
        assets.duels.arenas.iter().filter(fits).map(one).collect()
    }

    /// Whom the computer plays for practice: name, class, level and picture.
    #[func]
    fn sparring_partners(&self) -> Array<VarDictionary> {
        let Some(assets) = &self.assets else { return Array::new() };
        let one = |(picture, index): &(u32, i32)| {
            let (name, job, grow_type, level) = assets.fighter(*index).unwrap_or_default();
            vdict! {
                "picture" => *picture, "name" => &GString::from(&name), "job" => job, "grow_type" => grow_type,
                "level" => level,
            }
        };
        assets.duels.partners.iter().map(one).collect()
    }

    #[func]
    fn look_at_arenas(&mut self) {
        self.arena(ArenaStep::Look);
    }

    #[func]
    fn open_room(&mut self, name: GString, mode: i32, password: GString) {
        self.arena(ArenaStep::Open { name: name.to_string(), mode: mode_of(mode), password: password.to_string() });
    }

    #[func]
    fn join_room(&mut self, room: u32, password: GString) {
        self.arena(ArenaStep::Join { room, password: password.to_string() });
    }

    #[func]
    fn leave_room(&mut self) {
        self.arena(ArenaStep::Leave);
    }

    #[func]
    fn set_room_mode(&mut self, mode: i32) {
        self.arena(ArenaStep::Mode { mode: mode_of(mode) });
    }

    #[func]
    fn set_room_map(&mut self, map: i32) {
        self.arena(ArenaStep::Map { map });
    }

    #[func]
    fn take_side(&mut self, seat: u8, side: u8) {
        self.arena(ArenaStep::Side { seat, side });
    }

    #[func]
    fn set_ready(&mut self, ready: bool) {
        self.arena(ArenaStep::Ready { ready });
    }

    #[func]
    fn invite_to_room(&mut self, name: GString) {
        self.arena(ArenaStep::Invite { name: name.to_string() });
    }

    #[func]
    fn take_partner(&mut self, which: u8, side: u8) {
        self.arena(ArenaStep::Partner { which, side });
    }

    #[func]
    fn set_sparring(&mut self, fight: bool) {
        self.arena(ArenaStep::Spar { fight });
    }

    #[func]
    fn dismiss(&mut self, seat: u8) {
        self.arena(ArenaStep::Dismiss { seat });
    }

    #[func]
    fn start_room(&mut self) {
        self.arena(ArenaStep::Start);
    }

    #[func]
    fn say_in_room(&mut self, text: GString) {
        self.arena(ArenaStep::Say { text: text.to_string() });
    }

    #[func]
    fn enter_cup(&mut self, take_part: bool) {
        self.arena(if take_part { ArenaStep::EnterCup } else { ArenaStep::LeaveCup });
    }

    #[func]
    fn start_cup(&mut self) {
        self.arena(ArenaStep::StartCup);
    }

    #[func]
    fn declare_war(&mut self, guild: GString) {
        self.tell(&ToServer::Guild(GuildStep::War { guild: guild.to_string() }));
    }

    #[func]
    fn answer_war(&mut self, accept: bool) {
        self.tell(&ToServer::Guild(GuildStep::AnswerWar { accept }));
    }
}
