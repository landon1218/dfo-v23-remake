//! Parties and multiplayer presence: forming parties, inviting players, party chat,
//! online player/party listing, and live party HUD vitals syncing.

use super::{Conn, Game, Where};
use anyhow::{Context, Result, bail, ensure};
use dfo_protocol::{FriendInfo, OnlinePlayer, PartyInfo, PartyMember, PartySummary, ToClient};
use dfo_sim::{Id, State};
use std::collections::BTreeSet;

pub(super) const MAX_PARTY: usize = 4;

pub(super) struct Party {
    pub id: u32,
    pub title: String,
    pub leader: Conn,
    pub members: Vec<Conn>,
    pub invites: BTreeSet<Conn>,
}

impl Game {
    pub(super) fn party_in_dungeon(&self, party_id: u32) -> bool {
        let Some(party) = self.parties.get(&party_id) else { return false };
        party.members.iter().any(|c| {
            self.sessions
                .get(c)
                .and_then(|s| s.play.as_ref())
                .is_some_and(|p| matches!(p.at, Where::Run(..)))
        })
    }

    fn party_info(&self, party_id: u32) -> Option<PartyInfo> {
        let party = self.parties.get(&party_id)?;
        let leader = self.sessions.get(&party.leader).and_then(|s| s.play.as_ref()).map_or(0, |p| p.me);
        let mut members = Vec::with_capacity(party.members.len());
        for &conn in &party.members {
            let Some(play) = self.sessions.get(&conn).and_then(|s| s.play.as_ref()) else { continue };
            let actor = self.scenes.get(&play.at).and_then(|s| s.room.actors.get(&play.me));
            let (hp, hp_max, mp, mp_max, dead) = match actor {
                Some(a) => (a.hp.max(0.0), a.body.stats.hp_max, a.mp.max(0.0), a.body.stats.mp_max, a.state == State::Dead),
                None => (0.0, 1.0, 0.0, 1.0, false),
            };
            members.push(PartyMember {
                id: play.me,
                name: play.save.name.clone(),
                job: play.save.job,
                grow_type: play.save.grow_type,
                level: play.level,
                hp,
                hp_max,
                mp,
                mp_max,
                dead,
            });
        }
        Some(PartyInfo { id: party.id, title: party.title.clone(), leader, members })
    }

    pub(super) fn broadcast_party(&self, party_id: u32) {
        let Some(info) = self.party_info(party_id) else { return };
        let Some(party) = self.parties.get(&party_id) else { return };
        let msg = ToClient::PartyState(Some(info));
        for &conn in &party.members {
            self.send(conn, &msg);
        }
    }

    pub(super) fn sync_parties(&self) {
        let ids: Vec<u32> = self.parties.keys().copied().collect();
        for id in ids {
            self.broadcast_party(id);
        }
    }

    pub(super) fn place_name(&self, at: Where) -> (String, bool) {
        match at {
            Where::Town(town, _) => (
                self.towns.get(&town).map(|t| t.name.clone()).unwrap_or_else(|| format!("Town {town}")),
                false,
            ),
            Where::Run(run, _) => (
                self.runs.get(&run).map(|r| r.dungeon.name.clone()).unwrap_or_else(|| "Dungeon".into()),
                true,
            ),
        }
    }

    pub(super) fn list_players(&self, conn: Conn) -> Result<()> {
        let mut players = Vec::new();
        for session in self.sessions.values() {
            let Some(play) = session.play.as_ref() else { continue };
            let (place, in_dungeon) = self.place_name(play.at);
            players.push(OnlinePlayer {
                id: play.me,
                name: play.save.name.clone(),
                job: play.save.job,
                grow_type: play.save.grow_type,
                level: play.level,
                party: play.party,
                place,
                in_dungeon,
            });
        }
        players.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        let mut parties = Vec::new();
        for party in self.parties.values() {
            let leader = self
                .sessions
                .get(&party.leader)
                .and_then(|s| s.play.as_ref())
                .map(|p| p.save.name.clone())
                .unwrap_or_default();
            parties.push(PartySummary {
                id: party.id,
                title: party.title.clone(),
                leader,
                members: party.members.len() as u8,
                max_members: MAX_PARTY as u8,
                in_dungeon: self.party_in_dungeon(party.id),
            });
        }
        self.send(conn, &ToClient::OnlinePlayers { players, parties });
        Ok(())
    }

