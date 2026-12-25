//! Monsters and objects that are driven by the original's scripts.

use dfo_data::Content;
use dfo_sim::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
    sync::{Arc, LazyLock},
};

static LIBRARY: LazyLock<Arc<Library>> = LazyLock::new(|| {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let client = std::env::var_os("DFO_CLIENT").map_or_else(|| root.join("client/game"), PathBuf::from);
    Arc::new(Library::new(Arc::new(Content::open(client, vec![root.join("content")]).unwrap())).unwrap())
});

const ME: Id = 1;
const FOE: Id = 2;

/// Someone who only stands there and cannot be beaten, with a monster beside them.
fn arena(monster: i32, level: u32, seed: u32, gap: f32) -> Room {
    let mut r = Room::new(Ground::open(2000.0, 400.0), seed).with_library(LIBRARY.clone(), 0);
    let mut me = Actor::new(ME, CHARACTERS, Arc::new(LIBRARY.player(0, 0, level, &[]).unwrap()), [900.0, 200.0, 0.0]);
    me.hp = 1e9;
    r.add(me);
    let body = LIBRARY.monster(monster, level, 0).unwrap();
    r.add(Actor::new(FOE, MONSTERS, body, [900.0 + gap, 210.0, 0.0]));
    r
}

/// What was seen of a monster's fight.
#[derive(Debug, Default)]
struct Seen {
    attacks: BTreeSet<u8>,
    customs: BTreeSet<u8>,
    objects: BTreeMap<i32, usize>,
    summons: usize,
    hits: usize,
    shows: usize,
    statuses: usize,
    most: usize,
}

impl Seen {
    fn add(&mut self, other: Self) {
        self.attacks.extend(other.attacks);
        self.customs.extend(other.customs);
        for (object, count) in other.objects {
            *self.objects.entry(object).or_default() += count;
        }
        self.summons += other.summons;
        self.hits += other.hits;
        self.shows += other.shows;
        self.statuses += other.statuses;
        self.most = self.most.max(other.most);
    }
}

fn watch(r: &mut Room, ms: f32) -> Seen {
    let mut seen = Seen::default();
    for _ in 0..(ms * 0.001 / TICK) as u32 {
        r.step();
        if let Some(me) = r.actors.get_mut(&ME) {
            me.hp = 1e9;
        }
        match r.actors.get(&FOE).map(|a| a.state) {
            Some(State::Attack(n)) => _ = seen.attacks.insert(n),
            Some(State::Custom(n)) => _ = seen.customs.insert(n),
            _ => {}
        }
        seen.most = seen.most.max(r.actors.len());
        for event in std::mem::take(&mut r.events) {
            match event {
                Event::Arrived { id } => {
                    // Some are gone again in the same moment.
                    let Some(a) = r.actors.get(&id) else { continue };
                    match a.sort() {
                        Sort::Object => *seen.objects.entry(a.body.index).or_default() += 1,
                        _ => seen.summons += 1,
                    }
                }
                Event::Hit { to: ME, .. } => seen.hits += 1,
                Event::Show { .. } => seen.shows += 1,
                Event::Status { id: ME, .. } => seen.statuses += 1,
                _ => {}
            }
        }
    }
    seen
}

#[test]
fn a_throwing_goblin_throws() {
    let mut r = arena(61715, 20, 3, 300.0);
    let seen = watch(&mut r, 30_000.0);
    println!("{seen:?}");
    assert!(!seen.attacks.is_empty(), "it never attacked");
    assert!(!seen.objects.is_empty(), "it threw nothing");
    assert!(seen.hits > 0, "nothing it threw hit");
    // What it threw is gone again after a while.
    r.remove(FOE);
    watch(&mut r, 15_000.0);
    assert_eq!(r.actors.keys().copied().collect::<Vec<_>>(), [ME]);
}

#[test]
fn each_throw_is_one_stone() {
    // The stone thrower of Lorien has no script, only a table of what it throws.
    let mut r = arena(2, 2, 3, 200.0);
    let (mut throws, mut stones, mut throwing) = (0, 0, false);
    for _ in 0..(60.0 / TICK) as u32 {
        r.step();
        let now = matches!(r.actors[&FOE].state, State::Attack(_));
        throws += usize::from(now && !throwing);
        throwing = now;
        r.actors.get_mut(&ME).unwrap().hp = 1e9;
        let events = std::mem::take(&mut r.events);
        stones += events.iter().filter(|e| matches!(e, Event::Arrived { .. })).count();
    }
    println!("{throws} throws, {stones} stones");
    assert!(throws > 3 && stones == throws);
}

