//! Whether every quest that is offered can be done: that its people stand somewhere, its targets are found in the
//! dungeons it names, its things can be had, its rooms can turn up and the quests before it can be done too.

use crate::Env;
use anyhow::Result;
use dfo_data::{Command, Dungeon, Find, Goal, Goods, GoodsList, Inside, Map, MapIndex, Monster, Quest, Reward, Service, Shop, Target, Town, Value, WorldMap, quest_list};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// They come from duels, and count as an item.
const VICTORY_POINTS: i32 = 2;

/// Who and what can turn up in a dungeon.
#[derive(Default)]
struct Crowd {
    found: BTreeSet<Target>,
}

impl Crowd {
    fn add(&mut self, map: &Map) {
        self.found.extend(map.monsters.iter().chain(&map.guards).map(|m| Target::Monster(m.index)));
        self.found.extend(map.fighters.iter().map(|f| Target::Character(f.index)));
        for object in &map.objects {
            self.found.insert(Target::Object(object.index));
            for inside in &object.inside {
                match inside {
                    Inside::Monster { index, .. } => drop(self.found.insert(Target::Monster(*index))),
                    Inside::Object { index, .. } => drop(self.found.insert(Target::Object(*index))),
                    Inside::Items { .. } => {}
                }
            }
        }
    }

    /// Whom those who are there call: numbers after `summon(` in programs of ours, or in the original's scripts.
    fn add_called(&mut self, called: &HashMap<i32, BTreeSet<i32>>) {
        loop {
            let more: Vec<Target> = self
                .found
                .iter()
                .filter_map(|t| if let Target::Monster(n) = t { called.get(n) } else { None })
                .flatten()
                .map(|n| Target::Monster(*n))
                .filter(|t| !self.found.contains(t))
                .collect();
            if more.is_empty() {
                return;
            }
            self.found.extend(more);
        }
    }

    fn has(&self, who: Target) -> bool {
        who == Target::Anyone || self.found.contains(&who)
    }
}

/// What a number of a script can come to, where that is plain.
fn kinds(value: &Value) -> Vec<i32> {
    let text = format!("{value:?}");
    text.split(|c: char| !c.is_ascii_digit() && c != '.').filter_map(|n| Some(n.parse::<f64>().ok()? as i32)).collect()
}

/// For each monster the others that it can call.
fn callers(env: &Env) -> Result<HashMap<i32, BTreeSet<i32>>> {
    let mut called = HashMap::new();
    for (index, path) in env.content.list("monster/monster.usa.lst")? {
        let ours = env.root.join("content/remake").join(path.replace(".mob", ".rhai"));
        let mut numbers = BTreeSet::new();
        if let Ok(text) = std::fs::read_to_string(ours) {
            for part in text.split("summon(").skip(1) {
                let digits: String = part.chars().take_while(char::is_ascii_digit).collect();
                numbers.extend(digits.parse::<i32>().ok());
            }
            // Some take the kind from their file, where it is one number among others.
            if text.contains("summon(me.number") {
                numbers.extend(env.library.monster(index, 30, 0).into_iter().flat_map(|b| b.numbers.iter().map(|n| *n as i32).collect::<Vec<_>>()));
            }
        }
        if let Ok(body) = env.library.monster(index, 30, 0) {
            for command in body.scripts.values().flat_map(|s| s.behaviors.iter().flatten()) {
                if let Command::SummonMonster(spawn) = command {
                    numbers.extend(kinds(&spawn.index));
                }
            }
        }
        if !numbers.is_empty() {
            called.insert(index, numbers);
        }
    }
    Ok(called)
}

