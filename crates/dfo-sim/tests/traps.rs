//! Traps and other things of the map whose behaviour was code in the original, played by the programs in
//! `content/remake/passiveobject/mapobject`.

use dfo_data::{Content, Equipment};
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

/// A slayer of level 40 with a sword.
static SLAYER: LazyLock<Arc<Body>> = LazyLock::new(|| {
    let sword = "equipment/character/swordman/weapon/ssword/bantu_lefthand.equ";
    let sword = Equipment::load(&LIBRARY.content, sword).unwrap();
    Arc::new(LIBRARY.player(0, 0, 40, &[sword]).unwrap())
});

#[derive(Default, Debug)]
struct Seen {
    /// What came into the room.
    came: BTreeMap<i32, u32>,
    blows: u32,
    statuses: BTreeSet<String>,
    changes: BTreeSet<String>,
    held: bool,
    /// Blows that the trap took, and all its pictures.
    taken: u32,
    motions: BTreeSet<String>,
    /// When the trap was gone.
    gone: Option<f32>,
}

/// Someone of level 40 at `gap` from a trap, who strikes it all the time or only stands there.
fn watch(index: i32, gap: [f32; 2], strikes: bool, seconds: f32, seed: u32) -> Seen {
    let mut r = Room::new(Ground::open(1600.0, 400.0), seed).with_library(LIBRARY.clone(), 0);
    let at = [800.0, 200.0];
    r.add(Actor::new(ME, CHARACTERS, SLAYER.clone(), [at[0] - gap[0], at[1] + gap[1], 0.0]));
    r.actors.get_mut(&ME).unwrap().stats.hp_max = 1e7;
    let id = r.place(index, 30, [at[0], at[1], 0.0]).unwrap();
    let (mut seen, mut known) = (Seen::default(), r.actors.keys().copied().collect::<BTreeSet<_>>());
    for n in 0..(seconds / TICK) as u32 {
        let me = r.actors.get_mut(&ME).unwrap();
        me.hp = 1e7;
        if strikes && n % 30 == 0 {
            me.left = gap[0] < 0.0;
            me.control.presses.push(Press::Attack);
        }
        r.step();
        for (_, a) in r.actors.iter().filter(|(id, _)| !known.contains(id)) {
            *seen.came.entry(a.body.index).or_default() += 1;
        }
        known.extend(r.actors.keys());
        seen.motions.extend(r.actors.get(&id).map(|a| format!("{:?}", a.motion)));
        let me = &r.actors[&ME];
        seen.statuses.extend(Status::ALL.iter().filter(|(_, s)| me.suffers(s)).map(|(_, s)| s.to_string()));
        seen.changes.extend(me.changes().map(str::to_owned));
        seen.held |= me.is_held();
        if seen.gone.is_none() && !r.actors.contains_key(&id) {
            seen.gone = Some(n as f32 * TICK);
        }
        for event in std::mem::take(&mut r.events) {
            seen.blows += u32::from(matches!(event, Event::Hit { to: ME, .. }));
            seen.taken += u32::from(matches!(event, Event::Hit { to, .. } if to == id));
        }
    }
    assert_eq!(r.mistakes(), Vec::<String>::new(), "{index}");
    seen
}

/// All of them run without a mistake, stood upon and struck; `--nocapture` tells what each does.
#[test]
fn every_program_of_the_map_runs() {
    let known = LIBRARY.objects.iter().filter(|(_, f)| f.to_lowercase().contains("mapobject/"));
    let programmed = |i: &i32| LIBRARY.object(*i, 30).is_ok_and(|b| b.program.is_some());
    let all: Vec<_> = known.filter(|(i, _)| programmed(i)).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|threads| {
        for _ in 0..4 {
            threads.spawn(|| {
                while let Some(&(&index, file)) = all.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    let on = watch(index, [0.0, 0.0], false, 16.0, 1);
                    let struck = watch(index, [40.0, 0.0], true, 10.0, 2);
                    println!("{index} {file}\n   on {on:?}\n   struck {struck:?}");
                }
            });
        }
    });
    let ran = all.len();
    assert!(ran > 65, "only {ran}");
}

