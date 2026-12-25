//! Quests: having them, what counts towards them, and what they bring.

use super::{
    Conn, Game, Run, Where,
    services::{Source, now},
    trade::{VICTORY_POINTS, today},
};
use crate::db::{Post, Save};
use anyhow::{Context, Result, ensure};
use dfo_data::{Content, Feat, Find, Goal, Grade, List, Quest, Reward, Tab, Target, quest_list};
use dfo_protocol::{Item, Loot, QuestBook, QuestState, Score, ToClient, places};
use dfo_sim::{Actor, CHARACTERS, Id};
use std::{collections::BTreeMap, sync::Arc};

/// As many at once as in the original.
const MOST_QUESTS: usize = 10;

/// Quests that can be done in this version: some lead to places or things that are not in it.
pub(super) fn load(content: &Content, dungeons: &[i32], exists: impl Fn(i32) -> bool) -> Result<BTreeMap<i32, Arc<Quest>>> {
    let mut quests = BTreeMap::new();
    let maps = content.list("map/map.usa.lst")?;
    let room = |map: i32| maps.get(&map).is_some_and(|p| content.exists(p));
    for (index, path) in quest_list(content)? {
        let quest = match Quest::load(content, &path) {
            Ok(quest) => quest,
            Err(e) => {
                eprintln!("quest {index}: {e:#}");
                continue;
            }
        };
        if quest.possible(|d| dungeons.contains(&d), &exists, room) {
            quests.insert(index, Arc::new(quest));
        }
    }
    Ok(quests)
}

/// Map number to path, for the rooms quests are about.
pub(super) fn rooms(quests: &BTreeMap<i32, Arc<Quest>>, maps: &List) -> BTreeMap<i32, String> {
    let goal = |q: &Quest| if let Goal::Room { map, .. } = q.goal { Some(map) } else { None };
    let wanted = quests.values().flat_map(|q| [goal(q), q.apparition.map(|a| a.map)]).flatten();
    let spoken_in = quests.values().flat_map(|q| q.said.iter().map(|s| s.map));
    wanted.chain(spoken_in).filter_map(|map| Some((map, maps.get(&map)?.clone()))).collect()
}

/// Dungeons and the quests that reveal them, without quests nobody can have: a
/// dungeon that only those would reveal is there for everyone.
pub(super) fn secrets(quests: &BTreeMap<i32, Arc<Quest>>, rows: Vec<(i32, Option<i32>)>) -> Vec<(i32, Option<i32>)> {
    let to_be_had = |quest: &Option<i32>| {
        quest.is_none_or(|n| quests.get(&n).is_some_and(|q| !q.withdrawn && !q.event))
    };
    let mut kept: Vec<_> = rows.iter().filter(|(_, quest)| to_be_had(quest)).copied().collect();
    for (dungeon, _) in rows {
        if !kept.iter().any(|(d, _)| *d == dungeon) {
            kept.push((dungeon, None));
        }
    }
    kept
}

impl Run {
    /// Whether something for this dungeon, at this difficulty or above, counts here.
    fn counts(&self, dungeon: Option<i32>, difficulty: Option<u8>) -> bool {
        dungeon.is_none_or(|d| d == self.index) && difficulty.is_none_or(|d| d <= self.difficulty)
    }
}

impl Game {
    fn quest(&self, index: i32) -> Result<Arc<Quest>> {
        self.quests.get(&index).cloned().context("There is no such quest.")
    }

    fn can_have(&self, save: &Save, level: u32, job: &str, index: i32, q: &Quest) -> bool {
        let done = |n: &i32| save.quests_done.contains(n);
        let again = match q.grade {
            Grade::Repeat => true,
            Grade::Daily => save.quest_days.get(&index) != Some(&today()),
            _ => !done(&index),
        };
        let first_class = matches!(q.reward, Reward::Class(_)) || q.job_change && q.grow_type.is_none();
        again
            && !q.withdrawn
            && !q.event
            && self.has_creature(save, q.creature)
            && !save.quests.contains_key(&index)
            && q.suits(job, save.grow_type.into(), level)
            && (!first_class || save.grow_type == 0)
            && (q.after.is_empty() || q.after.iter().any(|all| all.iter().all(done)))
            && !q.against.iter().any(|n| done(n) || save.quests.contains_key(n))
    }

