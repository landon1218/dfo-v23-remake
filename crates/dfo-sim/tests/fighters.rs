//! Player characters that the computer plays, each with its own gear, skills, trees and keys.

use dfo_data::Content;
use dfo_sim::*;
use std::{
    collections::BTreeSet,
    path::PathBuf,
    sync::{Arc, LazyLock},
};

static LIBRARY: LazyLock<Arc<Library>> = LazyLock::new(|| {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let client = std::env::var_os("DFO_CLIENT").map_or_else(|| root.join("client/game"), PathBuf::from);
    Arc::new(Library::new(Arc::new(Content::open(client, vec![root.join("content")]).unwrap())).unwrap())
});

const IT: Id = 1;
const FOE: Id = 2;
/// Its files were never shipped.
const LOST: i32 = 20605;
/// The Reckless Slayer, who comes close and strikes.
const RIVAL: i32 = 411;
/// Something that flies straight on.
const ARROW: i32 = 30041;

/// The fighter against another one that takes a lot: they are made to fight people.
fn duel(index: i32, team: u8, seed: u32) -> Room {
    let mut r = Room::new(Ground::open(1600.0, 400.0), seed).with_library(LIBRARY.clone(), 0);
    let body = LIBRARY.fighter(index, None, 0).unwrap_or_else(|e| panic!("{index}: {e:#}"));
    let level = body.stats.level;
    r.add(Actor::new(IT, team, body, [500.0, 200.0, 0.0]));
    let other = if team == MONSTERS { CHARACTERS } else { MONSTERS };
    let mut foe = Actor::new(FOE, other, LIBRARY.fighter(RIVAL, Some(level), 0).unwrap(), [680.0, 220.0, 0.0]);
    (foe.hp, foe.stats.hp_max) = (1e9, 1e9);
    r.add(foe);
    r
}

#[derive(Default)]
struct Bout {
    hits: usize,
    skills: BTreeSet<u16>,
    blows: usize,
    moved: f32,
    said: usize,
    made: usize,
}

fn fight(r: &mut Room, seconds: f32, bout: &mut Bout) {
    let mut before = (State::Stand, r.actors[&IT].pos);
    for _ in 0..(seconds / TICK) as u32 {
        r.step();
        if let Some(a) = r.actors.get(&IT) {
            if a.state != before.0 {
                match a.state {
                    State::Skill(skill, _) => _ = bout.skills.insert(skill),
                    State::Attack(_) | State::Shoot(_) | State::JumpAttack | State::DashAttack => bout.blows += 1,
                    _ => {}
                }
            }
            bout.moved += (a.pos[0] - before.1[0]).hypot(a.pos[1] - before.1[1]);
            before = (a.state, a.pos);
        }
        for event in std::mem::take(&mut r.events) {
            match event {
                Event::Hit { by: IT, .. } => bout.hits += 1,
                Event::Show { by: IT, show: Show::Say(_) } => bout.said += 1,
                Event::Arrived { .. } => bout.made += 1,
                _ => {}
            }
        }
    }
}

