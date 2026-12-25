//! Every quest that somebody in a town offers: it can be accepted, and once done it is paid for.

mod bot;

use bot::*;
use dfo_data::{Content, Goal, Grade, List, Map, Quest, Reward, Tables, Town, quest_list};
use dfo_protocol::*;
use dfo_sim::Control;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, Mutex},
};

const JOBS: [&str; 6] = ["swordman", "fighter", "gunner", "mage", "priest", "at gunner"];
const VICTORY_POINTS: i32 = 2;
/// Quests of places that are not in this version, which the server leaves out.
const LEFT_OUT: usize = 102;

struct World {
    content: Arc<Content>,
    /// What it takes to reach level 2, 3 and so on.
    exp: Vec<i64>,
    quests: BTreeMap<i32, Quest>,
    /// Where everybody stands: town and area.
    homes: BTreeMap<i32, (i32, i32)>,
    stackable: List,
    equipment: List,
}

/// Who does it, and where.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Visit {
    town: i32,
    area: i32,
    job: usize,
    grow_type: i32,
    level: u32,
}

fn world() -> World {
    let content = Arc::new(Content::open(client(), vec![root().join("content")]).unwrap());
    let mut homes = BTreeMap::new();
    for (town, path) in content.list("town/town.usa.lst").unwrap() {
        let Ok(place) = Town::load(&content, &path) else { continue };
        for area in place.areas {
            let Ok(map) = Map::load(&content, &area.map) else { continue };
            for (npc, ..) in map.npcs {
                homes.entry(npc).or_insert((town, area.index));
            }
        }
    }
    let load = |(n, path): (i32, String)| Some((n, Quest::load(&content, &path).ok()?));
    let quests = quest_list(&content).unwrap().into_iter().filter_map(load).collect();
    let list = |kind: &str| content.list(&format!("{kind}/{kind}.usa.lst")).unwrap();
    let (stackable, equipment) = (list("stackable"), list("equipment"));
    World { quests, homes, stackable, equipment, exp: Tables::load(&content).unwrap().exp, content }
}

impl World {
    /// Those that anybody can have, each where this person stands, a few at a time.
    fn visits(&self, whom: impl Fn(&Quest) -> i32) -> Vec<(Visit, Vec<i32>)> {
        let mut all: BTreeMap<Visit, Vec<i32>> = BTreeMap::new();
        for (n, q) in self.quests.iter().filter(|(_, q)| !q.withdrawn && !q.event && q.creature.is_none()) {
            let Some(&(town, area)) = self.homes.get(&whom(q)) else { continue };
            let grow_type = q.grow_type.unwrap_or(0);
            let Some(job) = (0..6).find(|j| q.suits(JOBS[*j], grow_type, q.levels.0)) else { continue };
            let level = q.levels.1.min(self.exp.len() as u32 + 1);
            all.entry(Visit { town, area, job, grow_type, level }).or_default().push(*n);
        }
        // Whoever is to have one quest may not have done those that come instead of it, which others may need.
        let near = |a: &i32, b: &i32| {
            let (q, other) = (&self.quests[a], &self.quests[b].against);
            q.after.iter().flatten().any(|n| n == b || other.contains(n)) || q.against.contains(b)
        };
        let mut lots: Vec<(Visit, Vec<i32>)> = Vec::new();
        for (visit, list) in all {
            let first = lots.len();
            for quest in list {
                let fits = |some: &Vec<i32>| some.len() < 10 && !some.iter().any(|n| near(n, &quest) || near(&quest, n));
                match lots[first..].iter_mut().find(|(_, some)| fits(some)) {
                    Some((_, some)) => some.push(quest),
                    None => lots.push((visit, vec![quest])),
                }
            }
        }
        lots
    }