    /// Some dungeons stay hidden until one is on a certain quest, or has done it.
    pub(super) fn knows_of(&self, save: &Save, quest: i32) -> bool {
        save.quests.contains_key(&quest) || save.quests_done.contains(&quest)
    }

    fn offered(&self, conn: Conn) -> Result<Vec<i32>> {
        let play = self.playing(conn)?;
        let job = &self.class(play.save.job)?.job;
        let fits = |(n, q): &(&i32, &Arc<Quest>)| self.can_have(&play.save, play.level, job, **n, q);
        Ok(self.quests.iter().filter(fits).map(|(n, _)| *n).collect())
    }

    pub(super) fn send_quests(&self, conn: Conn) {
        let (Ok(offered), Ok(play)) = (self.offered(conn), self.playing(conn)) else { return };
        let done = play.save.quests_done.iter().copied().collect();
        self.send(conn, &ToClient::Quests(QuestBook { offered, done }));
    }

    pub(super) fn quest_states(&self, conn: Conn) -> Vec<QuestState> {
        let Ok(play) = self.playing(conn) else { return Vec::new() };
        let state = |(&quest, counts): (&i32, &Vec<u32>)| {
            let q = self.quests.get(&quest)?;
            let least = |have: u32, need: u32| (have.min(need), have >= need);
            let parts: Vec<(u32, bool)> = match &q.goal {
                Goal::Bring(things) => things.iter().map(|(item, need)| least(self.have(conn, *item), *need)).collect(),
                Goal::Hunt(prey) => {
                    let count = |i: usize| counts.get(i).copied().unwrap_or(0);
                    prey.iter().enumerate().map(|(i, p)| least(count(i), p.count)).collect()
                }
                Goal::Meet(npc) if *npc == q.taker => vec![(1, true)],
                Goal::Rank(rank) => vec![least(self.duels.rank(play.save.duel_points).into(), (*rank).max(0) as u32)],
                _ => vec![least(counts.first().copied().unwrap_or(0), 1)],
            };
            let ready = parts.iter().all(|(_, done)| *done);
            Some(QuestState { quest, progress: parts.into_iter().map(|(n, _)| n).collect(), ready })
        };
        play.save.quests.iter().filter_map(state).collect()
    }

    /// Whether they are where this person stands.
    fn stands_here(&self, conn: Conn, npc: i32) -> Result<()> {
        let at = self.playing(conn)?.at;
        let here = self.scenes.get(&at).is_some_and(|s| s.map.npcs.iter().any(|(index, ..)| *index == npc));
        ensure!(here, "Whom you need to talk to is not here.");
        Ok(())
    }

    pub(super) fn talk(&mut self, conn: Conn, npc: i32) -> Result<()> {
        self.stands_here(conn, npc)?;
        let on: Vec<i32> = self.playing(conn)?.save.quests.keys().copied().collect();
        for n in on {
            if self.quests.get(&n).is_some_and(|q| q.goal == Goal::Meet(npc)) {
                self.count(conn, n, 0, 1);
            }
        }
        Ok(())
    }

    pub(super) fn accept_quest(&mut self, conn: Conn, index: i32) -> Result<()> {
        self.stands_here(conn, self.quest(index)?.giver)?;
        self.take_quest(conn, index)
    }

    fn take_quest(&mut self, conn: Conn, index: i32) -> Result<()> {
        let q = self.quest(index)?;
        let play = self.playing(conn)?;
        ensure!(play.save.quests.len() < MOST_QUESTS, "Only up to {MOST_QUESTS} quests can be accepted at a time.");
        let job = &self.class(play.save.job)?.job;
        let open = self.can_have(&play.save, play.level, job, index, &q);
        ensure!(open, "This quest is not available for you to accept.");
        for &(item, count) in q.gives.iter().filter(|(item, _)| *item != 0) {
            let room = play.save.bag.room(&self.store, item)?;
            ensure!(room >= count, "Your quest item Inventory is already full; you cannot accept this quest.");
        }
        let parts = if let Goal::Hunt(prey) = &q.goal { prey.len() } else { 1 };
        self.playing_mut(conn)?.save.quests.insert(index, vec![0; parts]);
        for &(item, count) in &q.gives {
            self.pay(conn, item, count)?;
        }
        self.notice(conn, format!("You have accepted the '{}' quest.", q.name));
        self.quests_changed(conn);
        Ok(())
    }

