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
            if stem == "outragebreak" {
                out.push((76, 5)); // Frenzy
            }
            if stem == "ghoststepslash" {
                out.push((18, 5)); // Ghost Step
            }
        }
        1 => {
            out.push((51, 5)); // Sliding Grab
            if stem == "illusionbomb" {
                out.push((8, 5)); // Doppelganger
            }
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
            if stem == "bellatrix" {
                out.push((5, 5)); // Neutral Chaser
            }
            if stem.contains("chaser") {
                out.push((5, 5)); // Neutral Chaser
                out.push((6, 5)); // Fire Chaser
                out.push((40, 5)); // Chaser Generator
                out.extend([(7, 5), (8, 5), (9, 5), (14, 5)]); // the other Chasers, Palm Strike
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
                out.extend([(76, 5), (77, 5), (78, 5), (79, 5)]); // Dead Murker, Glarine, Aquarius, Flame Hulk
            }
        }
        4 => {
            if stem.starts_with("ducking") {
                out.push((2, 5)); // Ducking Dash
            }
            if ["sway", "hurricaneroll", "shadowboxer"].contains(&stem) {
                out.push((13, 5)); // Will Driver
            }
            if stem == "doubleshadowboxer" {
                out.push((35, 5)); // Shadow Clone
            }
        }
        _ => {}
    }
    out
}

/// What is done around a skill.
#[derive(Clone, Copy)]
enum Do {
    Skill(u16),
    Attack,
    Jump,
    Run,
    Halt,
}

/// How a skill is tried: what is done and when (in ms), when the skill itself follows, where the enemies stand, and
/// for how long it is watched.
struct Trial {
    acts: Vec<(f32, Do)>,
    start: Option<f32>,
    foes: [f32; 3],
    lying: bool,
    /// They neither reel nor move when struck.
    firm: bool,
    watch: f32,
}

/// Active skills that strike nobody: they strengthen, guard, call or move.
const PEACEFUL: [&[&str]; 5] = [
    &[
        "guard", "reflectguard", "autoguard", "ghoststep", "khazan", "darktoleranceup", "overdrive", "reckless", "bremen",
        "wavemark", "frenzy", "keiga", "kalla", "epidemicrasa", "sacrifice", "diehard",
    ],
    &[
        "crouch", "superarmor", "lightenchantweapon", "attackspeedup", "lighttoleranceup", "slowdownpowerup",
        "enchantpoison", "aimvitalpoint", "nenguard", "doublethrow", "provocation", "definitegrab",
        "nenmonsterwhitetiger", "muscleshift",
    ],
    &[
        "flamebullet", "freezebullet", "bulletguard", "silverbullet", "improvepiercing", "stayonjumpshoot",
        "highanglesliding", "improvehitdelay", "camouflage", "robotics", "revolvercriticaldamageup",
        "subweaponstuckdown",
    ],
    &[
        "magicaltempoup", "warpondamage", "disenchant", "elementalchain", "aurashield", "chaserautocreate",
        "mpregenrateup", "chillingpowder", "deathpowder", "sweetcandybar", "provocationdoll",
    ],
    &[
        "ducking", "striking", "changehptomp", "emblemofsafeguard", "fountainoflife", "divinelight", "revengeoflight",
        "deflectwall", "shadowboxer", "oppressiontalisman", "gloriousbless", "chakraofpassion", "chakraofcalmness",
        "cure", "bless", "hyunmoo", "sway", "hpmaxuppersonal", "hpmaxupparty", "healwind", "slowheal", "fastheal",
    ],
];

fn is_peaceful(job: i32, stem: &str) -> bool {
    const ALL: [&str; 5] = ["backstep", "jumppowerup", "magicalattackup", "superarmoroncast", "quickstanding"];
    ALL.contains(&stem) || PEACEFUL[if job == 5 { 2 } else { job as usize }].contains(&stem)
}

