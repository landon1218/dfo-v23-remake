//! Guilds: founding them and who belongs to them, what they earn together, and what they learn for it.
//! Prices, levels and skills are the original's. Its server kept the rest to itself, so ranks and their rights,
//! how many fit in and how points are handed out are ours.

use super::{services::now, *};
use crate::db::Post;
use anyhow::ensure;
use dfo_data::GuildRules;
use dfo_protocol::{Badge, DuelMode, Guild, GuildLesson, GuildMember, GuildStep};
use serde::{Deserialize, Serialize};

/// Six, as there are six medals in `interface/guild_rank.img`. Its texts only tell of recruits.
const MASTER: u8 = 0;
const VICE: u8 = 1;
const OFFICER: u8 = 2;
const RECRUIT: u8 = 5;
/// Pictures in `interface/guild/usa_guildmark.img`, the first of which is none.
const MARKS: u8 = 101;
/// How many fit into a guild at first, and how many more with each level.
const MEMBERS: [usize; 2] = [20, 10];
/// The part of the experience a guild needs for its next level that a war won brings.
const SPOILS: i64 = 20;
const NEEDS_BUCKEN: &str = "You need to talk to somebody who looks after guilds.";

/// A guild as it is kept.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Fellowship {
    pub name: String,
    pub mark: u8,
    pub level: u32,
    pub exp: i64,
    pub notice: String,
    pub skills: BTreeMap<u16, u8>,
    pub members: Vec<Fellow>,
    /// Wars against other guilds that were won and lost.
    #[serde(default)]
    pub wars: [u32; 2],
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Fellow {
    pub character: i64,
    pub name: String,
    pub job: i32,
    pub grow_type: u8,
    pub level: u32,
    pub rank: u8,
    pub memo: String,
    /// When they were last about, as a Unix time.
    pub seen: u64,
}

impl Fellowship {
    fn fits(&self) -> usize {
        MEMBERS[0] + MEMBERS[1] * (self.level.max(1) as usize - 1)
    }

    /// What is left of the points: one for each level, which is just enough for both skills in the end.
    fn points(&self, rules: &GuildRules) -> u32 {
        let paid = |(skill, level): (&u16, &u8)| {
            rules.skills.iter().find(|s| s.index == *skill).map_or(0, |s| s.points * u32::from(*level))
        };
        self.level.saturating_sub(self.skills.iter().map(paid).sum())
    }

    fn fellow(&self, character: i64) -> Option<&Fellow> {
        self.members.iter().find(|m| m.character == character)
    }
}

fn clean(text: &str, most: usize) -> String {
    text.trim().chars().filter(|c| !c.is_control()).take(most).collect()
}

impl Game {
    /// The guild of a character and their rank in it.
    fn guild_of(&self, character: i64) -> Option<(i64, u8)> {
        self.guilds.iter().find_map(|(id, g)| Some((*id, g.fellow(character)?.rank)))
    }

    pub(super) fn my_guild(&self, conn: Conn) -> Result<(i64, u8)> {
        self.guild_of(self.playing(conn)?.character).context("You are not in a guild.")
    }

    fn guild_mut(&mut self, id: i64) -> Result<&mut Fellowship> {
        self.guilds.get_mut(&id).context("That guild is no more.")
    }

    /// What shows beside the name of a member.
    pub(super) fn badge(&self, character: i64) -> Option<Badge> {
        let guild = &self.guilds[&self.guild_of(character)?.0];
        Some(Badge { guild: guild.name.clone(), mark: guild.mark })
    }

    /// The members of a guild who are playing.
    fn fellows(&self, id: i64) -> Vec<Conn> {
        let Some(guild) = self.guilds.get(&id) else { return Vec::new() };
        let member = |s: &Session| s.play.as_ref().is_some_and(|p| guild.fellow(p.character).is_some());
        self.sessions.iter().filter(|(_, s)| member(s)).map(|(conn, _)| *conn).collect()
    }

    fn keep_guild(&self, id: i64) -> Result<()> {
        self.guilds.get(&id).map_or(Ok(()), |g| self.db.store_guild(id, g))
    }