    pub(super) fn abandon_quest(&mut self, conn: Conn, index: i32) -> Result<()> {
        let q = self.quest(index)?;
        if !q.can_give_up {
            let town = matches!(self.playing(conn)?.at, Where::Town(..));
            ensure!(town, "You cannot abandon this quest inside of a dungeon.");
            let ready = self.quest_states(conn).iter().any(|s| s.quest == index && s.ready);
            ensure!(!ready, "You cannot abandon this quest once it is done.");
        }
        let gone = self.playing_mut(conn)?.save.quests.remove(&index);
        gone.context("You are not on that quest.")?;
        self.take_quest_items(conn, &q)?;
        self.notice(conn, format!("You have abandoned the '{}' quest.", q.name));
        self.quests_changed(conn);
        Ok(())
    }

    pub(super) fn finish_quest(&mut self, conn: Conn, index: i32, choice: u8) -> Result<()> {
        let q = self.quest(index)?;
        self.stands_here(conn, q.taker)?;
        let state = self.quest_states(conn).into_iter().find(|s| s.quest == index);
        ensure!(state.context("You are not on that quest.")?.ready, "This quest is not finished yet.");
        let along = self.has_creature(&self.playing(conn)?.save, q.creature);
        ensure!(along, "The creature that this quest is for must be with you.");
        let chosen = q.choices.get(usize::from(choice)).copied();
        ensure!(q.choices.is_empty() || chosen.is_some(), "Please select a reward item.");

        if let Goal::Bring(things) = &q.goal {
            for &(item, count) in things {
                let save = &mut self.playing_mut(conn)?.save;
                match item {
                    0 => save.gold -= i64::from(count),
                    VICTORY_POINTS => save.medals = save.medals.saturating_sub(count),
                    _ => _ = save.bag.spend(item, count),
                }
            }
        }
        let play = self.playing_mut(conn)?;
        let level = play.level;
        play.save.quests.remove(&index);
        let earlier = |(before, all, _): &&(Vec<i32>, bool, Vec<(i32, u32)>)| {
            let done = |n: &i32| play.save.quests_done.contains(n);
            if *all { before.iter().all(done) } else { before.iter().any(done) }
        };
        let instead = q.instead.as_ref().filter(earlier).map(|(.., items)| items.clone());
        play.save.quests_done.insert(index);
        if q.grade == Grade::Daily {
            play.save.quest_days.insert(index, today());
        }
        self.take_quest_items(conn, &q)?;
        if q.letter.as_ref().is_some_and(|l| l.after) {
            self.quest_letter(conn, &q);
        }

        let mut class_changed = false;
        match &q.reward {
            Reward::Items(items) => {
                let items = instead.unwrap_or_else(|| items.clone());
                let gold = if items.iter().any(|(item, _)| *item == 0) { self.quest_rules.gold(&q, level) } else { 0 };
                self.earn(conn, gold);
                for (item, count) in items.into_iter().filter(|(item, _)| *item != 0).chain(chosen) {
                    self.pay(conn, item, count)?;
                }
            }
            Reward::Class(class) => {
                let grow = (*class).max(0) as u8;
                let job = self.playing(conn)?.save.job;
                let cls = self.class(job)?;
                let title = cls.grow_name(usize::from(grow)).to_owned();
                let granted: Vec<(u16, u8)> = cls
                    .growth
                    .get(usize::from(grow))
                    .map(|g| g.skills.iter().map(|&(s, l)| (s as u16, l.max(1) as u8)).collect())
                    .unwrap_or_default();
                let play = self.playing_mut(conn)?;
                play.save.grow_type = grow;
                for (skill, lvl) in granted {
                    play.save.skills.entry(skill).and_modify(|cur| *cur = (*cur).max(lvl)).or_insert(lvl);
                }
                self.notice(conn, format!("You have advanced to {title}!"));
                class_changed = true;
            }
            Reward::Awakening(class) => {
                let job = self.playing(conn)?.save.job;
                let cls = self.class(job)?;
                let idx = usize::try_from(*class).unwrap_or(0).saturating_sub(1);
                let granted: Vec<(u16, u8)> = cls
                    .awakening_skills
                    .get(idx)
                    .map(|list| list.iter().map(|&(s, l)| (s as u16, l.max(1) as u8)).collect())
                    .unwrap_or_default();
                let play = self.playing_mut(conn)?;
                play.save.awakened = true;
                for (skill, lvl) in granted {
                    play.save.skills.entry(skill).and_modify(|cur| *cur = (*cur).max(lvl)).or_insert(lvl);
                }
                self.notice(conn, "Awakening complete! You have unlocked your awakened power.".into());
                class_changed = true;
            }
            Reward::CreatureEvolution(into) => self.creature_grows(conn, *into),
            Reward::ExpertJob(craft) => self.learn_craft(conn, *craft)?,
            _ => {}
        }
        if class_changed {
            self.refresh(conn, true)?;
            if let Some(pid) = self.playing(conn).ok().and_then(|p| p.party) {
                self.broadcast_party(pid);
            }
        }
        self.notice(conn, format!("You have completed the '{}' quest.", q.name));
        let nx_reward = if q.grade == Grade::Epic || matches!(q.reward, Reward::Class(_) | Reward::Awakening(_)) {
            100
        } else {
            50
        };
        self.award_nx(conn, nx_reward, &format!("Quest: {}", q.name));
        self.gain_exp(conn, self.quest_rules.exp(&q, level));
        // Some lead right on to the next one. Whoever cannot have it yet will be offered it later.
        if let Some(next) = q.next.filter(|n| self.offered(conn).is_ok_and(|open| open.contains(n)))
            && let Err(e) = self.take_quest(conn, next)
        {
            self.notice(conn, format!("{e:#}"));
        }
        self.quests_changed(conn);
        Ok(())
    }

