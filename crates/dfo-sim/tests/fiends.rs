//! The fiends of Hell Mode and the gates that hold them, played by the programs in `content/remake/monster/cosmofiend`.

use dfo_data::{Content, Equipment};
use dfo_sim::*;
use std::{collections::BTreeMap, path::PathBuf, sync::{Arc, LazyLock}};

static LIBRARY: LazyLock<Arc<Library>> = LazyLock::new(|| {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let client = std::env::var_os("DFO_CLIENT").map_or_else(|| root.join("client/game"), PathBuf::from);
    Arc::new(Library::new(Arc::new(Content::open(client, vec![root.join("content")]).unwrap())).unwrap())
});

const SWORD: &str = "equipment/character/swordman/weapon/ssword/bantu_lefthand.equ";
const ME: Id = 1;
const FIEND: Id = 10;

fn room(seed: u32) -> Room {
    let mut r = Room::new(Ground::open(1600.0, 400.0), seed).with_library(LIBRARY.clone(), 0);
    let me = LIBRARY.player(0, 0, 40, &[Equipment::load(&LIBRARY.content, SWORD).unwrap()]).unwrap();
    r.add(Actor::new(ME, CHARACTERS, Arc::new(me), [700.0, 200.0, 0.0]));
    r.actors.get_mut(&ME).unwrap().stats.hp_max = 1e6;
    r
}

/// Go up to someone and strike.
fn strike(r: &mut Room, foe: Id) {
    let sign = |v: f32, near: f32| if v.abs() > near { v.signum() as i8 } else { 0 };
    let Some(to) = r.actors.get(&foe).map(|a| a.pos) else { return };
    let tick = r.tick;
    let me = r.actors.get_mut(&ME).unwrap();
    let (dx, dy) = (to[0] - me.pos[0], to[1] - me.pos[1]);
    let close = dx.abs() < 70.0 && dy.abs() < 12.0;
    // Turn round first.
    let turned = me.left == (dx < 0.0);
    me.control = Control {
        x: if close && turned { 0 } else { sign(dx, 0.0) },
        y: sign(dy, 5.0),
        presses: if close && turned && tick % 10 == 0 { vec![Press::Attack] } else { Vec::new() },
        ..Control::default()
    };
}

/// How often each thing came into the room in so many seconds, and how often each thing struck.
fn watch(r: &mut Room, seconds: f32, mut each: impl FnMut(&mut Room, u32)) -> (BTreeMap<i32, u32>, u32, Vec<String>) {
    let (mut came, mut hits, mut said) = (BTreeMap::new(), 0, Vec::new());
    for t in 0..(seconds / TICK) as u32 {
        each(r, t);
        r.actors.get_mut(&ME).unwrap().hp = 1e6;
        r.step();
        for event in std::mem::take(&mut r.events) {
            match event {
                Event::Arrived { id } => {
                    if let Some(a) = r.actors.get(&id) {
                        *came.entry(a.body.index).or_default() += 1;
                    }
                }
                Event::Hit { to: ME, .. } => hits += 1,
                Event::Show { show: Show::Say(line), .. } => said.push(line),
                _ => {}
            }
        }
    }
    (came, hits, said)
}

/// A few fights, since luck decides which attacks one gets to see.
fn fight(index: i32, share_of_health: &[f32]) -> (BTreeMap<i32, u32>, u32, Vec<String>) {
    let mut all = (BTreeMap::new(), 0, Vec::new());
    for seed in 1..=4 {
        let (came, hits, said) = one_fight(index, share_of_health, seed);
        came.into_iter().for_each(|(thing, n)| *all.0.entry(thing).or_default() += n);
        all.1 += hits;
        all.2.extend(said);
    }
    all
}

fn one_fight(index: i32, share_of_health: &[f32], seed: u32) -> (BTreeMap<i32, u32>, u32, Vec<String>) {
    let mut r = room(seed);
    r.add(Actor::new(FIEND, MONSTERS, LIBRARY.monster(index, 28, 0).unwrap(), [900.0, 200.0, 0.0]));
    let parts = share_of_health.to_vec();
    let found = watch(&mut r, 90.0, |r, t| {
        // Every ten seconds it has lost more.
        if let (Some(part), Some(a)) = (parts.get((t / 600) as usize), r.actors.get_mut(&FIEND)) {
            a.hp = a.hp.min(a.stats.hp_max * part);
        }
    });
    assert_eq!(r.mistakes(), Vec::<String>::new());
    println!("{index}: {found:?}");
    found
}