/// One part of all of them, so that several parts run side by side.
fn all_fight(part: usize) {
    let (mut wrong, mut idle) = (Vec::new(), 0);
    let all: Vec<i32> = LIBRARY.fighters.keys().copied().filter(|i| *i != LOST).collect();
    for &index in all.iter().skip(part).step_by(4) {
        let r = duel(index, MONSTERS, 0);
        let me = &r.actors[&IT];
        let role = me.body.role.clone().unwrap();
        let (hp, level, known) = (me.stats.hp_max, me.stats.level, me.skills.len());
        // Some are careful or clumsy, so each gets several bouts.
        let mut bout = Bout::default();
        for seed in 0..6 {
            let mut r = duel(index, MONSTERS, 7 + index as u32 + seed);
            fight(&mut r, 45.0, &mut bout);
            wrong.extend(r.mistakes());
        }
        println!(
            "{index:5} {:22} job {} lv {level:2} hp {hp:7.0} skills {known:2} used {:2} blows {:3} hits {:3} moved {:6.0} made {:3} said {:2}",
            role.who.name, role.who.job, bout.skills.len(), bout.blows, bout.hits, bout.moved, bout.made, bout.said,
        );
        // The first waits for someone to look after, the next for someone further away, then one for company, and the
        // last for whoever comes near, while keeping away.
        let patient = [20900, 10611, 15401, 10608].contains(&index);
        if bout.blows + bout.skills.len() + bout.made == 0 && !patient {
            wrong.push(format!("{index} {} does nothing", role.who.name));
        }
        idle += usize::from(bout.hits == 0);
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    // Some keep away, or shoot over whoever stands too near; but not many.
    assert!(idle * 4 <= all.len().div_ceil(4), "{idle} never hit anyone");
}

#[test]
fn everyone_fights_1() {
    all_fight(0);
}

#[test]
fn everyone_fights_2() {
    all_fight(1);
}

#[test]
fn everyone_fights_3() {
    all_fight(2);
}

#[test]
fn everyone_fights_4() {
    all_fight(3);
}

#[test]
fn enemies_among_them_have_to_be_beaten() {
    let mut r = duel(600, MONSTERS, 3);
    r.actors.get_mut(&FOE).unwrap().hp = 1e9;
    assert_eq!(r.enemies_left(CHARACTERS), 1);
    r.actors.get_mut(&IT).unwrap().hp = 0.0;
    let mut died = false;
    for _ in 0..(8.0 / TICK) as u32 {
        r.step();
        died |= std::mem::take(&mut r.events).iter().any(|e| matches!(e, Event::Died { id: IT, .. }));
    }
    assert!(died && !r.actors.contains_key(&IT), "it should be gone after a while");
    assert_eq!(r.enemies_left(CHARACTERS), 0);
}

/// Grand Dolph is as experienced as whoever calls him, but his blessings stay at the first level.
#[test]
fn some_skills_keep_their_level() {
    for level in [20, 60] {
        let dolph = Actor::new(IT, CHARACTERS, LIBRARY.fighter(20404, Some(level), 0).unwrap(), [0.0; 3]);
        assert!([45, 7, 53].iter().all(|s| dolph.skills[s].level == 1), "at level {level}");
    }
}

#[test]
fn friends_do_not_have_to_be_beaten() {
    let r = duel(610, CHARACTERS, 3);
    assert_eq!((r.enemies_left(CHARACTERS), r.enemies_left(MONSTERS)), (1, 1));
}

/// `FIGHTER=600 fighters watch --ignored --nocapture` tells what one of them does.
#[test]
#[ignore]
fn watch() {
    let index = std::env::var("FIGHTER").ok().and_then(|n| n.parse().ok()).unwrap_or(600);
    let mut r = duel(index, MONSTERS, 7);
    let role = r.actors[&IT].body.role.clone().unwrap();
    println!("{} quick {:?} skills {:?}", role.who.name, role.who.quick, r.actors[&IT].skills.keys());
    for (n, k) in role.who.keys.iter().enumerate() {
        println!("  {n} {} {:?}", k.name, k.steps.iter().take(4).collect::<Vec<_>>());
    }
    for (n, frame) in r.actors[&IT].body.clips.get(&Motion::Attack(0)).iter().flat_map(|c| &c.frames).enumerate() {
        println!("  blow frame {n} hits {:?}", frame.hits);
    }
    let foe = &r.actors[&FOE].body.clips[&Motion::Rest].frames[0];
    println!("  foe {:?} step {:?}", foe.body, r.actors[&IT].body.attack_step);
    println!("  damage {} stats {:?}", role.who.damage, r.actors[&IT].stats);
    println!("  blow {:?}", r.actors[&IT].body.attacks.get(&Motion::Attack(0)));
    let mut before = (State::Stand, 0);
    for tick in 0..(20.0 / TICK) as u32 {
        r.step();
        let (Some(a), Some(foe)) = (r.actors.get(&IT), r.actors.get(&FOE)) else { break };
        let now = (a.state, a.control.presses.len() + a.control.held.len());
        if now != before || tick % 60 == 0 {
            println!(
                "{:6.2} {:?} at {:.0?} foe {:.0?} left {} target {:?} mp {:.0} control {:?} cooling {:?}",
                tick as f32 * TICK, a.state, a.pos, foe.pos, a.left, a.target, a.mp, a.control, a.cooldowns
            );
            before = now;
        }
        for event in std::mem::take(&mut r.events) {
            println!("        {event:?}");
        }
    }
    println!("{:?}", r.mistakes());
}

#[test]
fn some_wear_what_suits_their_level() {
    // The young mage's file says that her things grow with her; Anastatia's does not.
    let attack = |index: i32, level: u32| LIBRARY.fighter(index, Some(level), 0).unwrap().stats.physical_attack.1;
    assert!(attack(15404, 60) > 1.5 * attack(15404, 30));
    assert_eq!(attack(5602, 60), attack(5602, 40));
}

#[test]
fn the_wary_step_out_of_the_line_of_fire() {
    // Her `[far attack reaction rate]` is 100. The same fighter without it shows what she does anyway.
    let index = 5400;
    // Both keep their hands still: whoever is in the middle of a blow cannot step aside.
    let she = |wary: bool| {
        let mut body = (*LIBRARY.fighter(index, None, 0).unwrap()).clone();
        let mut role = (*body.role.clone().unwrap()).clone();
        let mut who = (*role.who).clone();
        assert_eq!(who.wary, 100.0);
        who.wary = if wary { who.wary } else { 0.0 };
        who.keys.clear();
        role.who = Arc::new(who);
        body.role = Some(Arc::new(role));
        Arc::new(body)
    };
    // How often she is out of the way by the time the thing that flies at her is there.
    let spared = |body: &Arc<Body>| {
        let out = (1..=40).filter(|seed| {
            let mut r = Room::new(Ground::open(1600.0, 400.0), *seed).with_library(LIBRARY.clone(), 0);
            r.add(Actor::new(IT, MONSTERS, body.clone(), [700.0, 200.0, 0.0]));
            let mut foe = Actor::new(FOE, CHARACTERS, LIBRARY.fighter(RIVAL, None, 0).unwrap(), [200.0, 200.0, 0.0]);
            (foe.hp, foe.stats.hp_max, foe.idle) = (1e9, 1e9, true);
            r.add(foe);
            (0..60 + seed).for_each(|_| r.step());
            let from = r.actors[&IT].pos;
            let mut thing = Actor::new(9_000, CHARACTERS, LIBRARY.object(ARROW, 1).unwrap(), [from[0] - 340.0, from[1], 40.0]);
            thing.vel = [500.0, 0.0, 0.0];
            r.add(thing);
            (0..40).for_each(|_| r.step());
            (r.actors[&IT].pos[1] - from[1]).abs() > 25.0
        });
        out.count()
    };
    let (wary, careless) = (spared(&she(true)), spared(&she(false)));
    println!("fighter {index} was out of the way {wary} of 40 times, and {careless} times if she did not care");
    assert!(wary >= careless + 12, "{wary} and {careless}");
}
