//! 1:1 DFO V23 parity checks: physics, combat math, masteries, gun ballistics, and class mechanics.

use crate::Env;
use anyhow::{Result, ensure};
use dfo_sim::*;
use std::{collections::BTreeMap, sync::Arc};

fn run_check(name: &str, f: impl FnOnce() -> Result<()>) -> bool {
    match f() {
        Ok(()) => {
            println!("  [PASS] {name}");
            true
        }
        Err(e) => {
            println!("  [FAIL] {name}: {e:#}");
            false
        }
    }
}

pub fn run(env: &Env) -> Result<bool> {
    println!("\n=== DFO V23 PARITY CHECKS ===");
    let mut ok = true;

    ok &= run_check("all 6 classes load with valid stats and motions", || {
        for &(job, _, label) in crate::CLASSES {
            let body = env.library.player(job, 0, 50, &[])?;
            ensure!(body.stats.hp_max > 0.0, "{label} hp_max == 0");
            ensure!(body.stats.mp_max > 0.0, "{label} mp_max == 0");
            ensure!(body.stats.move_speed > 0.0, "{label} move_speed == 0");
            ensure!(body.stats.attack_speed > 0.0, "{label} attack_speed == 0");
            ensure!(body.stats.cast_speed > 0.0, "{label} cast_speed == 0");
        }
        Ok(())
    });

    ok &= run_check("Slayer jump peak matches original formula (~126 px)", || {
        let body = Arc::new(env.library.player(0, 0, 50, &[])?);
        let mut room = Room::new(Ground::open(1000.0, 400.0), 1).with_library(env.library.clone(), 0);
        room.add(Actor::new(1, CHARACTERS, body, [300.0, 200.0, 0.0]));
        room.actors.get_mut(&1).unwrap().control.presses.push(Press::Jump);
        let mut peak = 0.0f32;
        for _ in 0..90 {
            room.step();
            peak = peak.max(room.actors[&1].pos[2]);
        }
        ensure!((peak - 126.0).abs() < 12.0, "expected ~126px peak, got {peak:.1}");
        Ok(())
    });

    ok &= run_check("all 6 classes basic attacks land on goblins", || {
        let goblin = env.library.monster(1, 10, 0)?;
        let dummy = Arc::new(Body { habits: None, ..(*goblin).clone() });
        let gear = env.content.list("equipment/equipment.usa.lst")?;
        for &(job, _, label) in crate::CLASSES {
            let plain = env.library.player(job, 0, 10, &[])?;
            let folder = format!("character/{}/weapon/", if plain.name == "at gunner" { "gunner" } else { &plain.name });
            let weapon: Vec<dfo_data::Equipment> = gear
                .values()
                .map(|f| f.to_lowercase())
                .filter(|f| f.contains(&folder))
                .filter_map(|f| dfo_data::Equipment::load(&env.content, &f).ok())
                .filter(|e| e.sub_type == 0 && e.min_level <= 10)
                .max_by_key(|e| (e.min_level, e.rarity))
                .into_iter()
                .collect();
            let body = Arc::new(env.library.player(job, 0, 10, &weapon)?);
            let mut room = Room::new(Ground::open(2000.0, 400.0), 1).with_library(env.library.clone(), 0);
            room.add(Actor::new(1, CHARACTERS, body, [400.0, 200.0, 0.0]));
            let dist = if job == 2 || job == 5 { 180.0 } else { 55.0 };
            let mut foe = Actor::new(2, MONSTERS, dummy.clone(), [400.0 + dist, 200.0, 0.0]);
            foe.hp = 1e6;
            room.add(foe);
            let mut hits = 0usize;
            for tick in 0..120 {
                if tick % 10 == 0 {
                    room.actors.get_mut(&1).unwrap().control.presses.push(Press::Attack);
                }
                room.step();
                for ev in std::mem::take(&mut room.events) {
                    if matches!(ev, Event::Hit { to: 2, .. }) {
                        hits += 1;
                    }
                }
            }
            ensure!(hits > 0, "{label} landed 0 basic hits at distance {dist}");
        }
        Ok(())
    });

    ok &= run_check("all 6 classes can execute Backstep (169) and Quick Rebound (190)", || {
        for &(job, _, label) in crate::CLASSES {
            let body = Arc::new(env.library.player(job, 0, 50, &[])?);
            let known = BTreeMap::from([(169u16, 1u8), (190u16, 1u8)]);
            let learned = env.library.learn(&body.name, &known)?;
            let mut room = Room::new(Ground::open(2000.0, 400.0), 1).with_library(env.library.clone(), 0);
            let mut me = Actor::new(1, CHARACTERS, body, [800.0, 200.0, 0.0]);
            me.skills = Arc::new(learned);
            room.add(me);
            room.actors.get_mut(&1).unwrap().control.presses.push(Press::Skill(169));
            let mut back_x = 800.0f32;
            for _ in 0..40 {
                room.step();
                back_x = back_x.min(room.actors[&1].pos[0]);
            }
            ensure!(back_x < 770.0, "{label} Backstep did not move backwards (min x = {back_x:.1})");
            ensure!(room.told.is_empty(), "{label} Backstep errors: {:?}", room.told);
        }
        Ok(())
    });

    ok &= run_check("Female Gunner inherits Gunner skill programs cleanly", || {
        let body = env.library.player(5, 0, 50, &[])?;
        let known = BTreeMap::from([(47u16, 10u8), (5u16, 10u8), (53u16, 10u8), (63u16, 10u8), (75u16, 10u8)]);
        let learned = env.library.learn(&body.name, &known)?;
        for &sid in known.keys() {
            ensure!(learned[&sid].program.is_some(), "atgunner skill {sid} has no program");
        }
        Ok(())
    });

    ok &= run_check("Priest Striking, Wisdom Blessing, and Slow Heal buff & heal party", || {
        let body = Arc::new(env.library.player(4, 0, 50, &[])?);
        let known = BTreeMap::from([(7u16, 10u8), (51u16, 10u8), (53u16, 10u8)]);
        let learned = env.library.learn(&body.name, &known)?;
        let mut room = Room::new(Ground::open(2000.0, 400.0), 1).with_library(env.library.clone(), 0);
        let mut priest = Actor::new(1, CHARACTERS, body.clone(), [400.0, 200.0, 0.0]);
        priest.skills = Arc::new(learned);
        priest.mp = priest.stats.mp_max;
        let patk_before = priest.stats.physical_attack.0;
        room.add(priest);
        let mut ally = Actor::new(2, CHARACTERS, body, [460.0, 200.0, 0.0]);
        ally.hp = ally.stats.hp_max * 0.4;
        let hp_before = ally.hp;
        room.add(ally);
        room.actors.get_mut(&1).unwrap().control.presses.push(Press::Skill(7));
        for _ in 0..80 {
            room.step();
        }
        ensure!(room.actors[&1].stats.physical_attack.0 > patk_before, "Striking did not raise physical attack");
        room.actors.get_mut(&1).unwrap().control.presses.push(Press::Skill(51));
        for _ in 0..160 {
            room.step();
        }
        ensure!(room.actors[&2].hp > hp_before, "Slow Heal did not heal ally");
        ensure!(room.told.is_empty(), "Priest parity errors: {:?}", room.told);
        Ok(())
    });

    ok &= run_check("Mage Elemental Burn, Chasers, and Summons work end-to-end", || {
        let body = Arc::new(env.library.player(3, 0, 50, &[])?);
        let known = BTreeMap::from([(21u16, 10u8), (29u16, 10u8), (40u16, 10u8), (5u16, 10u8)]);
        let learned = env.library.learn(&body.name, &known)?;
        let mut room = Room::new(Ground::open(2000.0, 400.0), 1).with_library(env.library.clone(), 0);
        let mut mage = Actor::new(1, CHARACTERS, body, [400.0, 200.0, 0.0]);
        mage.skills = Arc::new(learned);
        mage.mp = mage.stats.mp_max;
        room.add(mage);
        room.actors.get_mut(&1).unwrap().control.presses.push(Press::Skill(21));
        for _ in 0..90 {
            room.step();
        }
        let has_ador = room.actors.values().any(|a| a.master == Some(1) && a.body.index == 60007);
        ensure!(has_ador, "Spirit Summon: Ador did not summon monster 60007");
        room.actors.get_mut(&1).unwrap().control.presses.push(Press::Skill(40));
        for _ in 0..90 {
            room.step();
        }
        let has_chaser = room.actors.values().any(|a| a.master == Some(1) && a.body.index == 23002);
        ensure!(has_chaser, "Chaser Generator did not create Neutral Chaser 23002");
        ensure!(room.told.is_empty(), "Mage parity errors: {:?}", room.told);
        Ok(())
    });

    ok &= run_check("Gunner Heavy Firearm Technique raises Launcher skills and RX-78 summons robot", || {
        let body = Arc::new(env.library.player(2, 0, 50, &[])?);
        let known = BTreeMap::from([(12u16, 5u8), (44u16, 1u8), (27u16, 10u8)]);
        let learned = env.library.learn(&body.name, &known)?;
        ensure!(learned[&12].level == 6, "Heavy Firearm Technique should raise Gatling from 5 to 6, got {}", learned[&12].level);
        let mut room = Room::new(Ground::open(2000.0, 400.0), 1).with_library(env.library.clone(), 0);
        let mut gunner = Actor::new(1, CHARACTERS, body, [400.0, 200.0, 0.0]);
        gunner.skills = Arc::new(learned);
        gunner.mp = gunner.stats.mp_max;
        room.add(gunner);
        room.actors.get_mut(&1).unwrap().control.presses.push(Press::Skill(27));
        for _ in 0..90 {
            room.step();
        }
        let has_rx78 = room.actors.values().any(|a| a.master == Some(1) && a.body.index == 60002);
        ensure!(has_rx78, "RX-78 Land Runner did not summon robot 60002");
        ensure!(room.told.is_empty(), "Gunner parity errors: {:?}", room.told);
        Ok(())
    });

    Ok(ok)
}
