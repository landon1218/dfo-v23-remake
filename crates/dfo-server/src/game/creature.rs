//! The creatures people have along: what they learn, eat, say and do, and what they grow into.

use super::{Conn, Game, Where, services::now, trade::counted};
use crate::{bag::Store, db::Save};
use anyhow::{Context, Result, ensure};
use dfo_data::{
    Answer, Around, Chatter, Content, Creature, Effect, Equipment, Goods, Moment, Occasion, Outcome, PERFORMERS, Raising, Whom,
};
use dfo_protocol::{Drop, Item, Loot, Pet, ToClient};
use dfo_sim::{CHARACTERS, Id, Performance, TICKS_PER_SECOND};
use std::{collections::BTreeMap, sync::Arc};

const SLOT: &str = "creature";
const NOBODY: &str = "You have no creature with you.";
const SECOND: u64 = TICKS_PER_SECOND as u64;
/// Ours: how much it learns from each new room.
const LEARNS: u32 = 1;
/// How far from its owner a client may say that it is, across and in depth. Also ours.
const STRAYS: [f32; 2] = [150.0, 60.0];
const LONGEST_NAME: usize = 12;
/// These have skills that work by themselves, each in its own way.
const VALEFOR: i32 = 6;
const BELZ: i32 = 12;
const HAAGENTI: i32 = 18;
const BOBOS: [i32; 2] = [20, 32];
const AMY: i32 = 21;
/// Ours: longer than this and Bobo does not remember it.
const LONGEST_CRY: usize = 40;
const CRY: &str = "bobo:";

pub(super) struct Creatures {
    common: Raising,
    kinds: BTreeMap<i32, Kind>,
    /// What each kind is as something to wear, once it is out of its egg.
    items: BTreeMap<i32, i32>,
}

struct Kind {
    creature: Arc<Creature>,
    chatter: Chatter,
}

/// What a player's creature is busy with; none of it is kept.
#[derive(Default)]
pub(super) struct Mood {
    /// The ticks from which it can use its skill and its greater one again.
    ready: [u64; 2],
    /// Whether it has yet to say that it is rested.
    tells: [bool; 2],
    /// When it says something again for no reason, and from when it answers to its name.
    chats: u64,
    answers: u64,
    /// Ticks it has been along since it last got hungrier.
    along: u64,
    /// What it shouts, until when, and when next.
    cry: Option<(String, u64, u64)>,
    /// What it fetches, and when it is there.
    errand: Option<(Id, u64)>,
}

impl Creatures {
    pub(super) fn load(content: &Content, store: &Store) -> Result<Self> {
        let words = content.list("creature/script/creature.lst")?;
        let mut kinds = BTreeMap::new();
        for (species, file) in content.list("creature/creature.usa.lst")? {
            if !content.exists(&file) {
                continue;
            }
            let creature = Creature::load(content, &file).with_context(|| file.clone())?;
            let chatter = match words.get(&species).filter(|f| content.exists(f)) {
                Some(file) => Chatter::load(content, file).with_context(|| file.clone())?,
                None => Chatter::default(),
            };
            kinds.insert(species, Kind { creature: Arc::new(creature), chatter });
        }
        let mut items = BTreeMap::new();
        for (index, _) in store.list.equipment.iter().filter(|(_, file)| file.starts_with("equipment/creature/")) {
            let Ok(e) = store.equipment(*index) else { continue };
            if let Some(species) = e.species.filter(|_| e.slot == SLOT && e.sub_type == 0) {
                items.entry(species).or_insert(*index);
            }
        }
        Ok(Self { common: Raising::load(content)?, kinds, items })
    }
}

impl Game {
    /// The one that is along, its kind and its level.
    pub(super) fn creature_of(&self, save: &Save) -> Option<(Item, i32, Arc<Creature>, u8)> {
        let item = *save.worn.get(SLOT)?;
        let species = self.store.equipment(item.index).ok()?.species?;
        let creature = self.creatures.kinds.get(&species)?.creature.clone();
        let level = self.creatures.common.level(item.exp, &creature);
        Some((item, species, creature, level))
    }

    fn creature_name(&self, save: &Save) -> String {
        let Some(item) = save.worn.get(SLOT) else { return String::new() };
        save.creature_names.get(&item.index).cloned().unwrap_or_else(|| self.store.name(item.index))
    }

