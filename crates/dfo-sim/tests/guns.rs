//! The Gunner's guns, using the original client's data.

use dfo_data::{Content, Equipment};
use dfo_sim::*;
use std::{
    path::PathBuf,
    sync::{Arc, LazyLock},
};

static LIBRARY: LazyLock<Arc<Library>> = LazyLock::new(|| {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let client = std::env::var_os("DFO_CLIENT")
        .map_or_else(|| root.join("client/game"), PathBuf::from);
    Arc::new(Library::new(Arc::new(Content::open(client, vec![root.join("content")]).unwrap())).unwrap())
});

const MALE: i32 = 2;
const FEMALE: i32 = 5;

/// The first weapon of a kind that anyone can use from the start.
fn weapon(kind: u32) -> Equipment {
    let list = LIBRARY.content.list("equipment/equipment.usa.lst").unwrap();
    let files = list.values().filter(|f| f.starts_with("equipment/character/gunner/weapon/"));
    files
        .filter_map(|f| Equipment::load(&LIBRARY.content, f).ok())
        .find(|e| e.slot == "weapon" && e.sub_type == kind && e.int_data.is_empty())
        .unwrap()
}

fn gunner(job: i32, kind: u32) -> Arc<Body> {
    Arc::new(LIBRARY.player(job, 0, 1, &[weapon(kind)]).unwrap())
}

/// A goblin that takes everything and only stands there.
fn dummy(id: Id, pos: [f32; 3]) -> Actor {
    let body = Body { habits: None, ..(*LIBRARY.monster(1, 1, 0).unwrap()).clone() };
    let mut a = Actor::new(id, MONSTERS, Arc::new(body), pos);
    (a.hp, a.body) = (1e6, a.body.clone());
    a
}

fn room() -> Room {
    Room::new(Ground::open(2000.0, 400.0), 1).with_library(LIBRARY.clone(), 0)
}

/// Keep pressing attack, and list when each shot sounded.
fn shoot(r: &mut Room, ms: f32, mut each: impl FnMut(&mut Room)) -> Vec<(f32, String)> {
    let mut shots = Vec::new();
    for tick in 0..(ms * 0.001 / TICK) as u32 {
        if tick % 4 == 0 {
            r.actors.get_mut(&1).unwrap().control.presses.push(Press::Attack);
        }
        r.step();
        each(r);
        for e in r.events.drain(..) {
            if let Event::Show { by: 1, show: Show::Sound(name) } = e {
                shots.push((tick as f32 * TICK * 1000.0, name));
            }
        }
    }
    shots
}

#[test]
fn a_string_of_shots_ends_with_the_other_hand_and_a_reload() {
    for (kind, count, plain, last) in
        [(0, 4, "G_WREVOLVERA", "G_WREVOLVERB"), (1, 6, "G_SMALLGUNA", "G_SMALLGUNB"), (2, 3, "G_MUSKETA", "G_MUSKETB")]
    {
        let mut r = room();
        r.add(Actor::new(1, CHARACTERS, gunner(MALE, kind), [300.0, 200.0, 0.0]));
        let mut steps = Vec::new();
        let shots = shoot(&mut r, 5000.0, |r| {
            if let State::Shoot(step) = r.actors[&1].state {
                if steps.last() != Some(&step) {
                    steps.push(step);
                }
            }
        });
        println!("{kind}: {shots:?}");
        let string: Vec<&str> = shots.iter().take(count).map(|(_, name)| name.as_str()).collect();
        assert_eq!(string, [&vec![plain; count - 1][..], &[last]].concat());
        use GunStep::*;
        assert_eq!(steps[..5], [Draw, Shoot, LastDraw, LastShot, Reload]);
    }
}

