//! What the creatures of the original can do, played by the programs in `content/remake/creature`.

use dfo_data::{Content, Creature, PERFORMERS, Raising};
use dfo_sim::*;
use std::{path::PathBuf, sync::{Arc, LazyLock}};

static LIBRARY: LazyLock<Arc<Library>> = LazyLock::new(|| {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let client = std::env::var_os("DFO_CLIENT").map_or_else(|| root.join("client/game"), PathBuf::from);
    Arc::new(Library::new(Arc::new(Content::open(client, vec![root.join("content")]).unwrap())).unwrap())
});

const ME: Id = 1;
const FOES: std::ops::Range<Id> = 10..18;
const AT: [f32; 2] = [900.0, 200.0];

/// Someone among enemies that only stand there and can take a lot.
fn arena(seed: u32) -> Room {
    let mut r = Room::new(Ground::open(2000.0, 400.0), seed).with_library(LIBRARY.clone(), 0);
    let mut me = LIBRARY.player(0, 0, 40, &[]).unwrap();
    me.stats.physical_attack = (100.0, 120.0);
    r.add(Actor::new(ME, CHARACTERS, Arc::new(me), [AT[0], AT[1], 0.0]));
    for id in FOES {
        let n = (id - FOES.start) as f32;
        let mut body = Body::clone(&LIBRARY.monster(1, 40, 0).unwrap());
        body.habits = None;
        body.scripts.clear();
        let pos = [AT[0] - 90.0 + 60.0 * n, AT[1] - 30.0 + 20.0 * (id % 4) as f32, 0.0];
        let mut foe = Actor::new(id, MONSTERS, Arc::new(body), pos);
        (foe.hp, foe.stats.hp_max) = (1e7, 1e7);
        r.add(foe);
    }
    r
}

fn species() -> Vec<(i32, Creature)> {
    let list = LIBRARY.content.list("creature/creature.usa.lst").unwrap();
    list.iter().map(|(i, file)| (*i, Creature::load(&LIBRARY.content, file).unwrap())).collect()
}

fn show_off(r: &mut Room, index: i32, creature: &Creature, over: bool) -> Id {
    let raising = Raising::load(&LIBRARY.content).unwrap();
    let skill = &creature.skills[usize::from(over)];
    let what = Performance {
        object: PERFORMERS + index * 2 + i32::from(over),
        strength: raising.strength(30, 40, creature),
        level: 30,
        piercing: skill.piercing,
        values: skill.at(30, creature.levels[1]),
        numbers: creature.numbers.clone(),
    };
    r.show_off(ME, [AT[0] - 55.0, AT[1], creature.height], &what).unwrap()
}

#[test]
fn every_creature_shows_what_it_can_do() {
    let mut wrong = Vec::new();
    for (index, creature) in species() {
        for over in [false, true] {
            let skill = &creature.skills[usize::from(over)];
            if skill.passive || !creature.knows(over, 50) {
                continue;
            }
            let (mut hits, mut most, mut statuses, mut pictures, mut summons) = (0, 0.0_f32, 0, 0, 0);
            let mut r = arena(5);
            let before = r.actors[&ME].stats.clone();
            let id = show_off(&mut r, index, &creature, over);
            let mut stronger = false;
            for _ in 0..(8.0 / TICK) as u32 {
                r.step();
                stronger |= r.actors.get(&ME).is_some_and(|a| a.stats != before || a.armor() != dfo_data::DamageType::Normal);
                for event in std::mem::take(&mut r.events) {
                    match event {
                        Event::Hit { by, amount, .. } if by == ME => (hits, most) = (hits + 1, most.max(amount)),
                        Event::Status { .. } => statuses += 1,
                        Event::Recovered { .. } => stronger = true,
                        Event::Show { .. } => pictures += 1,
                        Event::Arrived { id } => summons += usize::from(r.actors.get(&id).is_some_and(|a| a.sort() == Sort::Monster)),
                        _ => {}
                    }
                }
            }
            let resists = r.actors.values().any(|a| a.team == MONSTERS && a.stats.resistance[0] < 0.0);
            let lasts = r.actors.contains_key(&id);
            println!(
                "{index:2} {:14} {:24} hits {hits:3} most {most:6.0} statuses {statuses:2} pictures {pictures:3} summons {summons} stronger {stronger} resists less {resists} lasts {lasts}",
                creature.name, skill.name
            );
            wrong.extend(r.mistakes());
            if hits + statuses + summons == 0 && !stronger && !resists {
                wrong.push(format!("{index} {} {over}: nothing happens", creature.name));
            }
            if lasts && summons == 0 {
                wrong.push(format!("{index} {} {over}: goes on and on", creature.name));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn they_learn_and_grow_as_the_files_say() {
    let raising = Raising::load(&LIBRARY.content).unwrap();
    let all = species();
    let faras = &all.iter().find(|(i, _)| *i == 1).unwrap().1;
    assert_eq!(raising.level(0, faras), 1);
    assert_eq!(raising.level(2, faras), 2);
    assert_eq!(raising.level(raising.exp(20), faras), 20);
    assert_eq!(raising.level(raising.exp(20) - 1, faras), 19);
    assert_eq!(raising.level(u32::MAX, faras), 50);
    assert_eq!(faras.grows, Some((2, 20, false)));
    assert!(!faras.knows(true, 9) && faras.knows(true, 10) && faras.knows(false, 1));
    // (9 + 6 L) and (7 + 5 L) with L = 10 * 0.4 + 30 * 1.6 = 52.
    assert_eq!(raising.strength(10, 30, faras), (321.0, 267.0));
    let pentabas = &all.iter().find(|(i, _)| *i == 2).unwrap().1;
    assert_eq!(pentabas.levels, [20, 50]);
    let told = pentabas.skills[1].told(1, 50);
    assert!(told.contains("100% chance") && told.contains("for 4 seconds") && !told.contains("%d"), "{told}");
}