    pub(super) fn pet(&self, conn: Conn) -> Option<Pet> {
        let play = self.playing(conn).ok()?;
        let (item, _, creature, level) = self.creature_of(&play.save)?;
        let common = &self.creatures.common;
        let rest = |over: bool| {
            let skill = &creature.skills[usize::from(over)];
            let left = play.mood.ready[usize::from(over)].saturating_sub(self.tick);
            (!skill.passive && creature.knows(over, level)).then_some(left as f32 * 1000.0 / SECOND as f32)
        };
        let end = if level < creature.levels[1] { common.exp(level + 1) } else { common.exp(level) };
        let from = common.exp(level);
        Some(Pet {
            name: self.creature_name(&play.save),
            level,
            exp: [from, item.exp.clamp(from, end.max(from)), end],
            food: item.food,
            rest: [rest(false), rest(true)],
        })
    }

    /// A creature as it is when one takes it along: out of its egg, rested, and no younger than its kind can be.
    pub(super) fn taken_along(&self, item: Item) -> Item {
        let Ok(e) = self.store.equipment(item.index) else { return item };
        let index = e.becomes.filter(|_| e.sub_type == 1).unwrap_or(item.index);
        let kind = self.store.equipment(index).ok().and_then(|e| self.creatures.kinds.get(&e.species?));
        let least = kind.map_or(0, |k| self.creatures.common.exp(k.creature.levels[0]));
        Item { index, exp: item.exp.max(least), food: self.rested(&item), resting: 0, ..item }
    }

    /// How well fed one is that was put away.
    pub(super) fn rested(&self, item: &Item) -> u8 {
        if item.resting == 0 {
            return item.food;
        }
        let seconds = now().saturating_sub(item.resting.into());
        let more = seconds as f32 / self.creatures.common.rest_s;
        (f32::from(item.food) + more).min(100.0) as u8
    }

    // ---- what it says ----

    fn creature_says(&mut self, conn: Conn, occasion: Occasion) {
        let Ok(play) = self.playing(conn) else { return };
        let (at, me) = (play.at, play.me);
        let Some((_, species, ..)) = self.creature_of(&play.save) else { return };
        let Some(kind) = self.creatures.kinds.get(&species) else { return };
        let (lines, chance) = kind.chatter.on(occasion, matches!(at, Where::Run(..)));
        let cries = occasion == Occasion::Called;
        let said = (!lines.is_empty() && self.rng.percent(chance))
            .then(|| lines[self.rng.below(lines.len() as u32) as usize].to_owned());
        if said.is_some() || cries {
            self.broadcast(at, &ToClient::CreatureSays { id: me, text: said.unwrap_or_default(), cries });
        }
    }

    /// Whether what was typed was for Bobo, who shouts it, and nobody else. A creature that hears its name answers.
    pub(super) fn heard(&mut self, conn: Conn, text: &str) -> Result<bool> {
        let play = self.playing(conn)?;
        let Some((item, species, creature, level)) = self.creature_of(&play.save) else { return Ok(false) };
        let (at, me, tick) = (play.at, play.me, self.tick);
        let cry = text.get(..CRY.len()).filter(|t| t.eq_ignore_ascii_case(CRY)).map(|_| text[CRY.len()..].trim());
        if let Some(cry) = cry.filter(|_| BOBOS.contains(&species)) {
            if item.food == 0 {
                self.creature_says(conn, Occasion::Starved);
            } else if cry.chars().count() > LONGEST_CRY {
                let text = creature.words.get(self.rng.below(creature.words.len().max(1) as u32) as usize).cloned();
                let text = text.unwrap_or_default();
                self.broadcast(at, &ToClient::CreatureSays { id: me, text, cries: false });
            } else {
                let ticks = |i: usize| creature.numbers.get(i).map_or(SECOND, |ms| *ms as u64 * SECOND / 1000);
                let until = tick + ticks(usize::from(creature.knows(true, level)));
                let mood = &mut self.playing_mut(conn)?.mood;
                mood.cry = (!cry.is_empty()).then(|| (cry.to_owned(), until, tick));
            }
            return Ok(true);
        }
        let called = text.to_lowercase().contains(&self.creature_name(&self.playing(conn)?.save).to_lowercase());
        let wait = (self.creatures.common.answer_ms / 1000.0 * SECOND as f32) as u64;
        let mood = &mut self.playing_mut(conn)?.mood;
        if called && tick >= mood.answers {
            mood.answers = tick + wait;
            self.creature_says(conn, Occasion::Called);
        }
        Ok(false)
    }

