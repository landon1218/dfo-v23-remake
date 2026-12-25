//! Slayer against Lorien's goblins, using the original client's data.

use dfo_data::{Content, Dungeon, Equipment, Map, Reaction};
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

fn slayer(level: u32) -> Arc<Body> {
    let sword = "equipment/character/swordman/weapon/ssword/bantu_lefthand.equ";
    let sword = Equipment::load(&LIBRARY.content, sword).unwrap();
    Arc::new(LIBRARY.player(0, 0, level, &[sword]).unwrap())
}

fn goblin(level: u32) -> Arc<Body> {
    LIBRARY.monster(1, level, 0).unwrap()
}

/// A goblin that only stands there.
fn dummy(level: u32) -> Arc<Body> {
    Arc::new(Body { habits: None, ..(*goblin(level)).clone() })
}

fn room() -> Room {
    Room::new(Ground::open(2000.0, 400.0), 1).with_library(LIBRARY.clone(), 0)
}

fn run(room: &mut Room, ms: f32, mut each: impl FnMut(&Room)) {
    for _ in 0..(ms * 0.001 / TICK).round() as u32 {
        room.step();
        each(room);
    }
}

#[test]
fn bodies_hold_the_original_numbers() {
    let s = slayer(1);
    assert_eq!((s.stats.hp_max, s.stats.strength, s.stats.weight), (180.0, 7.0, 68_000.0));
    assert_eq!(s.stats.physical_attack, (80.0, 80.0));
    assert_eq!((s.jump_frames, s.down_frames), ([1, 8, 15], [3, 4]));
    assert_eq!((s.combo_frames.as_slice(), s.reach), ([5, 4].as_slice(), [20.0, 5.0]));
    let hits = &s.clips[&Motion::Attack(0)].frames[3].hits;
    assert_eq!(hits[0].pos, [49.0, -10.0, 47.0]);
    let g = goblin(1);
    assert_eq!((g.stats.hp_max, g.stats.physical_defense, g.stats.hit_recovery), (50.0, 150.0, 500.0));
    let habits = g.habits.as_ref().unwrap();
    assert_eq!((g.stats.sight, g.stats.warlike, habits.attack_delay_ms), (300.0, 60.0, 1500.0));
    assert_eq!(habits.attacks.iter().map(|c| (c.attack, c.weight)).collect::<Vec<_>>(), [(0, 20.0)]);
}

#[test]
fn walking_running_and_jumping_cover_the_right_distance() {
    let mut r = room();
    r.add(Actor::new(1, 0, slayer(1), [100.0, 200.0, 0.0]));
    r.actors.get_mut(&1).unwrap().control = Control { x: 1, ..Control::default() };
    run(&mut r, 1000.0, |_| {});
    let walked = r.actors[&1].pos[0] - 100.0;
    assert!((walked - 143.0 * 0.85).abs() < 3.0, "{walked}");

    r.actors.get_mut(&1).unwrap().control = Control { x: 1, run: true, ..Control::default() };
    let from = r.actors[&1].pos[0];
    run(&mut r, 1000.0, |_| {});
    let ran = r.actors[&1].pos[0] - from;
    assert!((ran - 286.0 * 0.85).abs() < 5.0, "{ran}");

    let me = r.actors.get_mut(&1).unwrap();
    me.control = Control { presses: vec![Press::Jump], ..Control::default() };
    let (mut top, mut air) = (0.0_f32, 0);
    run(&mut r, 2000.0, |r| {
        top = top.max(r.actors[&1].pos[2]);
        air += u32::from(r.actors[&1].pos[2] > 0.0);
    });
    assert!((top - 125.6).abs() < 2.0, "{top}");
    let seconds = air as f32 * TICK;
    assert!((seconds - 2.0 * 613.9 / 1500.0).abs() < 0.04, "{seconds}");
    assert_eq!(r.actors[&1].state, State::Stand);
}

#[test]
fn a_hit_stuns_for_the_documented_time_and_pushes_thirty_pixels() {
    let mut r = room();
    r.add(Actor::new(1, 0, slayer(1), [100.0, 200.0, 0.0]));
    r.add(Actor::new(2, 1, dummy(20), [170.0, 200.0, 0.0]));
    r.actors.get_mut(&1).unwrap().control.presses.push(Press::Attack);
    let (mut flinch, mut frozen) = (0, 0);
    run(&mut r, 1500.0, |r| {
        let g = &r.actors[&2];
        flinch += u32::from(g.state == State::Flinch);
        frozen += u32::from(g.freeze_ms > 0.0);
    });
    let hits = r.events.iter().filter(|e| matches!(e, Event::Hit { .. })).count();
    assert_eq!(hits, 1, "one swing hits once: {:?}", r.events);
    let moved = r.actors[&2].pos[0] - 170.0;
    assert!((moved - 30.0).abs() < 4.0, "{moved}");
    // Short sword: 90 ms of hit stop, then 375 ms of stun.
    let ms = |ticks: u32| ticks as f32 * TICK * 1000.0;
    assert!((ms(frozen) - 90.0).abs() < 20.0, "{}", ms(frozen));
    assert!((ms(flinch) - 465.0).abs() < 40.0, "{}", ms(flinch));
}