    /// Item 0 is gold. Things that are not in this version are left out.
    fn pay(&mut self, conn: Conn, item: i32, count: u32) -> Result<()> {
        if item == 0 {
            self.earn(conn, count.into());
        } else if count > 0 && self.store.get(item).is_ok() {
            let item = self.fresh(item, count, Source::Plain);
            self.give(conn, item)?;
        }
        Ok(())
    }

    /// What was only for this quest goes with it.
    fn take_quest_items(&mut self, conn: Conn, q: &Quest) -> Result<()> {
        let items_of = |q: &Quest| -> Vec<i32> {
            let brought = if let Goal::Bring(things) = &q.goal { things.as_slice() } else { &[] };
            q.gives.iter().chain(brought).map(|(item, _)| *item).chain(q.finds.iter().map(|f| f.item)).collect()
        };
        let save = &mut self.sessions.get_mut(&conn).and_then(|s| s.play.as_mut()).context("You are not in the game.")?.save;
        let others = save.quests.keys().filter_map(|n| self.quests.get(n)).flat_map(|q| items_of(q));
        let needed: Vec<i32> = others.collect();
        let gone = items_of(q);
        save.bag.items.retain(|place, item| {
            !places(Tab::Quest).contains(place) || !gone.contains(&item.index) || needed.contains(&item.index)
        });
        Ok(())
    }

    fn quests_changed(&mut self, conn: Conn) {
        self.send_sheet(conn);
        self.send_quests(conn);
    }

    // ---- what counts ----

    /// Every quest that someone in this room is on, but for those they would have to do without the others.
    fn quests_at(&self, at: Where) -> Vec<(Id, Conn, i32, Arc<Quest>)> {
        let Some(scene) = self.scenes.get(&at) else { return Vec::new() };
        let together = scene.players.len() > 1;
        let of = |(id, conn): (&Id, &Conn)| {
            let quests = self.playing(*conn).map(|p| p.save.quests.keys().copied().collect()).unwrap_or_else(|_| Vec::new());
            let (id, conn) = (*id, *conn);
            let counts = move |n| self.quests.get(&n).filter(|q| !(together && q.alone)).map(|q| (id, conn, n, q.clone()));
            quests.into_iter().filter_map(counts)
        };
        scene.players.iter().flat_map(of).collect()
    }