    pub(super) fn name_creature(&mut self, conn: Conn, name: &str) -> Result<()> {
        let name: String = name.trim().chars().filter(|c| !c.is_control()).collect();
        ensure!(name.chars().count() <= LONGEST_NAME, "A name can have up to {LONGEST_NAME} letters.");
        self.proper(&name)?;
        let play = self.playing_mut(conn)?;
        let index = play.save.worn.get(SLOT).context(NOBODY)?.index;
        // As the original has it, "No Name" gives back the name it came with.
        if name.is_empty() || name.eq_ignore_ascii_case("no name") {
            play.save.creature_names.remove(&index);
        } else {
            play.save.creature_names.insert(index, name);
        }
        self.creature_says(conn, Occasion::Named);
        self.send_sheet(conn);
        Ok(())
    }

    pub(super) fn creature_taken(&mut self, conn: Conn) {
        if let Ok(play) = self.playing_mut(conn) {
            // One cannot rest by being taken off and on again.
            play.mood = Mood { ready: play.mood.ready, ..Mood::default() };
        }
        self.creature_says(conn, Occasion::Taken);
    }

    pub(super) fn creature_cheers(&mut self, conn: Conn) {
        self.creature_says(conn, Occasion::OwnerLevelUp);
    }

    // ---- what it does ----

    pub(super) fn show_off(&mut self, conn: Conn, over: bool, pos: [f32; 2]) -> Result<()> {
        let (tick, which) = (self.tick, usize::from(over));
        let play = self.playing(conn)?;
        let (at, owner) = (play.at, play.level);
        let (item, species, creature, level) = self.creature_of(&play.save).context(NOBODY)?;
        let skill = &creature.skills[which];
        ensure!(matches!(at, Where::Run(..)), "Creatures only use their skills in dungeons.");
        ensure!(!skill.passive && creature.knows(over, level), "{} does not know that yet.", self.creature_name(&play.save));
        if item.food == 0 {
            self.creature_says(conn, Occasion::Starved);
            return Ok(());
        }
        if tick < play.mood.ready[which] {
            if over {
                self.creature_says(conn, Occasion::WaitsForOver);
            }
            return Ok(());
        }
        let common = &self.creatures.common;
        let costs = common.mana(skill, level, owner, &creature);
        let what = Performance {
            object: PERFORMERS + species * 2 + i32::from(over),
            strength: common.strength(level, owner, &creature),
            level,
            piercing: skill.piercing,
            values: skill.at(level, creature.levels[1]),
            numbers: creature.numbers.clone(),
        };
        let actor = self.actor(conn).context(NOBODY)?;
        ensure!(actor.alive(), "Your creature waits for you to get up.");
        ensure!(actor.mp >= costs, "Not enough MP.");
        actor.mp -= costs;
        let (me, here) = (actor.id, actor.pos);
        let from = [0, 1].map(|i| pos[i].clamp(here[i] - STRAYS[i], here[i] + STRAYS[i]));
        ensure!(from.iter().all(|n| n.is_finite()), NOBODY);
        let scene = self.scenes.get_mut(&at).context(NOBODY)?;
        let by = scene.room.show_off(me, [from[0], from[1], creature.height], &what)?;
        let rest = (skill.rest / 1000.0 * SECOND as f32) as u64;
        let mood = &mut self.playing_mut(conn)?.mood;
        (mood.ready[which], mood.tells[which]) = (tick + rest, true);
        self.broadcast(at, &ToClient::CreatureActs { id: me, by });
        if over {
            self.creature_says(conn, Occasion::UsesOver);
        }
        self.send_sheet(conn);
        Ok(())
    }

    /// What its presence does for its owner, as one more piece to wear.
    pub(super) fn tamed(&self, save: &Save) -> Option<Equipment> {
        let (item, species, creature, level) = self.creature_of(save)?;
        if item.food == 0 {
            return None;
        }
        let mut piece = Equipment { slot: "tamed".into(), ..Equipment::default() };
        let at = |over: bool| creature.skills[usize::from(over)].at(level, creature.levels[1]);
        let afflicts = |status: &str, chance: f32, numbers: Vec<f32>| Answer {
            when: Moment::Struck,
            chance,
            outcomes: vec![(Whom::Other, Outcome::Does(Effect::Afflict { status: status.into(), numbers }))],
            ..Answer::default()
        };
        match species {
            // How long it lasts and whom it works on; its chance is among the other numbers.
            VALEFOR => {
                let [seconds, most, ..] = at(false)[..] else { return None };
                let chance = creature.numbers.first().copied().unwrap_or(3.0);
                piece.powers.answers.push(afflicts("freeze", chance, vec![100.0, most, seconds * 1000.0]));
            }
            // The chance is only in the description. The status counts how far one still sees.
            BELZ if creature.knows(true, level) => {
                let [seconds, sight, aim, most, ..] = at(true)[..] else { return None };
                let numbers = vec![100.0, most, seconds * 1000.0, 100.0 - sight, aim];
                piece.powers.answers.push(afflicts("blind", 4.0, numbers));
            }
            HAAGENTI => {
                piece.stats.0.insert("hp regen speed".into(), at(false).first().copied()?.into());
            }
            _ => return None,
        }
        Some(piece)
    }