#[test]
fn three_presses_make_a_three_hit_combo() {
    let mut r = room();
    r.add(Actor::new(1, 0, slayer(1), [100.0, 200.0, 0.0]));
    r.add(Actor::new(2, 1, dummy(20), [160.0, 200.0, 0.0]));
    let mut seen = Vec::new();
    for tick in 0..180 {
        if tick % 6 == 0 {
            r.actors.get_mut(&1).unwrap().control.presses.push(Press::Attack);
        }
        r.step();
        if let State::Attack(n) = r.actors[&1].state {
            if seen.last() != Some(&n) {
                seen.push(n);
            }
        }
    }
    assert_eq!(&seen[..3], [0, 1, 2]);
    let hits = r.events.iter().filter(|e| matches!(e, Event::Hit { .. })).count();
    assert!(hits >= 3, "{hits} hits");
}

#[test]
fn knockdowns_bounce_then_get_up() {
    let mut r = room();
    r.add(Actor::new(2, 1, dummy(20), [500.0, 200.0, 0.0]));
    r.actors.get_mut(&2).unwrap().throw(100.0, 300.0);
    let (mut states, mut top) = (Vec::new(), 0.0_f32);
    run(&mut r, 4000.0, |r| {
        let g = &r.actors[&2];
        top = top.max(g.pos[2]);
        if states.last() != Some(&g.state) {
            states.push(g.state);
        }
    });
    assert_eq!(states, [State::Thrown, State::Lying, State::GetUp, State::Stand]);
    assert!((60.0..95.0).contains(&top), "{top}");
}

#[test]
fn a_lorien_room_can_be_cleared() {
    let dungeons = LIBRARY.content.list("dungeon/dungeon.usa.lst").unwrap();
    let lorien = Dungeon::load(&LIBRARY.content, &dungeons[&1]).unwrap();
    let map = Map::load(&LIBRARY.content, "map/lorien/4.map").unwrap();
    let mut r = Room::new(Ground::load(&LIBRARY.content, &map).unwrap(), 5);
    let gate = map.gates.unwrap()[0];
    r.add(Actor::new(1, 0, slayer(1), [gate[0] + 40.0, gate[1], 0.0]));
    for m in &map.monsters {
        let level = (lorien.basis_level as i32 + if m.relative_level { m.level } else { 0 }).max(1) as u32;
        let id = r.fresh_id();
        r.add(Actor::new(id, 1, LIBRARY.monster(m.index, level, 0).unwrap(), m.pos));
    }
    assert_eq!(r.enemies_left(0), 5);
    let mut seconds = 0.0;
    while r.enemies_left(0) > 0 && r.actors[&1].alive() && seconds < 120.0 {
        // A simple bot: line up with the nearest goblin and swing.
        let me = r.actors[&1].pos;
        let near = r.actors.values().filter(|a| a.team == 1 && a.alive());
        let near = near.min_by_key(|a| (a.pos[0] - me[0]).abs() as i32).unwrap().pos;
        let (dx, dy) = (near[0] - me[0], near[1] - me[1]);
        let close = dx.abs() < 90.0 && dy.abs() < 12.0;
        let sign = |v: f32, dead: f32| if v.abs() > dead { v.signum() as i8 } else { 0 };
        r.actors.get_mut(&1).unwrap().control = Control {
            x: sign(dx, if close { 0.0 } else { 60.0 }),
            y: sign(dy, 5.0),
            run: !close,
            presses: if close && r.tick % 10 == 0 { vec![Press::Attack] } else { Vec::new() },
            ..Control::default()
        };
        r.step();
        seconds += TICK;
    }
    let taken = r.events.iter().filter(|e| matches!(e, Event::Hit { to: 1, .. })).count();
    println!("cleared in {seconds:.1} s, hit {taken} times, {} HP left", r.actors[&1].hp);
    assert_eq!(r.enemies_left(0), 0);
    assert!(r.actors[&1].alive());
}

