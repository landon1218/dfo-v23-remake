//! Whether monsters find their way in the rooms they stand in. `EVERY=1` looks at every room and not only at each eighth.

use dfo_data::{Content, Map};
use dfo_sim::*;
use std::{
    collections::BTreeMap,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
};

const ME: Id = 1;
/// How long each room is watched, and how long nobody walks without getting anywhere.
const SECONDS: u32 = 20;
const STILL: u32 = 2 * TICKS_PER_SECOND;

/// Which monsters of a room walk on the spot while someone stands at `at`, and where.
fn stuck(library: &Arc<Library>, map: &Map, at: [f32; 2]) -> Vec<(i32, [i32; 2])> {
    let ground = Ground::load(&library.content, map).unwrap();
    let [x, y] = ground.nearest_free(at, [20.0, 5.0]);
    let mut r = Room::new(ground, 1).with_library(library.clone(), 0);
    for o in &map.objects {
        let _ = r.place(o.index, 10, o.pos);
    }
    r.add(Actor::new(ME, CHARACTERS, Arc::new(library.player(0, 0, 40, &[]).unwrap()), [x, y, 0.0]));
    for (i, m) in map.monsters.iter().enumerate() {
        if let Ok(body) = library.monster(m.index, 10, 0) {
            r.add(Actor::new(1000 + i as Id, MONSTERS, body, m.pos));
        }
    }
    let mut last: BTreeMap<Id, ([f32; 3], u32)> = BTreeMap::new();
    let mut out = BTreeMap::new();
    for _ in 0..SECONDS * TICKS_PER_SECOND {
        let me = r.actors.get_mut(&ME).unwrap();
        (me.hp, me.stats.hp_max, me.pos) = (1e7, 1e7, [x, y, 0.0]);
        r.step();
        for a in r.actors.values().filter(|a| a.id >= 1000 && a.sort() == Sort::Monster) {
            let still = last.entry(a.id).or_insert((a.pos, 0));
            // It has to want to go somewhere.
            let walks = matches!(a.state, State::Walk | State::Run) && a.pos == still.0 && (a.control.x, a.control.y) != (0, 0);
            *still = (a.pos, if walks { still.1 + 1 } else { 0 });
            if still.1 == STILL {
                out.insert(a.id, (a.body.index, [a.pos[0] as i32, a.pos[1] as i32]));
            }
        }
    }
    out.into_values().collect()
}

#[test]
fn monsters_get_around_what_stands_there() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let client = std::env::var_os("DFO_CLIENT").map_or_else(|| root.join("client/game"), PathBuf::from);
    let library = Arc::new(Library::new(Arc::new(Content::open(client, vec![root.join("content")]).unwrap())).unwrap());
    let maps: Vec<String> = library.content.list("map/map.usa.lst").unwrap().into_values().collect();
    let every = std::env::var("EVERY").ok().and_then(|n| n.parse().ok()).unwrap_or(8);
    let (next, rooms, out) = (AtomicUsize::new(0), AtomicUsize::new(0), Mutex::new(Vec::new()));
    std::thread::scope(|threads| {
        for _ in 0..4 {
            threads.spawn(|| {
                while let Some(path) = maps.get(next.fetch_add(every, Ordering::Relaxed)) {
                    let Ok(map) = Map::load(&library.content, path) else { continue };
                    let (false, false, Some(gates)) = (map.dungeons.is_empty(), map.monsters.is_empty(), map.gates) else { continue };
                    rooms.fetch_add(1, Ordering::Relaxed);
                    // Where one comes in on the left, and near the door above.
                    for at in [gates[0], gates[2]] {
                        out.lock().unwrap().extend(stuck(&library, &map, at).into_iter().map(|s| (path.clone(), at, s)));
                    }
                }
            });
        }
    });
    let (rooms, stuck) = (rooms.into_inner(), out.into_inner().unwrap());
    println!("{rooms} rooms, {} stuck", stuck.len());
    stuck.iter().for_each(|s| println!("{s:?}"));
    // Two in all rooms: a librarian who flees into a corner (`gbl1/g1(n)004.map`), and an Expeller before a gap between grass
    // and wall that is narrower than one stride (`darkentrance/(0,0)d2401.map`).
    assert!(rooms > 800 / every && stuck.len() <= 2, "{} stuck", stuck.len());
}
