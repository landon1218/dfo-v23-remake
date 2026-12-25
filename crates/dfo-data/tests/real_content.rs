//! Load all content the original client ships. Set `DFO_CLIENT` to use another copy.

use dfo_data::*;
use rayon::prelude::*;
use std::{
    collections::BTreeMap,
    path::PathBuf,
    sync::{LazyLock, Mutex},
};

fn client() -> PathBuf {
    std::env::var_os("DFO_CLIENT").map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../client/game"),
        PathBuf::from,
    )
}

static CONTENT: LazyLock<Content> = LazyLock::new(|| Content::open(client(), vec![]).unwrap());

fn check<T>(ext: &str, load: impl Fn(&str) -> anyhow::Result<T> + Sync) {
    let entries = CONTENT.pvf().entries();
    let all: Vec<&str> = entries.iter().map(|e| e.path.as_str()).filter(|p| p.to_lowercase().ends_with(ext)).collect();
    let bad: Vec<String> = all.par_iter().filter_map(|p| load(p).err().map(|e| format!("{p}: {e:#}"))).collect();
    println!("{ext}: {} files, {} failed\n  {}", all.len(), bad.len(), bad.join("\n  "));
    assert!(!all.is_empty() && bad.is_empty());
}

#[test]
fn all_animations() {
    let unknown = Mutex::new(BTreeMap::<String, usize>::new());
    check(".ani", |p| {
        for tag in Ani::load(&CONTENT, p)?.unknown {
            *unknown.lock().unwrap().entry(tag).or_default() += 1;
        }
        Ok(())
    });
    println!("unknown animation tags: {:?}", unknown.into_inner().unwrap());
}

#[test]
fn all_combat_content() {
    check(".atk", |p| AttackInfo::load(&CONTENT, p));
    check(".chr", |p| Character::load(&CONTENT, p));
    check(".mob", |p| Monster::load(&CONTENT, p));
    check(".skl", |p| Skill::load(&CONTENT, p));
}

#[test]
fn all_places() {
    check(".til", |p| Tile::load(&CONTENT, p));
    check(".map", |p| Map::load(&CONTENT, p));
    check(".dgn", |p| Dungeon::load(&CONTENT, p));
    check(".twn", |p| Town::load(&CONTENT, p));
}

/// A door must lead to a room with the matching door, which proves the bit order.
#[test]
fn every_dungeon_door_connects() {
    let (mut doors, mut broken) = (0, Vec::new());
    for (index, path) in CONTENT.list("dungeon/dungeon.usa.lst").unwrap() {
        for (n, maze) in Dungeon::load(&CONTENT, &path).unwrap().mazes.iter().enumerate() {
            let [w, h] = maze.size;
            if maze.doors.len() != w * h {
                broken.push(format!("{index} {path} maze {n}: {} rooms for {w}x{h}", maze.doors.len()));
                continue;
            }
            for (y, x) in (0..h).flat_map(|y| (0..w).map(move |x| (y, x))) {
                let here = maze.door(x, y);
                for (bit, back, to) in [
                    (RIGHT, LEFT, (x + 1 < w).then(|| maze.door(x + 1, y))),
                    (LEFT, RIGHT, x.checked_sub(1).map(|x| maze.door(x, y))),
                    (UP, DOWN, y.checked_sub(1).map(|y| maze.door(x, y))),
                    (DOWN, UP, (y + 1 < h).then(|| maze.door(x, y + 1))),
                ] {
                    if here & bit != 0 {
                        doors += 1;
                        if to.is_none_or(|there| there & back == 0) {
                            broken.push(format!("{index} {path} maze {n}: room {x},{y} door {bit}"));
                        }
                    }
                }
            }
        }
    }
    println!("{doors} doors, {} one-way\n  {}", broken.len(), broken.join("\n  "));
    assert!(doors > 500 && broken.len() * 50 < doors);
}

#[test]
fn slayer_matches_the_script() {
    let c = Character::load(&CONTENT, "character/swordman/swordman.chr").unwrap();
    assert_eq!((c.job.as_str(), c.width), ("swordman", [40.0, 10.0]));
    assert_eq!((c.growth_names.len(), c.growth.len()), (5, 5));
    assert_eq!(c.initial.get("hp max"), 180.0);
    assert_eq!(c.stats_at(11, 0).get("hp max"), 180.0 + 45.0 * 10.0);
    assert_eq!(c.growth[1].skills, [(27, 1), (33, 1), (37, 1), (172, 1)]);
    assert_eq!((c.attacks.len(), c.attack_motions.len(), c.weapon_hits.len()), (3, 3, 6));
    println!("{:?}", c.motions.keys());
    for (motion, path) in &c.motions {
        assert!(CONTENT.exists(path), "{motion}: {path}");
    }
}