#[test]
fn blaze_calls_stars_and_spirits() {
    let (came, hits, said) = fight(1050, &[]);
    for thing in [30500, 30501, 30502, 30503, 610] {
        assert!(came.contains_key(&thing), "nothing of {thing}");
    }
    assert!(hits > 10 && said.len() > 3);
}

#[test]
fn miasma_fills_the_room() {
    let (came, hits, said) = fight(1051, &[]);
    for thing in [30513, 30514, 30515, 30070, 1061, 30516] {
        assert!(came.contains_key(&thing), "nothing of {thing}");
    }
    assert!(hits > 10 && said.len() > 3);
}

#[test]
fn nightshade_sows_when_she_is_hurt() {
    let (came, hits, said) = fight(1052, &[1.0, 0.75, 0.75, 0.55, 0.35, 0.15]);
    for thing in [30520, 30521, 30522, 30525, 30527, 905] {
        assert!(came.contains_key(&thing), "nothing of {thing}");
    }
    assert_eq!(came[&30521], 160);
    assert_eq!(came[&30522], 4);
    assert!(hits > 5 && said.len() > 3);
}

#[test]
fn what_blaze_is_dealt_comes_back() {
    let mut r = room(3);
    r.add(Actor::new(FIEND, MONSTERS, LIBRARY.monster(1050, 28, 0).unwrap(), [760.0, 200.0, 0.0]));
    let (mut last, mut back) = (0.0_f32, 0);
    for t in 0..(90.0 / TICK) as u32 {
        // Blow after blow would keep him from doing anything.
        if t % 300 < 60 { strike(&mut r, FIEND) } else { r.actors.get_mut(&ME).unwrap().control = Control::default() }
        r.actors.get_mut(&ME).unwrap().hp = 1e6;
        let fiend = r.actors.get_mut(&FIEND).unwrap();
        fiend.hp = fiend.stats.hp_max;
        r.step();
        for event in std::mem::take(&mut r.events) {
            match event {
                Event::Hit { by: ME, to: FIEND, amount, .. } => last = amount,
                // Burns hurt as well.
                Event::Hurt { to: ME, amount } => back += u32::from(amount == last.floor()),
                _ => {}
            }
        }
    }
    println!("{back} blows came back");
    assert!(back > 0);
}

#[test]
fn a_gate_holds_until_it_breaks() {
    let mut r = room(5);
    let gate = r.place(30507, 19, [760.0, 200.0, 0.0]).unwrap();
    for id in 20..26 {
        let mut keeper = Body::clone(&LIBRARY.monster(1, 19, 0).unwrap());
        keeper.habits = None;
        r.add(Actor::new(id, MONSTERS, Arc::new(keeper), [900.0 + 20.0 * id as f32, 200.0, 0.0]));
    }
    let firm = |r: &Room| (20..26).filter(|id| r.actors[id].untouchable()).count();
    let mut opened = None;
    r.actors.get_mut(&ME).unwrap().stats.physical_attack = (300.0, 300.0);
    for t in 0..(120.0 / TICK) as u32 {
        strike(&mut r, gate);
        r.step();
        if t == 60 {
            assert_eq!(firm(&r), 4);
        }
        if std::mem::take(&mut r.events).iter().any(|e| matches!(e, Event::Opened { id, .. } if *id == gate)) {
            opened = Some(t);
            break;
        }
    }
    println!("it broke after {opened:?} ticks");
    assert!(opened.is_some_and(|t| t > 60));
    (0..30).for_each(|_| r.step());
    assert_eq!(firm(&r), 0);
    assert!(r.actors.contains_key(&gate) && r.actors[&gate].untouchable());
    assert_eq!(r.mistakes(), Vec::<String>::new());
}