pub fn run(env: &Env) -> Result<bool> {
    let content = &env.content;
    let present = |list: &str| -> Result<Vec<(i32, String)>> {
        Ok(content.list(list)?.into_iter().filter(|(_, p)| content.exists(p)).collect())
    };
    let (goods, maps) = (GoodsList::load(content)?, content.list("map/map.usa.lst")?);
    let exists = |item: i32| goods.equipment.contains_key(&item) || goods.stackables.contains_key(&item);
    let index = MapIndex::load(content)?;
    let called = callers(env)?;

    // Taking equipment apart yields some things.
    let taken = content.script("etc/disjoint.etc")?;
    let mut had: BTreeSet<i32> =
        ["cube index", "additional result"].iter().filter_map(|t| taken.numbers(t)).flatten().map(|n| n as i32).collect();
    let mut shown = BTreeSet::new();
    for (_, path) in present("worldmap/worldmap.usa.lst")? {
        shown.extend(WorldMap::load(content, &path)?.dungeons.into_iter().map(|d| d.0));
    }
    let monsters = content.list("monster/monster.usa.lst")?;
    let cards = dfo_data::Enchanting::load(content)?.drops;
    // Things any monster may leave, by level.
    let dropped = content.script("etc/worlddrop.etc")?.numbers("world drop").unwrap_or_default();
    for row in dropped.split(|n| *n < 0.0).filter(|r| r.len() > 3) {
        had.extend(row[2..].chunks_exact(2).filter(|p| p[1] > 0.0).map(|p| p[0] as i32));
    }
    let mut used: BTreeSet<String> = BTreeSet::new();
    let mut crowds: BTreeMap<i32, Crowd> = BTreeMap::new();
    for (number, path) in present("dungeon/dungeon.usa.lst")? {
        let dungeon = Dungeon::load(content, &path)?;
        let mut rooms: BTreeSet<String> = BTreeSet::new();
        for maze in &dungeon.mazes {
            for (y, x) in (0..maze.size[1]).flat_map(|y| (0..maze.size[0]).map(move |x| (y, x))) {
                if maze.door(x, y) != 0 {
                    let bosses = [true, false].into_iter().filter(|boss| !boss || maze.bosses.contains(&[x, y]));
                    let here = bosses.flat_map(|boss| index.at(number, maze, [x, y], boss));
                    rooms.extend(here.map(str::to_owned));
                }
            }
        }
        let floors = dungeon.tower.iter().flat_map(|t| t.floors.clone()).chain(dungeon.hell.map(|h| h.map));
        rooms.extend(floors.filter_map(|n| maps.get(&n).cloned()));
        used.extend(rooms.iter().cloned());
        let crowd = crowds.entry(number).or_default();
        for room in rooms.iter().filter(|r| content.exists(r)) {
            crowd.add(&Map::load(content, room)?);
        }
        crowd.add_called(&called);
        if !shown.contains(&number) {
            continue;
        }
        had.extend(dungeon.hidden.iter().flat_map(|(_, list)| list).map(|(item, _)| *item));
        for who in &crowd.found {
            let Target::Monster(n) = who else { continue };
            had.extend(cards.get(n).into_iter().flatten().map(|(item, _)| *item));
            let Some(m) = monsters.get(n).and_then(|p| Monster::load(content, p).ok()) else { continue };
            had.extend(m.drops.iter().chain(&m.champion_drops).map(|d| d.0).chain(m.lone_drops.iter().map(|d| d.0)));
        }
    }

    let mut people = BTreeSet::new();
    for (_, path) in present("town/town.usa.lst")? {
        for area in Town::load(content, &path)?.areas.iter().filter(|a| content.exists(&a.map)) {
            people.extend(Map::load(content, &area.map)?.npcs.iter().map(|n| n.0));
        }
    }
    let mut sold = BTreeSet::new();
    for (_, path) in present("itemshop/itemshop.usa.lst")? {
        sold.extend(Shop::load(content, &path)?.shelf.into_iter().flatten());
    }
    let quests: BTreeMap<i32, Quest> =
        quest_list(content)?.into_iter().filter_map(|(n, p)| Some((n, Quest::load(content, &p).ok()?))).collect();
    let listed = quests.values().filter(|q| !q.withdrawn && !q.event).count();
    // The server leaves out the same ones.
    let room = |map: i32| maps.get(&map).is_some_and(|p| content.exists(p));
    let possible = |q: &Quest| q.possible(|d| crowds.contains_key(&d), exists, room);
    let mut offered: BTreeMap<_, _> =
        quests.iter().filter(|(_, q)| !q.withdrawn && !q.event && possible(q)).map(|(n, q)| (*n, q)).collect();
    let placed = offered.len();
    // Many continue a story whose beginning was withdrawn, so nobody can get to them.
    loop {
        let reached = |q: &Quest| q.after.is_empty() || q.after.iter().any(|set| set.iter().all(|b| offered.contains_key(b)));
        let lost: Vec<i32> = offered.iter().filter(|(_, q)| !reached(q)).map(|(n, _)| *n).collect();
        if lost.is_empty() {
            break;
        }
        offered.retain(|n, _| !lost.contains(n));
    }
    let mut given = BTreeSet::new();
    for q in offered.values() {
        given.extend(q.gives.iter().chain(&q.choices).map(|(item, _)| *item));
        if let Reward::Items(items) = &q.reward {
            given.extend(items.iter().map(|(item, _)| *item));
        }
        given.extend(q.finds.iter().map(|f| f.item));
    }
    had.extend(given.iter().chain(&sold));
    // What is made of other things, or comes out of them.
    let mut made = Vec::new();
    for item in goods.stackables.keys() {
        let Ok(Goods::Stackable(s)) = goods.read(content, *item) else { continue };
        // Recipes are among what monsters leave.
        if s.kind == "recipe" && s.creation_rate.is_some_and(|r| r > 0) {
            had.insert(*item);
        }
        match &s.service {
            Some(Service::Craft { needs, makes }) => {
                let needs = needs.iter().map(|n| n.0).filter(|n| *n != 0).chain([*item]).collect::<Vec<_>>();
                made.push((needs, vec![makes.0]));
            }
            Some(Service::Open { draws, .. }) => {
                made.push((vec![*item], draws.iter().flat_map(|d| &d.rows).map(|p| p.item).collect()));
            }
            _ => {}
        }
    }
    loop {
        let before = had.len();
        for (needs, gives) in &made {
            if needs.iter().all(|n| had.contains(n)) {
                had.extend(gives);
            }
        }
        if had.len() == before {
            break;
        }
    }

    let mut wrong: BTreeMap<i32, Vec<String>> = BTreeMap::new();
    for (n, q) in &offered {
        let mut say = |what: String| wrong.entry(*n).or_default().push(what);
        for npc in BTreeSet::from([q.giver, q.taker]) {
            if npc >= 0 && !people.contains(&npc) {
                say(format!("nobody {npc} in any town"));
            }
        }
        // The room that appears for it counts too.
        let mut extra = Crowd::default();
        if let Some(a) = &q.apparition {
            match maps.get(&a.map).filter(|m| content.exists(m)) {
                Some(map) => extra.add(&Map::load(content, map)?),
                None => say(format!("no room {}", a.map)),
            }
            extra.add_called(&called);
        }
        let there = |who: Target, dungeon: Option<i32>| match dungeon {
            Some(d) => crowds.get(&d).is_some_and(|c| c.has(who)) || extra.has(who),
            None => crowds.values().any(|c| c.has(who)) || extra.has(who),
        };
        let open = |d: Option<i32>| d.is_none_or(|d| crowds.contains_key(&d) && shown.contains(&d));
        match &q.goal {
            Goal::Bring(things) => {
                for (item, _) in things.iter().filter(|(item, _)| *item != 0) {
                    if !exists(*item) {
                        say(format!("no item {item}"));
                    } else if !had.contains(item) && *item != VICTORY_POINTS {
                        let what = goods.read(content, *item).map(|g| format!("{:?}", g.tab())).unwrap_or_default();
                        say(format!("item {item} ({what}) neither found, given nor sold"));
                    }
                }
            }
            Goal::Clear { dungeon, .. } if !open(*dungeon) => say(format!("no way to dungeon {dungeon:?}")),
            Goal::Hunt(prey) => {
                for p in prey {
                    if !open(p.dungeon) {
                        say(format!("no way to dungeon {:?}", p.dungeon));
                    } else if !there(p.who, p.dungeon) {
                        say(format!("{:?} is not in dungeon {:?}", p.who, p.dungeon));
                    }
                }
            }
            Goal::Room { map, rescue } => match maps.get(map).filter(|m| content.exists(m)) {
                Some(path) => {
                    let room = Map::load(content, path)?;
                    let shows = q.apparition.is_some_and(|a| a.map == *map) || used.contains(path);
                    if !shows {
                        say(format!("room {map} never appears"));
                    }
                    // Those one brings along join in another room.
                    let near = |who: i32| room.dungeons.iter().any(|d| there(Target::Character(who), Some(*d)));
                    for who in rescue.iter().filter(|w| !near(**w)) {
                        say(format!("fighter {who} is not in the dungeon of room {map}"));
                    }
                }
                None => say(format!("no room {map}")),
            },
            Goal::Meet(npc) if !people.contains(npc) => say(format!("nobody {npc} in any town")),
            _ => {}
        }
        // One of those who have a thing is enough, at each difficulty by itself.
        for item in q.finds.iter().map(|f| f.item).collect::<BTreeSet<_>>() {
            let from: Vec<_> = q.finds.iter().filter(|f| f.item == item).collect();
            let works = |f: &&&Find| open(f.dungeon) && f.who.is_none_or(|who| there(who, f.dungeon));
            if !exists(item) {
                say(format!("no item {item}"));
            } else if !from.iter().any(|f| works(&f)) {
                say(format!("nobody has item {item}: {:?}", from.iter().map(|f| (f.who, f.dungeon)).collect::<Vec<_>>()));
            }
        }
    }
    // Then those that wait for one that cannot be done.
    let direct = wrong.len();
    loop {
        let stuck: Vec<i32> = offered
            .iter()
            .filter(|(n, q)| {
                let can = |set: &Vec<i32>| set.iter().all(|b| offered.contains_key(b) && !wrong.contains_key(b));
                !wrong.contains_key(*n) && !q.after.is_empty() && !q.after.iter().any(can)
            })
            .map(|(n, _)| *n)
            .collect();
        if stuck.is_empty() {
            break;
        }
        for n in stuck {
            wrong.entry(n).or_default().push(format!("comes after {:?}", quests[&n].after));
        }
    }
    println!(
        "{} quests, {listed} not withdrawn, {placed} of them for places that are in the game, {} within reach; \
         {direct} cannot be done, {} wait for those",
        quests.len(),
        offered.len(),
        wrong.len() - direct
    );
    for (n, why) in &wrong {
        let q = &quests[n];
        println!("  {n} {:?} level {} {}: {}", q.grade, q.levels.0, q.name, why.join("; "));
    }
    Ok(wrong.is_empty())
}