    pub(super) fn create_party(&mut self, conn: Conn, title: String) -> Result<()> {
        let play = self.playing(conn)?;
        ensure!(play.party.is_none(), "You are already in a party.");
        ensure!(matches!(play.at, Where::Town(..)), "Create a party in town.");
        let name = play.save.name.clone();
        let clean: String = title.trim().chars().filter(|c| !c.is_control()).take(32).collect();
        let title = if clean.is_empty() { format!("{name}'s Party") } else { clean };
        let id = self.fresh_id();
        self.parties.insert(id, Party { id, title: title.clone(), leader: conn, members: vec![conn], invites: BTreeSet::new() });
        if let Ok(play) = self.playing_mut(conn) {
            play.party = Some(id);
        }
        self.notice(conn, format!("Created party \"{title}\"."));
        self.broadcast_party(id);
        Ok(())
    }

    pub(super) fn join_party(&mut self, conn: Conn, party_id: u32) -> Result<()> {
        let play = self.playing(conn)?;
        ensure!(play.party.is_none(), "Leave your current party first.");
        ensure!(matches!(play.at, Where::Town(..)), "You can only join a party in town.");
        let name = play.save.name.clone();
        ensure!(!self.party_in_dungeon(party_id), "That party is currently inside a dungeon.");
        let party = self.parties.get_mut(&party_id).context("That party no longer exists.")?;
        ensure!(party.members.len() < MAX_PARTY, "That party is full.");
        party.invites.remove(&conn);
        party.members.push(conn);
        let title = party.title.clone();
        let recipients = party.members.clone();
        if let Ok(play) = self.playing_mut(conn) {
            play.party = Some(party_id);
        }
        for c in recipients {
            self.notice(c, if c == conn { format!("Joined party \"{title}\".") } else { format!("{name} joined the party.") });
        }
        self.broadcast_party(party_id);
        Ok(())
    }

    pub(super) fn invite_party(&mut self, conn: Conn, target: String) -> Result<()> {
        let target_clean = target.trim();
        ensure!(!target_clean.is_empty(), "Enter a player name to invite.");
        if self.playing(conn)?.party.is_none() {
            self.create_party(conn, String::new())?;
        }
        let play = self.playing(conn)?;
        let party_id = play.party.context("You are not in a party.")?;
        let from_name = play.save.name.clone();
        ensure!(!self.party_in_dungeon(party_id), "Finish the dungeon before inviting players.");
        let (is_leader, full, title) = {
            let p = self.parties.get(&party_id).context("Party not found.")?;
            (p.leader == conn, p.members.len() >= MAX_PARTY, p.title.clone())
        };
        ensure!(is_leader, "Only the party leader can invite players.");
        ensure!(!full, "Your party is full (4/4).");
        let found = self
            .sessions
            .iter()
            .find(|(_, s)| s.play.as_ref().is_some_and(|p| p.save.name.eq_ignore_ascii_case(target_clean)))
            .map(|(c, s)| (*c, s.play.as_ref().unwrap().save.name.clone(), s.play.as_ref().unwrap().party, s.play.as_ref().unwrap().at));
        let Some((other_conn, other_name, other_party, other_at)) = found else {
            bail!("{target_clean} is not online.");
        };
        ensure!(other_conn != conn, "You cannot invite yourself.");
        let blocked_by_target = self
            .sessions
            .get(&other_conn)
            .and_then(|s| s.play.as_ref())
            .is_some_and(|p| p.save.blocked.iter().any(|b| b.eq_ignore_ascii_case(&from_name)));
        ensure!(!blocked_by_target, "{other_name} is not accepting invitations from you.");
        ensure!(other_party.is_none(), "{other_name} is already in a party.");
        ensure!(matches!(other_at, Where::Town(..)), "{other_name} is currently in a dungeon.");
        if let Some(p) = self.parties.get_mut(&party_id) {
            p.invites.insert(other_conn);
        }
        self.send(other_conn, &ToClient::PartyInvite { party: party_id, from: from_name, title });
        self.notice(conn, format!("Invited {other_name} to the party."));
        Ok(())
    }