    fn count(&mut self, conn: Conn, quest: i32, part: usize, most: u32) {
        let counts = self.playing_mut(conn).ok().and_then(|p| p.save.quests.get_mut(&quest));
        let Some(count) = counts.and_then(|c| c.get_mut(part)) else { return };
        if *count < most {
            *count += 1;
            if let Some(q) = self.quests.get(&quest)
                && self.quest_states(conn).iter().any(|s| s.quest == quest && s.ready)
            {
                self.notice(conn, format!("{}: You have satisfied the quest conditions.", q.name));
            }
            self.send_sheet(conn);
        }
    }

    /// Someone who counts has fallen.
    pub(super) fn quest_kill(&mut self, at: Where, run: u32, pos: [f32; 2], dead: Target) {
        let same = |who: Target| who == dead || who == Target::Anyone;
        for (id, conn, n, q) in self.quests_at(at) {
            let Some(r) = self.runs.get(&run) else { return };
            if let Goal::Hunt(prey) = &q.goal {
                let hit: Vec<(usize, u32)> = prey
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| same(p.who) && r.counts(p.dungeon, p.difficulty))
                    .map(|(i, p)| (i, p.count))
                    .collect();
                hit.into_iter().for_each(|(part, most)| self.count(conn, n, part, most));
            }
            for find in q.finds.iter().filter(|f| f.who.is_some_and(same)) {
                for _ in 0..self.found(at, run, id, conn, find) {
                    let aside = 24.0 * (self.rng.below(5) as f32 - 2.0);
                    self.drop(at, [pos[0] + aside, pos[1]], Loot::Item(find.item), Some(id));
                }
            }
        }
    }

    /// How many of a quest's things there are for someone this time.
    fn found(&mut self, at: Where, run: u32, id: Id, conn: Conn, find: &Find) -> u32 {
        let Some(r) = self.runs.get(&run) else { return 0 };
        let here = find.dungeon.is_none_or(|d| d == r.index) && find.difficulty.is_none_or(|d| d == r.difficulty);
        if !here || self.store.get(find.item).is_err() || !self.rng.percent(find.chance as f32) {
            return 0;
        }
        let lying = self.scenes.get(&at).map_or(0, |s| {
            s.drops.iter().filter(|d| d.owner == Some(id) && d.what == Loot::Item(find.item)).count() as u32
        });
        let left = find.most.unwrap_or(u32::MAX).saturating_sub(self.have(conn, find.item) + lying);
        find.count.min(left)
    }

    /// The last enemy in a room has fallen.
    pub(super) fn quest_room(&mut self, at: Where) {
        let Some(map) = self.scenes.get(&at).map(|s| s.map_path.clone()) else { return };
        for (_, conn, n, q) in self.quests_at(at) {
            if let Goal::Room { map: wanted, rescue } = &q.goal
                && self.quest_rooms.get(wanted) == Some(&map)
                && rescue.iter().all(|who| self.stands(at, *who))
            {
                self.count(conn, n, 0, 1);
            }
        }
    }

    /// What there is to say on coming into a room, or once it is won, to those on a quest. Everyone
    /// hears it once in a run.
    pub(super) fn quest_says(&mut self, at: Where, run: u32, won: bool, to: Option<Conn>) {
        let Some(map) = self.scenes.get(&at).map(|s| s.map_path.clone()) else { return };
        for (id, conn, quest, q) in self.quests_at(at) {
            if to.is_some_and(|c| c != conn) {
                continue;
            }
            for (i, said) in q.said.iter().enumerate() {
                let Some(r) = self.runs.get_mut(&run) else { return };
                if said.won == won
                    && r.difficulty >= said.difficulty
                    && self.quest_rooms.get(&said.map) == Some(&map)
                    && r.said.insert((id, quest, i))
                {
                    self.send(conn, &ToClient::QuestSays { quest, said: i as u8 });
                }
            }
        }
    }

    /// Letters that come on reaching a level.
    pub(super) fn level_letters(&mut self, conn: Conn, level: u32) {
        let due = |q: &&Arc<Quest>| q.levels.0 == level && q.letter.as_ref().is_some_and(|l| !l.after);
        for q in self.quests.values().filter(due).cloned().collect::<Vec<_>>() {
            self.quest_letter(conn, &q);
        }
    }

    /// The first thing goes with the letter itself, and one more letter brings each other one.
    fn quest_letter(&self, conn: Conn, q: &Quest) {
        let (Some(letter), Ok(play)) = (&q.letter, self.playing(conn)) else { return };
        let gold = letter.items.iter().filter(|(item, _)| *item == 0).map(|(_, n)| i64::from(*n)).sum();
        let mut things = letter.items.iter().filter(|(item, _)| *item != 0 && self.store.get(*item).is_ok());
        let first = things.next().map(|(item, count)| Item::new(*item, *count));
        let post = |gold, item| Post { from: letter.title.clone(), text: letter.text.trim().to_owned(), gold, item };
        let rest = things.map(|(item, count)| post(0, Some(Item::new(*item, *count))));
        for post in std::iter::once(post(gold, first)).chain(rest) {
            if let Err(e) = self.db.post(play.character, &post, now()) {
                eprintln!("letter: {e:#}");
            }
        }
        self.notice(conn, format!("You have mail: {}", letter.title));
        if let Err(e) = self.read_mail(conn) {
            eprintln!("letter: {e:#}");
        }
    }

    /// Whether a fighter on the players' side got through. Enemies are beaten when their room is.
    fn stands(&self, at: Where, who: i32) -> bool {
        let Some(scene) = self.scenes.get(&at) else { return false };
        let same = |a: &Actor| a.alive() && a.team == CHARACTERS && a.body.role.as_ref().is_some_and(|r| r.index == who);
        scene.room.actors.values().any(same)
    }

    /// The boss is down.
    pub(super) fn quest_clear(&mut self, at: Where, run: u32, seconds: u32, score: &Score) {
        let party = self.scenes.get(&at).map_or(1, |s| s.players.len() as u32);
        for (id, conn, n, q) in self.quests_at(at) {
            let Some(r) = self.runs.get_mut(&run) else { return };
            let (taken, tokens) = (r.tally.taken, r.gains(id).tokens);
            if let Goal::Clear { dungeon, difficulty, how } = q.goal
                && r.counts(dungeon, difficulty)
            {
                let done = match how {
                    Feat::Any => true,
                    Feat::Seconds(most) => seconds <= most,
                    Feat::Hits(most) => taken <= most,
                    Feat::Technique(least) => score.technique as u32 >= least,
                    Feat::Style(least) => score.style as u32 >= least,
                    Feat::NoToken => tokens == 0,
                    Feat::Party(1) => party == 1,
                    Feat::Party(least) => party >= least,
                    Feat::Score(least) => score.total as u32 >= least,
                };
                if done {
                    self.count(conn, n, 0, 1);
                }
            }
            for find in q.finds.iter().filter(|f| f.who.is_none()) {
                let count = self.found(at, run, id, conn, find);
                if count > 0 && self.give(conn, Item::new(find.item, count)).is_ok() {
                    self.notice(conn, format!("{count} {} have been obtained.", self.store.name(find.item)));
                    self.send_sheet(conn);
                }
            }
        }
    }

    /// The room a quest of someone in this run wants to show next, if any.
    pub(super) fn quest_map(&mut self, run: u32) -> Option<String> {
        let of_run = |at: &&Where| matches!(at, Where::Run(r, _) if *r == run);
        let places: Vec<Where> = self.scenes.keys().filter(of_run).copied().collect();
        for (_, conn, n, q) in places.into_iter().flat_map(|at| self.quests_at(at)).collect::<Vec<_>>() {
            let (Some(a), Some(r)) = (q.apparition, self.runs.get(&run)) else { continue };
            let Some(map) = self.quest_rooms.get(&a.map).filter(|m| !r.maps.values().any(|used| used == *m)) else { continue };
            let map = map.clone();
            let wanted = r.counts(Some(a.dungeon), a.difficulty)
                && !self.quest_states(conn).iter().any(|s| s.quest == n && s.ready);
            if wanted && self.rng.percent(a.chance as f32) {
                return Some(map);
            }
        }
        None
    }
}
