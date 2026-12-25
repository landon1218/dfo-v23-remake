//! What skills and worn things do all the time or when something happens, using the original client's data.

use dfo_data::{Content, Equipment};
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

const SLAYER: i32 = 0;

fn item(file: &str) -> Equipment {
    Equipment::load(&LIBRARY.content, &format!("equipment/character/{file}.equ")).unwrap()
}

/// The first five pieces of armor of a kind that do nothing special, all of one grade.
fn suit(kind: &str) -> Vec<Equipment> {
    let list = LIBRARY.content.list("equipment/equipment.usa.lst").unwrap();
    let piece = |place: &str| {
        let folder = format!("equipment/character/common/{place}/{kind}/");
        let files = list.values().filter(|f| f.starts_with(&folder));
        let mut found = files.filter_map(|f| Equipment::load(&LIBRARY.content, f).ok());
        found.find(|e| e.set_of.is_none() && e.powers.is_empty() && e.grade > 10).unwrap()
    };
    ["jacket", "shoulder", "pants", "shoes", "belt"]
        .map(piece)
        .into_iter()
        .map(|e| Equipment { grade: 40, ..e })
        .collect()
}

fn room() -> Room {
    Room::new(Ground::open(2000.0, 400.0), 1).with_library(LIBRARY.clone(), 0)
}

fn slayer(id: Id, worn: &[Equipment], skills: &[(u16, u8)], x: f32) -> Actor {
    let body = Arc::new(LIBRARY.player(SLAYER, 0, 50, worn).unwrap());
    let mut a = Actor::new(id, CHARACTERS, body.clone(), [x, 200.0, 0.0]);
    a.skills = Arc::new(LIBRARY.learn_with(&body.name, skills.iter().map(|(s, l)| (s, l)), &body.gear).unwrap());
    a
}

/// A goblin that takes everything and only stands there.
fn dummy(id: Id, x: f32) -> Actor {
    let body = Body { habits: None, ..(*LIBRARY.monster(1, 50, 0).unwrap()).clone() };
    let mut a = Actor::new(id, MONSTERS, Arc::new(body), [x, 200.0, 0.0]);
    a.hp = 1e7;
    a
}

/// What the fighter's numbers come to with these skills and things.
fn stats(worn: &[Equipment], skills: &[(u16, u8)]) -> Stats {
    let mut r = room();
    r.add(slayer(1, worn, skills, 300.0));
    r.step();
    assert!(r.told.is_empty(), "{:?}", r.told);
    r.actors[&1].stats.clone()
}

fn run(r: &mut Room, ms: f32, mut each: impl FnMut(&mut Room, u32)) {
    for tick in 0..(ms * 0.001 / TICK) as u32 {
        each(r, tick);
        r.step();
    }
}

#[test]
fn masteries_count_by_piece_and_grade() {
    let cloth = suit("cloth");
    let (plain, better) = (stats(&cloth, &[]), stats(&cloth, &[(187, 1)]));
    // 20 and 10 more for every ten grades, for the whole suit.
    assert!(
        (better.intelligence - plain.intelligence - 60.0).abs() < 0.5,
        "{} {}",
        plain.intelligence,
        better.intelligence
    );
    assert!((better.cast_speed - plain.cast_speed - 500.0).abs() < 0.5);
    // One piece counts for its share only.
    let (plain, better) = (stats(&cloth[..1], &[]), stats(&cloth[..1], &[(187, 1)]));
    assert!((better.cast_speed - plain.cast_speed - 150.0).abs() < 0.5);
}

#[test]
fn heavy_things_slow_those_who_never_learned_to_wear_them() {
    let heavy = suit("harmor");
    let (clumsy, used_to_it) = (stats(&heavy, &[]), stats(&heavy, &[(173, 1)]));
    assert!((used_to_it.attack_speed - clumsy.attack_speed - 400.0).abs() < 0.5);
    assert!((used_to_it.physical_defense - clumsy.physical_defense - 800.0).abs() < 1.0);
    // The Berserker's own mastery takes the place of the common one.
    let berserker = stats(&heavy, &[(173, 1), (56, 1)]);
    assert!((berserker.physical_defense - used_to_it.physical_defense).abs() < 1.0);
    assert!((berserker.hp_max - used_to_it.hp_max - 220.0).abs() < 0.5);
}