#[test]
fn goblins_attack_someone_who_stands_still() {
    let mut r = room();
    r.add(Actor::new(1, 0, slayer(1), [500.0, 200.0, 0.0]));
    r.add(Actor::new(2, 1, goblin(1), [650.0, 230.0, 0.0]));
    run(&mut r, 20_000.0, |_| {});
    let hits: Vec<f32> = r
        .events
        .iter()
        .filter_map(|e| if let Event::Hit { to: 1, amount, .. } = e { Some(*amount) } else { None })
        .collect();
    println!("goblin damage {hits:?}");
    assert!((3..20).contains(&hits.len()), "{} hits in 20 s", hits.len());
    assert!(hits.iter().all(|h| (5.0..30.0).contains(h)), "{hits:?}");
}

#[test]
fn skills_follow_their_scripts() {
    let use_skill = |skill: u16, level: u8| {
        let mut r = room();
        let mut me = Actor::new(1, 0, slayer(5), [500.0, 200.0, 0.0]);
        me.skills = Arc::new(LIBRARY.learn("swordman", [(&skill, &level)]).unwrap());
        (me.hp, me.mp) = (1e6, 500.0);
        me.control.presses.push(Press::Skill(skill));
        r.add(me);
        let mut target = Actor::new(2, 1, dummy(1), [560.0, 202.0, 0.0]);
        target.hp = 1e6;
        r.add(target);
        let mut top = 0.0_f32;
        run(&mut r, 1500.0, |r| top = top.max(r.actors[&2].pos[2]));
        let dealt: Vec<f32> = r
            .events
            .iter()
            .filter_map(|e| if let Event::Hit { to: 2, amount, .. } = e { Some(*amount) } else { None })
            .collect();
        (r, dealt, top)
    };
    let (r, upper, top) = use_skill(46, 1);
    let (_, upper_10, top_10) = use_skill(46, 10);
    let (_, ghost, _) = use_skill(5, 1);
    println!("upward {upper:?} to {top}, level 10 {upper_10:?} to {top_10}, ghost {ghost:?}");
    assert_eq!((upper.len(), ghost.len()), (1, 1));
    // Upward Slash throws the target up, higher at higher levels; Ghost Slash hits for 250%.
    assert!(top > 60.0 && top_10 > top * 1.3);
    assert!(ghost[0] > upper[0] * 1.8 && upper_10[0] > upper[0] * 1.2);
    let me = &r.actors[&1];
    assert!((me.mp - (me.stats.mp_max - 6.0)).abs() < 2.0 && me.state == State::Stand, "{}", me.mp);
    assert!(me.cooldowns.iter().any(|(s, left)| *s == 46 && (400.0..600.0).contains(left)), "{:?}", me.cooldowns);
}

#[test]
fn every_class_and_monster_loads() {
    for job in LIBRARY.characters.keys() {
        let b = LIBRARY.player(*job, 0, 1, &[]).unwrap();
        assert!(b.stats.hp_max > 0.0 && b.clips.contains_key(&Motion::Waiting), "class {job}");
        println!("{job} {} jump {:?} down {:?} combo {:?}", b.name, b.jump_frames, b.down_frames, b.combo_frames);
    }
    let (mut armed, mut harmless) = (0, 0);
    for (index, file) in &LIBRARY.monsters {
        if !LIBRARY.content.exists(file) {
            continue;
        }
        let b = LIBRARY.monster(*index, 10, 0).unwrap_or_else(|e| panic!("{index} {file}: {e:#}"));
        assert!(b.stats.hp_max >= 0.0);
        if b.habits.as_ref().unwrap().attacks.is_empty() { harmless += 1 } else { armed += 1 }
    }
    println!("{armed} monsters with plain attacks, {harmless} without");
}

#[test]
fn down_attacks_throw() {
    let g = goblin(1);
    assert_eq!(g.attacks[&Motion::Attack(0)].reaction, Reaction::Damage);
}

/// Do something once, next to a goblin, and say which states were seen and how often it was hit.
fn strike(start: impl FnOnce(&mut Room), press: impl Fn(&Actor) -> bool) -> (Vec<State>, usize) {
    let mut r = room();
    r.add(Actor::new(1, 0, slayer(1), [300.0, 200.0, 0.0]));
    r.add(Actor::new(2, 1, dummy(20), [370.0, 200.0, 0.0]));
    start(&mut r);
    let (mut seen, mut pressed) = (Vec::new(), false);
    for _ in 0..90 {
        if !pressed && press(&r.actors[&1]) {
            pressed = true;
            r.actors.get_mut(&1).unwrap().control.presses.push(Press::Attack);
        }
        r.step();
        if seen.last() != Some(&r.actors[&1].state) {
            seen.push(r.actors[&1].state);
        }
    }
    (seen, r.events.iter().filter(|e| matches!(e, Event::Hit { by: 1, .. })).count())
}