    pub(super) fn respond_invite(&mut self, conn: Conn, party_id: u32, accept: bool) -> Result<()> {
        let name = self.playing(conn)?.save.name.clone();
        let leader = {
            let party = self.parties.get_mut(&party_id).context("That party invitation expired.")?;
            ensure!(party.invites.remove(&conn), "That invitation is no longer valid.");
            party.leader
        };
        if !accept {
            self.notice(leader, format!("{name} declined the party invite."));
            return Ok(());
        }
        self.join_party(conn, party_id)
    }

    pub(super) fn leave_party(&mut self, conn: Conn) -> Result<()> {
        ensure!(self.playing(conn)?.party.is_some(), "You are not in a party.");
        self.leave_party_quiet(conn);
        Ok(())
    }

    pub(super) fn leave_party_quiet(&mut self, conn: Conn) {
        let Some(play) = self.sessions.get_mut(&conn).and_then(|s| s.play.as_mut()) else { return };
        let Some(party_id) = play.party.take() else { return };
        let name = play.save.name.clone();
        self.send(conn, &ToClient::PartyState(None));
        let Some(party) = self.parties.get_mut(&party_id) else { return };
        party.members.retain(|&c| c != conn);
        party.invites.remove(&conn);
        if party.members.is_empty() {
            self.parties.remove(&party_id);
            return;
        }
        let mut promoted = None;
        if party.leader == conn {
            party.leader = party.members[0];
            promoted = self.sessions.get(&party.leader).and_then(|s| s.play.as_ref()).map(|p| p.save.name.clone());
        }
        let recipients = party.members.clone();
        for c in recipients {
            self.notice(c, format!("{name} left the party."));
            if let Some(ref new_leader) = promoted {
                self.notice(c, format!("{new_leader} is now the party leader."));
            }
        }
        self.broadcast_party(party_id);
    }

    pub(super) fn kick_party(&mut self, conn: Conn, member_id: Id) -> Result<()> {
        let party_id = self.playing(conn)?.party.context("You are not in a party.")?;
        let party = self.parties.get(&party_id).context("Party not found.")?;
        ensure!(party.leader == conn, "Only the party leader can kick members.");
        let target_conn = party
            .members
            .iter()
            .copied()
            .find(|c| self.sessions.get(c).and_then(|s| s.play.as_ref()).is_some_and(|p| p.me == member_id))
            .context("That player is not in your party.")?;
        ensure!(target_conn != conn, "Use Leave Party to leave your own party.");
        self.notice(target_conn, "You were removed from the party.".into());
        self.leave_party_quiet(target_conn);
        Ok(())
    }

    pub(super) fn say_party(&self, conn: Conn, text: String) -> Result<()> {
        let clean: String = text.trim().chars().filter(|c| !c.is_control()).take(200).collect();
        if clean.is_empty() {
            return Ok(());
        }
        let play = self.playing(conn)?;
        let party_id = play.party.context("You are not in a party.")?;
        let from = play.save.name.clone();
        let Some(party) = self.parties.get(&party_id) else { return Ok(()) };
        let msg = ToClient::PartySaid { from, text: self.rules.manners.clean(&clean) };
        for &c in &party.members {
            self.send(c, &msg);
        }
        Ok(())
    }

    // ---- friends & block list ----

