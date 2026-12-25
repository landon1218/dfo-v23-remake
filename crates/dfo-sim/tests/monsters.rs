//! Monsters whose attacks were code in the original, played by the programs in `content/remake/monster`.

use dfo_data::{Content, Equipment};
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
        (60011, &[22215]),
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

/// Whoever cannot be struck keeps the doors of its room shut for good. Only one that blows itself up when somebody is
/// near may get away, and those that are in no dungeon and miss their pictures.
#[test]
fn every_monster_can_be_struck() {
    let sword = Equipment::load(&LIBRARY.content, "equipment/character/swordman/weapon/ssword/bantu_lefthand.equ").unwrap();
    let slayer = Arc::new(LIBRARY.player(0, 0, 40, &[sword]).unwrap());
    let mut safe = Vec::new();
    let mut total = 0;
    for (index, file) in LIBRARY.monsters.iter().filter(|(_, f)| LIBRARY.content.exists(f)) {
        let mut r = arena(*index, 1);
        r.add(Actor::new(ME, CHARACTERS, slayer.clone(), [700.0, 200.0, 0.0]));
        total += 1;
        let mut struck = false;
        for n in 0..(12.0 / TICK) as u32 {
            let Some(at) = r.actors.get(&FOE).map(|f| f.pos) else { break };
            r.actors.get_mut(&FOE).unwrap().hp = 1e7;
            let me = r.actors.get_mut(&ME).unwrap();
            me.hp = 1e7;
            if n % 30 == 0 {
                // From both sides, and in the air those that hover.
                me.left = n % 60 == 0;
                me.pos = [at[0] + if me.left { 45.0 } else { -45.0 }, at[1], (at[2] - 40.0).max(0.0)];
                me.control.presses.push(Press::Attack);
            }
            r.step();
            struck |= std::mem::take(&mut r.events).iter().any(|e| matches!(e, Event::Hit { to: FOE, .. }));
            if struck {
                break;
            }
        }
        if !struck {
            safe.push((*index, file.clone()));
        }
    }
    println!("{total} monsters, never struck: {safe:#?}");
    let missing = [
        1038, 56108, 56507, 60012, 60025, 61134, 61137, 61138, 61139, 61329, 61340, 61522, 61523,
    ];
    safe.retain(|(index, _)| !missing.contains(index));
    assert!(safe.is_empty(), "{} of {total}", safe.len());
}

/// A bishop's light, barrier and thunderbolt, a zealot's fury, and the Ministers of the Behemoth's stories.
#[test]
fn the_clergy_prays() {
    let (mut worn, mut came, mut furious) = (BTreeMap::<String, u32>::new(), BTreeMap::<i32, u32>::new(), 0);
    for seed in 1..=4 {
        let mut r = arena(262, seed);
        for (id, x) in [(3, 940.0), (4, 980.0)] {
            r.add(Actor::new(id, MONSTERS, LIBRARY.monster(264, 30, 0).unwrap(), [x, 230.0, 0.0]));
        }
        for _ in 0..(90.0 / TICK) as u32 {
            r.actors.get_mut(&ME).unwrap().hp = 1e7;
            r.step();
            for event in std::mem::take(&mut r.events) {
                match event {
                    Event::Show { by, show: Show::Attach { file, stay: true, .. } } => {
                        let name = file.rsplit('/').next().unwrap().trim_end_matches(".ani").to_owned();
                        furious += u32::from(by != FOE && name.starts_with("berserk"));
                        *worn.entry(name).or_default() += 1;
                    }
                    Event::Arrived { id } => *came.entry(r.actors[&id].body.index).or_default() += 1,
                    _ => {}
                }
            }
        }
        assert_eq!(r.mistakes(), Vec::<String>::new());
    }
    println!("{worn:?} {came:?} {furious}");
    assert!(["castbg", "casteffect", "casteffectglow", "defensebarrier"].iter().all(|n| worn.contains_key(*n)));
    assert!(furious > 0 && came.contains_key(&603) && came.contains_key(&30073));
    // The daggers each Minister has for himself, besides plain ones.
    for (index, own) in [(50009, 30041), (50012, 30042)] {
        // Those thrown from close by are gone in the step in which they come.
        let seen = watch(index, 30.0, 8);
        assert!(seen.came.contains_key(&own) && seen.came.contains_key(&30014) && seen.by_things > 0, "{index}");
    }
    assert!(watch(261, 60.0, 3).came.contains_key(&602));
    assert!(watch(430, 60.0, 2).blows.contains_key(&Some(0)));
}

/// Step so long, with whoever stands there unharmed; true as soon as something is seen.
fn until(r: &mut Room, seconds: f32, mut seen: impl FnMut(&mut Room) -> bool) -> bool {
    (0..(seconds / TICK) as u32).any(|_| {
        r.actors.get_mut(&ME).unwrap().hp = 1e7;
        r.step();
        seen(r)
    })
}

fn wound(r: &mut Room, id: Id, share: f32) {
    let a = r.actors.get_mut(&id).unwrap();
    a.hp = a.stats.hp_max * share;
}