    fn guild_card(&self, id: i64, conn: Conn) -> Option<Guild> {
        let guild = self.guilds.get(&id)?;
        let me = self.playing(conn).ok()?.character;
        let playing = |character: i64| {
            self.sessions.values().filter_map(|s| s.play.as_ref()).find(|p| p.character == character)
        };
        let member = |m: &Fellow| {
            let play = playing(m.character);
            GuildMember {
                name: m.name.clone(),
                job: play.map_or(m.job, |p| p.save.job),
                grow_type: play.map_or(m.grow_type, |p| p.save.grow_type),
                level: play.map_or(m.level, |p| p.level),
                rank: m.rank,
                memo: m.memo.clone(),
                place: play.map(|p| self.place_name(p.at).0),
                seen: m.seen,
            }
        };
        let next = self.guild_rules.next(guild.level);
        let lesson = |s: &dfo_data::GuildSkill| {
            let level = guild.skills.get(&s.index).copied().unwrap_or(0);
            let worth = |level: u8| s.worth(level).iter().map(|n| *n as f32).collect();
            GuildLesson {
                skill: s.index,
                name: s.name.clone(),
                explain: s.explain.clone(),
                icon: s.icon.clone(),
                level,
                most: s.max_level,
                gives: [worth(level), worth(level + 1)],
                points: s.points,
                gold: s.gold,
                required: s.required(level + 1),
            }
        };
        Some(Guild {
            name: guild.name.clone(),
            mark: guild.mark,
            level: guild.level,
            exp: guild.exp,
            need: next.map_or(0, |n| n.0),
            price: next.map_or(0, |n| n.1),
            points: guild.points(&self.guild_rules),
            fits: guild.fits() as u32,
            notice: guild.notice.clone(),
            rank: guild.fellow(me)?.rank,
            letter: self.guild_rules.letter,
            wars: guild.wars,
            members: guild.members.iter().map(member).collect(),
            lessons: self.guild_rules.skills.iter().map(lesson).collect(),
        })
    }

    pub(super) fn send_guild(&self, conn: Conn) {
        let id = self.my_guild(conn).ok().map(|g| g.0);
        self.send(conn, &ToClient::Guild(id.and_then(|id| self.guild_card(id, conn))));
    }

    /// Keep what has changed, and show it to everyone in it.
    fn guild_changed(&self, id: i64) -> Result<()> {
        self.keep_guild(id)?;
        self.fellows(id).into_iter().for_each(|conn| self.send_guild(conn));
        Ok(())
    }

    fn tell_guild(&self, id: i64, text: &str) {
        self.fellows(id).into_iter().for_each(|conn| self.notice(conn, text.to_owned()));
    }

    /// Someone came in or went: what the guild knows of them.
    pub(super) fn guild_sees(&mut self, conn: Conn, comes: bool) {
        let Ok(play) = self.playing(conn) else { return };
        let (character, job, grow_type, level) = (play.character, play.save.job, play.save.grow_type, play.level);
        let name = play.save.name.clone();
        let Some((id, _)) = self.guild_of(character) else { return };
        if let Some(m) = self.guilds.get_mut(&id).and_then(|g| g.members.iter_mut().find(|m| m.character == character)) {
            (m.job, m.grow_type, m.level, m.seen) = (job, grow_type, level, now());
        }
        if let Err(e) = self.keep_guild(id) {
            eprintln!("could not save a guild: {e:#}");
        }
        for other in self.fellows(id).into_iter().filter(|c| *c != conn) {
            self.notice(other, format!("{name} of your guild has {}.", if comes { "come online" } else { "left" }));
        }
    }

    /// Whoever leaves the game is gone from the lists of the others.
    pub(super) fn guild_misses(&self, character: i64) {
        if let Some((id, _)) = self.guild_of(character) {
            self.fellows(id).into_iter().for_each(|conn| self.send_guild(conn));
        }
    }

