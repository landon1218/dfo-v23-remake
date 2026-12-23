//! Somebody strong goes through every dungeon there is, as fast as the game can be worked out.
//! `DUNGEONS=11,12` takes only those, `SEED=7` another way through them, `JOBS=3` that many at once.

mod bot;

use bot::*;
use dfo_data::{Content, Dungeon, Feat, Goal, Map, Quest, Target};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
    sync::{Arc, Mutex},
};

/// What became of one kind of enemy.
#[derive(Default)]
struct Foe {
    met: BTreeSet<u32>,
    /// How long one of them stood close to the player.
    near: f32,
    hits: usize,
}

/// A quest that a dungeon has rooms of its own for, and the least difficulty for them.
type Errand = Option<(i32, u8)>;

fn go_through(content: Arc<Content>, dungeon: i32, (town, area): (i32, i32), seed: u32, errand: Errand) -> String {
    let done = |q: &i32| errand.is_none_or(|(quest, _)| quest != *q);
    let quests: Vec<i32> = content.list("quest/quest.usa.lst").unwrap().into_keys().filter(done).collect();
    let goal = errand.map(|(quest, _)| Quest::load(&content, &content.list("quest/quest.usa.lst").unwrap()[&quest]).unwrap().goal);
    let on = errand.zip(goal.as_ref()).map_or(String::new(), |((quest, _), goal)| {
        let parts = if let Goal::Hunt(prey) = goal { prey.len() } else { 1 };
        format!(r#""{quest}":{:?}"#, vec![0; parts])
    });
    // The quest may ask for more than its rooms do.
    let asked = match &goal {
        Some(Goal::Hunt(prey)) => prey.iter().filter_map(|p| p.difficulty).max(),
        Some(Goal::Clear { difficulty, .. }) => *difficulty,
        _ => None,
    };
    let difficulty = errand.map_or(0, |(_, difficulty)| difficulty.max(asked.unwrap_or(0)));
    let opened = if difficulty > 0 { format!(r#""{dungeon}":{difficulty}"#) } else { String::new() };
    // Where only a few Tokens can be used one has to last longer.
    let file = &content.list("dungeon/dungeon.usa.lst").unwrap()[&dungeon];
    let tough = if errand.is_some() || Dungeon::load(&content, file).unwrap().coins.is_some() { 60_000 } else { 0 };
    let save = format!(
        r#"{{"name":"Hero","job":0,"exp":90000000,"town":{town},"area":{area},"tokens":500,"grown":{{"hp max":{tough}}},"quests_done":{quests:?},
        "quests":{{{on}}},"opened":{{{opened}}},"bag":[[4183,1],[4083,1],[3209,1]],"worn":{{"coat":{{"index":11665,"count":1,"wear":0,"upgrade":0}},"pants":{{"index":13678,"count":1,"wear":0,"upgrade":0}},"shoulder":{{"index":15641,"count":1,"wear":0,"upgrade":0}},"shoes":{{"index":19641,"count":1,"wear":0,"upgrade":0}},"weapon":{{"index":{SWORD},"count":1,"wear":0,"upgrade":12}}}}}}"#
    );
    let mut bot = Bot::over(Wire::near(content, &save, seed), Arc::new(Content::open(client(), vec![root().join("content")]).unwrap()));
    bot.enter_the_game();
    let gate = bot.map.as_ref().unwrap().move_areas.iter().find(|a| a.to.is_none()).unwrap().rect;
    let [x, y] = [gate[0] + gate[2] / 2.0, gate[1] + gate[3] / 2.0];
    bot.until("reach the gate", 60, |b| !b.gate.is_empty(), |b| b.toward(x, y, [2.0, 2.0]));
    bot.rooms.clear();
    // Whoever has to be brought through alive is taken straight there.
    let escort = matches!(&goal, Some(Goal::Room { rescue, .. }) if !rescue.is_empty());
    let room = if let Some(Goal::Room { map, .. }) = &goal { Some(*map) } else { None };
    bot.thorough = errand.is_some() && room.is_none();
    bot.plan = room.map(|_| Dungeon::load(&bot.content, file).unwrap());
    let maps = bot.content.list("map/map.usa.lst").unwrap();
    let waits = |map: &i32| maps.get(map).and_then(|m| Map::load(&bot.content, m).ok()).is_some_and(|m| m.fighters.iter().any(|f| f.friend));
    let mazes = bot.plan.iter().flat_map(|p| &p.mazes).filter(|m| m.quest.map(|q| q.0) == errand.map(|e| e.0));
    let sought = |map: &i32| if escort { waits(map) } else { room == Some(*map) };
    bot.friend_at = mazes.flat_map(|m| &m.fixed).find(|(_, there)| there.iter().any(sought)).map(|(at, _)| *at);
    if let Some(Goal::Hunt(prey)) = &goal {
        bot.breaks = prey.iter().filter_map(|p| if let Target::Object(n) = p.who { Some(n) } else { None }).collect();
    }
    bot.enter_at(dungeon, difficulty);
    let began = bot.wire.seconds();
    bot.watch = Some(Box::default());
    let end = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let fallen = |b: &Bot, a: &dfo_protocol::ActorFrame| {
            a.state == dfo_sim::State::Dead && matches!(b.known.get(&a.id).map(|c| &c.look), Some(dfo_protocol::Look::Fighter { enemy: false, .. }))
        };
        let lost = |b: &Bot| escort && b.actors.values().any(|a| fallen(b, a));
        bot.explore(|b| b.cleared.is_some() || lost(b));
        assert!(bot.cleared.is_some(), "{LOST}: {}", bot.situation());
        // What is to be brought is not in every monster, and some quests ask how well one does.
        let sure = matches!(goal, Some(Goal::Hunt(_) | Goal::Room { .. } | Goal::Clear { how: Feat::Any, .. }));
        let Some((quest, _)) = errand.filter(|_| sure) else { return };
        // The news of the quest comes after that of the end.
        let counted = |b: &Bot| b.quest(quest).is_some_and(|q| q.ready || q.progress.iter().any(|n| *n > 0));
        let end = bot.wire.seconds() + 3.0;
        while bot.wire.seconds() < end && !counted(&bot) {
            bot.hear();
        }
        assert!(counted(&bot), "it did not count for quest {quest}: {:?}; {}", bot.quest(quest), bot.situation());
    }));
    let watch = bot.watch.take().unwrap();
    let mut foes: BTreeMap<String, Foe> = BTreeMap::new();
    for (id, seen) in watch.0 {
        let foe = foes.entry(seen.what).or_default();
        foe.met.insert(id);
        foe.near += seen.near;
        foe.hits += seen.hits;
    }
    let mut out = format!(
        "dungeon {dungeon}{} seed {seed}: {} after {:.0} s, {} rooms, {} hits given, {} taken, {} deaths\n",
        errand.map_or(String::new(), |(quest, _)| format!(" quest {quest}")),
        if end.is_ok() { "CLEARED" } else { "STUCK" },
        bot.wire.seconds() - began,
        bot.rooms.len(),
        bot.dealt,
        bot.hurt,
        watch.1,
    );
    if let Err(why) = end {
        let why = why.downcast_ref::<String>().cloned().unwrap_or_default();
        out += &format!("  why: {}\n  rooms: {:?}\n", &why[..why.len().min(20_000)], bot.rooms);
    }
    for (what, foe) in foes {
        out += &format!("  {what}: {} met, near for {:.0} s, {} hits\n", foe.met.len(), foe.near, foe.hits);
    }
    out
}