#[test]
fn jump_and_running_attacks_hit() {
    let jump = |r: &mut Room| r.actors.get_mut(&1).unwrap().control.presses.push(Press::Jump);
    // On the way up the sword passes over a goblin; on the way down it does not.
    assert_eq!(strike(jump, |a| a.pos[2] > 30.0).1, 0);
    let (seen, hits) = strike(jump, |a| a.vel[2] < 0.0 && a.pos[2] > 0.0);
    println!("jump: {seen:?}, {hits} hits");
    assert!(seen.contains(&State::JumpAttack) && hits >= 1);
    assert_eq!(seen.last(), Some(&State::Stand));

    let run = |r: &mut Room| {
        let a = r.actors.get_mut(&1).unwrap();
        (a.pos[0], a.control.x, a.control.run) = (150.0, 1, true);
    };
    let (seen, hits) = strike(run, |a| a.pos[0] > 250.0);
    println!("run: {seen:?}, {hits} hits");
    assert!(seen.contains(&State::DashAttack) && hits >= 1);
}

/// Every class without a gun strikes three times in a row, the third throwing or not.
#[test]
fn every_melee_class_has_its_whole_combo() {
    for job in [0, 1, 3, 4] {
        let body = Arc::new(LIBRARY.player(job, 0, 1, &[]).unwrap());
        let mut r = room();
        r.add(Actor::new(1, 0, body.clone(), [100.0, 100.0, 0.0]));
        let mut seen = Vec::new();
        for _ in 0..240 {
            let me = r.actors.get_mut(&1).unwrap();
            me.control.presses = vec![Press::Attack];
            if let State::Attack(n) = me.state
                && seen.last() != Some(&n)
            {
                seen.push(n);
            }
            r.step();
        }
        assert!(seen.starts_with(&[0, 1, 2]), "class {job} ({}): {seen:?} with {:?}", body.name, body.combo_frames);
    }
}

#[test]
fn hits_say_what_they_look_like() {
    let mut r = room();
    r.add(Actor::new(1, 0, slayer(1), [100.0, 100.0, 0.0]));
    r.add(Actor::new(2, 100, dummy(1), [160.0, 100.0, 0.0]));
    r.actors.get_mut(&1).unwrap().control.presses = vec![Press::Attack];
    let mut sparks = Vec::new();
    run(&mut r, 500.0, |_| {});
    sparks.extend(r.events.iter().filter_map(|e| if let Event::Hit { spark, .. } = e { Some(*spark) } else { None }));
    // A sword cuts and draws blood, even though the attack's own file does not say so.
    assert_eq!(sparks.first().map(|s| (s.cut, s.blood, s.glow, s.left)), Some((Some(true), true, Glow::None, false)));
}

#[test]
fn a_mage_trips_when_her_running_attack_misses() {
    let staff =
        Equipment::load(&LIBRARY.content, "equipment/character/mage/weapon/staff/staff_apprentice.equ").unwrap();
    let body = Arc::new(LIBRARY.player(3, 0, 1, &[staff]).unwrap());
    let go = |foe: Option<f32>| {
        let mut r = room();
        r.add(Actor::new(1, 0, body.clone(), [100.0, 100.0, 0.0]));
        if let Some(x) = foe {
            r.add(Actor::new(2, 100, dummy(20), [x, 100.0, 0.0]));
        }
        let mut seen: Vec<State> = Vec::new();
        for tick in 0..150 {
            let me = r.actors.get_mut(&1).unwrap();
            (me.control.x, me.control.run) = if tick < 40 { (1, true) } else { (0, false) };
            if tick == 40 {
                me.control.presses.push(Press::Attack);
            }
            r.step();
            let state = r.actors[&1].state;
            if seen.last() != Some(&state) {
                seen.push(state);
            }
        }
        seen
    };
    let missed = go(None);
    assert!(missed.windows(3).any(|w| w == [State::DashAttack, State::Custom(0), State::Stand]), "{missed:?}");
    let landed = go(Some(330.0));
    assert!(landed.contains(&State::DashAttack) && !landed.contains(&State::Custom(0)), "{landed:?}");
    assert_eq!(landed.last(), Some(&State::Stand));
}

