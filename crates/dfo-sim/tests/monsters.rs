//! Monsters whose attacks were code in the original, played by the programs in `content/remake/monster`.

use dfo_data::Content;
use dfo_sim::*;
use std::{collections::BTreeMap, path::PathBuf, sync::{Arc, LazyLock}};

static LIBRARY: LazyLock<Arc<Library>> = LazyLock::new(|| {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let client = std::env::var_os("DFO_CLIENT").map_or_else(|| root.join("client/game"), PathBuf::from);
    Arc::new(Library::new(Arc::new(Content::open(client, vec![root.join("content")]).unwrap())).unwrap())
});

const ME: Id = 1;
const FOE: Id = 2;

/// Someone of level 40 who only stands there, and this monster 200 away.
fn arena(index: i32, seed: u32) -> Room {
    let mut r = Room::new(Ground::open(1600.0, 400.0), seed).with_library(LIBRARY.clone(), 0);
    r.add(Actor::new(ME, CHARACTERS, Arc::new(LIBRARY.player(0, 0, 40, &[]).unwrap()), [700.0, 200.0, 0.0]));
    r.actors.get_mut(&ME).unwrap().stats.hp_max = 1e7;
    r.add(Actor::new(FOE, MONSTERS, LIBRARY.monster(index, 30, 0).unwrap(), [900.0, 200.0, 0.0]));
    r
}

#[derive(Default, Debug)]
struct Seen {
    /// What came into the room.
    came: BTreeMap<i32, u32>,
    /// Blows by each attack; those of things count for no attack.
    blows: BTreeMap<Option<u8>, u32>,
    by_things: u32,
    /// How high it was at most.
    high: f32,
}

fn watch(index: i32, seconds: f32, seeds: u32) -> Seen {
    let mut seen = Seen::default();
    for seed in 1..=seeds {
        let mut r = arena(index, seed);
        for _ in 0..(seconds / TICK) as u32 {
            r.actors.get_mut(&ME).unwrap().hp = 1e7;
            r.step();
            let foe = r.actors.get(&FOE);
            seen.high = foe.map_or(0.0, |f| f.pos[2] - f.body.floats).max(seen.high);
            let attack = foe.and_then(|f| if let State::Attack(n) = f.state { Some(n) } else { None });
            for event in std::mem::take(&mut r.events) {
                match event {
                    Event::Arrived { id } => {
                        if let Some(a) = r.actors.get(&id) {
                            *seen.came.entry(a.body.index).or_default() += 1;
                        }
                    }
                    Event::Hit { to: ME, thrown: false, .. } => *seen.blows.entry(attack).or_default() += 1,
                    Event::Hit { to: ME, .. } => seen.by_things += 1,
                    _ => {}
                }
            }
        }
        assert_eq!(r.mistakes(), Vec::<String>::new());
    }
    println!("{index}: {seen:?}");
    seen
}

#[test]
fn werewolves_leap_and_bite() {
    for index in [5001, 5002, 5003, 5005, 5007, 50000, 50072] {
        let seen = watch(index, 60.0, 3);
        assert!(seen.high > 60.0, "{index} leaps");
        assert!(seen.blows.get(&Some(3)).is_some_and(|n| *n >= 4), "{index} bites");
        assert!((1..3).any(|n| seen.blows.contains_key(&Some(n))), "{index} strikes as it lands");
    }
}

#[test]
fn starfish_and_spiders_leap() {
    let seen = watch(250, 60.0, 2);
    assert!(seen.high > 15.0 && seen.blows.get(&Some(0)).is_some_and(|n| *n >= 6));
    let seen = watch(420, 60.0, 2);
    assert!(seen.high > 40.0 && !seen.blows.is_empty());
}

/// Who throws or makes something, what that is, and whether it hits.
#[test]
fn monsters_throw_what_is_theirs() {
    for (index, things) in [
        (6, &[30021, 30022][..]),
        (7, &[30049]),
        (8, &[30058]),
        (82, &[30568, 30569]),
        (263, &[30014]),
        (270, &[30034, 30035]),
        (273, &[30015]),
        (401, &[30089, 30092]),
        (421, &[30017, 48003]),
        (607, &[30562]),
        (1082, &[30536]),
        (50004, &[30076, 30023]),
        (50062, &[30079, 30080, 30081, 30077]),
        (50024, &[30059, 30060, 600]),
        (50023, &[30066, 30067, 601]),
    ] {
        let seen = watch(index, 60.0, 4);
        assert!(things.iter().all(|t| seen.came.contains_key(t)), "{index}: {:?}", seen.came);
        assert!(seen.by_things > 0, "{index} hits nobody with it");
    }
}

#[test]
fn puppeteers_and_priests_call_others() {
    for (index, who) in [(37, 31), (38, 32), (39, 33), (50006, 34), (1040, 1038), (1041, 1040), (1042, 1041), (1093, 1069)] {
        let seen = watch(index, 60.0, 2);
        assert!(seen.came.contains_key(&who), "{index}: {:?}", seen.came);
    }
}

/// The undead zealots run at one and blow up, and those beside them with them.
#[test]
fn zealots_blow_themselves_up() {
    let mut r = arena(1038, 1);
    for (id, x) in [(3, 940.0), (4, 1500.0)] {
        r.add(Actor::new(id, MONSTERS, LIBRARY.monster(1038, 30, 0).unwrap(), [x, 200.0, 0.0]));
    }
    let mut blows = 0;
    for _ in 0..(4.0 / TICK) as u32 {
        r.step();
        blows += std::mem::take(&mut r.events).iter().filter(|e| matches!(e, Event::Hit { to: ME, .. })).count();
    }
    assert_eq!(r.mistakes(), Vec::<String>::new());
    let alive = |id: Id| r.actors.get(&id).is_some_and(|a| a.alive());
    assert!(!alive(FOE) && !alive(3) && alive(4) && blows > 0, "{blows} blows");
}

/// The Exodus Golem strikes with an arm that is its gear, and the zeppelin drops onto one.
#[test]
fn golem_arms_and_the_zeppelin_come_down() {
    let mut r = arena(76, 1);
    r.actors.get_mut(&ME).unwrap().pos[0] = 700.0;
    let arm = &r.actors[&FOE].body;
    assert!(arm.clips[&Motion::Attack(0)].frames.iter().any(|f| !f.hits.is_empty()), "its arm can hit");
    let seen = watch(280, 60.0, 2);
    assert!(seen.blows.values().sum::<u32>() > 0, "{seen:?}");
}