#[test]
fn every_kilogram_slows() {
    let coat = suit("harmor").remove(0);
    let (light, heavy) = (Equipment { weight: 0.0, ..coat.clone() }, Equipment { weight: 10_000.0, ..coat });
    let slower = stats(&[light], &[]).move_speed - stats(&[heavy], &[]).move_speed;
    assert!((slower - 13.0).abs() < 0.01, "{slower}");
}

/// Hodor, called by a Summoner this clever.
fn hodor(more: f32) -> (Stats, Stats) {
    const HODOR: u16 = 25;
    let mut body = LIBRARY.player(3, 0, 50, &[]).unwrap();
    body.stats.intelligence += more;
    let body = Arc::new(body);
    let mut me = Actor::new(1, CHARACTERS, body.clone(), [300.0, 200.0, 0.0]);
    me.skills = Arc::new(LIBRARY.learn_with(&body.name, [(&HODOR, &1u8)], &body.gear).unwrap());
    me.pockets = [(3037, 100)].into();
    let mut r = room();
    r.add(me);
    run(&mut r, 6000.0, |r, tick| {
        if tick == 5 {
            r.actors.get_mut(&1).unwrap().control.presses.push(Press::Skill(HODOR));
        }
    });
    let called = r.actors.values().find(|a| a.sort() == Sort::Monster);
    let called = called.unwrap_or_else(|| panic!("nobody came: {:?} {:?}", r.told, r.actors[&1].state));
    (r.actors[&1].stats.clone(), called.stats.clone())
}

#[test]
fn clever_summoners_call_stronger_servants() {
    let [(me, plain), (wise, better), (_, best)] = [0.0, 100.0, 200.0].map(hodor);
    assert!(wise.intelligence > me.intelligence + 99.0);
    // Each point adds 0.2 % of what a servant has by itself, beside what the skill's level gives.
    for of in [|s: &Stats| s.hp_max, |s: &Stats| s.physical_attack.0] {
        let [a, b, c] = [&plain, &better, &best].map(of);
        let own = (b - a) / 0.2;
        assert!((b - a - (c - b)).abs() < 0.01 * a, "{a} {b} {c}");
        assert!(own > 0.5 * a && a > own * (1.0 + me.intelligence * 0.002) * 0.999, "{a} {own}");
    }
}

#[test]
fn players_ail_each_other_half_as_much() {
    let burnt = |team: Option<Id>| {
        let mut r = room();
        r.add(slayer(1, &[], &[], 300.0));
        r.add(slayer(2, &[], &[], 600.0));
        r.actors.get_mut(&2).unwrap().hp = 900.0;
        let before = r.actors[&2].hp;
        r.afflict(team, 2, "poison", &[100.0, 50.0, 3000.0, 100.0]);
        run(&mut r, 3500.0, |_, _| {});
        before - r.actors[&2].hp
    };
    let (alone, by_player) = (burnt(None), burnt(Some(1)));
    assert!(alone > 90.0 && (by_player - alone / 2.0).abs() < 5.0, "{alone} {by_player}");
}

#[test]
fn whoever_is_confused_enough_turns_on_its_own_side() {
    let mut r = room();
    let mut mad = Actor::new(2, MONSTERS, LIBRARY.monster(1, 50, 0).unwrap(), [600.0, 200.0, 0.0]);
    mad.hp = 1e7;
    r.add(mad);
    r.add(dummy(3, 700.0));
    run(&mut r, 1000.0, |_, _| {});
    assert_eq!(r.actors[&2].target, None);
    r.afflict(None, 2, "confuse", &[100.0, 60.0, 9000.0, 1.0]);
    let mut hits = 0;
    run(&mut r, 9000.0, |r, _| {
        hits += r.events.drain(..).filter(|e| matches!(e, Event::Hit { to: 3, .. })).count();
    });
    assert!(hits > 0, "{:?}", r.actors[&2].target);
}