#[test]
fn lorien_matches_the_script() {
    let dungeons = CONTENT.list("dungeon/dungeon.usa.lst").unwrap();
    let d = Dungeon::load(&CONTENT, &dungeons[&1]).unwrap();
    assert_eq!(d.name, "Lorien Forest");
    assert_eq!((d.min_level, d.mazes.len(), d.difficulty.len()), (1, 2, 13));
    assert_eq!((d.mazes[0].size, d.mazes[0].doors.len()), ([3, 2], 6));
    let m = Map::load(&CONTENT, "map/lorien/104.map").unwrap();
    assert_eq!((m.tiles.len(), m.monsters.len(), m.objects.len(), m.props.len()), (5, 5, 27, 13)); // one of the objects is special
    assert_eq!(m.monsters[0].pos, [526.0, 219.0, 0.0]);
    let monsters = CONTENT.list("monster/monster.usa.lst").unwrap();
    let goblin = Monster::load(&CONTENT, &monsters[&1]).unwrap();
    assert_eq!((goblin.name.as_str(), goblin.sight, goblin.warlike), ("Goblin", 300.0, 60.0));
    assert_eq!(goblin.stat("move speed", 3), Some(300.0));
    assert_eq!(goblin.attack_kinds.len(), 2);
    assert_eq!(goblin.attack_kinds[0][0], 20.0);
    let town = Town::load(&CONTENT, "town/elvengard.twn").unwrap();
    assert_eq!((town.name.as_str(), town.areas.len()), ("Elvenguard", 4));
}

#[test]
fn upper_slash_matches_the_script() {
    let s = Skill::load(&CONTENT, "skill/swordman/upperslash.skl").unwrap();
    assert!(s.active && !s.magical);
    assert_eq!((s.max_level, s.required_level, s.cost), (20, 1, 20));
    assert_eq!(s.dungeon.static_data, [100.0, -250.0, 100.0, -50.0]);
    assert_eq!((s.dungeon.levels.len(), &s.dungeon.levels[0][..]), (20, &[100.0, 350.0, 100.0][..]));
    assert_eq!(s.dungeon.cooldown_ms, [2000.0, 2000.0]);
}