    /// Each new room teaches it something.
    pub(super) fn creature_learns(&mut self, conn: Conn) {
        let Ok(play) = self.playing(conn) else { return };
        let Some((item, _, creature, before)) = self.creature_of(&play.save) else { return };
        if item.food == 0 || before >= creature.levels[1] {
            return;
        }
        let exp = item.exp.max(self.creatures.common.exp(before)) + LEARNS;
        let level = self.creatures.common.level(exp, &creature);
        if let Some(worn) = self.playing_mut(conn).ok().and_then(|p| p.save.worn.get_mut(SLOT)) {
            worn.exp = exp;
        }
        if level > before {
            self.notice(conn, format!("Your creature reached level {level}!"));
            self.creature_says(conn, Occasion::LevelUp);
            // Some grow up by themselves, others need a quest.
            match creature.grows {
                Some((into, from, false)) if level >= from => self.creature_grows(conn, into),
                _ => drop(self.refresh(conn, false)),
            }
        }
        self.send_sheet(conn);
    }

    pub(super) fn creature_grows(&mut self, conn: Conn, into: i32) {
        let (Some(&index), Ok(play)) = (self.creatures.items.get(&into), self.playing(conn)) else { return };
        let Some(old) = play.save.worn.get(SLOT).copied() else { return };
        let grown = self.taken_along(Item { index, ..old });
        if let Ok(play) = self.playing_mut(conn) {
            play.save.worn.insert(SLOT.into(), grown);
            if let Some(name) = play.save.creature_names.remove(&old.index) {
                play.save.creature_names.insert(index, name);
            }
        }
        self.notice(conn, format!("{} has grown into {}!", self.store.name(old.index), counted(&self.store.name(index), 1)));
        if let Err(e) = self.refresh(conn, false) {
            eprintln!("a creature that grew: {e:#}");
        }
        self.creature_says(conn, Occasion::Grown);
        self.send_quests(conn);
    }

    /// Whether the creature that a quest is for is along.
    pub(super) fn has_creature(&self, save: &Save, wanted: Option<(i32, u8)>) -> bool {
        let is = |(kind, from): (i32, u8)| self.creature_of(save).is_some_and(|(_, k, _, level)| k == kind && level >= from);
        wanted.is_none_or(is)
    }

    // ---- as time goes by ----

    /// Hunger, chatter and errands, looked after every few ticks.
    pub(super) fn mind_creature(&mut self, conn: Conn, passed: u64) {
        let Ok(play) = self.playing(conn) else { return };
        let Some((item, species, creature, level)) = self.creature_of(&play.save) else { return };
        let (at, me, tick) = (play.at, play.me, self.tick);
        let hunger = (self.creatures.common.hunger_s * SECOND as f32) as u64;
        let Ok(play) = self.playing_mut(conn) else { return };
        play.mood.along += passed;
        if play.mood.along >= hunger && item.food > 0 {
            play.mood.along = 0;
            play.save.worn.entry(SLOT.into()).and_modify(|i| i.food -= 1);
            if item.food == 1 {
                self.creature_says(conn, Occasion::Starved);
                // What it does for its owner by being there ends too.
                drop(self.refresh(conn, false));
            } else {
                self.send_sheet(conn);
            }
        }
        for (over, occasion) in [(false, Occasion::Rested), (true, Occasion::RestedOver)] {
            let which = usize::from(over);
            let Ok(play) = self.playing_mut(conn) else { return };
            if play.mood.tells[which] && tick >= play.mood.ready[which] {
                play.mood.tells[which] = false;
                self.creature_says(conn, occasion);
            }
        }
        if BOBOS.contains(&species) {
            self.cry(conn, at, me, &creature);
        }
        if species == AMY && item.food > 0 {
            self.fetch(conn, at, me, &creature, level);
        }
        let Ok(play) = self.playing(conn) else { return };
        if play.mood.chats == 0 || tick >= play.mood.chats {
            let first = play.mood.chats == 0;
            let dungeon = matches!(at, Where::Run(..));
            let [least, most] = self.creatures.common.chatter_s[usize::from(dungeon)];
            let wait = least + (most - least) * self.rng.below(1000) as f32 / 1000.0;
            if let Ok(play) = self.playing_mut(conn) {
                play.mood.chats = tick + (wait * SECOND as f32) as u64;
            }
            if !first {
                self.chat(conn, at, me, species, item.food);
            }
        }
    }