#[test]
fn the_tau_captain_strikes_and_tackles() {
    let mut r = arena(50071, 1);
    let struck = until(&mut r, 30.0, |r| r.events.drain(..).any(|e| matches!(e, Event::Hit { to: ME, .. })));
    assert!(struck, "his axe finds whoever stands still");

    // He only tackles once enough was done to him from afar.
    let mut r = arena(50071, 2);
    assert!(!until(&mut r, 15.0, |r| r.actors[&FOE].state == State::Attack(1)));
    let shoot = |r: &mut Room| {
        let x = r.actors[&FOE].pos[0];
        r.actors.get_mut(&ME).unwrap().pos[0] = if x > 800.0 { x - 400.0 } else { x + 400.0 };
        r.blow(ME, FOE, 400.0, None);
    };
    let tackled = (0..8).any(|_| {
        shoot(&mut r);
        until(&mut r, 0.4, |r| r.actors[&FOE].state == State::Attack(1))
    });
    assert!(tackled, "he answers arrows with a tackle");
    assert!(until(&mut r, 6.0, |r| r.actors[&FOE].state != State::Attack(1)), "it ends");
    // Calves make him quicker.
    let speed = r.actors[&FOE].stats.move_speed;
    for n in 0..3 {
        r.add(Actor::new(50 + n, MONSTERS, LIBRARY.monster(16, 30, 0).unwrap(), [1500.0, 380.0, 0.0]));
    }
    assert!(until(&mut r, 1.0, |r| r.actors[&FOE].stats.move_speed > speed * 1.25));
}

#[test]
fn the_heart_appears_behind_whoever_knocks_it_down() {
    let behind = (1..=6).filter(|seed| {
        let mut r = arena(50072, *seed);
        r.actors.get_mut(&ME).unwrap().pos = [860.0, 200.0, 0.0];
        r.actors.get_mut(&ME).unwrap().left = false;
        until(&mut r, 0.2, |_| false);
        r.blow(ME, FOE, 1.0, Some([10.0, 200.0]));
        until(&mut r, 5.0, |r| {
            let (me, foe) = (&r.actors[&ME], &r.actors[&FOE]);
            foe.state == State::Attack(3) && foe.pos[0] < me.pos[0] - 20.0
        })
    });
    let behind = behind.count();
    println!("behind them {behind} of 6 times");
    assert!(behind >= 3);
}

#[test]
fn the_undead_weaken_without_their_caller() {
    let mut r = arena(1041, 1);
    let called = |r: &Room| r.actors.values().find(|a| a.body.index == 1040 && a.master == Some(FOE)).map(|a| a.id);
    assert!(until(&mut r, 90.0, |r| called(r).is_some()), "the priest calls");
    let one = called(&r).unwrap();
    until(&mut r, 0.5, |_| false);
    let before = r.actors[&one].stats.level;
    wound(&mut r, FOE, 0.0001);
    r.blow(ME, FOE, 1e9, None);
    until(&mut r, 1.0, |_| false);
    assert_eq!(r.actors[&one].stats.level, before - 5);
}

#[test]
fn rune_ghosts_slow_whom_they_bite() {
    let mut r = arena(1089, 1);
    let speed = r.actors[&ME].stats.move_speed;
    let slowed = until(&mut r, 40.0, |r| r.actors[&ME].stats.move_speed < speed * 0.96);
    assert!(slowed && r.actors.get(&FOE).is_none_or(|f| !f.alive()), "it clings to them and is gone");
    until(&mut r, 11.0, |_| false);
    assert_eq!(r.actors[&ME].stats.move_speed, speed, "for ten seconds");
    assert_eq!(r.mistakes(), Vec::<String>::new());
}

#[test]
fn soul_eaters_devour_ghosts() {
    let mut r = arena(50069, 1);
    // Something that stays, by the number of Kazan.
    let kazan = Body { index: 20011, ..(*LIBRARY.object(838, 1).unwrap()).clone() };
    r.add(Actor::new(70, CHARACTERS, Arc::new(kazan), [860.0, 260.0, 0.0]));
    let mut ate = false;
    let gone = until(&mut r, 40.0, |r| {
        ate |= r.actors[&FOE].state == State::Attack(3);
        !r.actors.contains_key(&70)
    });
    println!("ate {ate}, gone {gone}");
    assert!(ate && gone);
}

#[test]
fn the_guard_of_light_calls_spirits() {
    let mut r = arena(50068, 1);
    let spirits = |r: &Room| r.actors.values().filter(|a| a.body.index == 603).count();
    until(&mut r, 3.0, |_| false);
    assert_eq!(spirits(&r), 0);
    for (share, all) in [(0.7, 1), (0.5, 3), (0.3, 6)] {
        wound(&mut r, FOE, share);
        assert!(until(&mut r, 20.0, |r| spirits(r) == all), "{share}: {} came", spirits(&r));
    }
    assert_eq!(r.mistakes(), Vec::<String>::new());
}