#[test]
fn mods_override_and_extend() {
    let dir = std::env::temp_dir().join(format!("dfo-mod-test-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("character/custom")).unwrap();
    std::fs::write(dir.join("character/character.usa.lst"), "90 `Custom/Custom.chr`").unwrap();
    std::fs::write(dir.join("character/custom/custom.chr"), "[job] `[custom]` [initial value] [HP MAX] 5").unwrap();
    let content = Content::open(client(), vec![dir.clone()]).unwrap();
    let list = content.list("character/character.usa.lst").unwrap();
    assert_eq!(list[&0], "character/swordman/swordman.chr");
    let custom = Character::load(&content, &list[&90]).unwrap();
    assert_eq!((custom.job.as_str(), custom.initial.get("hp max")), ("custom", 5.0));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn every_equipment_file_reads() {
    let list = CONTENT.list("equipment/equipment.usa.lst").unwrap();
    let results: Vec<_> = list.par_iter().map(|(id, path)| (id, path, Equipment::load(&CONTENT, path))).collect();
    let missing = results.iter().filter(|(_, path, _)| !CONTENT.exists(path)).count();
    let bad: Vec<_> = results.iter().filter(|(_, path, r)| r.is_err() && CONTENT.exists(path)).collect();
    assert!(bad.is_empty(), "{:?}", &bad[..bad.len().min(5)]);
    let weapons: Vec<_> = results.iter().filter_map(|(id, p, r)| Some((id, p, r.as_ref().ok()?))).filter(|(.., e)| e.slot == "weapon").collect();
    let layered = weapons.iter().filter(|(.., e)| !e.layers.is_empty()).count();
    println!("{} items, {missing} listed but absent, {} weapons, {layered} with layers", list.len(), weapons.len());
    assert!(weapons.len() > 1000 && layered * 10 > weapons.len() * 9);
}

#[test]
fn swords_bring_the_attack_boxes() {
    let sword = Equipment::load(&CONTENT, "equipment/character/swordman/weapon/ssword/bantu_lefthand.equ").unwrap();
    assert_eq!((sword.slot.as_str(), sword.min_level, sword.durability), ("weapon", 10, 35));
    assert_eq!(sword.ranges["equipment physical attack"], (80.0, 80.0));
    assert_eq!(sword.layers.iter().map(|l| l.order).collect::<Vec<_>>(), [2600, 650]);
    let swing = sword.layers[0].attack_motions[0].as_ref().unwrap();
    assert_eq!(swing, "equipment/character/swordman/weapon/ssword/sswdc/attack1.ani");
    let ani = Ani::load(&CONTENT, swing).unwrap();
    let hits: Vec<usize> = (0..ani.frames.len()).filter(|&i| !ani.frames[i].attack_boxes.is_empty()).collect();
    assert_eq!(hits, [3]);
    let goblin = Equipment::load(&CONTENT, "equipment/monster/goblin/weapon01.equ").unwrap();
    assert_eq!(goblin.layers.len(), 1);
    assert!(CONTENT.exists(&goblin.layers[0].motions["waiting"]));
}

/// The files of guns have the pictures of both gunners.
#[test]
fn guns_show_only_what_is_for_their_class() {
    let gun = Equipment::load(&CONTENT, "equipment/character/gunner/weapon/revolver/rev_default.equ").unwrap();
    let dashes = |job: &str| gun.layers_for(job).map(|l| l.motions["dash"].rsplit('/').nth(1).unwrap().to_owned()).collect::<Vec<_>>();
    assert_eq!(dashes("gunner"), ["revc", "revb"]);
    assert_eq!(dashes("at gunner"), ["at_revc", "at_revb"]);
}

#[test]
fn guilds_and_faces_read() {
    let rules = GuildRules::load(&CONTENT).unwrap();
    assert_eq!((rules.price, rules.letter, rules.highest()), (300_000, 50_000, 10));
    assert_eq!((rules.next(1), rules.next(9), rules.next(10)), (Some((1350, 300_000)), Some((313_498, 3_900_000)), None));
    assert_eq!([1, 30, 31, 70].map(|level| rules.brings(level)), [2, 2, 1, 1]);
    let [stats, exp] = &rules.skills[..] else { panic!("{:?}", rules.skills) };
    assert_eq!((stats.name.as_str(), exp.name.as_str()), ("Stat Boost", "Experience Boost"));
    assert_eq!((stats.worth(1), stats.worth(5), exp.worth(5)), (&[4.0; 4][..], &[30.0; 4][..], &[5.0][..]));
    // A point for each level is just enough for both.
    let needs: Vec<u32> = (1..=5).flat_map(|level| [exp.required(level), stats.required(level)]).collect();
    assert_eq!(needs, (1..=10).collect::<Vec<_>>());

    let faces = Emoticon::all(&CONTENT).unwrap();
    assert_eq!(faces.len(), 25);
    for face in &faces {
        Ani::load(&CONTENT, &face.ani).unwrap_or_else(|e| panic!("{face:?}: {e:#}"));
    }
    let lessons = Lessons::load(&CONTENT).unwrap();
    for (n, step) in &lessons.steps {
        println!("{n} {} low={} {:?}", step.title, step.low, step.lines(5).first());
        assert!(!step.title.is_empty() && !step.lines(0).is_empty() && matches!(step.words.len(), 1 | 6), "{n}: {step:?}");
    }
    println!("{:?}\n{:?}", lessons.loading, lessons.tips.len());
    assert!(lessons.steps.len() >= 36 && lessons.book.len() == 22 && lessons.tips.len() >= 20 && lessons.loading.len() == 12);
    assert_eq!((lessons.rate, lessons.most_level, lessons.ms), (5, 10, 5000.0));

    let manners = Manners::load(&CONTENT).unwrap();
    assert!(["Winner", "Magma", "Seria2"].iter().all(|n| manners.allows(n)));
    assert!(!["GM", "g_m", "Ne-xon", "iamnexon"].iter().any(|n| manners.allows(n)));
    assert_eq!(manners.clean("Well, Damn that Goblin"), "Well, #$%^& that Goblin");

    // One for each awakening skill there is.
    let all = CutIn::all(&CONTENT).unwrap();
    println!("{} cut-ins", all.len());
    assert!(all.len() >= 20 && !all.contains_key(&(0, 73)));
    for (skill, one) in &all {
        Ani::load(&CONTENT, &one.ani).unwrap_or_else(|e| panic!("{skill:?}: {e:#}"));
        assert!(one.turns && one.at(500.0) == Some([-5.0, 480.0]), "{skill:?}");
    }
    let shown = |text: &str| Emoticon::in_text(&faces, text).map(|e| e.ani.trim_start_matches("common/emoticon/"));
    assert_eq!(shown("well /LOL that was"), Some("lol.ani"));
    assert_eq!([shown("/bye"), shown("/puke"), shown("/..."), shown("bye")], [Some("bye.ani"), Some("overeat.ani"), Some("think.ani"), None]);
}

#[test]
fn stat_tables_read() {
    let t = Tables::load(&CONTENT).unwrap();
    let goblin = t.monster(1);
    assert_eq!((goblin.hp, goblin.strength, goblin.physical_defense), (50.0, 30.0, 150.0));
    assert_eq!(t.difficulty[3].rate_hp, 2.5);
    assert_eq!((t.level_for(0), t.level_for(999), t.level_for(1000), t.level_for(2653)), (1, 1, 2, 3));
    println!("{} monster levels, {} player levels", t.monsters.len(), t.exp.len());
}

#[test]
fn every_dungeon_cell_has_a_room() {
    let index = MapIndex::load(&CONTENT).unwrap();
    let (mut cells, mut missing) = (0, std::collections::BTreeMap::<_, Vec<_>>::new());
    for (id, path) in CONTENT.list("dungeon/dungeon.usa.lst").unwrap() {
        let dungeon = Dungeon::load(&CONTENT, &path).unwrap();
        for maze in &dungeon.mazes {
            for (y, x) in (0..maze.size[1]).flat_map(|y| (0..maze.size[0]).map(move |x| (y, x))) {
                let doors = maze.door(x, y);
                if doors != 0 {
                    cells += 1;
                    if index.rooms(id, doors, maze.bosses.contains(&[x, y])).is_empty() {
                        missing.entry((id, dungeon.name.clone())).or_default().push((x, y, doors));
                    }
                }
            }
        }
    }
    let count: usize = missing.values().map(Vec::len).sum();
    println!("{cells} cells, {count} without a map");
    missing.iter().for_each(|(dungeon, cells)| println!("  {dungeon:?} {cells:?}"));
    assert_eq!(index.rooms(1, LEFT | DOWN, false), ["map/lorien/9.map"]);
    assert!(count * 20 < cells);
}

#[test]
fn world_maps_have_their_pictures() {
    let packs = dfo_formats::Packs::sprites(client()).unwrap();
    let dungeons = CONTENT.list("dungeon/dungeon.usa.lst").unwrap();
    let mut signs = 0;
    for path in CONTENT.list("worldmap/worldmap.usa.lst").unwrap().values().filter(|p| CONTENT.exists(p)) {
        let map = WorldMap::load(&CONTENT, path).unwrap();
        let (image, _) = map.image.unwrap();
        assert!(packs.contains(&image), "{path}: {image}");
        for path in map.dungeons.iter().filter_map(|(d, _)| dungeons.get(d)).filter(|p| CONTENT.exists(p)) {
            let d = Dungeon::load(&CONTENT, path).unwrap();
            let (sign, _) = d.sign.unwrap_or_else(|| panic!("{path} has no sign"));
            assert!(packs.contains(&sign), "{path}: {sign}");
            signs += 1;
        }
        println!("{}: {} dungeons", map.name, map.dungeons.len());
    }
    assert!(signs > 40, "{signs}");
}

#[test]
fn people_objects_and_sounds_resolve() {
    let npcs = CONTENT.list("npc/npc.usa.lst").unwrap();
    let mut drawn = 0;
    let (mut dialogs, mut speakers) = (0, 0);
    for (index, path) in npcs.iter().filter(|(_, p)| CONTENT.exists(p)) {
        let npc = Npc::load(&CONTENT, *index, path).unwrap_or_else(|e| panic!("{path}: {e:#}"));
        for dialog in &npc.dialogs {
            dialogs += 1;
            speakers += usize::from(dialog.lines.iter().any(|(who, _)| *who != Speaker::Npc(*index)));
            assert!(!dialog.lines.is_empty() && dialog.lines.iter().all(|(_, l)| !l.contains("npc:")), "{path}: {dialog:?}");
        }
        drawn += usize::from(npc.ani.is_some_and(|a| CONTENT.exists(&a)));
    }
    let linus = Npc::load(&CONTENT, 1, &npcs[&1]).unwrap();
    println!("{dialogs} conversations, {speakers} among several");
    assert!(dialogs > 150 && linus.greeting.len() > 10);
    println!("{} people, {drawn} drawn; {} {:?} {:?}", npcs.len(), linus.name, linus.roles, linus.speeches.first());
    assert!(drawn * 10 > npcs.len() * 8 && linus.roles.contains(&("item shop".into(), 2)));

    let objects = CONTENT.list("passiveobject/passiveobject.usa.lst").unwrap();
    let mut failed = Vec::new();
    for path in objects.values().filter(|p| CONTENT.exists(p)) {
        failed.extend(Object::load(&CONTENT, path).err().map(|e| format!("{path}: {e:#}")));
    }
    let gate = Object::load(&CONTENT, &objects[&361]).unwrap();
    println!("{} objects; {} failed {:?}", objects.len(), failed.len(), failed.first());
    assert!(failed.is_empty() && gate.files.len() == 7 && gate.numbers.len() == 14);

    let sounds = AudioTags::load(client()).unwrap();
    let packs = dfo_formats::Packs::sounds(client()).unwrap();
    for tag in ["R_SM_GUE", "UPPER_SLASH_01", "R_MINERALSWDA", "R_SLESSSWDA_HIT"] {
        let (file, music) = sounds.file(tag, 0.5).unwrap_or_else(|| panic!("no sound {tag}"));
        assert!(!music && packs.contains(file), "{tag}: {file}");
    }
    let (file, music) = sounds.file("M_FOREST_TOWN", 0.5).unwrap();
    assert!(music && client().join(file).is_file(), "{file}");
}

/// Read every file with this ending; how often each thing the reader did not know came up.
fn unknown_in(ext: &str, read: impl Fn(&str) -> anyhow::Result<Vec<String>> + Sync) -> BTreeMap<String, usize> {
    let unknown = Mutex::new(BTreeMap::<String, usize>::new());
    check(ext, |p| {
        for tag in read(p)? {
            *unknown.lock().unwrap().entry(tag).or_default() += 1;
        }
        Ok(())
    });
    let unknown = unknown.into_inner().unwrap();
    println!("  unknown: {unknown:?}");
    unknown
}

#[test]
fn every_behaviour_script_is_understood() {
    let acts = unknown_in(".act", |f| Ok(Action::load(&CONTENT, f)?.unknown));
    let particles = unknown_in(".ptl", |f| Ok(Particle::load(&CONTENT, f)?.unknown));
    let trees = unknown_in(".ai", |f| Ok(Tree::load(&CONTENT, f)?.unknown));
    assert!(acts.values().sum::<usize>() < 40);
    // Eight left-over copies have their tags in Korean, which the original cannot read either.
    assert!(particles.keys().filter(|t| t.is_ascii()).count() < 2);
    // What is left belongs to computer-controlled players.
    assert!(trees.len() < 60);
}

#[test]
fn monsters_and_objects_carry_their_scripts() {
    let monsters = CONTENT.list("monster/monster.usa.lst").unwrap();
    let (mut scripted, mut thinking) = (0, 0);
    for file in monsters.values().filter(|f| CONTENT.exists(f)) {
        let m = Monster::load(&CONTENT, file).unwrap_or_else(|e| panic!("{file}: {e:#}"));
        scripted += usize::from(m.attack_actions.iter().any(Option::is_some));
        thinking += usize::from(!m.minds.is_empty());
        for files in &m.minds {
            files.load(&CONTENT).unwrap_or_else(|e| panic!("{file}: {e:#}"));
        }
    }
    println!("{scripted} monsters attack by script, {thinking} think by script");
    assert!(scripted > 190 && thinking > 200);

    let objects = CONTENT.list("passiveobject/passiveobject.usa.lst").unwrap();
    let files: Vec<_> = objects.values().filter(|f| CONTENT.exists(f)).collect();
    let all: Vec<_> = files.iter().map(|f| Object::load(&CONTENT, f).unwrap_or_else(|e| panic!("{f}: {e:#}"))).collect();
    let with = |test: fn(&Object) -> bool| all.iter().filter(|o| test(o)).count();
    let (acting, homing, ending) = (with(|o| o.action.is_some()), with(|o| o.homing.is_some()), with(|o| !o.ends.is_empty()));
    println!("{} objects: {acting} scripted, {homing} homing, {ending} with an end", all.len());
    assert!(acting > 300 && homing > 20 && ending > 80);

    let mohini = monsters.values().find(|f| f.ends_with("mohini.mob")).unwrap();
    let mohini = Monster::load(&CONTENT, mohini).unwrap();
    assert_eq!((mohini.cooldowns[0], mohini.keep_distance, mohini.lie_frames), (3000.0, 200.0, Some([1, 2, 3, 3, 4])));
    let minds = mohini.minds[0].load(&CONTENT).unwrap();
    assert!(matches!(minds.action.nodes[0], Node::Ask { ask: Ask::Inside([90.0, 90.0, 40.0, 40.0]), .. }));
}

/// What an Enchanter works with is in the original's list of all countries only, and ours takes it from there.
#[test]
fn lists_of_ours_can_take_from_others() {
    let content = Content::open(client(), vec![concat!(env!("CARGO_MANIFEST_DIR"), "/../../content").into()]).unwrap();
    let path = "stackable/stackable.usa.lst";
    let (before, now) = (CONTENT.list(path).unwrap(), content.list(path).unwrap());
    let all = content.list("stackable/stackable.lst").unwrap();
    let taken: Vec<i32> = now.keys().filter(|i| !before.contains_key(i)).copied().collect();
    let wanted: Vec<i32> = [3227].into_iter().chain(3600..=3637).chain(5800..=5837).collect();
    assert_eq!(taken, wanted);
    assert!(taken.iter().all(|i| now[i] == all[i] && content.exists(&now[i])));
    assert!(before.iter().all(|(i, file)| &now[i] == file));
}

#[test]
fn usable_items_shops_and_prices() {
    check(".stk", |p| Stackable::load(&CONTENT, 0, p));
    check(".shp", |p| Shop::load(&CONTENT, p));
    let list = CONTENT.list("stackable/stackable.usa.lst").unwrap();
    let item = |index: i32| Stackable::load(&CONTENT, index, &list[&index]).unwrap();

    let haste = item(1006);
    let changes = vec![("move speed".to_owned(), false, 150.0), ("attack speed".to_owned(), false, 150.0)];
    assert_eq!(haste.effects, [(Effect::Change { changes, ms: 20000.0, most: 1 }, false)]);
    assert_eq!((haste.price, haste.value, haste.cooldown_ms, haste.cooldown_group), (2000, 200, 10000.0, 10));
    let stone = item(6003);
    assert!(matches!(&stone.effects[..], [(Effect::Throw { object: 50606, motion: 1, .. }, false)]), "{:?}", stone.effects);
    let cure = item(1005);
    assert_eq!(cure.effects, [(Effect::Cure { status: Some("freeze".into()), level: 55 }, false)]);

    let equipment = CONTENT.list("equipment/equipment.usa.lst").unwrap();
    let mut missing = Vec::new();
    for (index, path) in Shop::list(&CONTENT).unwrap() {
        let Ok(shop) = Shop::load(&CONTENT, &path) else { continue };
        let sold: Vec<i32> = shop.shelf.iter().flatten().copied().collect();
        missing.extend(sold.iter().filter(|i| !equipment.contains_key(i) && !list.contains_key(i)).map(|i| (index, *i)));
        println!("shop {index}: {} of npc {}, {} places, {} things", shop.kind, shop.npc, shop.shelf.len(), sold.len());
    }
    println!("not in any list: {missing:?}");

    let prices = Prices::load(&CONTENT).unwrap();
    assert_eq!((prices.sells_for(400, false), prices.sells_for(400, true)), (80, 60));
    assert_eq!((prices.wear, prices.skill_wear), ([8.0, 20.0, 7.0], 0.6));
    assert_eq!(prices.gold_limit(1), 100_000);
    assert_eq!(prices.repair(5, 1000, 20, 20, 0), 100);
}

#[test]
fn quests_and_the_story() {
    let list = quest_list(&CONTENT).unwrap();
    let load = |(n, f): (&i32, &String)| (*n, Quest::load(&CONTENT, f).unwrap_or_else(|e| panic!("quest {n} {f}: {e:#}")));
    let quests: BTreeMap<i32, Quest> = list.iter().map(load).collect();
    assert_eq!(quests.len(), 1407);

    let lst = |p: &str| CONTENT.list(p).unwrap();
    let (npcs, maps, dungeons) = (lst("npc/npc.usa.lst"), lst("map/map.usa.lst"), lst("dungeon/dungeon.usa.lst"));
    let (monsters, characters) = (lst("monster/monster.lst"), lst("aicharacter/aicharacter.lst"));
    let goods = GoodsList::load(&CONTENT).unwrap();
    let mut wrong = Vec::new();
    for (n, q) in &quests {
        let mut items: Vec<i32> = q.gives.iter().chain(&q.choices).map(|(i, _)| *i).collect();
        items.extend(q.finds.iter().map(|f| f.item));
        if let Reward::Items(paid) = &q.reward {
            items.extend(paid.iter().map(|(i, _)| *i));
        }
        let mut prey: Vec<Target> = q.finds.iter().filter_map(|f| f.who).collect();
        let mut at: Vec<i32> = q.finds.iter().filter_map(|f| f.dungeon).collect();
        let mut rooms: Vec<i32> = q.apparition.iter().map(|a| a.map).collect();
        match &q.goal {
            Goal::Bring(things) => items.extend(things.iter().map(|(i, _)| *i)),
            Goal::Clear { dungeon, .. } => at.extend(*dungeon),
            Goal::Hunt(all) => {
                prey.extend(all.iter().map(|p| p.who));
                at.extend(all.iter().filter_map(|p| p.dungeon));
            }
            Goal::Room { map, rescue } => {
                rooms.push(*map);
                prey.extend(rescue.iter().map(|c| Target::Character(*c)));
            }
            Goal::Meet(npc) if !npcs.contains_key(npc) => wrong.push(format!("{n} meets npc {npc}")),
            _ => {}
        }
        wrong.extend(items.iter().filter(|i| **i != 0 && goods.read(&CONTENT, **i).is_err()).map(|i| format!("{n} item {i}")));
        wrong.extend(at.iter().filter(|d| !dungeons.contains_key(d)).map(|d| format!("{n} dungeon {d}")));
        wrong.extend(rooms.iter().filter(|m| !maps.contains_key(m)).map(|m| format!("{n} room {m}")));
        wrong.extend([q.giver, q.taker].iter().filter(|i| !npcs.contains_key(i)).map(|i| format!("{n} npc {i}")));
        wrong.extend(prey.iter().filter_map(|who| match who {
            Target::Monster(i) if !monsters.contains_key(i) => Some(format!("{n} monster {i}")),
            Target::Character(i) if !characters.contains_key(i) => Some(format!("{n} character {i}")),
            _ => None,
        }));
        if !q.withdrawn && (q.name.is_empty() || q.offer.is_empty() || q.task.is_empty() || q.thanks.is_empty()) {
            wrong.push(format!("{n} has no text"));
        }
    }
    println!("{} things wrong: {wrong:?}", wrong.len());
    let offered = quests.values().filter(|q| !q.withdrawn && !q.event);
    println!("{} quests offered, {} for creatures", offered.clone().count(), offered.filter(|q| q.creature.is_some()).count());

    // What is said on the way, and letters.
    let told: Vec<(&i32, &Said)> = quests.iter().flat_map(|(n, q)| q.said.iter().map(move |s| (n, s))).collect();
    assert_eq!((told.len(), told.iter().filter(|(_, s)| s.won).count()), (21, 3));
    let unknown: Vec<_> = told.iter().filter(|(_, s)| !maps.contains_key(&s.map)).map(|(n, _)| **n).collect();
    assert!(unknown.is_empty() || unknown == [4358], "{unknown:?}");
    let bwanga = &quests[&4007];
    assert_eq!((bwanga.said[0].map, bwanga.said[0].difficulty), (16019, 2));
    assert_eq!(bwanga.said[0].lines[0].0, Speaker::Monster(61806));
    let back = dfo_data::who_says(&bwanga.thanks, Speaker::Npc(bwanga.taker));
    assert_eq!(back.iter().map(|(who, _)| *who).collect::<Vec<_>>(), [Speaker::Npc(40), Speaker::Monster(61806)]);
    let letters: Vec<(i32, bool)> = quests.iter().filter_map(|(n, q)| Some((*n, q.letter.as_ref()?.after))).collect();
    assert_eq!(letters, [(3127, false), (3128, false), (3129, false), (3912, true), (3917, true), (4106, true)]);
    assert_eq!(quests[&3912].letter.as_ref().unwrap().items, [(4326, 1)]);
    assert!(quests[&1007].suits("gunner", 0, 2) && quests[&1007].suits("at gunner", 0, 2) && !quests[&1007].suits("mage", 0, 2));
    assert_eq!((quests[&4601].missing, quests[&3710].labels.len()), (Some(10), 1));
    // Nobody's words are left with their mark in them.
    for (n, q) in &quests {
        for words in [&q.offer, &q.thanks] {
            let lines = dfo_data::who_says(words, Speaker::You);
            assert!(lines.iter().all(|(_, l)| !l.contains("::")), "{n}: {lines:?}");
        }
    }

    let q = &quests[&7];
    assert_eq!((&q.after, q.giver, q.levels.0), (&vec![vec![6], vec![114]], 2, 12));
    assert_eq!(q.goal, Goal::Bring(vec![(3079, 1)]));
    let found = Find { who: Some(Target::Monster(22)), dungeon: Some(8), difficulty: Some(1), item: 3079, count: 1, chance: 100, most: Some(1) };
    assert_eq!(q.finds[0], found);
    assert_eq!(quests[&137].instead, Some((vec![4502], true, vec![(0, 100)])));
    assert_eq!(quests[&289].after, [[7, 288]]);

    // Letter W pays 375 percent, this quest half as much again in gold, and seven levels above it 60 percent of all.
    let rules = QuestRules::load(&CONTENT).unwrap();
    assert_eq!((rules.exp(q, 12), rules.gold(q, 12), rules.exp(q, 19)), (19470, 3150, 11682));

    let story = Episode::list(&CONTENT).unwrap();
    println!("{:?}", story.iter().map(|e| format!("{}-{} {} {}", e.number, e.part, e.name, e.quests.len())).collect::<Vec<_>>());
    assert_eq!((story[0].number, &story[0].quests), (1, &vec![101, 102, 103, 4301]));
}

#[test]
fn fighters_of_the_computer_read() {
    let list = fighter_list(&CONTENT).unwrap();
    let (mut unknown, mut empty) = (BTreeMap::<String, usize>::new(), Vec::new());
    for (index, file) in &list {
        let f = Fighter::load(&CONTENT, file).unwrap_or_else(|e| panic!("{index} {file}: {e:#}"));
        assert!(!f.name.is_empty() && f.level > 0 && !f.keys.is_empty(), "{index} {file}");
        for difficulty in 0..4 {
            let minds = f.minds(&CONTENT, difficulty).unwrap();
            for what in unanswered(&minds) {
                *unknown.entry(what).or_default() += 1;
            }
            if minds.action.nodes.is_empty() {
                empty.push((*index, difficulty));
            }
        }
        empty.extend(f.keys.iter().filter(|k| k.steps.is_empty()).map(|_| (*index, 9)));
    }
    println!("{} fighters; not understood: {unknown:#?}; nothing in: {empty:?}", list.len());
    assert!(list.len() > 100);

    // GSD, who helps in some dungeons.
    let gsd = Fighter::load(&CONTENT, list.values().find(|f| f.ends_with("/gsd.aic")).unwrap()).unwrap();
    assert_eq!((gsd.job, gsd.grow_type, gsd.level), (0, 4, 84));
    let guard = &gsd.keys[gsd.keys_named("auto_guard").unwrap()];
    assert!(matches!(guard.steps[1], KeyStep::Press { key: Key::Direct(3), until: Until::Time(_), .. }), "{guard:?}");

    let maps = CONTENT.list("map/map.usa.lst").unwrap();
    let maps: Vec<Map> = maps.values().filter_map(|p| Map::load(&CONTENT, p).ok()).collect();
    let all: Vec<&MapFighter> = maps.iter().flat_map(|m| &m.fighters).collect();
    println!("{} stand in maps, {} as friends, {} as bosses", all.len(), all.iter().filter(|f| f.friend).count(),
        all.iter().filter(|f| f.boss).count());
    let strangers: Vec<i32> = all.iter().map(|f| f.index).filter(|i| !list.contains_key(i)).collect();
    println!("not in the list: {strangers:?}");
    assert!(all.len() > 60);
}
