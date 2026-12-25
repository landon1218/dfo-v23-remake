//! Becoming an Enchanter, buying scrolls and putting monster cards into gear.

mod bot;

use bot::*;
use dfo_data::{Content, Map, Shop, Town};
use dfo_protocol::*;
use dfo_sim::Control;
use std::sync::Arc;

const SHARAN: i32 = 12;
/// Her shelves.
const SHOP: i32 = 16;
const SWORD: i32 = 27900;
/// Beads of fire on a weapon, and strength on a coat.
const VINOSHU: (i32, i32) = (5804, 3604);
const HUNTER: (i32, i32) = (5825, 3625);
const COAT: i32 = 10051;
const NEEDS: [(i32, u32); 5] = [(3227, 200), (3166, 900), (3174, 90), (3167, 20), (3168, 100)];
const EYE: i32 = 3216;

fn place_of(bot: &Bot, index: i32) -> u16 {
    bot.sheet.bag.iter().find(|(_, i)| i.index == index).unwrap_or_else(|| panic!("no {index}")).0
}

#[test]
fn an_enchanter_puts_cards_into_gear() {
    if !client().join("Script.pvf").exists() {
        return eprintln!("skipped: no original client");
    }
    let content = Arc::new(Content::open(client(), vec![root().join("content")]).unwrap());
    let mut home = None;
    for (town, path) in content.list("town/town.usa.lst").unwrap() {
        let Ok(place) = Town::load(&content, &path) else { continue };
        for area in place.areas {
            if Map::load(&content, &area.map).is_ok_and(|m| m.npcs.iter().any(|(npc, ..)| *npc == SHARAN)) {
                home = home.or(Some((town, area.index)));
            }
        }
    }
    let (town, area) = home.expect("Sharan stands somewhere");
    let needs: String = NEEDS.iter().map(|(i, n)| format!("[{i},{n}],")).collect();
    let save = format!(
        r#"{{"name":"Mia","job":3,"grow_type":1,"exp":300000000,"town":{town},"area":{area},"gold":50000000,
        "nx_seeded":true,"quests":{{"2702":[0]}},"quests_done":[2701],"worn":{{}},
        "bag":[{needs}[{EYE},20],[{SWORD},1],[{COAT},1],[{},60],[{},40],[3619,2]]}}"#,
        VINOSHU.1, HUNTER.1
    );
    let mut bot = Bot::over(Wire::near(content.clone(), &save, 3), content.clone());
    bot.enter_the_game();
    let nothing = |_: &Bot| Control::default();
    let count = |b: &Bot, index: i32| b.carries(index);
    let shelf = Shop::load(&content, &Shop::list(&content).unwrap()[&SHOP]).unwrap().shelf;
    let buy = |item: i32, count: u32| {
        let shelf = shelf.iter().position(|i| *i == Some(item)).expect("she sells it") as u16;
        ToServer::Buy { shop: SHOP, shelf, count }
    };

    // Sharan sells scrolls to anyone, but only a specialist can use them.
    bot.send(buy(5819, 1));
    bot.until("buy the first scroll", 5, |b| count(b, 5819) == 1, nothing);
    bot.send(buy(HUNTER.0, 40));
    bot.until("buy more", 5, |b| count(b, HUNTER.0) == 40, nothing);
    let on = |b: &Bot, item: i32| place_of(b, item);
    let paint = |b: &Bot, scroll: i32, item: i32| ToServer::Enchant { scroll: on(b, scroll), on: on(b, item) };
    let no = bot.told_no(paint(&bot, HUNTER.0, COAT));
    assert!(no.contains("Specialist"), "{no}");
    bot.send(ToServer::FinishQuest { quest: 2702, choice: 255 });
    bot.until("become one", 5, |b| b.sheet.craft == (1, 0), nothing);
    assert_eq!((count(&bot, 5819), count(&bot, 3619)), (0, 1), "Sharan keeps what she asked for");

    // A coat is no weapon, and rare cards need more practice.
    let no = bot.told_no(paint(&bot, HUNTER.0, SWORD));
    assert!(no.contains("kind of equipment"), "{no}");
    bot.send(buy(VINOSHU.0, 1));
    bot.until("buy a rare one", 5, |b| count(b, VINOSHU.0) == 1, nothing);
    let no = bot.told_no(paint(&bot, VINOSHU.0, SWORD));
    assert!(no.contains("Level 2"), "{no}");

    // It takes its materials every time, and works more often than not on a coat for beginners.
    let coat = |b: &Bot| b.sheet.bag.iter().find(|(_, i)| i.index == COAT).unwrap().1;
    let solvent = count(&bot, 3227);
    let mut tries = 0;
    while coat(&bot).card == 0 {
        tries += 1;
        bot.send(paint(&bot, HUNTER.0, COAT));
        bot.until("try", 5, |b| b.forged.len() == tries, nothing);
        bot.until("see it", 5, |b| count(b, 3227) == solvent - tries as u32, nothing);
        let how = bot.forged[tries - 1].how;
        assert_eq!(how == Forging::Enchanted, coat(&bot).card == HUNTER.1, "{how:?}");
    }
    println!("it worked after {tries}: {:?}", bot.sheet.craft);
    assert_eq!((count(&bot, HUNTER.0), count(&bot, HUNTER.1)), (40 - tries as u32, 40 - tries as u32));
    assert!(bot.sheet.craft.1 > 0, "one learns from it");
    let no = bot.told_no(paint(&bot, HUNTER.0, COAT));
    assert!(no.contains("already"), "{no}");

    // It is felt once it is worn.
    let before = bot.sheet.stats.strength;
    bot.send(ToServer::Equip { place: place_of(&bot, COAT) });
    bot.until("wear it", 5, |b| b.sheet.worn.iter().any(|(_, i)| i.card == HUNTER.1), nothing);
    println!("{before} -> {}", bot.sheet.stats.strength);
    assert!(bot.sheet.stats.strength >= before + 2.0);
}