#[test]
fn dungeon_boundaries_block_walking_out_of_bounds_and_walls() {
    let map = Map::load(&LIBRARY.content, "map/lorien/4.map").unwrap();
    let ground = Ground::load(&LIBRARY.content, &map).unwrap();
    let reach = [20.0, 5.0];
    // Top treeline (y < 144) and bottom border (y >= 348) and negative y must be blocked.
    assert!(!ground.fits([300.0, 100.0], reach, false));
    assert!(!ground.fits([300.0, -20.0], reach, false));
    assert!(!ground.fits([300.0, 355.0], reach, false));
    assert!(!ground.fits([300.0, 420.0], reach, false));
    assert!(ground.fits([300.0, 250.0], reach, false));

    let mut r = Room::new(ground.clone(), 1);
    r.add(Actor::new(1, 0, slayer(1), [300.0, 250.0, 0.0]));
    // Try walking straight UP for 3 seconds — must stop at treeline (~149), never walk into sky.
    r.actors.get_mut(&1).unwrap().control = Control { y: -1, ..Control::default() };
    run(&mut r, 3000.0, |_| {});
    assert!(r.actors[&1].pos[1] >= 144.0, "walked past top treeline: y={}", r.actors[&1].pos[1]);

    // Try walking straight DOWN for 3 seconds — must stop before row 29 (~343).
    r.actors.get_mut(&1).unwrap().control = Control { y: 1, ..Control::default() };
    run(&mut r, 3000.0, |_| {});
    assert!(r.actors[&1].pos[1] <= 348.0, "walked past bottom border: y={}", r.actors[&1].pos[1]);

    // Even if an actor somehow begins slightly inside a wall, walking UP must NOT push them deeper into the wall.
    r.actors.get_mut(&1).unwrap().pos = [300.0, 120.0, 0.0];
    r.actors.get_mut(&1).unwrap().control = Control { y: -1, ..Control::default() };
    run(&mut r, 1000.0, |_| {});
    assert!(r.actors[&1].pos[1] >= 120.0, "stuck actor walked deeper into wall: y={}", r.actors[&1].pos[1]);
    // Walking DOWN (toward walkable ground) escapes cleanly.
    r.actors.get_mut(&1).unwrap().control = Control { y: 1, ..Control::default() };
    run(&mut r, 1000.0, |_| {});
    assert!(ground.fits([r.actors[&1].pos[0], r.actors[&1].pos[1]], reach, false));
}

/// In every room of every dungeon, someone who keeps walking one way stops at the edge of the ground.
#[test]
fn nobody_walks_off_the_ground_of_any_dungeon_room() {
    let content = &LIBRARY.content;
    let body = slayer(1);
    let (mut rooms, mut bad) = (0, Vec::new());
    for path in content.list("map/map.usa.lst").unwrap().into_values().filter(|p| content.exists(p)) {
        let map = Map::load(content, &path).unwrap();
        if map.dungeons.is_empty() || map.doors.is_none() {
            continue;
        }
        let ground = Ground::load(content, &map).unwrap();
        let mut r = Room::new(ground.clone(), 1);
        let middle = [ground.width() / 2.0, ground.depth() / 2.0];
        r.add(Actor::new(1, 0, body.clone(), [middle[0], middle[1], 0.0]));
        let reach = body.reach;
        let start = ground.nearest_free(middle, reach);
        rooms += 1;
        for (x, y) in [(0, -1), (0, 1), (-1, 0), (1, 0), (-1, -1), (1, 1)] {
            let me = r.actors.get_mut(&1).unwrap();
            (me.pos, me.control) = ([start[0], start[1], 0.0], Control { x, y, run: true, ..Control::default() });
            run(&mut r, 2500.0, |_| {});
            let at = r.actors[&1].pos;
            if !ground.fits([at[0], at[1]], reach, false) || at[1] < 60.0 {
                bad.push(format!("{path}: {x},{y} from {start:?} to {at:?}"));
            }
        }
    }
    assert!(rooms > 100, "only {rooms} rooms");
    assert!(bad.is_empty(), "{} of {rooms} rooms let one out:\n{}", bad.len(), bad.join("\n"));
}

/// Barrels and pillars are in the way of whoever walks or runs.
#[test]
fn solid_objects_stop_whoever_walks_into_them() {
    for (index, run_up) in [(221, false), (221, true), (801, false), (801, true), (325, true), (811, true)] {
        let mut r = room();
        r.add(Actor::new(1, 0, slayer(1), [300.0, 200.0, 0.0]));
        r.place(index, 1, [600.0, 200.0, 0.0]).unwrap();
        run(&mut r, 1000.0, |_| {});
        r.actors.get_mut(&1).unwrap().control = Control { x: 1, run: run_up, ..Control::default() };
        run(&mut r, 4000.0, |_| {});
        let at = r.actors[&1].pos;
        assert!(at[0] < 600.0, "walked through object {index} (running: {run_up}) to {at:?}");
    }
}