fn trial(job: i32, skill: u16, stem: &str) -> Trial {
    use Do::{Attack, Halt, Jump, Run, Skill};
    let near = [55.0, 120.0, 220.0];
    let plain = Trial { acts: Vec::new(), start: None, foes: near, lying: false, firm: false, watch: 5400.0 };
    let after = |acts: Vec<(f32, Do)>, start: f32| Trial { acts, start: Some(start), ..plain };
    let summons = |lower: u16| vec![(16.0, Skill(lower)), (1100.0, Skill(lower)), (2200.0, Skill(lower))];
    let again = |times: &[f32]| times.iter().map(|&at| (at, Skill(skill))).collect::<Vec<_>>();
    match (job, stem) {
        (0, "backstepcutter") => Trial { foes: [-60.0, -20.0, 40.0], ..after(vec![(16.0, Skill(169))], 120.0) },
        (0, "weaponcombo") => after(vec![(16.0, Attack), (250.0, Attack), (500.0, Attack), (750.0, Attack)], 900.0),
        (0, "outragebreak") => after(vec![(16.0, Skill(76))], 1500.0),
        (0, "ghoststepslash") => Trial {
            foes: [250.0, 380.0, 500.0],
            ..after(vec![(16.0, Skill(18)), (900.0, Run), (1700.0, Halt)], 1500.0)
        },
        // What ends it comes with the key.
        (0, "waveeye") => Trial { acts: again(&[4000.0]), start: Some(50.0), watch: 9500.0, ..plain },
        (0, "hellbenter") => Trial { acts: again(&[3000.0]), start: Some(50.0), watch: 6500.0, ..plain },
        (0, "blache") => Trial { watch: 11_000.0, ..plain },
        (0, "dashattackmultihit") | (4, "secondupper") => after(vec![(16.0, Run), (300.0, Attack), (720.0, Halt)], 420.0),
        (1, "dashafterdash") => Trial {
            foes: [150.0, 190.0, 240.0],
            ..after(vec![(16.0, Run), (300.0, Attack), (720.0, Halt), (800.0, Skill(skill)), (1200.0, Skill(skill))], 420.0)
        },
        (1, "mount" | "holdup") => Trial { lying: true, ..plain },
        (1, "stomp") => Trial { foes: [30.0, 50.0, 120.0], ..after(vec![(16.0, Jump)], 350.0) },
        (1, "strongestlowkick") => Trial { watch: 8000.0, ..plain },
        // Her side's blows make the flowers bloom.
        (1, "nenflower") => {
            Trial { watch: 9000.0, ..after((0..20).map(|n| (1000.0 + n as f32 * 300.0, Attack)).collect(), 50.0) }
        }
        (1, "poisonmist") => Trial { acts: again(&[3000.0]), start: Some(50.0), watch: 5500.0, ..plain },
        (2 | 5, "robotrx78" | "robotexs" | "robottempester" | "sparrowfactory") => {
            Trial { foes: [140.0, 220.0, 300.0], watch: 12_000.0, ..plain }
        }
        (2 | 5, "robotez8") => Trial { watch: 12_000.0, ..plain },
        (2 | 5, "robotsexplosion") => after(vec![(16.0, Skill(27))], 400.0),
        (2 | 5, "g2" | "g3") => after(vec![(16.0, Skill(79))], 1500.0),
        (2 | 5, "walkshoot") => after((0..8).map(|n| (500.0 + n as f32 * 250.0, Attack)).collect(), 50.0),
        (2 | 5, "turningshoot") => Trial { foes: [-130.0, -180.0, 120.0], ..plain },
        (2 | 5, "grenadenone" | "grenadelight" | "grenadewater") => {
            Trial { acts: again(&[900.0, 1800.0]), start: Some(50.0), ..plain }
        }
        // Out of a blow taken from the one who strikes at 200 ms.
        (3, "warpondamage") => after(Vec::new(), 520.0),
        // Right after the palm strike her Chasers can be sent.
        (3, "chaserlaunch") => after(vec![(16.0, Skill(40)), (1500.0, Skill(14))], 2300.0),
        (3, "chasersexplosion") => after(vec![(16.0, Skill(40))], 1500.0),
        (3, "bellatrix") => {
            // Each chain of basic attacks gives one of the four Chasers it takes.
            let acts = (0..56).map(|n| (16.0 + n as f32 * 250.0, Attack)).collect();
            Trial { foes: [80.0, 220.0, 360.0], firm: true, watch: 12_000.0, ..after(acts, 14_200.0) }
        }
        (3, "summonspiritfire" | "summonspiritwater" | "summonspiritdark" | "summonspiritlight" | "summonhodor") => {
            Trial { watch: 9000.0, ..plain }
        }
        (3, "summonsandor" | "summonauxo" | "summonluis") => Trial { watch: 9000.0, ..plain },
        (3, "summonbabydragon") => Trial { foes: [120.0, 200.0, 300.0], watch: 14_000.0, ..plain },
        (3, "thunderstrike") => after((0..6).map(|n| (900.0 + n as f32 * 300.0, Attack)).collect(), 50.0),
        (3, "sacrificespirit" | "followme" | "summonmonsterreckless" | "summonspiritfirehigher") => after(summons(21), 3400.0),
        (3, "summonspiritwaterhigher") => after(summons(22), 3400.0),
        (3, "summonspiritdarkhigher") => after(summons(23), 3400.0),
        (3, "summonspiritlighthigher") => after(summons(24), 3400.0),
        (3, "summonecheverra") => {
            // Three of the higher spirits, each of which takes lower ones with it.
            let mut all = Vec::new();
            for (n, (lower, higher)) in [(21, 79), (22, 78), (23, 76)].into_iter().enumerate() {
                let at = n as f32 * 5000.0;
                all.extend(summons(lower).into_iter().map(|(ms, what)| (ms + at, what)));
                all.push((at + 3400.0, Skill(higher)));
            }
            after(all, 15_500.0)
        }
        (4, "duckingstraight" | "duckingbodyblow" | "duckingupper") => after(vec![(16.0, Skill(2))], 120.0),
        // Two of them pass the ball round; the second stands further on.
        (4, "baekho") => Trial {
            foes: [180.0, 280.0, 380.0],
            ..after(vec![(16.0, Skill(skill)), (1200.0, Run), (3600.0, Halt)], 6200.0)
        },
        // What the Monk does within the circle of his weapon.
        (4, "sway" | "hurricaneroll" | "shadowboxer") => after(vec![(16.0, Skill(13))], 1500.0),
        _ => plain,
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
    // Item 0 is gold.
    me.pockets.insert(0, 1_000_000);
    let before_stats = format!("{:?}", me.stats);
    room.add(me);

    // Add an ally (for heals, cures, party buffs, auras).
    let mut ally = Actor::new(50, CHARACTERS, body.clone(), [1060.0, 300.0, 0.0]);
    ally.hp = ally.stats.hp_max * 0.5;
    room.add(ally);

    // Add enemies at melee, mid, and far range (plus one lying down, one attacking back if needed).
    let trial = trial(job, skill, &stem);
    for (i, x) in trial.foes.iter().enumerate() {
        let id = 2 + i as u32;
        let mut target = Actor::new(id, MONSTERS, dummy_body.clone(), [1000.0 + x, 300.0 + i as f32 * 4.0, 0.0]);
        target.left = true;
        room.add(target);
        let t = room.actors.get_mut(&id).unwrap();
        (t.stats.hp_max, t.hp) = (1e7, 1e7);
        if trial.firm {
            t.shield_for(dfo_data::DamageType::SuperArmor, 1e9);
        }
        if trial.lying || i == 2 && (stem.contains("down") || stem.contains("punisher") || stem.contains("spriggan")) {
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
    let start_ms = match trial.start {
        Some(ms) => ms,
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

    let total_ms = start_ms + trial.watch;
    // Once the skill itself is over, ordinary blows show what it added to them.
    let blows_from = total_ms - 1200.0;
    let total_ticks = (total_ms / 1000.0 * TICKS_PER_SECOND as f32) as u32;

    for tick in 0..total_ticks {
        let ms = tick as f32 * TICK * 1000.0;
        let due = |at: f32| ms >= at && ms - TICK * 1000.0 < at;

        if let Some(me) = room.actors.get_mut(&1) {
            for (_, what) in trial.acts.iter().filter(|(at, _)| due(*at)) {
                match what {
                    Do::Skill(which) => me.control.presses.push(Press::Skill(*which)),
                    Do::Attack => me.control.presses.push(Press::Attack),
                    Do::Jump => me.control.presses.push(Press::Jump),
                    Do::Run => (me.control.x, me.control.run) = (1, true),
                    Do::Halt => (me.control.x, me.control.run) = (0, false),
                }
            }
            if ms < start_ms && !trial.acts.is_empty() {
                me.mp = me.stats.mp_max;
                me.cooldowns.clear();
            }
            if air_only && trial.start.is_none() && due(16.0) {
                me.control.presses.push(Press::Jump);
            }
            if jump_down && me.state == State::Lying && due(start_ms) {
                me.control.presses.push(Press::Jump);
            } else if own.info.active && due(start_ms) {
                me.control.presses.push(Press::Skill(skill));
            }
            if tick % 12 == 0 && if own.info.active { ms > blows_from } else { ms < 2000.0 } {
                me.control.presses.push(Press::Attack);
            }
            if use_again && trial.acts.is_empty() && stem != "dotarea" && (due(start_ms + 280.0) || due(start_ms + 560.0) || due(start_ms + 850.0)) {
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
            // The leap back is a motion of its own.
            let leaps = stem == "backstep" && (me.pos[0] - 1000.0).abs() > 50.0;
            if leaps || matches!(me.state, State::Skill(s, _) if s == skill) {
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
                Event::Hit { to, amount, .. } if to != 1 && to != 50 && (!own.info.active || ms < blows_from) => {
                    hits += 1;
                    total_damage += amount;
                }
                Event::Hurt { to, amount } if to != 1 && to != 50 && (!own.info.active || ms < blows_from) => {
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
                    Show::Attach { file, .. }
                    | Show::Animation { file, .. }
                    | Show::Pour { file, .. }
                    | Show::Orbit { file, .. }
                    | Show::Particle { file, .. } => {
                        if !file.is_empty() && !env.content.exists(&dfo_data::real_file(&file)) {
                            missing_assets.insert(file);
                        }
                    }
                    Show::Sound(tag) => {
                        // Over as soon as it has begun.
                        entered_skill |= stem == "chaserlaunch" && tag.starts_with("LAUNCH_");
                        // Each class has its own sound for this one.
                        if !tag.is_empty() && tag != "back step" && env.audio.get(&tag).is_none() {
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
    } else if own.info.active && (!entered_skill || hits == 0 && !is_peaceful(job, &stem)) {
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