/// Whoever has to be brought through alive falls to a few blows, and this hero does not look after them: only whether
/// there is a way through is asked here.
fn toughen(content: &Content, folder: &Path, quests: impl Iterator<Item = i32>) {
    let (listed, fighters) = (content.list("quest/quest.usa.lst").unwrap(), dfo_data::fighter_list(content).unwrap());
    for quest in quests {
        let Goal::Room { rescue, .. } = Quest::load(content, &listed[&quest]).unwrap().goal else { continue };
        for file in rescue.iter().filter_map(|who| fighters.get(who)) {
            const RATES: &str = "[character status rate]";
            let text = content.text(file).unwrap();
            let (before, after) = text.split_once(RATES).unwrap();
            // The first of them is that of health.
            let rest = after.trim_start().trim_start_matches(|c: char| c.is_ascii_digit() || c == '.');
            let changed = folder.join(file);
            std::fs::create_dir_all(changed.parent().unwrap()).unwrap();
            std::fs::write(changed, format!("{before}{RATES}\n200 {rest}")).unwrap();
        }
    }
}

/// Go through all of these, several at once, and see to it that each comes to its end.
fn all_of(sharp: i32, list: impl Fn(&Content) -> Vec<(i32, Errand)>) {
    let content = Content::open(client(), vec![root().join("content")]).unwrap();
    let sword = sharpen(&content, sharp);
    toughen(&content, &sword, list(&content).into_iter().filter_map(|(_, errand)| Some(errand?.0)));
    let content = Arc::new(Content::open(client(), vec![root().join("content"), sword.clone()]).unwrap());
    let number = |name: &str, or: u32| std::env::var(name).ok().and_then(|n| n.parse().ok()).unwrap_or(or);
    let only: Option<Vec<i32>> =
        std::env::var("DUNGEONS").ok().map(|list| list.split(',').filter_map(|n| n.trim().parse().ok()).collect());
    let gates = gates(&content);
    let wanted = |(d, _): &(i32, Errand)| gates.contains_key(d) && only.as_ref().map_or(*d != TOWER, |o| o.contains(d));
    let left: Mutex<Vec<(i32, Errand)>> = Mutex::new(list(&content).into_iter().filter(wanted).rev().collect());
    let stuck = Mutex::new(Vec::new());
    std::thread::scope(|all| {
        for _ in 0..number("JOBS", 3) {
            all.spawn(|| {
                while let Some((dungeon, errand)) = { left.lock().unwrap().pop() } {
                    let (content, gate) = (content.clone(), gates[&dungeon]);
                    let seed = number("SEED", 1);
                    let go = |seed: u32| {
                        let content = content.clone();
                        let went = std::thread::spawn(move || go_through(content, dungeon, gate, seed, errand)).join();
                        went.unwrap_or_else(|e| {
                            let why = e.downcast_ref::<String>().cloned().unwrap_or_default();
                            format!("dungeon {dungeon} seed {seed}: STUCK before it began: {}\n", &why[..why.len().min(600)])
                        })
                    };
                    // Not everybody who is brought along gets through at the first try, and some fights are lost. What
                    // cannot be done at all fails each time.
                    let mut went = go(seed);
                    for n in 1..20 {
                        let more = if went.contains(LOST) { 20 } else { 4 };
                        if errand.is_none() || !went.contains("STUCK") || n >= more {
                            break;
                        }
                        println!("dungeon {dungeon} {errand:?}: try {n} failed");
                        went = go(seed + 100 * n);
                    }
                    print!("{went}");
                    if went.contains("STUCK") {
                        stuck.lock().unwrap().push((dungeon, errand));
                    }
                }
            });
        }
    });
    std::fs::remove_dir_all(sword).unwrap();
    let stuck = stuck.into_inner().unwrap();
    assert!(stuck.is_empty(), "not finished: {stuck:?}");
}

#[test]
fn every_dungeon_can_be_finished() {
    all_of(10, |content| gates(content).into_keys().map(|d| (d, None)).collect());
}

/// Those with rooms of their own for a quest, by someone who is on it.
#[test]
fn every_quest_layout_can_be_finished() {
    // Many ask for the harder difficulties.
    all_of(40, |content| {
        let mut all = BTreeSet::new();
        for (n, path) in content.list("dungeon/dungeon.usa.lst").unwrap() {
            let Ok(dungeon) = Dungeon::load(content, &path) else { continue };
            let quests = dungeon.mazes.iter().filter_map(|m| m.quest);
            all.extend(quests.map(|(quest, least)| (n, Some((quest, least.unwrap_or(0))))));
        }
        let listed = content.list("quest/quest.usa.lst").unwrap();
        all.into_iter().filter(|(_, errand)| errand.is_some_and(|(quest, _)| listed.contains_key(&quest))).collect()
    });
}

/// What is said when a run ends because somebody fell who was to be brought through.
const LOST: &str = "who came along is dead";
/// The Tower of Illusion takes an hour; `play_through` climbs a short one.
const TOWER: i32 = 11001;
