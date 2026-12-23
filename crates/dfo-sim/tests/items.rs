//! Using the original's items in a fight.

use dfo_data::{Content, Effect, Stackable};
use dfo_sim::*;
use std::{
    path::PathBuf,
    sync::{Arc, LazyLock},
};

static LIBRARY: LazyLock<Arc<Library>> = LazyLock::new(|| {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let client = std::env::var_os("DFO_CLIENT").map_or_else(|| root.join("client/game"), PathBuf::from);
    Arc::new(Library::new(Arc::new(Content::open(client, vec![root.join("content")]).unwrap())).unwrap())
});
static LIST: LazyLock<dfo_data::List> = LazyLock::new(|| LIBRARY.content.list("stackable/stackable.usa.lst").unwrap());

fn item(index: i32) -> Stackable {
    Stackable::load(&LIBRARY.content, index, &LIST[&index]).unwrap()
}

/// A player of this class, 1, and 200 pixels ahead a goblin that only stands there, 2.
fn arena(job: i32) -> Room {
    let mut r = Room::new(Ground::open(2000.0, 400.0), 1).with_library(LIBRARY.clone(), 0);
    r.add(Actor::new(1, CHARACTERS, Arc::new(LIBRARY.player(job, 0, 10, &[]).unwrap()), [300.0, 200.0, 0.0]));
    let goblin = Arc::new(Body { habits: None, ..(*LIBRARY.monster(1, 60, 0).unwrap()).clone() });
    r.add(Actor::new(2, MONSTERS, goblin, [500.0, 200.0, 0.0]));
    r
}

fn run(r: &mut Room, ms: f32) {
    (0..(ms * 0.001 / TICK).round() as u32).for_each(|_| r.step());
}

#[test]
fn potions_heal_bit_by_bit() {
    let mut r = arena(0);
    r.actors.get_mut(&1).unwrap().hp = 1.0;
    let potion = item(1001);
    let Effect::Recover { mana: false, percent: false, amount, ms } = potion.effects[0].0 else {
        panic!("{:?}", potion.effects)
    };
    assert!(r.use_item(1, &potion.effects));
    run(&mut r, ms / 2.0);
    let half = r.actors[&1].hp;
    assert!((half - 1.0 - amount / 2.0).abs() < amount * 0.1, "{half} of {amount}");
    run(&mut r, ms);
    let whole = r.actors[&1].hp;
    assert!((whole - 1.0 - amount).abs() < amount * 0.1, "{whole} of {amount}");
    assert!(r.events.contains(&Event::Recovered { id: 1, mana: false, amount }));
}

/// Whatever the class and the way of throwing, something flies off and one can go on fighting.
#[test]
fn everyone_can_throw_everything() {
    for job in 0..5 {
        // A stone, a boomerang and a bomb: one for each way of throwing.
        for (way, index) in [(1, "stone1"), (2, "boomerang1"), (3, "bomber1")] {
            let index = LIST.iter().find(|(_, path)| path.ends_with(&format!("{index}.stk"))).map(|(i, _)| *i).unwrap();
            let thing = item(index);
            assert!(matches!(thing.effects[0].0, Effect::Throw { motion, .. } if motion == way), "{:?}", thing.effects);
            let mut r = arena(job);
            assert!(r.use_item(1, &thing.effects));
            assert_eq!(r.actors[&1].state, State::Skill(THROWING, 0));
            let mut flew = false;
            for _ in 0..90 {
                r.step();
                flew |= r.actors.len() > 2;
            }
            assert!(flew, "class {job} throws nothing with {index}");
            assert_eq!(r.actors[&1].state, State::Stand, "class {job} with {index}");
        }
    }
}

#[test]
fn cures_shields_and_speed_do_what_they_say() {
    let mut r = arena(0);
    r.afflict(Some(2), 1, "freeze", &[1000.0, 10.0, 60_000.0]);
    assert_eq!(r.actors[&1].state, State::Bound);
    assert!(r.use_item(1, &item(1008).effects), "an antidote");
    assert_eq!(r.actors[&1].state, State::Bound);
    assert!(r.use_item(1, &item(1005).effects), "a defrosting potion");
    assert_eq!(r.actors[&1].state, State::Stand);

    let before = r.actors[&1].stats.move_speed;
    let haste = item(1006).effects;
    assert!(r.use_item(1, &haste) && r.use_item(1, &haste));
    assert_eq!(r.actors[&1].stats.move_speed, before + 150.0, "twice does not add up");
    run(&mut r, 20_100.0);
    assert_eq!(r.actors[&1].stats.move_speed, before);

    assert!(r.use_item(1, &item(1104).effects));
    assert_eq!(r.actors[&1].armor(), dfo_data::DamageType::SuperArmor);
    run(&mut r, 10_100.0);
    assert_eq!(r.actors[&1].armor(), dfo_data::DamageType::Normal);
}

#[test]
fn every_class_can_throw_stones() {
    for job in 0..6 {
        let mut r = arena(job);
        assert!(r.use_item(1, &item(6003).effects));
        assert!(!r.use_item(1, &item(6003).effects), "still busy with the first");
        run(&mut r, 2500.0);
        let hits = r.events.iter().filter(|e| matches!(e, Event::Hit { by: 1, thrown: true, to: 2, .. })).count();
        assert_eq!(hits, 1, "class {job}: {:?}", r.events);
        assert_eq!(r.actors[&1].state, State::Stand);
    }
}

