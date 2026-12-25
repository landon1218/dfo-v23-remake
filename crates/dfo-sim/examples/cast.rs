//! Try skills out: `cast JOB SKILLS [key=value ...]`, where SKILLS is `all` or numbers with commas.
//!
//! at=80,120     where dummies stand (in front; more numbers make more dummies)
//! level=10      of the skill; also=6:5,27:1 gives further skills
//! char=50       level of the fighter
//! weapon=3      kind of weapon
//! hold=600      keep the skill's key down for so long
//! again=300,600 press the skill again then
//! attack=300    press attack then; jump=... likewise
//! way=1,0       direction keys held
//! dash=250      run first, attack after so many ms and use the skill 250 ms later
//! run=400       run for so long at the beginning
//! keep=600,900  keep the jump key down from then until then
//! air=200       jump first and use the skill after so many ms
//! first=169:150  use that skill first and this one so many ms later
//! lead=40@0,14@900  use these skills at these times (ms) before; `start=3000` then says when this one is used
//! bare=300      press the skill key alone after so many ms; turn=200:-1,300:1 hold a direction from then on
//! foe=300,600    someone in front strikes back then; foe_at=50 says how far in front it stands
//! down=yes      the dummies begin lying on the ground
//! firm=yes      the dummies neither reel nor move when struck
//! never=yes     do not use the skill, only know it
//! dice=7        where the dice begin; other numbers bring other luck
//! ms=4000       how long to look
//! show=yes      tell everything that happens

use dfo_data::{Content, Equipment};
use dfo_sim::*;
use std::{collections::BTreeMap, path::PathBuf, sync::Arc};