    /// Somebody who has done everything but these, on some quests that are as good as done.
    fn someone(&self, visit: Visit, but: &[i32], on: &[i32]) -> String {
        let mut bag: BTreeMap<i32, u32> = BTreeMap::new();
        let mut states = Vec::new();
        for n in on {
            let parts = match &self.quests[n].goal {
                Goal::Bring(things) => {
                    things.iter().for_each(|(item, count)| *bag.entry(*item).or_default() += count);
                    1
                }
                Goal::Hunt(prey) => prey.len(),
                _ => 1,
            };
            states.push(format!(r#""{n}":{:?}"#, vec![1000; parts]));
        }
        let medals = bag.remove(&VICTORY_POINTS).unwrap_or(0);
        let gold = bag.remove(&0).unwrap_or(0) + 1000;
        let bag: Vec<(i32, u32)> = bag.into_iter().collect();
        let bag = bag.iter().map(|(item, n)| format!("[{item},{n}]")).collect::<Vec<_>>().join(",");
        let barred: BTreeSet<i32> = but.iter().flat_map(|n| &self.quests[n].against).copied().collect();
        let done: Vec<i32> = self.quests.keys().filter(|n| !but.contains(n) && !barred.contains(n)).copied().collect();
        let Visit { town, area, job, grow_type, level } = visit;
        let exp = if level < 2 { 0 } else { self.exp[level as usize - 2] };
        format!(
            r#"{{"name":"Hero","job":{job},"grow_type":{grow_type},"exp":{exp},"town":{town},"area":{area},"gold":{gold},"medals":{medals},
            "duel_points":100000000,"quests_done":{done:?},"quests":{{{}}},"bag":[{bag}]}}"#,
            states.join(",")
        )
    }
}

/// `None` if it went well.
fn answer(bot: &mut Bot, message: ToServer, good: &str) -> Option<String> {
    (bot.refused.clear(), bot.notices.clear());
    bot.send(message);
    let heard = |b: &Bot| !b.refused.is_empty() || b.notices.iter().any(|n| n.contains(good));
    bot.until("be answered", 5, heard, |_| Control::default());
    bot.refused.first().cloned()
}

/// Several games at once, each with somebody for every visit, and what went wrong in the end.
fn all_of(world: &World, visits: &[(Visit, Vec<i32>)], on_them: bool, go: impl Fn(&mut Bot, Visit, &[i32]) -> Vec<String> + Sync) -> Vec<String> {
    let wrong = Mutex::new(Vec::new());
    std::thread::scope(|threads| {
        for part in visits.chunks(visits.len().div_ceil(3)) {
            let (go, wrong) = (&go, &wrong);
            threads.spawn(move || {
                let saves: Vec<String> = part.iter().map(|(v, some)| world.someone(*v, some, if on_them { some } else { &[] })).collect();
                let wire = Wire::near_with(world.content.clone(), &saves, 1);
                let mut next = Some(Bot::over(wire, world.content.clone()));
                for (visit, some) in part {
                    let mut bot = next.take().unwrap();
                    bot.enter_the_game();
                    let found = go(&mut bot, *visit, some);
                    wrong.lock().unwrap().extend(found);
                    next = bot.next();
                }
            });
        }
    });
    wrong.into_inner().unwrap()
}

fn judge(what: &str, total: usize, wrong: Vec<String>) {
    let (absent, wrong): (Vec<_>, Vec<_>) = wrong.into_iter().partition(|w| w.contains("There is no such quest."));
    println!("{total} quests, {} of them left out, the others {what}", absent.len());
    assert!(total > 800 && absent.len() <= LEFT_OUT, "{absent:#?}");
    assert!(wrong.is_empty(), "{} of {total}: {wrong:#?}", wrong.len());
}