/// What things out of the bag turn into, and how many blows they deal to someone who stands in their way.
#[test]
fn bombs_nuts_flasks_and_disks_do_their_work() {
    // The item, what comes of it, and the fewest blows.
    let all: [(i32, &[i32], usize); 7] = [
        (6004, &[50580, 50590], 1),
        (6012, &[50100, 50200], 1),
        (6047, &[51000, 51100], 1),
        (6005, &[50700, 50750, 40002, 40003], 2),
        (6002, &[50300], 2),
        (6001, &[50400], 2),
        (6020, &[50001, 40002], 1),
    ];
    for (index, things, blows) in all {
        let (mut came, mut hits) = (std::collections::BTreeSet::new(), 0);
        // Where it comes down differs, so the goblin stands in different places.
        for ahead in [60.0, 130.0, 200.0, 260.0, 320.0] {
            let mut r = arena(0);
            let foe = r.actors.get_mut(&2).unwrap();
            (foe.pos[0], foe.stats.hp_max, foe.hp) = (300.0 + ahead, 1e6, 1e6);
            assert!(r.use_item(1, &item(index).effects));
            for t in 0..(7.0 / TICK) as u32 {
                // Mines wait for someone to come.
                if t == 120 && index == 6020 {
                    let mine = r.actors.values().find(|a| a.body.index == 50001).map(|a| a.pos);
                    r.actors.get_mut(&2).unwrap().pos = mine.expect("the mine lies there");
                }
                r.step();
                for event in std::mem::take(&mut r.events) {
                    match event {
                        Event::Arrived { id } => came.extend(r.actors.get(&id).map(|a| a.body.index)),
                        Event::Hit { to: 2, .. } => hits += 1,
                        _ => {}
                    }
                }
            }
            assert_eq!(r.mistakes(), Vec::<String>::new());
            let left: Vec<_> = r.actors.values().filter(|a| a.sort() == Sort::Object).map(|a| a.body.index).collect();
            assert!(left.is_empty() || index == 6020, "{index} leaves {left:?} behind");
        }
        println!("{index} {}: {came:?}, {hits} blows", item(index).name);
        assert!(things.iter().all(|t| came.contains(t)) && hits >= blows, "{index}: {came:?}, {hits} blows");
    }
}

/// Nothing the original has breaks the room, and everything thrown appears.
#[test]
fn every_item_can_be_used() {
    let (mut used, mut silent) = (0, Vec::new());
    for (&index, path) in LIST.iter() {
        let Ok(item) = Stackable::load(&LIBRARY.content, 0, path) else { continue };
        if item.effects.is_empty() {
            continue;
        }
        used += 1;
        let mut r = arena(0);
        assert!(r.use_item(1, &item.effects), "{index} {}", item.name);
        let makes = |e: &Effect| matches!(e, Effect::Throw { .. } | Effect::Summon { .. });
        run(&mut r, 2000.0);
        if item.effects.iter().any(|(e, _)| makes(e)) && !r.events.iter().any(|e| matches!(e, Event::Arrived { .. })) {
            silent.push((index, item.name));
        }
    }
    println!("{used} items used; nothing appeared for {silent:?}");
    assert!(used > 150 && silent.is_empty());
}

#[test]
fn items_the_original_has_in_code_work() {
    // A battle potion works five times at once and not more, all of them for as long as the last.
    let mut r = arena(0);
    let before = r.actors[&1].stats.move_speed;
    let haste = item(6502);
    let mut speeds = vec![before];
    for _ in 0..6 {
        assert!(r.use_item(1, &haste.effects));
        speeds.push(r.actors[&1].stats.move_speed);
    }
    assert!(speeds[..6].windows(2).all(|s| s[1] > s[0]) && speeds[6] == speeds[5], "{speeds:?}");
    // One that throws everybody back does no harm.
    let goblin = |r: &Room| (r.actors[&2].hp, r.actors[&2].pos[0]);
    let (hp, x) = goblin(&r);
    assert!(r.use_item(1, &item(6506).effects));
    run(&mut r, 1000.0);
    assert!(goblin(&r).0 == hp && goblin(&r).1 > x + 20.0, "{:?} from {:?}", goblin(&r), (hp, x));
    // Fire only for what is in the air.
    let mut r = arena(0);
    assert!(r.use_item(1, &item(1126).effects));
    assert_eq!(goblin(&r), (hp, x));
    r.actors.get_mut(&2).unwrap().pos[2] = 50.0;
    assert!(r.use_item(1, &item(1126).effects));
    assert!(goblin(&r).0 < hp);
    // The weapon is of one of the elements, for a while.
    assert!(r.use_item(1, &item(1091).effects));
    assert!((1.0..=4.0).contains(&r.actors[&1].stats.weapon_element));
    run(&mut r, 31_000.0);
    assert_eq!(r.actors[&1].stats.weapon_element, 0.0);
}