    pub(super) fn guild(&mut self, conn: Conn, step: GuildStep) -> Result<()> {
        match step {
            GuildStep::Look => self.send_guild(conn),
            GuildStep::Found { name, mark } => self.found_guild(conn, &name, mark)?,
            GuildStep::Invite { name } => self.invite_to_guild(conn, &name)?,
            GuildStep::Answer { accept } => self.answer_guild(conn, accept)?,
            GuildStep::Leave => {
                let ((id, rank), character) = (self.my_guild(conn)?, self.playing(conn)?.character);
                ensure!(rank != MASTER || self.guilds[&id].members.len() == 1, "Make somebody else the Guild Master first.");
                self.part(id, character)?;
            }
            GuildStep::Expel { name } => {
                let (id, rank) = self.my_guild(conn)?;
                let them = self.other_fellow(id, &name)?;
                ensure!(rank <= VICE && them.rank > rank, "You cannot expel {}.", them.name);
                self.tell_guild(id, &format!("{} was expelled from the guild.", them.name));
                self.part(id, them.character)?;
            }
            GuildStep::Rank { name, rank: to } => self.rank_fellow(conn, &name, to)?,
            GuildStep::Memo { text } => {
                let ((id, _), character) = (self.my_guild(conn)?, self.playing(conn)?.character);
                if let Some(m) = self.guild_mut(id)?.members.iter_mut().find(|m| m.character == character) {
                    m.memo = clean(&text, 30);
                }
                self.guild_changed(id)?;
            }
            GuildStep::Notice { text } => {
                let (id, rank) = self.my_guild(conn)?;
                ensure!(rank <= VICE, "Only the Guild Master and Vice Masters can do that.");
                self.guild_mut(id)?.notice = clean(&text, 80);
                self.guild_changed(id)?;
            }
            GuildStep::Mark { mark } => {
                let id = self.lead(conn)?;
                ensure!(mark < MARKS, "There is no such mark.");
                self.guild_mut(id)?.mark = mark;
                self.guild_changed(id)?;
                self.show_badges(self.fellows(id));
            }
            GuildStep::Grow => self.grow_guild(conn)?,
            GuildStep::Learn { skill } => self.teach_guild(conn, skill)?,
            GuildStep::Disband => {
                let id = self.lead(conn)?;
                self.served(conn, "guild", NEEDS_BUCKEN)?;
                self.tell_guild(id, "Your guild has been disbanded.");
                self.end_guild(id)?;
            }
            GuildStep::Say { text } => {
                let (id, _) = self.my_guild(conn)?;
                let (from, text) = (self.playing(conn)?.save.name.clone(), clean(&text, 200));
                if !text.is_empty() {
                    let said = ToClient::GuildSaid { from, text: self.rules.manners.clean(&text) };
                    self.fellows(id).into_iter().for_each(|c| self.send(c, &said));
                }
            }
            GuildStep::Write { text } => self.write_to_guild(conn, &text)?,
            GuildStep::War { guild } => self.declare_war(conn, &guild)?,
            GuildStep::AnswerWar { accept } => self.answer_war(conn, accept)?,
        }
        Ok(())
    }

    /// One's guild, if one is its master.
    fn lead(&self, conn: Conn) -> Result<i64> {
        let (id, rank) = self.my_guild(conn)?;
        ensure!(rank == MASTER, "Only the Guild Master can do that.");
        Ok(id)
    }

    fn other_fellow(&self, id: i64, name: &str) -> Result<Fellow> {
        let guild = self.guilds.get(&id).context("That guild is no more.")?;
        let them = guild.members.iter().find(|m| m.name.eq_ignore_ascii_case(name.trim()));
        them.cloned().with_context(|| format!("{name} is not in your guild."))
    }

    fn found_guild(&mut self, conn: Conn, name: &str, mark: u8) -> Result<()> {
        self.served(conn, "guild", NEEDS_BUCKEN)?;
        let (name, price) = (name.trim(), self.guild_rules.price);
        ensure!(self.my_guild(conn).is_err(), "You are already in a guild.");
        ensure!(mark < MARKS, "There is no such mark.");
        self.proper(name)?;
        let play = self.playing(conn)?;
        ensure!(play.save.gold >= price, "You need {price} Gold to create a guild.");
        let founder = self.new_fellow(conn, MASTER)?;
        let guild = Fellowship {
            name: name.to_owned(),
            mark,
            level: 1,
            exp: 0,
            notice: String::new(),
            skills: BTreeMap::new(),
            members: vec![founder],
            wars: [0; 2],
        };
        let id = self.db.found_guild(&guild)?;
        self.guilds.insert(id, guild);
        self.spend(conn, price)?;
        self.notice(conn, format!("The guild {name} has been created."));
        self.guild_changed(id)?;
        self.show_badges(vec![conn]);
        Ok(())
    }

    fn new_fellow(&self, conn: Conn, rank: u8) -> Result<Fellow> {
        let p = self.playing(conn)?;
        let (name, memo) = (p.save.name.clone(), String::new());
        let (job, grow_type) = (p.save.job, p.save.grow_type);
        Ok(Fellow { character: p.character, name, job, grow_type, level: p.level, rank, memo, seen: now() })
    }