#[test]
fn weapon_masteries_need_their_weapon() {
    let katana = item("swordman/weapon/katana/kat_ghostslash");
    let of = |skills: &[(u16, u8)]| stats(std::slice::from_ref(&katana), skills);
    let (plain, right, wrong) = (of(&[]), of(&[(13, 5)]), of(&[(12, 5)]));
    assert!(right.physical_attack.0 > plain.physical_attack.0 && right.hit_rate > plain.hit_rate);
    assert_eq!(wrong.physical_attack, plain.physical_attack);
    // Weapon Wielder's Zenith is worth one level.
    assert_eq!(of(&[(13, 5), (27, 1)]).physical_attack, of(&[(13, 6)]).physical_attack);
}

#[test]
fn things_raise_the_levels_of_learned_skills() {
    let necklace = item("common/amulet/neck_sixdragonball");
    let a = slayer(1, &[necklace], &[(72, 3)], 300.0);
    assert_eq!(a.skills[&72].level, 4);
    assert!(slayer(1, &[], &[(72, 3)], 300.0).skills[&72].level == 3);
}

#[test]
fn bloody_cross_grows_as_health_falls() {
    let mut r = room();
    r.add(slayer(1, &[], &[(19, 10)], 300.0));
    let mut strength = |share: f32| {
        let a = r.actors.get_mut(&1).unwrap();
        a.hp = a.stats.hp_max * share;
        run(&mut r, 500.0, |_, _| {});
        r.actors[&1].stats.strength
    };
    let (well, hurt, nearly_dead) = (strength(1.0), strength(0.35), strength(0.02));
    assert!(well < hurt && hurt < nearly_dead, "{well} {hurt} {nearly_dead}");
    assert!((strength(1.0) - well).abs() < 0.01);
}

#[test]
fn a_weapon_can_electrocute() {
    let mut r = room();
    let mut weapon = item("swordman/weapon/beamsword/beamswd_1000slash");
    let answer = &mut weapon.powers.answers[0];
    assert_eq!(answer.rest_ms, 12_000.0);
    answer.chance = 100.0;
    r.add(slayer(1, &[weapon], &[], 300.0));
    r.add(dummy(2, 360.0));
    let before = r.actors[&1].stats.physical_critical;
    let mut seen = false;
    run(&mut r, 3000.0, |r, tick| {
        if tick % 4 == 0 {
            r.actors.get_mut(&1).unwrap().control.presses.push(Press::Attack);
        }
        seen |= r.actors[&2].statuses().any(|s| Status::named("lightning") == Some(s));
    });
    assert!(seen);
    assert!(r.actors[&1].stats.physical_critical > before);
}

#[test]
fn friends_near_share_an_aura() {
    let mut r = room();
    let weapon = item("swordman/weapon/beamsword/beamswd_cainus");
    r.add(slayer(1, &[weapon], &[], 300.0));
    r.add(slayer(2, &[], &[], 500.0));
    r.add(slayer(3, &[], &[], 1500.0));
    run(&mut r, 1000.0, |_, _| {});
    let dark = |r: &Room, id: Id| r.actors[&id].stats.resistance[2];
    assert_eq!(dark(&r, 2) - dark(&r, 3), 15.0);
    // It ends soon after they part.
    r.actors.get_mut(&2).unwrap().pos[0] = 1400.0;
    run(&mut r, 1000.0, |_, _| {});
    assert_eq!(dark(&r, 2), dark(&r, 3));
}

#[test]
fn quick_rebound_gets_up_untouchable() {
    let mut r = room();
    r.add(slayer(1, &[], &[(190, 1)], 300.0));
    r.step();
    r.actors.get_mut(&1).unwrap().throw(-100.0, 200.0);
    let mut rebounded = false;
    run(&mut r, 3000.0, |r, _| {
        let a = r.actors.get_mut(&1).unwrap();
        if a.state == State::Lying {
            a.control.presses.push(Press::Jump);
        }
        rebounded |= matches!(a.state, State::Skill(190, _)) && a.invincible_ms > 0.0;
    });
    assert!(rebounded);
    assert_eq!(r.actors[&1].state, State::Stand);
}
