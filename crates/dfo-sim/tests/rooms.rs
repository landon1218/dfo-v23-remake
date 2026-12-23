//! Whether one can get around in the rooms of the dungeons.

use dfo_data::{Content, Map, Pass};
use dfo_sim::*;
use std::{
    collections::{BTreeSet, VecDeque},
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
};

/// A player's half width and depth.
const WHO: [f32; 2] = [20.0, 5.0];
const STEP: [f32; 2] = [6.0, 3.0];
/// These step aside or burn down.
const OPEN: [i32; 5] = [30397, 30398, 8128, 832, 833];

struct Room {
    size: [usize; 2],
    /// Where a player can stand.
    free: Vec<bool>,
    gates: [[f32; 2]; 4],
    /// Doors that nobody touches who walks straight at them.
    askew: Vec<usize>,
    /// Which sides have a door.
    sides: Vec<usize>,
}

impl Room {
    fn new(library: &Library, map: &Map) -> Option<Self> {
        let (gates, doors) = (map.gates?, map.doors?);
        let ground = Ground::load(&library.content, map).unwrap();
        let gates = doorsteps(&ground, gates);
        let solid = |o: &dfo_data::MapObject| {
            let body = library.object(o.index, 1).ok()?;
            let object = body.object.as_ref()?;
            let breaks = object.wear.as_ref().is_some_and(|w| w.crumbles || w.clears) || object.wear.is_none() && object.hp_max.is_some() || OPEN.contains(&o.index);
            (object.pass != Pass::All && !breaks && o.pos[2] < 100.0).then_some(([o.pos[0], o.pos[1]], body.reach))
        };
        let blocks: Vec<_> = map.objects.iter().filter_map(solid).collect();
        let size = [0, 1].map(|i| ([ground.width(), ground.depth()][i] / STEP[i]) as usize + 1);
        let stands = |at: [f32; 2]| {
            let hit = |(pos, r): &([f32; 2], [f32; 2])| (0..2).all(|i| (at[i] - pos[i]).abs() < r[i] + WHO[i]);
            ground.fits(at, WHO, false) && !blocks.iter().any(hit)
        };
        let free = (0..size[0] * size[1]).map(|c| stands(Self::at(size, c))).collect();
        let sides: Vec<usize> = (0..4).filter(|&s| doors & [dfo_data::LEFT, dfo_data::RIGHT, dfo_data::UP, dfo_data::DOWN][s] != 0).collect();
        let straight = |side: usize| {
            let (axis, inward, gate) = (side / 2, if side % 2 == 0 { 1.0 } else { -1.0 }, gates[side]);
            let from = |n: i32| if axis == 0 { [gate[0] + n as f32 * inward, gate[1]] } else { [gate[0], gate[1] + n as f32 * inward] };
            // The nearest place to stand on the way out, which one comes to at the latest.
            // Without one the door is in the side of a passage, and one touches it in passing.
            (0..=60).find(|n| ground.fits(from(*n), WHO, false)).is_none_or(|n| n as f32 + 2.0 <= DOOR_REACH[axis][axis])
        };
        let askew = sides.iter().copied().filter(|s| !straight(*s)).collect();
        Some(Self { size, free, gates, askew, sides })
    }

    fn at(size: [usize; 2], c: usize) -> [f32; 2] {
        [(c % size[0]) as f32 * STEP[0], (c / size[0]) as f32 * STEP[1]]
    }

    /// Everywhere one gets to from these places over places that `passes`.
    fn spread(&self, from: Vec<usize>, passes: impl Fn(usize) -> bool) -> Vec<bool> {
        let mut seen = vec![false; self.free.len()];
        from.iter().for_each(|&c| seen[c] = true);
        let mut queue = VecDeque::from(from);
        let [wide, deep] = self.size;
        while let Some(c) = queue.pop_front() {
            let (x, y) = (c % wide, c / wide);
            let next = [(x > 0, -1), (x + 1 < wide, 1), (y > 0, -(wide as isize)), (y + 1 < deep, wide as isize)];
            for n in next.into_iter().filter(|s| s.0).map(|s| c.wrapping_add_signed(s.1)) {
                if self.free[n] && !seen[n] && passes(n) {
                    seen[n] = true;
                    queue.push_back(n);
                }
            }
        }
        seen
    }