    /// Pay out of one's own purse, and keep it at once.
    fn spend(&mut self, conn: Conn, gold: i64) -> Result<()> {
        self.playing_mut(conn)?.save.gold -= gold;
        self.store(self.playing(conn)?);
        self.send_sheet(conn);
        Ok(())
    }

    /// Members have become others, or no longer are any.
    fn show_badges(&mut self, conns: Vec<Conn>) {
        for conn in conns {
            if let Err(e) = self.refresh(conn, false) {
                eprintln!("guild: {e:#}");
            }
        }
    }

    fn invite_to_guild(&mut self, conn: Conn, name: &str) -> Result<()> {
        let (id, rank) = self.my_guild(conn)?;
        ensure!(rank <= OFFICER, "Recruits and ordinary members cannot invite anybody.");
        let other = self.find_player(name).with_context(|| format!("{name} is not online."))?;
        let (from, guild) = (self.playing(conn)?.save.name.clone(), &self.guilds[&id]);
        ensure!(guild.members.len() < guild.fits(), "Your guild is full.");
        let them = self.playing(other)?;
        let theirs = them.save.name.clone();
        ensure!(self.guild_of(them.character).is_none(), "{theirs} is already in a guild.");
        let blocked = them.save.blocked.iter().any(|b| b.eq_ignore_ascii_case(&from));
        ensure!(!blocked, "{theirs} is not accepting invitations from you.");
        let asks = ToClient::GuildInvite { from, guild: guild.name.clone() };
        self.playing_mut(other)?.guild_invite = Some(id);
        self.send(other, &asks);
        self.notice(conn, format!("Invited {theirs} to the guild."));
        Ok(())
    }

    fn answer_guild(&mut self, conn: Conn, accept: bool) -> Result<()> {
        let id = self.playing_mut(conn)?.guild_invite.take().context("Nobody invited you.")?;
        if !accept {
            return Ok(());
        }
        ensure!(self.my_guild(conn).is_err(), "You are already in a guild.");
        let fellow = self.new_fellow(conn, RECRUIT)?;
        let name = fellow.name.clone();
        let guild = self.guild_mut(id)?;
        ensure!(guild.members.len() < guild.fits(), "That guild is full.");
        guild.members.push(fellow);
        self.tell_guild(id, &format!("{name} has joined the guild."));
        self.guild_changed(id)?;
        self.show_badges(vec![conn]);
        Ok(())
    }

    /// Take somebody out of a guild. The last one takes it along.
    fn part(&mut self, id: i64, character: i64) -> Result<()> {
        let guild = self.guild_mut(id)?;
        guild.members.retain(|m| m.character != character);
        if guild.members.is_empty() {
            self.end_guild(id)?;
        } else {
            // Without a master, whoever is next takes over.
            if !guild.members.iter().any(|m| m.rank == MASTER)
                && let Some(next) = guild.members.iter_mut().min_by_key(|m| (m.rank, std::cmp::Reverse(m.level)))
            {
                next.rank = MASTER;
            }
            self.guild_changed(id)?;
        }
        let gone = self.sessions.iter().find(|(_, s)| s.play.as_ref().is_some_and(|p| p.character == character));
        if let Some(conn) = gone.map(|(conn, _)| *conn) {
            self.send(conn, &ToClient::Guild(None));
            self.notice(conn, "You are no longer in a guild.".into());
            self.show_badges(vec![conn]);
        }
        Ok(())
    }

    /// A character is gone for good.
    pub(super) fn guild_forgets(&mut self, character: i64) -> Result<()> {
        self.guild_of(character).map_or(Ok(()), |(id, _)| self.part(id, character))
    }

    fn end_guild(&mut self, id: i64) -> Result<()> {
        let fellows = self.fellows(id);
        self.db.end_guild(id)?;
        self.guilds.remove(&id);
        fellows.iter().for_each(|conn| self.send(*conn, &ToClient::Guild(None)));
        self.show_badges(fellows);
        Ok(())
    }

    fn rank_fellow(&mut self, conn: Conn, name: &str, to: u8) -> Result<()> {
        let ((id, mine), me) = (self.my_guild(conn)?, self.playing(conn)?.character);
        let them = self.other_fellow(id, name)?;
        ensure!(them.character != me && mine <= VICE && them.rank > mine, "You cannot change the rank of {}.", them.name);
        ensure!(to <= RECRUIT && (to > mine || mine == MASTER), "You cannot give anybody that rank.");
        for m in &mut self.guild_mut(id)?.members {
            if m.character == them.character {
                m.rank = to;
            } else if m.character == me && to == MASTER {
                // There is but one of them.
                m.rank = VICE;
            }
        }
        self.guild_changed(id)?;
        // Recruits have nothing of what the guild has learned.
        let both: Vec<Conn> = self.find_player(&them.name).into_iter().chain([conn]).collect();
        self.show_badges(both);
        Ok(())
    }