/// What each trap is there for.
#[test]
fn traps_do_what_their_files_say() {
    let on = |index| watch(index, [0.0, 0.0], false, 16.0, 1);
    let struck = |index| watch(index, [40.0, 0.0], true, 12.0, 2);
    let made = |seen: Seen, what: i32| assert!(seen.came.contains_key(&what), "{what} is missing: {seen:?}");
    // Blows and statuses.
    for (index, blows) in [(261, 1), (1014, 1), (1037, 2), (1057, 2), (8107, 1), (1025, 1), (1072, 1)] {
        let seen = on(index);
        assert!(seen.blows >= blows, "{index}: {seen:?}");
    }
    for (index, status) in [(1011, "poison"), (1056, "burn"), (1051, "curse")] {
        assert!(on(index).statuses.contains(status), "{index}");
    }
    for (index, change) in [(1008, "bog"), (1010, "bog"), (1031, "bog"), (1027, "weak gravity"), (889, "darkness")] {
        assert!(on(index).changes.contains(change), "{index}");
    }
    // What comes out of them.
    for (index, what) in
        [(268, 40006), (340, 40002), (342, 344), (819, 420), (1006, 48021), (1023, 1030), (1028, 1029), (1032, 1025)]
    {
        made(on(index), what);
    }
    for (index, what) in [(1034, 30028), (1038, 30082), (1039, 48023), (1047, 48025), (837, 5006), (838, 16)] {
        made(on(index), what);
    }
    for index in [1023, 1034] {
        assert!(on(index).held, "{index}");
    }
    // Struck, they end, break or are cut.
    made(struck(818), 30095);
    made(struck(1024), 1031);
    assert!(struck(262).gone.is_some(), "a rolling stone goes on until it breaks");
    assert!(struck(1015).gone.is_some(), "a bunker falls");
    let bell = struck(1026);
    assert!(bell.taken == 3 && bell.gone.is_none() && bell.motions.contains("Etc(5)"), "{bell:?}");
    assert!(struck(1071).changes.contains("weak gravity"), "the lump that swells jerks in the end");
}

/// The barriers of Vilmark: one burns down after a time, the other once its monsters are gone.
#[test]
fn barriers_fall() {
    let gone = watch(832, [300.0, 0.0], false, 25.0, 1);
    assert!(gone.gone.is_some_and(|s| (18.0..20.5).contains(&s)) && gone.came.contains_key(&40005), "{gone:?}");

    let mut r = Room::new(Ground::open(1600.0, 400.0), 1).with_library(LIBRARY.clone(), 0);
    let barrier = r.place(833, 30, [800.0, 200.0, 0.0]).unwrap();
    let ivan = Body { habits: None, ..(*LIBRARY.monster(5006, 30, 0).unwrap()).clone() };
    r.add(Actor::new(9, MONSTERS, Arc::new(ivan), [300.0, 200.0, 0.0]));
    (0..(30.0 / TICK) as u32).for_each(|_| r.step());
    assert!(r.actors.contains_key(&barrier), "it stands as long as one of them lives");
    r.fell_all(MONSTERS);
    (0..(10.0 / TICK) as u32).for_each(|_| r.step());
    assert!(!r.actors.contains_key(&barrier), "and then it falls");
    assert_eq!(r.mistakes(), Vec::<String>::new());
}

/// A script may wait for the end of others: Ricu's barrier burns once all the Bantu fighters are gone.
#[test]
fn scripts_hear_of_the_end_of_others() {
    let mut r = Room::new(Ground::open(1600.0, 400.0), 1).with_library(LIBRARY.clone(), 0);
    let barrier = r.place(8128, 30, [800.0, 200.0, 0.0]).unwrap();
    let still = |index| Arc::new(Body { habits: None, ..(*LIBRARY.monster(index, 30, 0).unwrap()).clone() });
    for (id, index) in [(5, 3), (6, 1012), (7, 1012)] {
        r.add(Actor::new(id, MONSTERS, still(index), [100.0 * id as f32, 200.0, 0.0]));
    }
    let wait = |r: &mut Room, falls: Id| {
        r.actors.get_mut(&falls).unwrap().hp = 0.0;
        (0..(20.0 / TICK) as u32).for_each(|_| r.step());
        r.actors.contains_key(&barrier)
    };
    assert!(wait(&mut r, 5), "another monster means nothing");
    assert!(wait(&mut r, 6), "one of them is left");
    assert!(!wait(&mut r, 7), "all are gone");
}

/// Monsters find their way around things that stand in the room.
#[test]
fn monsters_walk_around_things() {
    let mut r = Room::new(Ground::open(1600.0, 400.0), 1).with_library(LIBRARY.clone(), 0);
    r.add(Actor::new(ME, CHARACTERS, SLAYER.clone(), [500.0, 300.0, 0.0]));
    // A wall between them that is open only at its left end.
    for x in 0..12 {
        r.place(701, 1, [400.0 + 70.0 * x as f32, 240.0, 0.0]).unwrap();
    }
    r.add(Actor::new(9, MONSTERS, LIBRARY.monster(1, 30, 0).unwrap(), [700.0, 180.0, 0.0]));
    let mut nearest = f32::INFINITY;
    for _ in 0..(40.0 / TICK) as u32 {
        r.actors.get_mut(&ME).unwrap().hp = 1e5;
        r.step();
        let goblin = r.actors[&9].pos;
        if goblin[1] > 250.0 {
            nearest = nearest.min((goblin[0] - r.actors[&ME].pos[0]).abs());
        }
    }
    assert!(nearest < 80.0, "{nearest}");
}