#[test]
fn every_thinking_monster_fights() {
    let content = &LIBRARY.content;
    let (mut total, mut idle, mut unhurt, mut crowd) = (0, Vec::new(), 0, Vec::new());
    let mut all = Seen::default();
    for (index, file) in LIBRARY.monsters.iter().filter(|(_, f)| content.exists(f)) {
        let body = LIBRARY.monster(*index, 30, 0).unwrap();
        let habits = body.habits.as_ref().unwrap();
        // Only those that have something to fight with. The goblin kingdom's go for the tank of its game (61520) alone.
        let tank = file.contains("/goblinkingdom/");
        if habits.minds.is_none() || body.scripts.is_empty() || body.stats.warlike <= 0.0 || tank {
            continue;
        }
        total += 1;
        if std::env::var_os("TRACE").is_some() {
            eprintln!("{index} {file}");
        }
        let mut r = arena(*index, 30, *index as u32, 150.0);
        let mut seen = watch(&mut r, 15_000.0);
        // Some keep away or only fight at close quarters, so now go after it.
        for _ in 0..5 {
            if let Some([x, y, _]) = r.actors.get(&FOE).map(|a| a.pos) {
                r.actors.get_mut(&ME).unwrap().pos = [(x - 40.0).max(20.0), y, 0.0];
            }
            seen.add(watch(&mut r, 3_000.0));
        }
        if seen.attacks.is_empty() && seen.customs.is_empty() {
            idle.push(file.clone());
        }
        unhurt += usize::from(seen.hits == 0);
        if seen.most > 120 {
            crowd.push((file.clone(), seen.most, seen.objects.clone()));
        }
        all.add(seen);
    }
    let objects: usize = all.objects.values().sum();
    println!(
        "{total} monsters: {} never attacked, {unhurt} never hit; {} hits, {objects} objects of {} kinds, {} summons, {} statuses, {} shows",
        idle.len(),
        all.hits,
        all.objects.len(),
        all.summons,
        all.statuses,
        all.shows
    );
    println!("idle: {idle:#?}");
    println!("crowded: {crowd:#?}");
    assert!(total > 150 && idle.len() * 10 < total, "{} of {total} never attacked", idle.len());
}

#[test]
fn paths_lead_around_walls() {
    let map = dfo_data::Map::load(&LIBRARY.content, "map/lorien/4.map").unwrap();
    let ground = Ground::load(&LIBRARY.content, &map).unwrap();
    let reach = [15.0, 5.0];
    let free: Vec<[f32; 2]> = (0..ground.width() as i32 / 40)
        .flat_map(|x| (0..20).map(move |y| [x as f32 * 40.0 + 20.0, y as f32 * 20.0 + 100.0]))
        .filter(|p| ground.fits(*p, reach, false))
        .collect();
    assert!(free.len() > 50);
    let mut bends = 0;
    for pair in free.windows(17).step_by(5) {
        let (from, to) = (pair[0], pair[16]);
        let path = ground.path(from, to, reach, false);
        bends += usize::from(path.len() > 1);
        let mut at = from;
        for next in &path {
            // As one walks: both ways at once, then along what is left.
            while at != *next {
                (0..2).for_each(|i| at[i] += (next[i] - at[i]).clamp(-1.0, 1.0) * [2.5, 2.0][i]);
                (0..2).for_each(|i| if (next[i] - at[i]).abs() < 2.5 { at[i] = next[i] });
                assert!(ground.fits(at, reach, false), "{from:?} to {to:?} goes through a wall at {at:?}: {path:?}");
            }
        }
    }
    println!("{bends} ways had to bend");
}

#[test]
fn statuses_do_what_they_say() {
    let give = |name: &str, numbers: &[f32], ms: f32| {
        let mut r = arena(1, 30, 9, 600.0);
        r.afflict(Some(ME), FOE, name, numbers);
        let before = r.actors[&FOE].stats.clone();
        watch(&mut r, ms);
        (r, before)
    };
    let (r, _) = give("freeze", &[100.0, 30.0, 2000.0], 1500.0);
    assert_eq!(r.actors[&FOE].state, State::Bound);
    let (r, _) = give("freeze", &[100.0, 30.0, 2000.0], 2500.0);
    assert_ne!(r.actors[&FOE].state, State::Bound);
    let (r, _) = give("poison", &[100.0, 30.0, 5000.0, 1000.0], 2600.0);
    let full = r.actors[&FOE].stats.hp_max;
    let lost = full - r.actors[&FOE].hp;
    assert!((400.0..600.0).contains(&lost), "{lost}");
    let (r, _) = give("poison", &[100.0, 30.0, 5000.0, 1000.0], 6000.0);
    assert_eq!(r.actors[&FOE].hp, full - 1000.0);
    let (_, slowed) = give("slow", &[100.0, 30.0, 5000.0, 50.0, 20.0], 100.0);
    let plain = LIBRARY.monster(1, 30, 0).unwrap();
    assert!((slowed.move_speed - plain.stats.move_speed * 0.5).abs() < 1.0);
    // An effect 20 levels below its target never takes hold.
    let (r, _) = give("stun", &[100.0, 10.0, 5000.0], 100.0);
    assert_eq!(r.actors[&FOE].statuses().count(), 0);
}

/// Watch one monster closely: `WATCH=61715 cargo test -p dfo-sim watch_one -- --nocapture`.
#[test]
fn watch_one() {
    let Some(index) = std::env::var("WATCH").ok().and_then(|v| v.parse().ok()) else { return };
    let mut r = arena(index, 30, 7, 150.0);
    let b = r.actors[&FOE].body.clone();
    let h = b.habits.as_ref().unwrap();
    let attacks: BTreeSet<_> = b.clips.keys().filter(|m| matches!(m, Motion::Attack(_))).collect();
    println!(
        "{} {attacks:?} warlike {} obeys {}% think {} move {}",
        b.name, b.stats.warlike, h.obedience, h.think_ms, h.move_think_ms
    );
    let mut last = String::new();
    for _ in 0..60 * 20 {
        r.step();
        for e in std::mem::take(&mut r.events) {
            println!("{:6.2} {e:?}", r.tick as f32 / 60.0);
        }
        let Some(a) = r.actors.get(&FOE) else { break };
        let now = format!("{:?} {:?} target {:?} left {}", a.state, a.motion, a.target, a.left);
        if now != last || r.tick % 120 == 0 {
            println!("{:6.2} {now} at {:?}", r.tick as f32 / 60.0, a.pos);
            last = now;
        }
        r.actors.get_mut(&ME).unwrap().hp = 1e9;
    }
}