/// A barrel falls apart at the first blow and gives up what is inside; a stone pillar stays as a stump.
#[test]
fn things_of_the_map_break() {
    let blow = |index: i32, blows: usize| {
        let mut r = room();
        r.add(Actor::new(1, 0, slayer(1), [300.0, 200.0, 0.0]));
        let id = r.place(index, 1, [350.0, 200.0, 0.0]).unwrap();
        let mut events = Vec::new();
        for _ in 0..blows {
            r.actors.get_mut(&1).unwrap().control.presses.push(Press::Attack);
            for _ in 0..90 {
                r.step();
                events.append(&mut r.events);
            }
        }
        let opened = events.iter().filter(|e| matches!(e, Event::Opened { id: i, .. } if *i == id)).count();
        (r.actors.get(&id).map(|a| a.motion), opened)
    };
    assert_eq!(blow(221, 1), (None, 1), "barrel");
    assert_eq!(blow(231, 1), (Some(Motion::Etc(0)), 1), "pillar");
    assert_eq!(blow(231, 4), (Some(Motion::Etc(0)), 1), "pillar struck again");
}

/// Whatever was in a big thing that still stands lies where one can get at it: 45 px along and 25 in depth is as far
/// as one picks things up.
#[test]
fn what_was_in_big_things_can_be_reached() {
    for index in [227, 816, 818, 831, 8533, 8534] {
        let mut r = room();
        r.add(Actor::new(1, 0, slayer(1), [600.0, 330.0, 0.0]));
        let id = r.place(index, 1, [600.0, 220.0, 0.0]).unwrap();
        let lies = r.beside(id, [600.0, 220.0]);
        r.actors.get_mut(&1).unwrap().control = Control { y: -1, ..Control::default() };
        run(&mut r, 3000.0, |_| {});
        let at = r.actors[&1].pos;
        assert!(at[1] > 220.0, "{index} is in nobody's way: {at:?}");
        assert!((at[1] - lies[1]).abs() < 25.0 && lies[1] > 220.0, "{index}: {at:?}, and it lies at {lies:?}");
        // Nothing keeps one from it once the thing is gone.
        r.actors.remove(&id);
        assert_eq!(r.beside(id, [600.0, 220.0]), [600.0, 220.0]);
    }
}

/// The same at the near edge of a room, where nobody can stand in front of it.
#[test]
fn what_falls_at_the_edge_can_be_reached() {
    let mut r = room();
    let deep = (0..1000).map(|y| y as f32).filter(|y| r.ground.fits([600.0, *y], [20.0, 5.0], false)).last().unwrap();
    let at = [600.0, deep];
    r.place(227, 1, [at[0], at[1], 0.0]).unwrap();
    let id = *r.actors.keys().last().unwrap();
    let lies = r.lands(r.beside(id, at), [30.0, 15.0]);
    r.add(Actor::new(1, 0, slayer(1), [600.0, deep - 100.0, 0.0]));
    r.actors.get_mut(&1).unwrap().control = Control { y: 1, ..Control::default() };
    run(&mut r, 3000.0, |_| {});
    let me = r.actors[&1].pos;
    assert!((me[1] - lies[1]).abs() < 25.0, "{me:?}, and it lies at {lies:?}");
    // On open ground it stays where it fell.
    assert_eq!(r.lands([600.0, deep - 100.0], [30.0, 15.0]), [600.0, deep - 100.0]);
}

/// Whoever touches the fairy out of a barrel is healed, once.
#[test]
fn fairies_heal_who_touches_them() {
    let mut r = room();
    r.add(Actor::new(1, 0, slayer(10), [300.0, 200.0, 0.0]));
    r.actors.get_mut(&1).unwrap().hp = 1.0;
    let id = r.let_out(2002, 1, [360.0, 200.0, 0.0]).unwrap();
    run(&mut r, 1000.0, |_| {});
    assert!(r.actors.contains_key(&id), "it waits");
    assert!(r.actors[&1].hp < 5.0);
    r.actors.get_mut(&1).unwrap().control = Control { x: 1, ..Control::default() };
    run(&mut r, 1500.0, |_| {});
    let me = &r.actors[&1];
    assert!(me.hp >= me.stats.hp_max && !r.actors.contains_key(&id), "{} of {}", me.hp, me.stats.hp_max);
}

/// The ground of a room as squares, and which of them can be walked to from its first door.
struct Walk {
    size: [usize; 2],
    seen: Vec<bool>,
}

const STEP: [f32; 2] = [8.0, 6.0];