    fn grow_guild(&mut self, conn: Conn) -> Result<()> {
        let id = self.lead(conn)?;
        self.served(conn, "guild", NEEDS_BUCKEN)?;
        let guild = &self.guilds[&id];
        let (need, price) = self.guild_rules.next(guild.level).context("Your guild has reached the highest level.")?;
        ensure!(guild.exp >= need, "Your guild does not have enough experience yet.");
        ensure!(self.playing(conn)?.save.gold >= price, "You need {price} Gold for that.");
        self.spend(conn, price)?;
        let guild = self.guild_mut(id)?;
        (guild.level, guild.exp) = (guild.level + 1, 0);
        let text = format!("Your guild has reached level {}!", guild.level);
        self.tell_guild(id, &text);
        self.guild_changed(id)
    }

    fn teach_guild(&mut self, conn: Conn, skill: u16) -> Result<()> {
        let id = self.lead(conn)?;
        self.served(conn, "guild", NEEDS_BUCKEN)?;
        let guild = &self.guilds[&id];
        let lesson = self.guild_rules.skills.iter().find(|s| s.index == skill).context("There is no such skill.")?;
        let level = guild.skills.get(&skill).copied().unwrap_or(0) + 1;
        ensure!(level <= lesson.max_level, "Your guild knows all there is to know of it.");
        let (required, gold) = (lesson.required(level), lesson.gold);
        ensure!(guild.level >= required, "Your guild needs to be level {required} for that.");
        ensure!(guild.points(&self.guild_rules) >= lesson.points, "Your guild does not have enough GSP.");
        ensure!(self.playing(conn)?.save.gold >= gold, "You need {gold} Gold for that.");
        let text = format!("Your guild has learned {} Lv.{level}!", lesson.name);
        self.spend(conn, gold)?;
        self.guild_mut(id)?.skills.insert(skill, level);
        self.tell_guild(id, &text);
        self.guild_changed(id)?;
        self.show_badges(self.fellows(id));
        Ok(())
    }

    fn write_to_guild(&mut self, conn: Conn, text: &str) -> Result<()> {
        let (id, rank) = self.my_guild(conn)?;
        ensure!(rank <= VICE, "Only the Guild Master and Vice Masters can do that.");
        self.served(conn, "postbox", "There is no mailbox here.")?;
        let text: String = text.trim().chars().filter(|c| !c.is_control() || *c == '\n').take(400).collect();
        ensure!(!text.is_empty(), "There is nothing in this letter.");
        let (price, play) = (self.guild_rules.letter, self.playing(conn)?);
        ensure!(play.save.gold >= price, "You need {price} Gold to write to your whole guild.");
        let (me, post) = (play.character, Post { from: play.save.name.clone(), text, gold: 0, item: None });
        for m in self.guilds[&id].members.iter().filter(|m| m.character != me) {
            self.db.post(m.character, &post, now())?;
        }
        self.spend(conn, price)?;
        self.notice(conn, "Your letter to the guild is on its way.".into());
        for other in self.fellows(id).into_iter().filter(|c| *c != conn) {
            self.notice(other, format!("You have mail from {}.", post.from));
            self.read_mail(other)?;
        }
        Ok(())
    }

    // ---- wars ----

    /// Ours: the original had a channel for them and nothing more in its files. Whoever leads a guild declares war,
    /// somebody who leads the other one accepts, and a duel room opens in which each side takes its own members.
    fn declare_war(&mut self, conn: Conn, name: &str) -> Result<()> {
        let (id, rank) = self.my_guild(conn)?;
        ensure!(rank <= VICE, "Only the Guild Master and Vice Masters can do that.");
        let them = self.guilds.iter().find(|(_, g)| g.name.eq_ignore_ascii_case(name.trim()));
        let (other, theirs) = them.map(|(id, g)| (*id, g.name.clone())).with_context(|| format!("There is no guild called {name}."))?;
        ensure!(other != id, "That is your own guild.");
        let leads = |c: &Conn| self.my_guild(*c).is_ok_and(|(_, rank)| rank <= VICE);
        let leaders: Vec<Conn> = self.fellows(other).into_iter().filter(leads).collect();
        ensure!(!leaders.is_empty(), "Nobody who leads {theirs} is online.");
        let asks = ToClient::WarDeclared { from: self.playing(conn)?.save.name.clone(), guild: self.guilds[&id].name.clone() };
        for leader in leaders {
            self.playing_mut(leader)?.war_with = Some(id);
            self.send(leader, &asks);
        }
        self.tell_guild(id, &format!("Your guild has declared war on {theirs}!"));
        Ok(())
    }

