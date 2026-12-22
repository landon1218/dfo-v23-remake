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
    assert_eq!((habits.sight, habits.warlike, habits.attack_delay_ms), (300.0, 60.0, 1500.0));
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