#[test]
fn every_quest_can_be_accepted() {
    let world = world();
    let visits = world.visits(|q| q.giver);
    let total: usize = visits.iter().map(|(_, some)| some.len()).sum();
    let wrong = all_of(&world, &visits, false, |bot, visit, some| {
        let mut wrong = Vec::new();
        for &quest in some {
            let q = &world.quests[&quest];
            if let Some(no) = answer(bot, ToServer::AcceptQuest { quest }, "You have accepted") {
                wrong.push(format!("{quest} {} as {visit:?}: {no}", q.name));
                continue;
            }
            // In town nearly all can be given up again; those that are only a walk may be done already.
            let done = bot.quest(quest).is_some_and(|s| s.ready);
            if let Some(no) = answer(bot, ToServer::AbandonQuest { quest }, "You have abandoned")
                && !done
            {
                wrong.push(format!("{quest} {} as {visit:?}: {no}", q.name));
            }
        }
        wrong
    });
    judge("accepted", total, wrong);
}

#[test]
fn every_quest_is_paid_for() {
    let world = world();
    let visits = world.visits(|q| q.taker);
    let total: usize = visits.iter().map(|(_, some)| some.len()).sum();
    let wrong = all_of(&world, &visits, true, |bot, visit, some| {
        let mut wrong = Vec::new();
        for &quest in some {
            let q = &world.quests[&quest];
            let what = |why: String| format!("{quest} {} as {visit:?}: {why}", q.name);
            let before = bot.sheet.clone();
            if let Some(no) = answer(bot, ToServer::FinishQuest { quest, choice: 0 }, "You have completed") {
                wrong.push(what(format!("{no} {:?} {:?}", q.goal, bot.quest(quest))));
                continue;
            }
            bot.until("see it gone", 5, |b| b.quest(quest).is_none(), |_| Control::default());
            match &q.reward {
                Reward::Items(items) if q.instead.is_none() => {
                    // Some creatures' stones are not in this version.
                    let there = |item: &i32| world.stackable.contains_key(item) || world.equipment.contains_key(item);
                    let missing: Vec<i32> = items.iter().chain(q.choices.first()).map(|(item, _)| *item)
                        .filter(|item| *item != 0 && there(item) && bot.carries(*item) == 0).collect();
                    if !missing.is_empty() {
                        wrong.push(what(format!("did not get {missing:?}")));
                    }
                }
                Reward::Class(class) if i32::from(bot.sheet.grow_type) != *class => wrong.push(what("no new class".into())),
                Reward::Awakening(_) if !bot.notices.iter().any(|n| n.contains("Awakening complete")) => wrong.push(what("not awakened".into())),
                _ => {}
            }
            if let Some(letter) = q.letter.as_ref().filter(|l| l.after)
                && !bot.mail.iter().any(|m| m.from == letter.title)
            {
                wrong.push(what("no letter came".into()));
            }
            if let Goal::Bring(things) = &q.goal
                && let Some((_, count)) = things.iter().find(|(item, _)| *item == VICTORY_POINTS)
                && bot.sheet.medals + count != before.medals
            {
                wrong.push(what("the Victory Points were not taken".into()));
            }
            if q.grade != Grade::Repeat && bot.sheet.exp < before.exp {
                wrong.push(what("lost experience".into()));
            }
        }
        wrong
    });
    judge("paid for", total, wrong);
}

/// Some quests bring the next one with them, without a word to whoever has it.
#[test]
fn some_quests_lead_right_on() {
    let world = world();
    let mut seen = 0;
    for (visit, some) in world.visits(|q| q.taker) {
        for n in some {
            // At the end of a chain they name the first quest of another class.
            let follows = |next: &i32| world.quests.get(next).is_some_and(|q| q.after.contains(&vec![n]));
            let Some(next) = world.quests[&n].next.filter(follows) else { continue };
            let wire = Wire::near_with(world.content.clone(), &[world.someone(visit, &[n, next], &[n])], 1);
            let mut bot = Bot::over(wire, world.content.clone());
            bot.enter_the_game();
            assert_eq!(answer(&mut bot, ToServer::FinishQuest { quest: n, choice: 0 }, "You have completed"), None, "{n}");
            bot.until("be on the next one", 5, |b| b.quest(next).is_some() && b.quest(n).is_none(), |_| Control::default());
            seen += 1;
        }
    }
    println!("{seen} quests lead right on to another");
    assert!(seen >= 13, "{seen}");
}