fn main() -> anyhow::Result<()> {
    let mut words = std::env::args().skip(1);
    let job: i32 = words.next().expect("JOB SKILLS").parse()?;
    let which = words.next().expect("SKILLS");
    let given: BTreeMap<String, String> =
        words.filter_map(|w| w.split_once('=').map(|(k, v)| (k.to_owned(), v.to_owned()))).collect();
    let list = |key: &str| -> Vec<f32> {
        given.get(key).map_or(vec![], |v| v.split(',').filter_map(|n| n.parse().ok()).collect())
    };
    let one = |key: &str, default: f32| list(key).first().copied().unwrap_or(default);

    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let client = std::env::var_os("DFO_CLIENT").map_or_else(|| root.join("client/game"), PathBuf::from);
    let content = Arc::new(Content::open(client, vec![root.join("content")])?);
    let library = Arc::new(Library::new(content.clone())?);
    let class = library.player(job, 0, 1, &[])?.name;
    let skills = library.skill_list(&class)?;
    let wanted: Vec<u16> = match which.as_str() {
        "all" => skills.keys().map(|k| *k as u16).collect(),
        some => some.split(',').filter_map(|n| n.parse().ok()).collect(),
    };
    let kind = one("weapon", 0.0) as u32;
    let gear = content.list("equipment/equipment.usa.lst")?;
    // The female Gunner carries the Gunner's weapons.
    let folder = format!("character/{}/weapon/", if class == "at gunner" { "gunner" } else { &class });
    let char = one("char", 50.0) as u32;
    let own = gear.values().map(|f| f.to_lowercase()).filter(|f| f.contains(&folder));
    let own =
        own.filter_map(|f| Equipment::load(&content, &f).ok()).filter(|e| e.sub_type == kind && e.min_level <= char);
    let weapon: Vec<Equipment> = own.max_by_key(|e| (e.min_level, e.rarity)).into_iter().collect();
    println!("{class}, weapon {:?}", weapon.first().map(|w| (&w.name, w.min_level)));
    let body = Arc::new(library.player(job, 0, one("char", 50.0) as u32, &weapon)?);
    let goblin = library.monster(1, one("char", 50.0) as u32, 0)?;
    let dummy = Arc::new(Body { habits: None, ..(*goblin).clone() });

    for skill in wanted {
        let mut known = BTreeMap::from([(skill, one("level", 10.0) as u8)]);
        for more in given.get("also").map(|v| v.split(',').collect::<Vec<_>>()).unwrap_or_default() {
            let (s, l) = more.split_once(':').unwrap_or((more, "1"));
            known.insert(s.parse()?, l.parse()?);
        }
        let lead: Vec<(u16, f32)> = given.get("lead").map_or(vec![], |v| {
            v.split(',')
                .filter_map(|l| l.split_once('@'))
                .filter_map(|(s, ms)| s.parse().ok().zip(ms.parse().ok()))
                .collect()
        });
        lead.iter().for_each(|(s, _)| _ = known.entry(*s).or_insert(5));
        let turns: Vec<(f32, i8)> = given.get("turn").map_or(vec![], |v| {
            v.split(',')
                .filter_map(|l| l.split_once(':'))
                .filter_map(|(ms, x)| ms.parse().ok().zip(x.parse().ok()))
                .collect()
        });
        let learned = library.learn(&class, &known)?;
        let Some(own) = learned.get(&skill).cloned() else { continue };
        let Some(program) = own.program.as_ref() else {
            if which != "all" {
                println!("{skill} {}: no program", own.name);
            }
            continue;
        };
        let mut room = Room::new(Ground::open(3000.0, 600.0), one("dice", 7.0) as u32).with_library(library.clone(), 0);
        let mut me = Actor::new(1, 0, body.clone(), [1000.0, 300.0, 0.0]);
        me.skills = Arc::new(learned);
        me.pockets.extend([(3037, 99), (0, 99999)]);
        let before = me.stats.clone();
        room.add(me);
        let places = if given.contains_key("at") { list("at") } else { vec![80.0] };
        for (i, x) in places.iter().enumerate() {
            let id = 2 + i as u32;
            let mut target = Actor::new(id, 1, dummy.clone(), [1000.0 + x, 300.0 + i as f32 * 2.0, 0.0]);
            target.left = true;
            room.add(target);
            let target = room.actors.get_mut(&id).expect("just added");
            (target.stats.hp_max, target.hp) = (1e7, 1e7);
            if given.contains_key("down") {
                target.lie_down();
            }
            if given.contains_key("firm") {
                target.shield_for(dfo_data::DamageType::SuperArmor, 1e9);
            }
        }
        let foe = 100;
        if given.contains_key("foe") {
            let mut other = Actor::new(foe, 1, body.clone(), [1000.0 + one("foe_at", 50.0), 298.0, 0.0]);
            (other.left, other.weapon_hit) = (true, body.weapon_hit.clone());
            room.add(other);
        }
        let me = room.actors.get_mut(&1).expect("just added");
        me.mp = me.stats.mp_max;
        let gifts = format!("{:?}", me.stats) != format!("{before:?}");
        let (mut seen, mut hits, mut missing, mut over) = (Vec::new(), Vec::<(i32, u32, f32)>::new(), Vec::new(), 0.0);
        let way = list("way");
        let air = one("air", -1.0);
        let dash = one("dash", -1.0);
        let sooner = given.get("first").and_then(|f| f.split_once(':'));
        let sooner: Option<(u16, f32)> = sooner.and_then(|(s, ms)| Some((s.parse().ok()?, ms.parse().ok()?)));
        let start = match sooner {
            Some((_, ms)) => ms,
            None if given.contains_key("start") => one("start", 0.0),
            None if dash >= 0.0 => dash + 250.0,
            None => air.max(0.0),
        };
        let mut pressed = Vec::new();
        for tick in 0..(one("ms", 4000.0) / 1000.0 * TICKS_PER_SECOND as f32) as u32 {
            let ms = tick as f32 * TICK * 1000.0;
            let due = |at: f32| ms >= at && ms - TICK * 1000.0 < at;
            let me = room.actors.get_mut(&1).expect("stays");
            let c = &mut me.control;
            (c.x, c.y) = (way.first().copied().unwrap_or(0.0) as i8, way.get(1).copied().unwrap_or(0.0) as i8);
            if let Some((_, x)) = turns.iter().rfind(|(at, _)| ms >= start + at) {
                c.x = *x;
            }
            c.presses.extend(lead.iter().filter(|(_, at)| due(*at)).map(|(s, _)| Press::Skill(*s)));
            if air >= 0.0 && due(0.0) {
                c.presses.push(Press::Jump);
            }
            if dash >= 0.0 && ms < dash + 50.0 {
                (c.x, c.run) = (1, true);
            }
            if ms < one("run", 0.0) {
                (c.x, c.run) = (1, true);
            }
            if dash >= 0.0 && due(dash) {
                c.presses.push(Press::Attack);
            }
            if let Some((first, _)) = sooner.filter(|_| due(0.0)) {
                c.presses.push(Press::Skill(first));
            }
            if due(start) && !given.contains_key("never") {
                c.presses.push(Press::Skill(skill));
            }
            let own = Press::Skill(skill);
            for (key, press) in
                [("again", own), ("attack", Press::Attack), ("jump", Press::Jump), ("bare", Press::Skill(0))]
            {
                if list(key).into_iter().any(|at| due(start + at)) {
                    c.presses.push(press);
                    pressed.push((ms as i32, key));
                }
            }
            c.held = if ms < start + one("hold", 0.0) { vec![Press::Skill(skill)] } else { vec![] };
            if let [from, to] = list("keep")[..] && ms >= start + from && ms < start + to {
                c.held.push(Press::Jump);
            }
            if list("foe").into_iter().any(due) {
                room.actors.get_mut(&foe).expect("stays").control.presses.push(Press::Attack);
            }
            room.step();
            let me = &room.actors[&1];
            if seen.last().is_none_or(|(_, s, m)| (*s, *m) != (me.state, me.motion)) {
                seen.push((ms as i32, me.state, me.motion));
            }
            if matches!(me.state, State::Skill(..)) {
                over = ms;
            }
            for event in std::mem::take(&mut room.events) {
                let first = |stem: &str| format!("{}1.ani", stem.trim_end_matches(".ani"));
                if let Event::Show { show: Show::Dart { tail: file, .. } | Show::Trail { file, .. }, .. } = &event {
                    missing.extend(Some(first(file)).filter(|f| !content.exists(f)));
                }
                let file = match &event {
                    Event::Show { show: Show::Attach { file, .. } | Show::Animation { file, .. }, .. } => Some(file),
                    Event::Show { show: Show::Dart { file, .. } | Show::Orbit { file, .. }, .. } => Some(file),
                    Event::Show { show: Show::Particle { file, .. } | Show::Pour { file, .. }, .. } => Some(file),
                    _ => None,
                };
                missing.extend(file.filter(|f| !content.exists(&dfo_data::real_file(f))).cloned());
                match &event {
                    Event::Hit { to, amount, .. } => hits.push((ms as i32, *to, *amount)),
                    _ if given.contains_key("show") => println!("  {ms:5.0} {event:?}"),
                    _ => {}
                }
            }
            if given.contains_key("show") && tick % 6 == 0 {
                for a in room.actors.values() {
                    let at = a.pos.map(|p| p.round());
                    println!("  {ms:5.0} {} {} {at:?} {:?} {:?} f{}", a.id, a.body.name, a.state, a.motion, a.frame);
                }
            }
        }
        missing.sort();
        missing.dedup();
        let total: f32 = hits.iter().map(|h| h.2).sum();
        // The first fourteen and the last four.
        let one = |(ms, to, n): &(_, _, f32)| format!("{ms}:{to}:{n:.0}");
        let mut first = hits.iter().take(14).map(one).collect::<Vec<_>>().join(" ");
        if hits.len() > 14 {
            let last: Vec<_> = hits.iter().skip(14.max(hits.len().saturating_sub(4))).map(one).collect();
            first = format!("{first} .. {}", last.join(" "));
        }
        let stages: Vec<String> = seen
            .iter()
            .filter(|(_, s, _)| matches!(s, State::Skill(..)))
            .map(|(ms, s, m)| {
                let State::Skill(_, stage) = s else { unreachable!() };
                format!("{ms}:{stage}{m:?}")
            })
            .collect();
        let me = &room.actors[&1];
        let buffs = if gifts { " gives stats" } else { "" };
        println!(
            "{skill} {} ({}) over {over:.0} | {} | {} hits {total:.0}: {first} | x {:.0} cools {:?}{buffs}",
            own.name,
            own.info.name,
            stages.join(" "),
            hits.len(),
            me.pos[0] - 1000.0,
            me.cooldowns
        );
        if !missing.is_empty() {
            println!("   MISSING {missing:?}");
        }
        let _ = (program, &pressed);
    }
    Ok(())
}