    /// Doors that cannot be touched at all, and those that cannot be reached from the first without touching another.
    /// `reach` is how near counts as touching, to the left and right and up and down.
    fn cut_off(&self, reach: [[f32; 2]; 2]) -> BTreeSet<usize> {
        let touches = |c: usize, side: usize| {
            (0..2).all(|i| (Self::at(self.size, c)[i] - self.gates[side][i]).abs() <= reach[side / 2][i])
        };
        let spots = |side: usize| (0..self.free.len()).filter(|&c| self.free[c] && touches(c, side)).collect::<Vec<_>>();
        let mut bad: BTreeSet<usize> = self.sides.iter().copied().filter(|&s| spots(s).is_empty()).collect();
        if let Some(first) = self.sides.iter().copied().find(|s| !bad.contains(s)) {
            for side in self.sides.iter().copied().filter(|&s| s != first && !spots(s).is_empty()) {
                let other = |c: usize| self.sides.iter().any(|&s| s != first && s != side && touches(c, s));
                let seen = self.spread(spots(first), |c| !other(c));
                if !spots(side).iter().any(|&c| seen[c]) {
                    bad.insert(side);
                }
            }
        }
        bad
    }
}

fn library() -> Library {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let client = std::env::var_os("DFO_CLIENT").map_or_else(|| root.join("client/game"), PathBuf::from);
    Library::new(Arc::new(Content::open(client, vec![root.join("content")]).unwrap())).unwrap()
}

/// Every room of every dungeon.
fn rooms(library: &Library) -> Vec<(String, Room)> {
    let maps: Vec<String> = library.content.list("map/map.usa.lst").unwrap().into_values().collect();
    let (next, out) = (AtomicUsize::new(0), Mutex::new(Vec::new()));
    std::thread::scope(|threads| {
        for _ in 0..4 {
            threads.spawn(|| {
                while let Some(path) = maps.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let Ok(map) = Map::load(&library.content, path) else { continue };
                    if map.dungeons.is_empty() {
                        continue;
                    }
                    let room = Room::new(library, &map);
                    out.lock().unwrap().extend(room.map(|r| (format!("{path} {:?}", map.dungeons), r)));
                }
            });
        }
    });
    out.into_inner().unwrap()
}

/// From every door of every room one gets to all others, around whatever cannot be broken and without coming so near to
/// another that one goes through it, and whoever walks straight at one touches it.
#[test]
fn every_door_can_be_reached() {
    let library = library();
    let rooms = rooms(&library);
    let bad: Vec<_> = rooms
        .iter()
        .map(|(name, room)| (name, room.cut_off(DOOR_REACH), &room.askew))
        .filter(|(_, off, askew)| !off.is_empty() || !askew.is_empty())
        .collect();
    println!("{} rooms", rooms.len());
    assert!(rooms.len() > 1000 && bad.is_empty(), "{bad:?}");
}

/// Two trees of the White Land stand so that nothing is between them but a line. Whoever is dropped behind them gets out.
#[test]
fn one_gets_out_between_two_trees() {
    let library = Arc::new(library());
    let map = Map::load(&library.content, "map/whiteland/easy3(2,2).map").unwrap();
    let ground = Ground::load(&library.content, &map).unwrap();
    let mut room = dfo_sim::Room::new(ground, 1).with_library(library.clone(), 0);
    for o in &map.objects {
        room.place(o.index, 30, o.pos).unwrap();
    }
    room.add(Actor::new(1, CHARACTERS, Arc::new(library.player(0, 0, 30, &[]).unwrap()), [992.0, 543.0, 0.0]));
    for _ in 0..2 * TICKS_PER_SECOND {
        room.actors.get_mut(&1).unwrap().control = Control { x: -1, y: 1, ..Control::default() };
        room.step();
    }
    let pos = room.actors[&1].pos;
    assert!(pos[0] < 940.0 && pos[1] > 570.0, "{pos:?}");
}