    pub(super) fn send_friends(&self, conn: Conn) {
        let Ok(play) = self.playing(conn) else { return };
        let mut friends = Vec::with_capacity(play.save.friends.len());
        for fname in &play.save.friends {
            let online_play = self
                .sessions
                .values()
                .filter_map(|s| s.play.as_ref())
                .find(|p| p.save.name.eq_ignore_ascii_case(fname));
            if let Some(op) = online_play {
                let (place, in_dungeon) = self.place_name(op.at);
                friends.push(FriendInfo {
                    name: op.save.name.clone(),
                    online: true,
                    job: op.save.job,
                    grow_type: op.save.grow_type,
                    level: op.level,
                    place,
                    in_dungeon,
                });
            } else {
                friends.push(FriendInfo {
                    name: fname.clone(),
                    online: false,
                    job: -1,
                    grow_type: 0,
                    level: 0,
                    place: "Offline".into(),
                    in_dungeon: false,
                });
            }
        }
        friends.sort_by(|a, b| b.online.cmp(&a.online).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
        let mut blocked = play.save.blocked.clone();
        blocked.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()));
        self.send(conn, &ToClient::Friends { friends, blocked });
    }

    pub(super) fn list_friends(&self, conn: Conn) -> Result<()> {
        let _ = self.playing(conn)?;
        self.send_friends(conn);
        Ok(())
    }

    pub(super) fn add_friend(&mut self, conn: Conn, name: String) -> Result<()> {
        let clean: String = name.trim().chars().filter(|c| !c.is_control()).take(16).collect();
        ensure!(clean.chars().count() >= 2, "Enter a character name to add.");
        let my_name = self.playing(conn)?.save.name.clone();
        ensure!(!my_name.eq_ignore_ascii_case(&clean), "You cannot add yourself as a friend.");
        let canonical = self
            .sessions
            .values()
            .filter_map(|s| s.play.as_ref())
            .find(|p| p.save.name.eq_ignore_ascii_case(&clean))
            .map(|p| p.save.name.clone())
            .unwrap_or(clean);
        let play = self.playing_mut(conn)?;
        ensure!(play.save.friends.len() < 50, "Your friend list is full (50/50).");
        ensure!(
            !play.save.friends.iter().any(|f| f.eq_ignore_ascii_case(&canonical)),
            "{canonical} is already on your friend list."
        );
        play.save.blocked.retain(|b| !b.eq_ignore_ascii_case(&canonical));
        play.save.friends.push(canonical.clone());
        if let Ok(p) = self.playing(conn) {
            self.store(p);
        }
        self.notice(conn, format!("Added {canonical} to your friend list."));
        self.send_friends(conn);
        Ok(())
    }

    pub(super) fn remove_friend(&mut self, conn: Conn, name: String) -> Result<()> {
        let clean = name.trim();
        let play = self.playing_mut(conn)?;
        let before = play.save.friends.len();
        play.save.friends.retain(|f| !f.eq_ignore_ascii_case(clean));
        ensure!(play.save.friends.len() < before, "{clean} is not on your friend list.");
        if let Ok(p) = self.playing(conn) {
            self.store(p);
        }
        self.notice(conn, format!("Removed {clean} from your friend list."));
        self.send_friends(conn);
        Ok(())
    }

    pub(super) fn block_player(&mut self, conn: Conn, name: String) -> Result<()> {
        let clean: String = name.trim().chars().filter(|c| !c.is_control()).take(16).collect();
        ensure!(clean.chars().count() >= 2, "Enter a character name to block.");
        let my_name = self.playing(conn)?.save.name.clone();
        ensure!(!my_name.eq_ignore_ascii_case(&clean), "You cannot block yourself.");
        let play = self.playing_mut(conn)?;
        ensure!(play.save.blocked.len() < 50, "Your block list is full (50/50).");
        ensure!(
            !play.save.blocked.iter().any(|b| b.eq_ignore_ascii_case(&clean)),
            "{clean} is already blocked."
        );
        play.save.friends.retain(|f| !f.eq_ignore_ascii_case(&clean));
        play.save.blocked.push(clean.clone());
        if let Ok(p) = self.playing(conn) {
            self.store(p);
        }
        self.notice(conn, format!("Blocked {clean}."));
        self.send_friends(conn);
        Ok(())
    }

    pub(super) fn unblock_player(&mut self, conn: Conn, name: String) -> Result<()> {
        let clean = name.trim();
        let play = self.playing_mut(conn)?;
        let before = play.save.blocked.len();
        play.save.blocked.retain(|b| !b.eq_ignore_ascii_case(clean));
        ensure!(play.save.blocked.len() < before, "{clean} is not blocked.");
        if let Ok(p) = self.playing(conn) {
            self.store(p);
        }
        self.notice(conn, format!("Unblocked {clean}."));
        self.send_friends(conn);
        Ok(())
    }
}