#[test]
fn a_bullet_crosses_its_range_and_stops_at_the_first_goblin() {
    for (kind, reach) in [(0, 400.0), (1, 280.0), (2, 440.0), (3, 0.0), (4, 337.0)] {
        let mut r = room();
        r.add(Actor::new(1, CHARACTERS, gunner(MALE, kind), [300.0, 200.0, 0.0]));
        r.actors.get_mut(&1).unwrap().control.presses.push(Press::Attack);
        let (mut first, mut furthest) = (None, 0.0_f32);
        for _ in 0..90 {
            r.step();
            for b in r.actors.values().filter(|a| a.sort() == Sort::Object) {
                first.get_or_insert(b.pos);
                furthest = furthest.max(b.pos[0]);
            }
        }
        let start = first.expect("no bullet");
        println!("{kind}: from {start:?} to {furthest}");
        assert!((furthest - start[0] - reach).abs() < 30.0, "{kind}: {}", furthest - start[0]);
    }
    let mut r = room();
    r.add(Actor::new(1, CHARACTERS, gunner(MALE, 0), [300.0, 200.0, 0.0]));
    r.add(dummy(2, [550.0, 200.0, 0.0]));
    r.add(dummy(3, [580.0, 200.0, 0.0]));
    let mut hits = Vec::new();
    for _ in 0..30 {
        r.actors.get_mut(&1).unwrap().control.presses.push(Press::Attack);
        (0..60).for_each(|_| r.step());
        hits.extend(r.events.drain(..).filter_map(|e| match e {
            Event::Hit { to, sound, .. } => Some((to, sound)),
            _ => None,
        }));
        r.actors.insert(2, dummy(2, [550.0, 200.0, 0.0]));
        r.actors.insert(3, dummy(3, [580.0, 200.0, 0.0]));
    }
    let on = |id| hits.iter().filter(|(to, _)| *to == id).count();
    println!("{} and {} hits", on(2), on(3));
    assert!(on(2) >= 20 && on(3) <= 8, "{} and {}", on(2), on(3));
    assert_eq!(hits[0].1.as_deref(), Some("R_GUN_HIT"));
}

#[test]
fn the_shot_bends_towards_whom_it_can_reach() {
    // A goblin is lower than the gun, so the Gunner aims low when it is near.
    let low = |x: f32, control: Control| {
        let mut r = room();
        r.add(Actor::new(1, CHARACTERS, gunner(MALE, 0), [300.0, 200.0, 0.0]));
        r.add(dummy(2, [x, 205.0, 0.0]));
        let mut low = false;
        for tick in 0..60 {
            let presses = if tick == 0 { vec![Press::Attack] } else { Vec::new() };
            r.actors.get_mut(&1).unwrap().control = Control { presses, ..control.clone() };
            r.step();
            low |= r.actors[&1].motion == Motion::Etc(1);
        }
        low
    };
    assert!(low(460.0, Control::default()));
    assert!(!low(900.0, Control::default()));
    assert!(!low(460.0, Control { x: 1, ..Control::default() }));
    assert!(low(900.0, Control { y: 1, ..Control::default() }));
}

#[test]
fn shots_in_the_air_push_back_and_up() {
    for (job, kind, count) in [(MALE, 0, 4), (FEMALE, 0, 4), (MALE, 1, 5), (MALE, 3, 1)] {
        let mut r = room();
        r.add(Actor::new(1, CHARACTERS, gunner(job, kind), [300.0, 200.0, 0.0]));
        r.actors.get_mut(&1).unwrap().control.presses.push(Press::Jump);
        let (mut air, mut back) = (0.0, 300.0_f32);
        while r.actors[&1].pos[2] < 60.0 {
            r.step();
        }
        let shots = shoot(&mut r, 2500.0, |r| {
            let a = &r.actors[&1];
            if a.pos[2] > 0.0 && a.airborne() {
                air += TICK;
                back = back.min(a.pos[0]);
            }
        });
        // Those after landing belong to the next string.
        let shots = shots.iter().filter(|(ms, _)| *ms < air * 1000.0).count();
        println!("{job} {kind}: {shots} shots, {air:.2} s in the air, back to {back}");
        assert_eq!(shots, count);
        assert!(back < 298.0);
    }
}