    fn answer_war(&mut self, conn: Conn, accept: bool) -> Result<()> {
        let from = self.playing_mut(conn)?.war_with.take().context("Nobody has declared war on you.")?;
        let (id, rank) = self.my_guild(conn)?;
        ensure!(rank <= VICE, "Only the Guild Master and Vice Masters can do that.");
        let [ours, theirs] = [id, from].map(|g| self.guilds.get(&g).map(|g| g.name.clone()));
        let (ours, theirs) = (ours.unwrap_or_default(), theirs.context("That guild is no more.")?);
        if !accept {
            self.tell_guild(from, &format!("{ours} does not want a war."));
            return Ok(());
        }
        let name = format!("{theirs} vs {ours}");
        self.open_room(conn, &name, DuelMode::Team, String::new(), Some([from, id]))?;
        let text = format!("There is war between {theirs} and {ours}! Come to the duel room \"{name}\".");
        for guild in [from, id] {
            self.tell_guild(guild, &text);
        }
        Ok(())
    }

    pub(super) fn war_decided(&mut self, guilds: [i64; 2], winner: Option<u8>) {
        let names = guilds.map(|g| self.guilds.get(&g).map(|g| g.name.clone()).unwrap_or_default());
        for (side, id) in (0u8..).zip(guilds) {
            let need = self.guilds.get(&id).and_then(|g| self.guild_rules.next(g.level)).map(|n| n.0);
            let Ok(guild) = self.guild_mut(id) else { continue };
            match winner {
                Some(w) if w == side => {
                    guild.wars[0] += 1;
                    if let Some(need) = need {
                        guild.exp = (guild.exp + need / SPOILS).min(need);
                    }
                }
                Some(_) => guild.wars[1] += 1,
                None => {}
            }
            let other = &names[usize::from(1 - side)];
            let text = match winner {
                Some(w) if w == side => format!("Your guild has won the war against {other}!"),
                Some(_) => format!("Your guild has lost the war against {other}."),
                None => format!("The war against {other} ends without a winner."),
            };
            self.tell_guild(id, &text);
            if let Err(e) = self.guild_changed(id) {
                eprintln!("could not save a guild: {e:#}");
            }
        }
    }

    /// A member has brought down a monster.
    pub(super) fn guild_earns(&mut self, conn: Conn) {
        let (Ok((id, _)), Ok(level)) = (self.my_guild(conn), self.playing(conn).map(|p| p.level)) else { return };
        let brings = self.guild_rules.brings(level);
        if brings == 0 || !self.rng.percent(self.guild_rules.chance as f32) {
            return;
        }
        let Some(need) = self.guilds.get(&id).and_then(|g| self.guild_rules.next(g.level)).map(|n| n.0) else { return };
        let Ok(guild) = self.guild_mut(id) else { return };
        // It waits to be raised before it can earn more.
        let was = guild.exp;
        guild.exp = (was + brings).min(need);
        if was < need && guild.exp == need {
            self.tell_guild(id, "Your guild can be raised to the next level!");
        }
        if was < need && let Err(e) = self.guild_changed(id) {
            eprintln!("could not save a guild: {e:#}");
        }
    }

    /// What the guild's skills give to this character: more of each of the four stats, and more experience in percent.
    pub(super) fn guild_gifts(&self, name: &str) -> ([f64; 4], f64) {
        let mut gifts = ([0.0; 4], 0.0);
        let member = |g: &&Fellowship| g.members.iter().any(|m| m.name == name && m.rank != RECRUIT);
        let Some(guild) = self.guilds.values().find(member) else { return gifts };
        for skill in &self.guild_rules.skills {
            match skill.worth(guild.skills.get(&skill.index).copied().unwrap_or(0)) {
                [a, b, c, d] => gifts.0 = [*a, *b, *c, *d],
                [more] => gifts.1 = *more,
                _ => {}
            }
        }
        gifts
    }
}
