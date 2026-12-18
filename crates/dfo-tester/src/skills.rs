//! Automated multi-scenario 60 Hz simulation verification of every implemented skill across all 6 classes.

use crate::Env;
use anyhow::Result;
use dfo_data::Equipment;
use dfo_sim::*;
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    sync::Arc,
};

#[derive(Debug, Serialize)]
pub struct SkillReport {
    pub job: i32,
    pub class_label: String,
    pub skill: u16,
    pub stem: String,
    pub name: String,
    pub active: bool,
    pub status: String,
    pub entered_skill: bool,
    pub hits: usize,
    pub total_damage: f32,
    pub healed: f32,
    pub restored_mp: f32,
    pub spawned_objects: usize,
    pub summoned_allies: usize,
    pub stat_change: bool,
    pub buffed: bool,
    pub moved_px: f32,
    pub cooldown_applied: bool,
    pub script_errors: Vec<String>,
    pub missing_assets: Vec<String>,
    pub missing_sounds: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct SuiteReport {
    pub total_tested: usize,
    pub passed: usize,
    pub warnings: usize,
    pub failed: usize,
    pub skills: Vec<SkillReport>,
}

fn best_weapon(env: &Env, class: &str, kind: u32, level: u32) -> Vec<Equipment> {
    let Ok(gear) = env.content.list("equipment/equipment.usa.lst") else { return vec![] };
    let folder = format!("character/{}/weapon/", if class == "at gunner" { "gunner" } else { class });
    gear.values()
        .map(|f| f.to_lowercase())
        .filter(|f| f.contains(&folder))
        .filter_map(|f| Equipment::load(&env.content, &f).ok())
        .filter(|e| e.sub_type == kind && e.min_level <= level)
        .max_by_key(|e| (e.min_level, e.rarity))
        .into_iter()
        .collect()
}

/// Default weapon subtype that covers a class's skills cleanly, or override for weapon-specific skills.
fn weapon_for_skill(job: i32, stem: &str) -> u32 {
    match job {
        0 => match stem {
            s if s.contains("beamsword") || s.contains("lightsabre") => 4,
            s if s.contains("katana") => 1,
            s if s.contains("blunt") => 2,
            s if s.contains("hsword") => 3,
            _ => 1, // katana
        },
        1 => match stem {
            s if s.contains("boxing") => 3,
            s if s.contains("claw") => 4,
            s if s.contains("gauntlet") => 1,
            s if s.contains("tonfa") => 2,
            _ => 0, // knuckle
        },
        2 | 5 => match stem {
            s if s.contains("cannon") => 4,
            s if s.contains("bowgun") => 3,
            s if s.contains("musket") => 2,
            s if s.contains("auto") => 1,
            _ => 0, // revolver
        },
        3 => match stem {
            s if s.contains("broom") => 4,
            s if s.contains("pole") => 2,
            s if s.contains("spear") => 3,
            s if s.contains("rod") => 1,
            _ => 0, // staff
        },
        4 => match stem {
            s if s.contains("totem") => 2,
            s if s.contains("scythe") => 3,
            s if s.contains("axe") => 4,
            s if s.contains("rosary") => 1,
            _ => 0, // cross
        },
        _ => 0,
    }
}

/// Extra prerequisite skills (or companion skills) that help a skill execute its full path.
fn companion_skills(job: i32, stem: &str) -> Vec<(u16, u8)> {
    let mut out = vec![(169, 1)]; // Backstep
    match job {
        0 => {
            if stem.contains("wave") || stem.contains("ghost") {
                out.push((52, 5)); // Wave Manifestation Brand
            }
            if stem.contains("frenzy") || stem.contains("blood") {
                out.push((65, 5)); // Frenzy
            }
        }
        1 => {
            out.push((51, 5)); // Sliding Grab
        }
        2 | 5 => {
            if stem == "robotsexplosion" {
                out.push((27, 5)); // RX-78 Land Runner
            }
            if stem == "g2" || stem == "g3" {
                out.push((79, 5)); // G-1 Corona
                out.push((80, 5)); // G-2 Rolling Thunder
            }
            if stem == "turningshoot" {
                out.push((5, 5)); // Headshot
            }
        }
        3 => {
            if stem.contains("chaser") {
                out.push((5, 5)); // Neutral Chaser
                out.push((6, 5)); // Fire Chaser
                out.push((40, 5)); // Chaser Generator
            }
            if stem.contains("summonspirit") && stem.contains("higher")
                || stem == "summonecheverra"
                || stem == "sacrificespirit"
                || stem == "followme"
                || stem == "summonmonsterreckless"
            {
                out.push((21, 5)); // Ador
                out.push((22, 5)); // Naias
                out.push((23, 5)); // Stalker
                out.push((24, 5)); // Wisp
                out.push((79, 5)); // Flame Hulk
            }
        }
        4 => {
            if stem.starts_with("ducking") {
                out.push((2, 5)); // Ducking Dash
            }
            if stem == "willdriver" {
                out.push((14, 5));
            }
            if stem == "doubleshadowboxer" {
                out.push((35, 5)); // Shadow Clone
            }
        }
        _ => {}
    }
    out
}

/// Optional prerequisite skill to cast right before the target skill so states/summons/chasers exist.
fn pre_cast_skill(job: i32, stem: &str) -> Option<(u16, f32)> {
    match (job, stem) {
        (4, "duckingstraight" | "duckingbodyblow" | "duckingupper") => Some((2, 120.0)),
        (2 | 5, "robotsexplosion") => Some((27, 400.0)),
        (2 | 5, "g2") => Some((79, 300.0)),
        (2 | 5, "g3") => Some((79, 300.0)),
        (3, "chaserlaunch" | "chasersexplosion") => Some((40, 300.0)),
        (3, "sacrificespirit" | "followme" | "summonmonsterreckless") => Some((21, 700.0)),
        (3, "summonspiritfirehigher") => Some((21, 700.0)),
        (3, "summonspiritwaterhigher") => Some((22, 700.0)),
        (3, "summonspiritdarkhigher") => Some((23, 700.0)),
        (3, "summonspiritlighthigher") => Some((24, 700.0)),
        _ => None,
    }
}

fn test_one_skill(
    env: &Env,
    job: i32,
    class: &str,
    class_label: &str,
    skill: u16,
    dummy_body: &Arc<Body>,
) -> Result<Option<SkillReport>> {
    let list = env.library.skill_list(class)?;
    let Some(path) = list.get(&i32::from(skill)) else { return Ok(None) };
    let stem = path.trim_end_matches(".skl").rsplit('/').next().unwrap_or(path).to_lowercase();

    let mut known = BTreeMap::from([(skill, 10u8)]);
    for (s, l) in companion_skills(job, &stem) {
        known.entry(s).or_insert(l);
    }
    let learned = env.library.learn(class, &known)?;
    let Some(own) = learned.get(&skill).cloned() else { return Ok(None) };
    let Some(program) = own.program.as_ref() else { return Ok(None) };

    let kind = weapon_for_skill(job, &stem);
    let weapon = best_weapon(env, class, kind, 50);
    let body = Arc::new(env.library.player(job, 0, 50, &weapon)?);

    let mut room = Room::new(Ground::open(3000.0, 600.0), 7).with_library(env.library.clone(), 0);
    let mut me = Actor::new(1, CHARACTERS, body.clone(), [1000.0, 300.0, 0.0]);
    me.skills = Arc::new(learned);
    // Give plenty of clear cube fragments and common skill consumables.
    for item_id in [3037, 3038, 3039, 3040, 3041, 3042] {
        me.pockets.insert(item_id, 999);
    }
    let before_stats = format!("{:?}", me.stats);
    room.add(me);

    // Add an ally (for heals, cures, party buffs, auras).
    let mut ally = Actor::new(50, CHARACTERS, body.clone(), [1060.0, 300.0, 0.0]);
    ally.hp = ally.stats.hp_max * 0.5;
    room.add(ally);

    // Add enemies at melee, mid, and far range (plus one lying down, one attacking back if needed).
    for (i, x) in [55.0f32, 120.0, 220.0].iter().enumerate() {
        let id = 2 + i as u32;
        let mut target = Actor::new(id, MONSTERS, dummy_body.clone(), [1000.0 + x, 300.0 + i as f32 * 4.0, 0.0]);
        target.left = true;
        room.add(target);
        let t = room.actors.get_mut(&id).unwrap();
        (t.stats.hp_max, t.hp) = (1e7, 1e7);
        if i == 2 && (stem.contains("down") || stem.contains("punisher") || stem.contains("spriggan")) {
            t.lie_down();
        }
    }

    // Add an enemy fighter that strikes back for counter / hurt skills (e.g. Sacred Counter, Phase Shift, Revenger).
    let needs_hurt = program.used("hurt")
        || stem.contains("counter")
        || stem.contains("warp")
        || stem.contains("guard")
        || stem.contains("parry")
        || stem.contains("crisis")
        || stem.contains("revenge")
        || stem.contains("aurashield")
        || stem.contains("shield")
        || stem.contains("sacrificeofsoul");
    if needs_hurt {
        let mut foe = Actor::new(100, MONSTERS, body.clone(), [1045.0, 300.0, 0.0]);
        (foe.left, foe.weapon_hit) = (true, body.weapon_hit.clone());
        room.add(foe);
    }

    // Initialize passive stats on tick 0.
    room.step();
    let stat_change = format!("{:?}", room.actors[&1].stats) != before_stats;
    if let Some(a) = room.actors.get_mut(&1) {
        a.hp = a.stats.hp_max * 0.65;
        a.mp = a.stats.mp_max;
    }

    let air_only = program.used("air") && program.used("not standing");
    let jump_down = program.used("jump when down");
    let use_again = program.used("again");
    let pre_cast = pre_cast_skill(job, &stem);
    let start_ms = match pre_cast {
        Some((_, d)) => d,
        None if air_only => 180.0,
        None if jump_down => 600.0,
        None if program.used("hurt") && program.used("not standing") => 320.0,
        None => 50.0,
    };

    if jump_down {
        if let Some(a) = room.actors.get_mut(&1) {
            a.lie_down();
        }
    }

    let mut entered_skill = false;
    let mut hits = 0usize;
    let mut total_damage = 0.0f32;
    let mut healed = 0.0f32;
    let mut restored_mp = 0.0f32;
    let mut max_disp = 0.0f32;
    let mut buffed = false;
    let mut cooldown_applied = false;
    let mut seen_objects = BTreeSet::new();
    let mut seen_summons = BTreeSet::new();
    let mut missing_assets = BTreeSet::new();
    let mut missing_sounds = BTreeSet::new();

    let total_ms = 4200.0f32;
    let total_ticks = (total_ms / 1000.0 * TICKS_PER_SECOND as f32) as u32;

    for tick in 0..total_ticks {
        let ms = tick as f32 * TICK * 1000.0;
        let due = |at: f32| ms >= at && ms - TICK * 1000.0 < at;

        if let Some(me) = room.actors.get_mut(&1) {
            if let Some((pre, _)) = pre_cast.filter(|_| due(16.0)) {
                me.control.presses.push(Press::Skill(pre));
            }
            if air_only && due(16.0) {
                me.control.presses.push(Press::Jump);
            }
            if jump_down && me.state == State::Lying && due(start_ms) {
                me.control.presses.push(Press::Jump);
            } else if own.info.active && due(start_ms) {
                me.control.presses.push(Press::Skill(skill));
            }
            if !own.info.active && tick % 12 == 0 && ms < 2000.0 {
                me.control.presses.push(Press::Attack);
            }
            if use_again && (due(start_ms + 280.0) || due(start_ms + 560.0) || due(start_ms + 850.0)) {
                me.control.presses.push(Press::Skill(skill));
            }
            // Hold skill key briefly (helps charged / channelled skills) then release.
            if own.info.active && ms >= start_ms && ms < start_ms + 450.0 {
                me.control.held = vec![Press::Skill(skill)];
            } else {
                me.control.held.clear();
            }
        }

        if needs_hurt && (due(start_ms + 150.0) || due(start_ms + 350.0) || due(200.0)) {
            if let Some(foe) = room.actors.get_mut(&100) {
                foe.control.presses.push(Press::Attack);
            }
        }

        room.step();

        if let Some(me) = room.actors.get(&1) {
            if matches!(me.state, State::Skill(s, _) if s == skill) {
                entered_skill = true;
            }
            if format!("{:?}", me.stats) != before_stats {
                buffed = true;
            }
            if me.cooldowns.iter().any(|(s, _)| *s == skill) {
                cooldown_applied = true;
            }
            let disp = (me.pos[0] - 1000.0).hypot(me.pos[1] - 300.0).max(me.pos[2]);
            max_disp = max_disp.max(disp);
        }

        for a in room.actors.values() {
            if a.master == Some(1) {
                match a.sort() {
                    Sort::Object => {
                        seen_objects.insert(a.id);
                    }
                    Sort::Monster => {
                        seen_summons.insert(a.id);
                    }
                    _ => {}
                }
            }
        }

        for ev in std::mem::take(&mut room.events) {
            match ev {
                Event::Hit { to, amount, .. } if to != 1 && to != 50 => {
                    hits += 1;
                    total_damage += amount;
                }
                Event::Hurt { to, amount } if to != 1 && to != 50 => {
                    hits += 1;
                    total_damage += amount;
                }
                Event::Recovered { mana, amount, .. } => {
                    if mana {
                        restored_mp += amount;
                    } else {
                        healed += amount;
                    }
                }
                Event::Show { show, .. } => match show {
                    Show::Attach { file, .. } | Show::Animation { file, .. } | Show::Particle { file, .. } => {
                        if !file.is_empty() && !env.content.exists(&file) {
                            missing_assets.insert(file);
                        }
                    }
                    Show::Sound(tag) => {
                        if !tag.is_empty() && env.audio.get(&tag).is_none() {
                            missing_sounds.insert(tag);
                        }
                    }
                    _ => {}
                },
                _ => {}
            }
        }
    }

    let script_errors: Vec<String> = room.told.into_iter().collect();
    let missing_assets: Vec<String> = missing_assets.into_iter().collect();
    let missing_sounds: Vec<String> = missing_sounds.into_iter().collect();

    let status = if !script_errors.is_empty() || !missing_assets.is_empty() {
        "FAIL"
    } else if own.info.active && !entered_skill && !buffed && !jump_down {
        "WARN"
    } else if !missing_sounds.is_empty() {
        "WARN"
    } else {
        "PASS"
    };

    Ok(Some(SkillReport {
        job,
        class_label: class_label.to_owned(),
        skill,
        stem,
        name: own.info.name.clone(),
        active: own.info.active,
        status: status.to_owned(),
        entered_skill,
        hits,
        total_damage,
        healed,
        restored_mp,
        spawned_objects: seen_objects.len(),
        summoned_allies: seen_summons.len(),
        stat_change,
        buffed,
        moved_px: max_disp,
        cooldown_applied,
        script_errors,
        missing_assets,
        missing_sounds,
    }))
}

pub fn run(
    env: &Env,
    classes: &[(i32, &str, &str)],
    only: Option<&[u16]>,
    json_out: Option<&str>,
    md_out: Option<&str>,
) -> Result<bool> {
    let goblin = env.library.monster(1, 50, 0)?;
    let dummy_body = Arc::new(Body { habits: None, ..(*goblin).clone() });
    let mut reports = Vec::new();

    for &(job, _folder, label) in classes {
        let body = env.library.player(job, 0, 1, &[])?;
        let class = body.name.clone();
        let list = env.library.skill_list(&class)?;
        let wanted: Vec<u16> = match only {
            Some(ids) => ids.to_vec(),
            None => list.keys().map(|&k| k as u16).collect(),
        };
        let (mut p, mut w, mut f) = (0, 0, 0);
        println!("\n=== SKILLS: {label} (job {job}) ===");
        for skill in wanted {
            let Some(rep) = test_one_skill(env, job, &class, label, skill, &dummy_body)? else { continue };
            match rep.status.as_str() {
                "PASS" => p += 1,
                "WARN" => w += 1,
                _ => f += 1,
            }
            if rep.status != "PASS" || only.is_some() {
                println!(
                    "  [{}] {:>3} {:<24} hits={:<3} dmg={:<7.0} obj={} sum={} move={:.0} errs={} miss_art={} miss_snd={}",
                    rep.status,
                    rep.skill,
                    rep.stem,
                    rep.hits,
                    rep.total_damage,
                    rep.spawned_objects,
                    rep.summoned_allies,
                    rep.moved_px,
                    rep.script_errors.len(),
                    rep.missing_assets.len(),
                    rep.missing_sounds.len(),
                );
                for e in &rep.script_errors {
                    println!("       ERR: {e}");
                }
                if !rep.missing_assets.is_empty() {
                    println!("       MISSING ART: {:?}", rep.missing_assets);
                }
                if !rep.missing_sounds.is_empty() {
                    println!("       MISSING SND: {:?}", rep.missing_sounds);
                }
            }
            reports.push(rep);
        }
        println!("  Summary {label}: {p} PASS, {w} WARN, {f} FAIL");
    }

    let passed = reports.iter().filter(|r| r.status == "PASS").count();
    let warnings = reports.iter().filter(|r| r.status == "WARN").count();
    let failed = reports.iter().filter(|r| r.status == "FAIL").count();
    let suite = SuiteReport { total_tested: reports.len(), passed, warnings, failed, skills: reports };

    println!(
        "\nTOTAL SKILLS TESTED: {} | PASS: {} | WARN: {} | FAIL: {}",
        suite.total_tested, suite.passed, suite.warnings, suite.failed
    );

    if let Some(path) = json_out {
        fs::write(path, serde_json::to_string_pretty(&suite)?)?;
        println!("Wrote JSON report to {path}");
    }
    if let Some(path) = md_out {
        let mut md = String::new();
        md.push_str("# DFO V23 Skill Verification Report\n\n");
        md.push_str(&format!(
            "- **Total tested**: {}\n- **Passed**: {}\n- **Warnings**: {}\n- **Failed**: {}\n\n",
            suite.total_tested, suite.passed, suite.warnings, suite.failed
        ));
        md.push_str("| Class | ID | Skill | Name | Status | Hits | Damage | Obj | Summon | Errors | Missing Art | Missing Snd |\n");
        md.push_str("| --- | ---: | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |\n");
        for r in &suite.skills {
            md.push_str(&format!(
                "| {} | {} | `{}` | {} | **{}** | {} | {:.0} | {} | {} | {} | {} | {} |\n",
                r.class_label,
                r.skill,
                r.stem,
                r.name,
                r.status,
                r.hits,
                r.total_damage,
                r.spawned_objects,
                r.summoned_allies,
                r.script_errors.len(),
                r.missing_assets.len(),
                r.missing_sounds.len(),
            ));
        }
        fs::write(path, md)?;
        println!("Wrote Markdown report to {path}");
    }

    Ok(suite.failed == 0)
}