impl Walk {
    fn new(ground: &Ground, from: [f32; 2], reach: [f32; 2], blocks: &[([f32; 3], [f32; 2])]) -> Self {
        let size = [(ground.width() / STEP[0]) as usize + 1, (ground.depth() / STEP[1]) as usize + 1];
        let mut walk = Self { size, seen: vec![false; size[0] * size[1]] };
        let at = |[x, y]: [usize; 2]| [x as f32 * STEP[0], y as f32 * STEP[1]];
        let free = |c: [usize; 2]| {
            let hit = |(pos, r): &([f32; 3], [f32; 2])| (0..2).all(|i| (at(c)[i] - pos[i]).abs() < r[i] + reach[i]);
            ground.fits(at(c), reach, false) && !blocks.iter().any(hit)
        };
        // Who comes in on top of something can walk off it.
        let cells = (0..size[0]).flat_map(|x| (0..size[1]).map(move |y| [x, y]));
        let far = |c: &[usize; 2]| (at(*c)[0] - from[0]).hypot(at(*c)[1] - from[1]) as i32;
        let mut open: Vec<_> = cells.filter(|c| free(*c)).min_by_key(far).into_iter().collect();
        while let Some([x, y]) = open.pop() {
            for [x, y] in [[x + 1, y], [x.wrapping_sub(1), y], [x, y + 1], [x, y.wrapping_sub(1)]] {
                if x < size[0] && y < size[1] && !walk.seen[y * size[0] + x] && free([x, y]) {
                    walk.seen[y * size[0] + x] = true;
                    open.push([x, y]);
                }
            }
        }
        walk
    }

    /// One can walk to within so many squares of this place.
    fn near(&self, to: [f32; 2], squares: [i32; 2]) -> bool {
        let c = [0, 1].map(|i| (to[i] / STEP[i]) as i32);
        (-squares[1]..=squares[1]).any(|dy| {
            (-squares[0]..=squares[0]).any(|dx| {
                let (x, y) = (c[0] + dx, c[1] + dy);
                x >= 0 && y >= 0 && (x as usize) < self.size[0] && (y as usize) < self.size[1] && self.seen[y as usize * self.size[0] + x as usize]
            })
        })
    }
}

/// What cannot be broken never closes the way between the doors of a room, nor to those one must beat there.
#[test]
fn solid_objects_leave_a_way_through_every_dungeon_room() {
    let reach = slayer(1).reach;
    let mut closed = Vec::new();
    for path in LIBRARY.content.list("map/map.usa.lst").unwrap().into_values().filter(|p| LIBRARY.content.exists(p)) {
        let map = Map::load(&LIBRARY.content, &path).unwrap();
        let (Some(gates), Some(doors)) = (map.gates, map.doors) else { continue };
        if map.dungeons.is_empty() {
            continue;
        }
        let Ok(ground) = Ground::load(&LIBRARY.content, &map) else { continue };
        let blocks: Vec<([f32; 3], [f32; 2])> = map
            .objects
            .iter()
            .filter_map(|o| {
                let body = LIBRARY.object(o.index, 1).ok()?;
                let object = body.object.as_ref()?;
                let lasts = object.wear.as_ref().is_none_or(|w| !w.crumbles && !w.clears) && object.hp_max.is_none();
                // Those who watch over doors step aside, and barriers have a script of their own.
                let lasts = lasts && object.action.is_none() && ![30397, 30398].contains(&o.index);
                (object.pass == dfo_data::Pass::Nobody && lasts).then_some((o.pos, body.reach))
            })
            .collect();
        // Doors in the order of `gates`: left, right, up, down.
        let bits = [dfo_data::LEFT, dfo_data::RIGHT, dfo_data::UP, dfo_data::DOWN];
        let mut ends: Vec<([f32; 2], [i32; 2])> = (0..4)
            .filter(|&i| doors & bits[i] != 0)
            // Where the server puts whoever comes in.
            .map(|i| ground.nearest_free([0, 1].map(|n| gates[i][n] + [[80.0, 0.0], [-80.0, 0.0], [0.0, 60.0], [0.0, -60.0]][i][n]), reach))
            .map(|at| (at, [16, 16]))
            .collect();
        let Some(&(first, _)) = ends.first() else { continue };
        // About as far as a blow goes.
        ends.extend(map.monsters.iter().map(|m| ([m.pos[0], m.pos[1]], [9, 3])));
        let [before, after] = [&[][..], &blocks[..]].map(|b| {
            let walk = Walk::new(&ground, first, reach, b);
            ends.iter().map(|(at, squares)| walk.near(*at, *squares)).collect::<Vec<_>>()
        });
        let lost: Vec<_> = (0..ends.len()).filter(|&i| before[i] && !after[i]).map(|i| ends[i].0).collect();
        if !lost.is_empty() {
            closed.push(format!("{path} from {first:?} to {lost:?}"));
        }
    }
    assert!(closed.is_empty(), "{} rooms:\n{}", closed.len(), closed.join("\n"));
}

#[test]
fn bare_hands_strike_who_stands_close() {
    for job in 0..5 {
        if job == 2 {
            continue;
        }
        let mut r = room();
        let body = Arc::new(LIBRARY.player(job, 0, 10, &[]).unwrap());
        r.add(Actor::new(1, 0, body, [100.0, 200.0, 0.0]));
        r.add(Actor::new(2, 1, dummy(1), [145.0, 200.0, 0.0]));
        r.actors.get_mut(&1).unwrap().control = Control { presses: vec![Press::Attack], ..Control::default() };
        run(&mut r, 1500.0, |_| {});
        let target = r.actors.get(&2);
        assert!(target.is_none_or(|t| t.hp < t.stats.hp_max), "class {job} hits nobody");
    }
}