    /// It says something for no reason.
    fn chat(&mut self, conn: Conn, at: Where, me: Id, species: i32, food: u8) {
        if self.playing(conn).is_ok_and(|p| p.mood.cry.is_some()) {
            return;
        }
        let around = match at {
            Where::Town(town, _) => Around { town, food, ..Around::default() },
            Where::Run(run, _) => {
                let enemies = self.scenes.get(&at).is_some_and(|s| s.room.enemies_left(CHARACTERS) > 0);
                let tally = self.runs.get(&run).map(|r| (r.tally.hits(me), r.tally.rank() as u8));
                let (hits, rank) = tally.unwrap_or_default();
                Around { dungeon: true, food, enemies, hits, rank, ..Around::default() }
            }
        };
        let lines = self.creatures.kinds.get(&species).map(|k| k.chatter.idle(around)).unwrap_or_default();
        if !lines.is_empty() {
            let text = lines[self.rng.below(lines.len() as u32) as usize].to_owned();
            self.broadcast(at, &ToClient::CreatureSays { id: me, text, cries: false });
        }
    }

    fn cry(&mut self, conn: Conn, at: Where, me: Id, creature: &Creature) {
        let tick = self.tick;
        let every = creature.numbers.get(2).map_or(5000, |ms| *ms as u64) * SECOND / 1000;
        let Ok(play) = self.playing_mut(conn) else { return };
        let Some((text, until, next)) = &mut play.mood.cry else { return };
        if tick >= *until {
            play.mood.cry = None;
        } else if tick >= *next {
            *next = tick + every;
            let text = text.clone();
            self.broadcast(at, &ToClient::CreatureSays { id: me, text, cries: false });
        }
    }

    /// Amy runs for the gold and gear that lie around.
    fn fetch(&mut self, conn: Conn, at: Where, me: Id, creature: &Creature, level: u8) {
        let Ok(play) = self.playing(conn) else { return };
        if !matches!(at, Where::Run(..)) {
            return;
        }
        if let Some((id, there)) = play.mood.errand {
            if self.tick < there {
                return;
            }
            if let Ok(play) = self.playing_mut(conn) {
                play.mood.errand = None;
            }
            let lies = self.scenes.get(&at).is_some_and(|s| s.drops.iter().any(|d| d.id == id));
            if lies && !self.take_drop(conn, at, me, id) {
                // Too much to carry: wait a little before trying again.
                let text = creature.words.first().cloned().unwrap_or_default();
                self.broadcast(at, &ToClient::CreatureSays { id: me, text, cries: false });
                let later = self.tick + SECOND * 10;
                if let Ok(play) = self.playing_mut(conn) {
                    play.mood.errand = Some((0, later));
                }
            }
            return;
        }
        let Some(scene) = self.scenes.get(&at) else { return };
        let Some(owner) = scene.room.actors.get(&me).filter(|a| a.alive()) else { return };
        let sees = creature.numbers.get(usize::from(creature.knows(true, level))).copied().unwrap_or(150.0);
        let gear = |index: i32| matches!(self.store.get(index), Ok(Goods::Equipment(_)));
        let wants = |d: &&Drop| match d.what {
            Loot::Gold(_) => true,
            Loot::Item(index) => gear(index),
        };
        let far = |d: &Drop| (d.pos[0] - owner.pos[0]).hypot(d.pos[1] - owner.pos[1]);
        let mine = scene.drops.iter().filter(|d| d.owner.is_none_or(|o| o == me)).filter(wants);
        let Some(next) = mine.filter(|d| far(d) <= sees).min_by(|a, b| far(a).total_cmp(&far(b))) else { return };
        let (id, to) = (next.id, next.pos);
        let there = self.tick + (far(next) / creature.speed[0].max(1.0) * SECOND as f32) as u64 + SECOND / 4;
        if let Ok(play) = self.playing_mut(conn) {
            play.mood.errand = Some((id, there));
        }
        self.broadcast(at, &ToClient::CreatureGoes { id: me, to });
    }
}