#[test]
fn weakness_takes_a_share_of_what_is_left() {
    let mut r = room();
    r.add(Actor::new(1, 0, slayer(20), [100.0, 200.0, 0.0]));
    r.add(Actor::new(2, 1, dummy(20), [900.0, 200.0, 0.0]));
    let full = r.actors[&1].hp;
    r.afflict(Some(2), 1, "weakness", &[100.0, 20.0, 50.0]);
    assert!((r.actors[&1].hp - full / 2.0).abs() <= 1.0, "{} of {full}", r.actors[&1].hp);
    for _ in 0..40 {
        r.afflict(Some(2), 1, "weakness", &[100.0, 20.0, 50.0]);
    }
    assert!(r.actors[&1].alive() && r.actors[&1].hp >= 1.0, "it never kills");
}

#[test]
fn whoever_is_confused_loses_the_way() {
    // How close goblins come to someone within ten seconds, on average.
    let closest = |confused: bool| {
        let tries = (1..=8).map(|seed| {
            let mut r = Room::new(Ground::open(2000.0, 400.0), seed).with_library(LIBRARY.clone(), 0);
            r.add(Actor::new(1, 0, slayer(60), [600.0, 200.0, 0.0]));
            r.add(Actor::new(2, 1, goblin(10), [880.0, 200.0, 0.0]));
            let mut gap = f32::MAX;
            for _ in 0..10 {
                if confused {
                    r.afflict(None, 2, "confuse", &[1000.0, 60.0, 5000.0]);
                }
                run(&mut r, 1000.0, |r| {
                    gap = gap.min(r.actors.get(&2).map_or(f32::MAX, |g| (g.pos[0] - r.actors[&1].pos[0]).abs()));
                });
            }
            gap
        });
        tries.sum::<f32>() / 8.0
    };
    let (clear, confused) = (closest(false), closest(true));
    println!("closest: {clear}, confused {confused}");
    assert!(clear + 40.0 < confused, "{clear} and {confused}");
}

/// Whoever keeps losing duels gets a little help in the next one.
#[test]
fn losing_duels_makes_one_a_little_stronger() {
    let duels = dfo_data::Duels::load(&LIBRARY.content).unwrap();
    assert_eq!(duels.comfort(0), None);
    assert_eq!(duels.comfort(1), Some([10.0, 3.0, -1.0, 10.0, 0.0]));
    assert_eq!(duels.comfort(9), Some([20.0, 6.0, -3.0, 20.0, 10.0]));
    let mut me = Actor::new(1, CHARACTERS, Arc::new(LIBRARY.player(0, 0, 40, &[]).unwrap()), [0.0; 3]);
    let before = me.stats.clone();
    me.set_comfort(duels.comfort(3));
    assert_eq!(me.stats.physical_critical, before.physical_critical + 20.0);
    assert_eq!((me.stats.evasion, me.stats.hit_rate), (before.evasion + 60.0, before.hit_rate + 30.0));
    me.set_comfort(None);
    assert_eq!(me.stats, before);

    // From the 21st rank on it is one's place among everybody that counts, and those at the very top lose points.
    let top = duels.contended();
    assert_eq!((duels.rank(top), duels.rank(top - 1)), (20, 19));
    let title = |better: usize| duels.title(top, better);
    assert_eq!([0, 9, 10, 30, 60, 100, 149, 150].map(title), [34, 34, 33, 32, 31, 30, 30, 20]);
    assert_eq!(duels.title(top - 1, 0), 19);
    assert_eq!(duels.faded(top, 100), top);
    assert_eq!(duels.faded(9_000_000, 10), 8_930_000);
    assert_eq!(duels.rank(duels.faded(9_000_000, 9_999)), 29);
}

#[test]
fn the_beaten_lie_on_the_ground() {
    for height in [0.0, 80.0] {
        let mut r = room();
        r.add(Actor::new(1, CHARACTERS, slayer(1), [300.0, 200.0, height]));
        run(&mut r, 50.0, |_| {});
        r.blow(1, 1, 1e6, None);
        run(&mut r, 1500.0, |_| {});
        let me = &r.actors[&1];
        let lying = (State::Dead, Motion::Down, me.body.down_frames[1], 0.0);
        assert_eq!((me.state, me.motion.clone(), me.frame, me.pos[2]), lying);
        // Up again, as ever.
        r.revive(1, 1.0);
        run(&mut r, 100.0, |_| {});
        assert_eq!(r.actors[&1].state, State::Stand);
    }
}
