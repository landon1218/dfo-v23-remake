//! A bot plays the game over a real connection: new account, town, dungeon, boss, and back.

mod bot;

use bot::*;
use dfo_data::Content;
use dfo_protocol::*;
use dfo_sim::{Control, Press, State};
use std::time::{Duration, Instant};

#[test]
fn a_new_player_clears_lorien_and_is_remembered() {
    let (server, database) = server("play");
    let mut bot = Bot::new(&server);
    bot.send(ToServer::Login { name: "robot".into(), password: "hunter22".into() });
    bot.hear();
    assert_eq!(bot.refused, ["Wrong account name or password."]);
    bot.refused.clear();
    bot.send(ToServer::Register { name: "robot".into(), password: "hunter22".into() });
    bot.enter_the_game();
    assert_eq!(bot.place.as_ref().unwrap().kind, PlaceKind::Town { town: 1, area: 0 });
    assert_eq!((bot.sheet.level, bot.sheet.hp_max, bot.sheet.worn.len()), (1, 180.0, 1));

    bot.walk_to_the_dungeon_gate();
    println!("gate: {:?}", bot.gate);
    let lorien = bot.gate.iter().find(|d| d.index == 1).unwrap();
    assert_eq!(lorien.difficulty, Some(0));
    bot.send(ToServer::EnterDungeon { dungeon: 1, difficulty: 1, hell: false });
    bot.send(ToServer::EnterDungeon { dungeon: 1, difficulty: 0, hell: false });
    bot.until("enter Lorien", 10, |b| matches!(b.place.as_ref().unwrap().kind, PlaceKind::Dungeon { .. }), |_| {
        Control::default()
    });
    assert!(bot.refused.iter().any(|r| r.contains("difficulty before")), "{:?}", bot.refused);

    let began = Instant::now();
    bot.clear_the_dungeon();
    println!(
        "cleared in {:.0} s through {:?}; {} hits given, {} taken; {:?}",
        began.elapsed().as_secs_f32(),
        bot.rooms,
        bot.dealt,
        bot.hurt,
        bot.sheet
    );
    assert!(bot.dealt > 20 && bot.sheet.exp > 300, "{:?}", bot.sheet);

    // The score is the one last heard of, or better by a combo that was still going.
    let nothing = |_: &Bot| Control::default();
    let ending = bot.cleared.clone().unwrap();
    println!("{ending:?}");
    let heard = bot.score.unwrap();
    assert_eq!(heard.loss > 0.0, bot.hurt > 0, "{heard:?}");
    assert_eq!((ending.score.technique, ending.score.loss), (heard.technique, heard.loss));
    assert!(ending.score.total > 0.0 && ending.score.style >= heard.style, "{ending:?}");
    let price = ending.card_price;
    assert!(ending.records[2] && ending.exp > 0 && price == 100, "{ending:?}");
    bot.until("be paid for it", 5, |b| b.sheet.exp >= ending.exp, nothing);

    // One free card; a gold one only for those who can pay; no second one of either.
    let gold = bot.sheet.gold;
    bot.send(ToServer::PickCard { paid: false, place: 2 });
    bot.send(ToServer::PickCard { paid: false, place: 1 });
    bot.send(ToServer::PickCard { paid: true, place: 0 });
    bot.refused.clear();
    let answered = |b: &Bot| b.cards.len() + b.refused.len() == 3;
    bot.until("turn the cards over", 5, answered, nothing);
    println!("{:?} {:?}", bot.cards, bot.refused);
    let free = bot.cards[&(false, 2)];
    let paid = bot.cards.contains_key(&(true, 0));
    assert_eq!(paid, gold + free.gold >= price);
    bot.until("have the prize", 5, |b| b.sheet.gold == gold + free.gold - if paid { price } else { 0 }, nothing);
    assert!(free.gold > 0 && free.item.is_none_or(|(item, _)| bot.sheet.bag.iter().any(|(_, b)| b.index == item)));

    // Into the same dungeon again, then out.
    bot.send(ToServer::GoOn { again: true });
    let cell = |b: &Bot| match b.place.as_ref().unwrap().kind {
        PlaceKind::Dungeon { cell, boss, .. } => Some((cell, boss)),
        _ => None,
    };
    bot.until("start over", 10, |b| cell(b).is_some_and(|(cell, boss)| cell != boss), nothing);
    bot.refused.clear();
    bot.send(ToServer::GoOn { again: true });
    bot.until("be told to finish first", 5, |b| !b.refused.is_empty(), nothing);
    assert!(bot.refused[0].contains("Finish"), "{:?}", bot.refused);
    bot.send(ToServer::LeaveDungeon);
    bot.until("return to town", 10, |b| matches!(b.place.as_ref().unwrap().kind, PlaceKind::Town { .. }), |_| {
        Control::default()
    });
    assert_eq!(bot.place.as_ref().unwrap().kind, PlaceKind::Town { town: 1, area: 2 });
    let before = bot.sheet.clone();

    // A second player sees the first and hears them; then the first logs in again and nothing is lost.
    let mut other = Bot::new(&server);
    other.send(ToServer::Register { name: "other".into(), password: "hunter22".into() });
    while !matches!(other.hear(), ToClient::Characters(_)) {}
    other.send(ToServer::CreateCharacter { name: "bot".into(), job: 1 });
    other.hear();
    assert_eq!(other.refused, ["That character name is taken."]);
    other.send(ToServer::CreateCharacter { name: "Friend".into(), job: 1 });
    other.hear();
    let id = other.characters[0].id;
    other.send(ToServer::Play { id });
    other.until("appear", 20, |b| b.me().is_some(), |_| Control::default());
    let mut again = Bot::new(&server);
    again.send(ToServer::Login { name: "Robot".into(), password: "hunter22".into() });
    again.enter_the_game();
    assert_eq!(again.place.as_ref().unwrap().kind, PlaceKind::Town { town: 1, area: 2 });
    assert_eq!((again.sheet.exp, again.sheet.gold, &again.sheet.bag), (before.exp, before.gold, &before.bag));
    again.until("walk back to Elvengard", 30, |b| b.place.as_ref().unwrap().map.ends_with("elvengard/elvengard.map"), |b| {
        b.toward(5.0, 250.0, [2.0, 8.0])
    });
    again.until("see the friend", 5, |b| b.known.values().any(|c| c.name == "Friend"), |_| Control::default());
    other.send(ToServer::Say { text: " hello\u{7} ".into() });
    again.until("hear the friend", 5, |b| !b.said.is_empty(), |_| Control::default());
    assert_eq!(again.said, ["Friend: hello"]);

    server.stop();
    let saved = dfo_server::db::Db::open(&database).unwrap();
    let account = saved.login("robot", "hunter22").unwrap();
    let save = &saved.characters(account).unwrap()[0].1;
    assert_eq!((save.exp, save.cleared.get(&1)), (before.exp, Some(&0)));
}

#[test]
fn gear_death_revival_and_leaving_work() {
    let (server, _database) = server("actions");
    let mut bot = Bot::new(&server);
    bot.send(ToServer::Register { name: "robot".into(), password: "hunter22".into() });
    bot.enter_the_game();
    let nothing = |_: &Bot| Control::default();
    let you = bot.place.as_ref().unwrap().you;
    let worn = |b: &Bot| match &b.known[&you].look {
        Look::Player { worn, .. } => worn.clone(),
        other => panic!("{other:?}"),
    };

    // Take the weapon off and put it on again; everyone nearby is told.
    let (slot, weapon) = bot.sheet.worn[0].clone();
    let hp = bot.sheet.hp_max;
    bot.send(ToServer::Unequip { slot: slot.clone() });
    bot.until("take the weapon off", 5, |b| b.sheet.worn.is_empty() && worn(b).is_empty(), nothing);
    assert_eq!(bot.sheet.bag, [(9, weapon)]);
    bot.send(ToServer::Unequip { slot: slot.clone() });
    bot.send(ToServer::Equip { place: 7 });
    bot.send(ToServer::LearnSkill { skill: 46 });
    bot.until("be refused three times", 5, |b| b.refused.len() == 3, nothing);
    println!("{:?}", bot.refused);
    bot.send(ToServer::Equip { place: 9 });
    let on = |b: &Bot| b.sheet.worn == [(slot.clone(), weapon)] && worn(b) == [weapon.index];
    bot.until("put the weapon on", 5, on, nothing);
    assert!(bot.sheet.bag.is_empty() && bot.sheet.hp_max == hp);

    // Stand among the goblins until they win, then get up again.
    bot.walk_to_the_dungeon_gate();
    bot.send(ToServer::EnterDungeon { dungeon: 1, difficulty: 0, hell: false });
    let inside = |b: &Bot| matches!(b.place.as_ref().unwrap().kind, PlaceKind::Dungeon { .. });
    bot.until("enter Lorien", 10, inside, nothing);
    let enter = Instant::now();
    while bot.me().is_none_or(|me| me.state != State::Dead) {
        assert!(enter.elapsed().as_secs() < 240, "still alive: {:?}", bot.me());
        if let ToClient::Snapshot { .. } = bot.hear() {
            let foes = bot.actors.values().filter(|a| a.id != you && a.state != State::Dead);
            let control = foes.min_by_key(|f| (f.pos[0] - bot.me().unwrap().pos[0]).abs() as i32);
            let control = control.map(|f| bot.toward(f.pos[0], f.pos[1], [60.0, 10.0]));
            bot.send(ToServer::Control(control.unwrap_or_default()));
        }
    }
    println!("died after {:.0} s and {} hits", enter.elapsed().as_secs_f32(), bot.hurt);
    assert!(bot.me().unwrap().hp <= 0.0 && bot.hurt > 10);
    bot.until("get up again", 10, |b| b.me().is_some_and(|me| me.state != State::Dead), nothing);
    assert!(bot.me().unwrap().hp > hp * 0.8, "{:?}", bot.me());

    // Leave in the middle of a fight, go in again, and lose the connection there.
    bot.send(ToServer::LeaveDungeon);
    bot.until("leave", 10, |b| !inside(b), nothing);
    bot.gate.clear();
    bot.until("step away from the gate", 10, |b| b.me().is_some_and(|me| me.pos[0] < 560.0), |b| {
        b.toward(500.0, 250.0, [2.0, 8.0])
    });
    bot.until("reach the gate again", 10, |b| !b.gate.is_empty(), |b| b.toward(656.0, 250.0, [2.0, 8.0]));
    bot.send(ToServer::EnterDungeon { dungeon: 1, difficulty: 0, hell: false });
    bot.until("enter Lorien again", 10, inside, nothing);
    drop(bot);
    let mut again = Bot::new(&server);
    again.send(ToServer::Login { name: "robot".into(), password: "hunter22".into() });
    again.enter_the_game();
    assert!(!inside(&again), "{:?}", again.place);

    // Back to the list, and delete the character.
    again.send(ToServer::Leave);
    while !matches!(again.hear(), ToClient::Characters(_)) {}
    let id = again.characters[0].id;
    again.send(ToServer::DeleteCharacter { id });
    while !matches!(again.hear(), ToClient::Characters(_)) {}
    assert!(again.characters.is_empty());
    server.stop();
}

/// Linus keeps shop 2 in Elvengard, next to where new players appear.
#[test]
fn shopping_repairing_and_drinking() {
    const POTION: i32 = 1001;
    const LINUS: i32 = 2;
    let (server, _database) = server_with("trade", |db| {
        let account = db.register("robot", "hunter22").unwrap();
        let save = r#"{"name":"Rich","job":0,"exp":100000,"town":1,"area":0,"gold":5000,
            "worn":{"weapon":{"index":27900,"count":1,"wear":10,"upgrade":0}},"bag":[[1001,30],[27900,1],[3171,4]]}"#;
        db.create(account, &serde_json::from_str(save).unwrap()).unwrap();
    });
    let mut bot = Bot::new(&server);
    bot.send(ToServer::Login { name: "robot".into(), password: "hunter22".into() });
    bot.enter_the_game();
    let nothing = |_: &Bot| Control::default();
    let at = |b: &Bot, place: u16| b.sheet.bag.iter().find(|(p, _)| *p == place).map(|(_, i)| (i.index, i.count));
    // An old save's bag is sorted into its tabs.
    assert_eq!([41, 9, 73].map(|p| at(&bot, p)), [Some((POTION, 30)), Some((27900, 1)), Some((3171, 4))]);
    assert_eq!((bot.sheet.tokens, bot.sheet.waiting, bot.sheet.gold), (5, 0, 5000));
    println!("weight {:?}", bot.sheet.weight);
    assert!(bot.sheet.weight[0] > 0.0 && bot.sheet.weight[1] >= 40_000.0);

    // Put potions on a quick slot and drink one; another has to wait.
    bot.send(ToServer::Move { from: 41, to: 3, count: 10 });
    bot.send(ToServer::Use { place: 3 });
    bot.send(ToServer::Use { place: 3 });
    bot.until("drink one", 5, |b| at(b, 3) == Some((POTION, 9)), nothing);
    assert_eq!((at(&bot, 41), bot.used.len(), bot.used[0].0), (Some((POTION, 20)), 1, POTION));
    bot.send(ToServer::Use { place: 73 });
    bot.until("not eat cubes", 5, |b| !b.refused.is_empty(), nothing);
    assert!(bot.refused.remove(0).contains("not consumable"));

    // Nobody here keeps shop 3.
    bot.send(ToServer::Buy { shop: 3, shelf: 0, count: 1 });
    bot.until("be refused", 5, |b| !b.refused.is_empty(), nothing);
    assert!(bot.refused.remove(0).contains("no such shop"));

    let shop = dfo_data::Shop::load(&bot.content, &dfo_data::Shop::list(&bot.content).unwrap()[&LINUS]).unwrap();
    let list = dfo_data::GoodsList::load(&bot.content).unwrap();
    let price = |i: i32| list.read(&bot.content, i).unwrap().price();
    let shelf = shop.shelf.iter().position(|i| i.is_some_and(|i| (1..2000).contains(&price(i)))).unwrap();
    let index = shop.shelf[shelf].unwrap();
    let price = price(index);
    println!("buying {index} for {price}");
    bot.send(ToServer::Buy { shop: LINUS, shelf: shelf as u16, count: 1 });
    bot.until("buy it", 5, |b| b.sheet.gold == 5000 - price, nothing);
    let place = bot.sheet.bag.iter().find(|(p, i)| i.index == index && *p != 9).unwrap().0;
    bot.send(ToServer::Sell { place, count: 1 });
    bot.until("sell it", 5, |b| b.sheet.gold > 5000 - price, nothing);
    let gold = bot.sheet.gold;
    println!("{:?}", bot.notices);
    assert!(gold < 5000 - price / 2, "shops pay less than they take");

    bot.send(ToServer::Repair(Repair::All));
    bot.until("repair it", 5, |b| b.sheet.worn[0].1.wear == 0, nothing);
    println!("{:?}", bot.notices);
    assert!(bot.sheet.gold <= gold);
    bot.send(ToServer::Repair(Repair::All));
    bot.send(ToServer::Discard { place: 9, count: 1 });
    bot.until("throw the other sword away", 5, |b| at(b, 9).is_none(), nothing);
    assert_eq!(bot.refused, ["There are no items available for repair."]);
    server.stop();
}

#[test]
fn reinforcing_dismantling_and_the_safe() {
    const SWORD: i32 = 27900;
    const COKE: i32 = 3171;
    const POTION: i32 = 1001;
    let (server, _database) = server_with("forge", |db| {
        let account = db.register("robot", "hunter22").unwrap();
        for (name, town, area) in [("AtKiri", 2, 0), ("AtRothon", 2, 1), ("AtSafe", 1, 1)] {
            let save = format!(
                r#"{{"name":"{name}","job":0,"exp":100000,"town":{town},"area":{area},"gold":5000000,
                "bag":[[{SWORD},1],[{SWORD},1],[{COKE},1000],[{COKE},1000],[{POTION},30]]}}"#
            );
            db.create(account, &serde_json::from_str(&save).unwrap()).unwrap();
        }
    });
    let nothing = |_: &Bot| Control::default();
    let at = |b: &Bot, place: u16| b.sheet.bag.iter().find(|(p, _)| *p == place).map(|(_, i)| (i.index, i.count));
    let begin = |who: &str| {
        let mut bot = Bot::new(&server);
        bot.send(ToServer::Login { name: "robot".into(), password: "hunter22".into() });
        bot.until("log in", 5, |b| b.characters.len() == 3, nothing);
        let id = bot.characters.iter().find(|c| c.name == who).unwrap().id;
        bot.send(ToServer::Play { id });
        bot.until("enter the game", 10, |b| b.me().is_some() && b.sheet.level > 0, nothing);
        bot
    };

    // The first levels always work and make the sword stronger.
    let mut kiri = begin("AtKiri");
    let attack = |b: &Bot| b.sheet.bag.iter().find(|(p, _)| *p == 9).map(|(_, i)| i.upgrade);
    for level in 1..=4 {
        let (gold, cokes) = (kiri.sheet.gold, kiri.carries(COKE));
        kiri.send(ToServer::Reinforce { place: 9 });
        kiri.until("reinforce it", 5, |b| b.forged.len() == level && attack(b) == Some(level as u8), nothing);
        assert_eq!(kiri.forged[level - 1].how, Forging::Raised);
        println!("+{level} for {} gold and {} cokes", gold - kiri.sheet.gold, cokes - kiri.carries(COKE));
        assert!(kiri.sheet.gold < gold && kiri.carries(COKE) < cokes);
    }
    let mut seen = std::collections::BTreeSet::new();
    while at(&kiri, 9).is_some() {
        let tries = kiri.forged.len();
        assert!(tries < 500, "it never breaks: {seen:?}");
        let before = attack(&kiri).unwrap();
        kiri.send(ToServer::Reinforce { place: 9 });
        kiri.until("reinforce it", 5, |b| b.forged.len() > tries, nothing);
        let got = kiri.forged.last().unwrap().clone();
        let now = if got.how == Forging::Broke { None } else { Some(got.upgrade) };
        kiri.until("get the sheet", 5, |b| attack(b) == now, nothing);
        match got.how {
            Forging::Raised => assert_eq!(got.upgrade, before + 1),
            Forging::Kept => assert_eq!(got.upgrade, before),
            Forging::Fell => assert!(got.upgrade < before),
            Forging::Broke => assert!(before >= 7 && !got.parts.is_empty(), "{got:?}"),
            Forging::Dismantled => panic!("{got:?}"),
        }
        seen.insert(format!("{:?}", got.how));
    }
    println!("after {} tries: {seen:?}, {:?}", kiri.forged.len(), kiri.forged.last());
    for (message, no) in [
        (ToServer::Reinforce { place: 73 }, "Only equipment items can be Reinforced."),
        (ToServer::Reinforce { place: 9 }, "There is nothing there."),
        (ToServer::Dismantle { place: 10 }, "Nobody here does that."),
        (ToServer::Stow { place: 10 }, "Your safe is not here."),
        (ToServer::Move { from: 10, to: 3000, count: 1 }, "Your safe is not here."),
    ] {
        assert_eq!(kiri.told_no(message), no);
    }
    kiri.send(ToServer::Leave);

    let mut rothon = begin("AtRothon");
    rothon.send(ToServer::Dismantle { place: 9 });
    rothon.until("take it apart", 5, |b| at(b, 9).is_none(), nothing);
    let parts = rothon.forged[0].parts.clone();
    println!("a sword is {parts:?}");
    assert!(parts.iter().all(|(item, count)| rothon.carries(*item) >= *count));
    rothon.send(ToServer::Leave);

    let mut safe = begin("AtSafe");
    safe.send(ToServer::Stow { place: 9 });
    safe.send(ToServer::Move { from: 41, to: 3007, count: 10 });
    safe.until("put them in", 5, |b| at(b, 3007).is_some(), nothing);
    assert_eq!([9, 3000, 41, 3007].map(|p| at(&safe, p)), [None, Some((SWORD, 1)), Some((POTION, 20)), Some((POTION, 10))]);
    assert_eq!(safe.told_no(ToServer::Move { from: 41, to: 3008, count: 1 }), "It cannot lie there.");
    let (gold, size) = (safe.sheet.gold, safe.sheet.safe);
    safe.send(ToServer::GrowSafe);
    safe.until("get a larger one", 5, |b| b.sheet.safe > size, nothing);
    assert_eq!(gold - safe.sheet.gold, 20_000);
    safe.send(ToServer::Move { from: 41, to: 3008, count: 1 });
    safe.send(ToServer::Sort { first: 3000 });
    safe.until("tidy it", 5, |b| at(b, 3001).is_some() && at(b, 3007).is_none(), nothing);
    safe.send(ToServer::Stow { place: 3000 });
    safe.send(ToServer::Stow { place: 3001 });
    safe.until("take all out", 5, |b| b.sheet.bag.iter().all(|(p, _)| *p < 3000), nothing);
    assert_eq!(safe.carries(POTION), 30);
    server.stop();
}

/// The first quests of the story: meet someone, clear a dungeon, hunt, and bring something back.
#[test]
fn the_first_quests_can_be_done() {
    let (server, database) = server_with("quests", |db| {
        let account = db.register("robot", "hunter22").unwrap();
        let save = r#"{"name":"Hero","job":0,"exp":12000,"town":1,"area":0,
            "worn":{"weapon":{"index":27900,"count":1,"wear":0,"upgrade":0}}}"#;
        db.create(account, &serde_json::from_str(save).unwrap()).unwrap();
    });
    let mut bot = Bot::new(&server);
    bot.send(ToServer::Login { name: "robot".into(), password: "hunter22".into() });
    bot.enter_the_game();
    let nothing = |_: &Bot| Control::default();
    let rules = dfo_data::QuestRules::load(&bot.content).unwrap();
    let files = dfo_data::quest_list(&bot.content).unwrap();
    let quest = |bot: &Bot, n: i32| dfo_data::Quest::load(&bot.content, &files[&n]).unwrap();

    bot.until("hear of quests", 5, |b| !b.quests.offered.is_empty(), nothing);
    println!("level {}, offered: {:?}", bot.sheet.level, bot.quests.offered);
    assert!(bot.quests.offered.contains(&101) && !bot.quests.offered.contains(&102));

    // Seria sends one to Linus, one part of town further.
    assert!(bot.told_no(ToServer::AcceptQuest { quest: 101 }).contains("not here"));
    assert!(bot.told_no(ToServer::AcceptQuest { quest: 102 }).contains("not available"));
    bot.walk_to(Some((1, 1)));
    assert!(bot.told_no(ToServer::AbandonQuest { quest: 101 }).contains("not on that quest"));
    bot.send(ToServer::AcceptQuest { quest: 101 });
    bot.until("be on it", 5, |b| !b.quests.offered.contains(&101), nothing);
    assert!(bot.quest(101).is_some_and(|q| q.ready));
    let (gold, exp, level) = (bot.sheet.gold, bot.sheet.exp, bot.sheet.level);
    let q = quest(&bot, 101);
    bot.walk_to(Some((1, 0)));
    bot.send(ToServer::FinishQuest { quest: 101, choice: 0 });
    bot.until("finish it", 5, |b| b.quests.done == [101], nothing);
    assert!(rules.gold(&q, level) > 0 && rules.exp(&q, level) > 0);
    assert_eq!((bot.sheet.gold, bot.sheet.exp), (gold + rules.gold(&q, level), exp + rules.exp(&q, level)));
    assert!(bot.quest(101).is_none() && bot.quests.offered.contains(&102) && !bot.quests.offered.contains(&101));

    // Clear Lorien for Linus.
    bot.send(ToServer::AcceptQuest { quest: 102 });
    bot.until("be on the next", 5, |b| b.quest(102).is_some(), nothing);
    assert!(bot.told_no(ToServer::FinishQuest { quest: 102, choice: 0 }).contains("not finished"));
    bot.walk_to_the_dungeon_gate();
    assert!(bot.gate.iter().all(|d| d.index != 1500), "the Vilmark dungeon is a secret: {:?}", bot.gate);
    assert!(bot.told_no(ToServer::FinishQuest { quest: 102, choice: 0 }).contains("not here"));
    bot.enter(1);
    bot.clear_the_dungeon();
    bot.until("have it count", 5, |b| b.quest(102).is_some_and(|q| q.ready), nothing);
    bot.leave_the_dungeon();
    bot.walk_to(Some((1, 0)));
    bot.send(ToServer::FinishQuest { quest: 102, choice: 0 });
    bot.until("finish the next", 5, |b| b.quests.done == [101, 102], nothing);
    assert_eq!(bot.carries(16400), 1, "{:?}", bot.sheet.bag);

    // Give one up and take it again, then hunt and search Lorien Hollow.
    bot.send(ToServer::AcceptQuest { quest: 103 });
    bot.send(ToServer::AcceptQuest { quest: 1014 });
    bot.until("be on two", 5, |b| b.sheet.quests.len() == 2, nothing);
    bot.send(ToServer::AbandonQuest { quest: 103 });
    bot.until("give one up", 5, |b| b.quests.offered.contains(&103), nothing);
    assert!(bot.quest(103).is_none());
    bot.send(ToServer::AcceptQuest { quest: 103 });
    bot.until("be on two again", 5, |b| b.sheet.quests.len() == 2, nothing);
    bot.walk_to_the_dungeon_gate();
    let mut runs = 0;
    while !bot.quest(103).unwrap().ready {
        runs += 1;
        assert!(runs < 5, "{:?}", bot.quest(103));
        if runs == 1 { bot.enter(2) } else { bot.cleared = None }
        bot.clear_the_dungeon();
        println!("run {runs}: {:?}, {} of 3087", bot.sheet.quests, bot.carries(3087));
        bot.until("be given what was there", 5, |b| b.carries(3087) == 1, nothing);
        if !bot.quest(103).unwrap().ready {
            let cell = |b: &Bot| b.place.clone();
            let before = cell(&bot);
            bot.send(ToServer::GoOn { again: true });
            bot.until("start over", 10, |b| cell(b) != before, nothing);
        }
    }
    bot.leave_the_dungeon();
    bot.walk_to(Some((1, 0)));
    assert!(bot.told_no(ToServer::FinishQuest { quest: 103, choice: 9 }).contains("select"));
    let wanted = quest(&bot, 103).choices[1].0;
    // Monsters may have left one as well.
    let found = bot.carries(wanted);
    bot.send(ToServer::FinishQuest { quest: 103, choice: 1 });
    bot.walk_to(Some((1, 1)));
    bot.send(ToServer::FinishQuest { quest: 1014, choice: 0 });
    bot.until("finish both", 5, |b| b.quests.done.len() == 4, nothing);
    assert_eq!((bot.carries(wanted), bot.carries(1106) > 0, bot.carries(3087)), (found + 1, true, 0), "{:?}", bot.sheet.bag);
    println!("{:?}", bot.notices);
    bot.hear();

    server.stop();
    let saved = dfo_server::db::Db::open(&database).unwrap();
    let account = saved.login("robot", "hunter22").unwrap();
    let save = &saved.characters(account).unwrap()[0].1;
    assert_eq!(save.quests_done.iter().copied().collect::<Vec<_>>(), [101, 102, 103, 1014]);
}

/// Monsters leave things that only those on a quest see.
#[test]
fn quest_items_are_found_on_monsters() {
    const VINE: i32 = 4170;
    let (server, _database) = server_with("finds", |db| {
        let account = db.register("robot", "hunter22").unwrap();
        let save = r#"{"name":"Hero","job":0,"exp":300000,"town":2,"area":6,"quests":{"502":[0]},"quests_done":[501],
            "worn":{"weapon":{"index":27900,"count":1,"wear":0,"upgrade":0}}}"#;
        db.create(account, &serde_json::from_str(save).unwrap()).unwrap();
    });
    let mut bot = Bot::new(&server);
    bot.send(ToServer::Login { name: "robot".into(), password: "hunter22".into() });
    bot.enter_the_game();
    assert_eq!(bot.quest(502).map(|q| (q.progress.clone(), q.ready)), Some((vec![0], false)));
    bot.walk_to(None);
    println!("gate: {:?}", bot.gate);
    assert!(bot.gate.iter().any(|d| d.index == 8 && d.difficulty.is_some()) && bot.gate.iter().all(|d| d.index != 9));
    bot.enter(4);
    bot.explore(|b| b.carries(VINE) > 1);
    println!("{:?}, carrying {}", bot.quest(502), bot.carries(VINE));
    assert!(bot.carries(VINE) > 0);
    assert_eq!(bot.quest(502).unwrap().progress, [bot.carries(VINE)]);
    server.stop();
}

/// Two players of the computer in the first dungeon, one on each side, and a quest to beat the enemy.
#[test]
fn computer_players_help_and_are_hunted() {
    const HUNT: i32 = 575;
    let content = Content::open(client(), vec![]).unwrap();
    let changed = std::env::temp_dir().join(format!("dfo-test-fighters-{}", std::process::id()));
    let write = |path: &str, text: String| {
        let file = changed.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    };
    let quest = dfo_data::quest_list(&content).unwrap().into_iter().find(|(i, _)| *i == HUNT).unwrap().1;
    let text = content.text(&quest).unwrap();
    assert!(text.contains("26 -1 11400 2 1"));
    write(&quest, text.replace("26 -1 11400 2 1", "1 -1 500 2 1"));
    for path in content.list("map/map.usa.lst").unwrap().into_values().filter(|p| p.contains("map/lorien/")) {
        let Ok(text) = content.text(&path) else { continue };
        let both = "500 420 255 0 `[monster]` `[normal]` 5 0\n15404 300 255 0 `[character]` `[normal]` 0 0";
        write(&path, format!("{text}\n[ai character]\n{both}\n[/ai character]\n"));
    }

    let (server, _database) = server_over("fighters", vec![changed.clone()], |db| {
        let account = db.register("robot", "hunter22").unwrap();
        let save = r#"{"name":"Hero","job":0,"exp":3000000,"town":1,"area":0,"quests":{"575":[0]},
            "worn":{"weapon":{"index":27900,"count":1,"wear":0,"upgrade":0}}}"#;
        db.create(account, &serde_json::from_str(save).unwrap()).unwrap();
    });
    let mut bot = Bot::new(&server);
    bot.send(ToServer::Login { name: "robot".into(), password: "hunter22".into() });
    bot.enter_the_game();
    bot.walk_to_the_dungeon_gate();
    bot.enter(1);
    let nothing = |_: &Bot| Control::default();
    let one = |b: &Bot, foe: bool| {
        let same = |c: &&ActorCard| matches!(&c.look, Look::Fighter { enemy, worn, .. } if *enemy == foe && !worn.is_empty());
        b.known.values().find(same).cloned()
    };
    bot.until("see them both", 5, |b| one(b, true).is_some() && one(b, false).is_some(), nothing);
    let (foe, friend) = (one(&bot, true).unwrap(), one(&bot, false).unwrap());
    println!("{foe:?}\n{friend:?}");
    // Each looks like one of their own class.
    let class = |index: i32| dfo_data::Fighter::load(&content, &dfo_data::fighter_list(&content).unwrap()[&index]).unwrap().job;
    for (card, index) in [(&foe, 500), (&friend, 15404)] {
        assert!(matches!(card.look, Look::Fighter { job, .. } if job == class(index)), "{card:?}");
    }
    assert!(!foe.name.is_empty() && !friend.name.is_empty() && foe.level > 1 && foe.hp_max > 100.0);
    // The friend goes for the enemy by itself.
    let hurt = |b: &Bot| b.actors.get(&foe.id).is_none_or(|a| a.hp < foe.hp_max);
    bot.until("see them fight", 30, hurt, nothing);
    bot.until("beat it", 90, |b| b.quest(HUNT).is_some_and(|q| q.ready), |b| b.fight(&[]));
    assert_eq!(bot.quest(HUNT).unwrap().progress, [1]);
    bot.until("have the doors open", 60, |b| b.open, |b| b.fight(&[]));
    server.stop();
    std::fs::remove_dir_all(changed).unwrap();
}

/// Three floors of the tower: monsters, somebody the map names, and whoever turns up.
#[test]
fn a_tower_is_climbed_as_equals() {
    const TOWER: i32 = 11001;
    const INVITATION: i32 = 4183;
    let content = Content::open(client(), vec![]).unwrap();
    let changed = std::env::temp_dir().join(format!("dfo-test-tower-{}", std::process::id()));
    let path = content.list("dungeon/dungeon.usa.lst").unwrap()[&TOWER].clone();
    let text = content.text(&path).unwrap();
    let (before, rest) = text.split_once("[death tower map indexes]").unwrap();
    let (_, after) = rest.split_once("[/death tower map indexes]").unwrap();
    let file = changed.join(&path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let floors = "[death tower map indexes]\n3\n1 31001\n2 31005\n3 31003\n[/death tower map indexes]";
    // Those one meets have the health of their level, to be done sooner.
    let (ours, theirs) = after.split_once("[tower apc equalization]").unwrap();
    let row = |line: &str| {
        let mut row: Vec<&str> = line.split_whitespace().collect();
        if row.len() == 12 && row.iter().all(|n| n.parse::<f32>().is_ok()) {
            row[2] = "1.0";
        }
        row.join(" ")
    };
    let theirs = theirs.lines().map(row).collect::<Vec<_>>().join("\n");
    std::fs::write(file, format!("{before}{floors}{ours}[tower apc equalization]{theirs}")).unwrap();

    let (server, _database) = server_over("tower", vec![changed.clone()], |db| {
        let account = db.register("robot", "hunter22").unwrap();
        let save = r#"{"name":"Hero","job":0,"exp":90000000,"town":3,"area":7,"bag":[[4183,1]],
            "worn":{"weapon":{"index":27071,"count":1,"wear":0,"upgrade":12}}}"#;
        db.create(account, &serde_json::from_str(save).unwrap()).unwrap();
    });
    let mut bot = Bot::new(&server);
    bot.send(ToServer::Login { name: "robot".into(), password: "hunter22".into() });
    bot.enter_the_game();
    let nothing = |_: &Bot| Control::default();
    let have = |b: &Bot| b.sheet.bag.iter().filter(|(_, i)| i.index == INVITATION).count();
    let (hp, strength) = (bot.sheet.hp_max, bot.sheet.stats.strength);
    let gate = bot.map.as_ref().unwrap().move_areas.iter().find(|a| a.to.is_none()).unwrap().rect;
    let [x, y] = [gate[0] + gate[2] / 2.0, gate[1] + gate[3] / 2.0];
    bot.until("reach the tower", 60, |b| !b.gate.is_empty(), |b| b.toward(x, y, [2.0, 2.0]));
    bot.enter(TOWER);
    bot.until("lose the invitation", 5, |b| have(b) == 0, nothing);
    bot.until("be greeted", 5, |b| !b.tower.is_empty(), nothing);
    // Health and strength are those of everyone else in here.
    let table = dfo_data::Dungeon::load(&content, &path).unwrap().tower.unwrap();
    assert_eq!(table.floors.len(), 25);
    let made = table.equality.evening(dfo_data::Climber::Player, bot.sheet.level).copied().unwrap();
    println!("level {} {made:?}: {hp} -> {}", bot.sheet.level, bot.sheet.hp_max);
    assert!((bot.sheet.hp_max / hp - made[2]).abs() < 0.05 && (bot.sheet.stats.strength / strength - made[3]).abs() < 0.05);

    let floor = |b: &Bot| match b.place.as_ref().unwrap().kind {
        PlaceKind::Dungeon { cell, .. } => cell[0] + 1,
        _ => 0,
    };
    bot.until("beat the first floor", 45, |b| b.open, |b| b.fight(&[]));
    // Nothing falls in here, and nobody goes up but by the stairs.
    assert!(bot.drops.is_empty() && floor(&bot) == 1);
    bot.until("climb the stairs", 30, |b| floor(b) == 2, |b| b.toward(620.0, 248.0, [2.0, 8.0]));
    let foe = |b: &Bot| {
        b.known.values().find(|c| matches!(c.look, Look::Fighter { enemy: true, .. })).cloned()
    };
    bot.until("meet a fighter", 5, |b| foe(b).is_some(), nothing);
    println!("{:?}", foe(&bot));
    bot.until("beat the second floor", 300, |b| b.open, |b| b.fight(&[]));
    bot.until("climb again", 30, |b| floor(b) == 3, |b| b.toward(620.0, 248.0, [2.0, 8.0]));
    bot.until("meet strangers", 5, |b| foe(b).is_some(), nothing);
    println!("{:?}", bot.known.values().filter(|c| matches!(c.look, Look::Fighter { .. })).collect::<Vec<_>>());
    bot.until("reach the top", 400, |b| b.cleared.is_some(), |b| b.fight(&[]));
    println!("{:?}\n{:?}\n{:?}", bot.tower, bot.notices, bot.cleared);
    let said: Vec<&str> = bot.tower.iter().map(|(_, text)| text.as_str()).collect();
    assert!(said.len() >= 6 && said[0].starts_with("Welcome to the Tower"));
    bot.send(ToServer::LeaveDungeon);
    bot.until("be oneself again", 10, |b| floor(b) == 0 && b.sheet.hp_max < hp * 1.5, nothing);
    server.stop();
    std::fs::remove_dir_all(changed).unwrap();
}

/// Two of very different levels fight each other twice: to the end, and until one runs away.
#[test]
fn players_duel_as_equals() {
    let (server, database) = server_with("duel", |db| {
        for (account, name, exp, weapon) in [("robot", "Hero", 90_000_000, 27071), ("rival", "Rival", 1_000_000, 27900)] {
            let account = db.register(account, "hunter22").unwrap();
            let save = format!(
                r#"{{"name":"{name}","job":0,"exp":{exp},"town":1,"area":0,"bag":[[1048,5]],
                "worn":{{"weapon":{{"index":{weapon},"count":1,"wear":0,"upgrade":12}}}}}}"#
            );
            db.create(account, &serde_json::from_str(&save).unwrap()).unwrap();
        }
    });
    let enter = |account: &str| {
        let mut bot = Bot::new(&server);
        bot.send(ToServer::Login { name: account.into(), password: "hunter22".into() });
        bot.enter_the_game();
        bot
    };
    let nothing = |_: &Bot| Control::default();
    let (mut hero, mut rival) = (enter("robot"), enter("rival"));
    let (hp, own) = (hero.sheet.hp_max, rival.sheet.hp_max);
    assert!(hp > own * 1.5, "{hp} {own}");
    let dueling = |b: &Bot| matches!(b.place.as_ref().unwrap().kind, PlaceKind::Duel { .. });

    // Only those who agree fight.
    hero.send(ToServer::Challenge { name: "Rival".into() });
    rival.until("be challenged", 5, |b| b.challengers == ["Hero"], nothing);
    rival.send(ToServer::AnswerChallenge { from: "Hero".into(), accept: false });
    hero.until("hear no", 5, |b| b.notices.iter().any(|n| n.contains("does not want to fight")), nothing);
    hero.send(ToServer::Challenge { name: "Rival".into() });
    rival.until("be challenged again", 5, |b| b.challengers.len() == 2, nothing);
    rival.send(ToServer::AnswerChallenge { from: "Hero".into(), accept: true });
    hero.until("reach the arena", 5, |b| dueling(b) && b.actors.len() >= 2, nothing);
    rival.until("reach the arena too", 5, |b| dueling(b) && b.actors.len() >= 2, nothing);
    let PlaceKind::Duel { sides, wait_ms, ms } = hero.place.clone().unwrap().kind else { unreachable!() };
    assert_eq!((sides.len(), ms), (2, 180_000));
    // Both have about the same health now, whatever their level.
    let (a, b) = (hero.sheet.hp_max, rival.sheet.hp_max);
    println!("{hp} -> {a}, {own} -> {b} in {:?}", hero.place.as_ref().unwrap().map);
    assert!(a > hp * 2.0 && (a / b - 1.0).abs() < 0.6, "{a} {b}");
    let no = hero.told_no(ToServer::Use { place: hero.sheet.bag[0].0 });
    assert!(no.contains("not allowed"), "{no}");

    let you = rival.place.as_ref().unwrap().you;
    let begun = Instant::now();
    let watching = std::thread::spawn(move || {
        rival.until("see the end", 150, |b| !b.duels.is_empty(), |_| Control::default());
        rival
    });
    let start = hero.me().unwrap().pos;
    let attack = |b: &Bot| {
        let Some(foe) = b.actors.get(&you) else { return Control::default() };
        let me = b.me().unwrap();
        let near = (foe.pos[0] - me.pos[0]).abs() < 60.0 && (foe.pos[1] - me.pos[1]).abs() < 10.0;
        let away = foe.pos[0] - me.pos[0];
        if near && (me.left == (away < 0.0) || away.abs() < 10.0) {
            return Control { presses: vec![Press::Attack], ..Control::default() };
        }
        // One that is close enough but behind has to be turned to first.
        b.toward(foe.pos[0], foe.pos[1], [if near { 0.0 } else { 40.0 }, 4.0])
    };
    hero.until("begin", 10, |b| b.me().is_some_and(|me| (me.pos[0] - start[0]).abs() > 5.0), attack);
    assert!(begun.elapsed().as_millis() as u32 + 1000 > wait_ms, "{:?}", begun.elapsed());
    hero.until("win", 150, |b| !b.duels.is_empty(), attack);
    let mut rival = watching.join().unwrap();
    println!("{:?} {:?} after {:?}", hero.duels, rival.duels, begun.elapsed());
    let (won, lost) = (hero.duels[0], rival.duels[0]);
    assert!(won.winner.is_some() && won.points == 400 && won.medals > lost.medals);
    assert!(lost.points <= 0 && lost.winner == won.winner);
    hero.until("go home", 10, |b| !dueling(b) && b.sheet.hp_max == hp, nothing);
    rival.until("go home too", 10, |b| !dueling(b) && b.sheet.hp_max == own, nothing);
    assert_eq!((hero.sheet.standing.won, rival.sheet.standing.lost), (1, 1));
    assert_eq!((hero.sheet.standing.points, hero.sheet.standing.span), (400, [0, 2000]));

    // Whoever goes away has lost.
    rival.send(ToServer::Challenge { name: "Hero".into() });
    hero.until("be challenged", 5, |b| !b.challengers.is_empty(), nothing);
    hero.send(ToServer::AnswerChallenge { from: "Rival".into(), accept: true });
    hero.until("fight again", 5, dueling, nothing);
    rival.until("fight again too", 5, dueling, nothing);
    hero.send(ToServer::LeaveDungeon);
    hero.until("give up", 5, |b| !dueling(b) && b.duels.len() == 2, nothing);
    rival.until("be left the winner", 5, |b| b.duels.len() == 2, nothing);
    assert!(hero.duels[1].points < 0 && rival.duels[1].points == 400, "{:?} {:?}", hero.duels, rival.duels);
    server.stop();
    let _ = std::fs::remove_file(database);
}

#[test]
fn creatures_learn_fight_and_grow() {
    const PARAS_EGG: i32 = 63006;
    const CHAF: i32 = 63003;
    const HARPAS: i32 = 63004;
    const LADYBUG: i32 = 4105;
    let (server, database) = server_with("creatures", |db| {
        let account = db.register("robot", "hunter22").unwrap();
        let save = format!(
            r#"{{"name":"Hero","job":0,"exp":12000,"town":1,"area":0,
            "worn":{{"weapon":{{"index":27900,"count":1,"wear":0,"upgrade":0}}}},
            "bag":[[{PARAS_EGG},1],[{CHAF},1],[{LADYBUG},10]]}}"#
        );
        let mut save: dfo_server::db::Save = serde_json::from_str(&save).unwrap();
        // Enough for level 15, and nearly starved.
        for item in save.bag.items.values_mut().chain(&mut save.bag.waiting).filter(|i| i.index == CHAF) {
            (item.exp, item.food) = (180, 1);
        }
        db.create(account, &save).unwrap();
    });
    let mut bot = Bot::new(&server);
    bot.send(ToServer::Login { name: "robot".into(), password: "hunter22".into() });
    bot.enter_the_game();
    let nothing = |_: &Bot| Control::default();
    let place = |b: &Bot, index: i32| b.sheet.bag.iter().find(|(_, i)| i.index == index).map(|(p, _)| *p);
    let along = |b: &Bot| b.sheet.worn.iter().find(|(slot, _)| slot == "creature").map(|(_, i)| *i);
    let pet = |b: &Bot| b.sheet.creature.clone().unwrap_or_default();

    // The egg hatches, and what comes out of it can be named and answers to its name.
    assert!(bot.told_no(ToServer::Creature { over: false, pos: [0.0; 2] }).contains("no creature"));
    let egg = place(&bot, PARAS_EGG).unwrap();
    bot.send(ToServer::Equip { place: egg });
    bot.until("have a creature", 5, |b| along(b).is_some_and(|i| i.index == 63000), nothing);
    assert_eq!((pet(&bot).level, pet(&bot).food, pet(&bot).rest), (1, 100, [Some(0.0), None]));
    bot.send(ToServer::NameCreature { name: "Pip".into() });
    bot.until("name it", 5, |b| pet(b).name == "Pip", nothing);
    bot.send(ToServer::Say { text: "Come here, pip!".into() });
    bot.until("hear it answer", 5, |b| b.chatter.iter().any(|(_, cries)| *cries), nothing);
    assert!(bot.told_no(ToServer::Creature { over: false, pos: [0.0; 2] }).contains("in dungeons"));

    // In a dungeon it fights and learns.
    bot.walk_to_the_dungeon_gate();
    bot.enter(1);
    bot.until("learn from it", 5, |b| pet(b).exp[1] > 0, nothing);
    let foe = |b: &Bot| {
        let me = b.me()?;
        let foes = b.actors.values().filter(|a| {
            a.hp > 0.0 && matches!(b.known.get(&a.id).map(|c| &c.look), Some(Look::Monster { .. }))
        });
        foes.map(|a| [a.pos[0], a.pos[1]]).min_by_key(|p| (p[0] - me.pos[0]).hypot(p[1] - me.pos[1]) as i32)
    };
    let near = |b: &Bot| foe(b).zip(b.me()).is_some_and(|(f, m)| (f[0] - m.pos[0]).abs() < 110.0 && (f[1] - m.pos[1]).abs() < 12.0);
    // Monsters step aside now and then.
    for time in 1..=6 {
        bot.until("reach a monster", 20, near, |b| foe(b).map_or(Control::default(), |[x, y]| b.toward(x - 90.0, y, [8.0, 6.0])));
        let behind = |b: &Bot| foe(b).is_some_and(|f| f[0] < b.me().unwrap().pos[0]);
        let turn = |b: &Bot| Control { x: if behind(b) { -1 } else { 1 }, ..Control::default() };
        bot.until("look at it", 3, |b| b.me().unwrap().left == behind(b), turn);
        let me = bot.me().unwrap();
        bot.send(ToServer::Creature { over: false, pos: [me.pos[0], me.pos[1]] });
        bot.until("see it perform", 5, |b| b.performers.len() == time, nothing);
        let by = bot.performers[time - 1];
        bot.until("have it there", 5, |b| b.actors.contains_key(&by), nothing);
        bot.until("have to wait", 5, |b| pet(b).rest[0].is_some_and(|ms| ms > 0.0), nothing);
        bot.until("be done", 10, |b| !b.actors.contains_key(&by), nothing);
        if time == 1 {
            bot.send(ToServer::Creature { over: false, pos: [me.pos[0], me.pos[1]] });
            assert!(bot.told_no(ToServer::Creature { over: true, pos: [0.0; 2] }).contains("does not know"));
            assert_eq!(bot.performers.len(), 1, "it was not rested yet");
        }
        if bot.by_creatures > 0 {
            break;
        }
        let rested = Instant::now() + Duration::from_millis(5_500);
        bot.until("let it rest", 12, |_| Instant::now() > rested, nothing);
    }
    assert!(bot.by_creatures > 0, "none of its blows hit anybody");
    bot.leave_the_dungeon();

    // Another one is old enough to grow, for whoever brings what Grandma Oran wants.
    bot.walk_to(Some((1, 0)));
    assert!(!bot.quests.offered.contains(&2105));
    let other = place(&bot, CHAF).unwrap();
    bot.send(ToServer::Equip { place: other });
    bot.until("take the other", 5, |b| along(b).is_some_and(|i| i.index == CHAF), nothing);
    bot.until("hear of growing up", 5, |b| b.quests.offered.contains(&2105) && along(b).is_some_and(|i| i.index == CHAF), nothing);
    assert_eq!(pet(&bot).level, 15);
    assert!(place(&bot, 63000).is_some());
    bot.send(ToServer::AcceptQuest { quest: 2105 });
    bot.until("be on it", 5, |b| b.quest(2105).is_some_and(|q| q.ready), nothing);
    bot.send(ToServer::FinishQuest { quest: 2105, choice: 0 });
    bot.until("see it grow", 5, |b| along(b).is_some_and(|i| i.index == HARPAS), nothing);
    assert_eq!(bot.carries(LADYBUG), 0);
    drop(server);
    let _ = std::fs::remove_file(database);
}

/// Hell Mode in the first dungeon that has it: who may enter, the gate, the fiend behind it and what is left of both.
#[test]
fn a_fiend_waits_behind_its_gate() {
    const DUNGEON: i32 = 11;
    const STONE: i32 = 4150;
    const GATE: i32 = 30507;
    const FIEND: i32 = 1050;
    const EYE: i32 = 3216;
    let (server, _database) = server_with("hell", |db| {
        for (account, name, done, bag) in [("robot", "Hero", "2601", "[4150,2]"), ("other", "Rookie", "", "[1048,1]")] {
            let account = db.register(account, "hunter22").unwrap();
            let save = format!(
                r#"{{"name":"{name}","job":0,"exp":90000000,"town":3,"area":3,"bag":[{bag}],"quests_done":[{done}],
                "worn":{{"weapon":{{"index":27071,"count":1,"wear":0,"upgrade":15}}}}}}"#
            );
            db.create(account, &serde_json::from_str(&save).unwrap()).unwrap();
        }
    });
    let enter = |account: &str| {
        let mut bot = Bot::new(&server);
        bot.send(ToServer::Login { name: account.into(), password: "hunter22".into() });
        bot.enter_the_game();
        bot.walk_to(None);
        bot
    };
    let hell = |b: &Bot, dungeon: i32| b.gate.iter().find(|d| d.index == dungeon).unwrap().hell;
    let challenge = ToServer::EnterDungeon { dungeon: DUNGEON, difficulty: 0, hell: true };
    let nothing = |_: &Bot| Control::default();

    // Without Grandis' quest it stays shut.
    let mut rookie = enter("other");
    println!("{:?}\n{:?}", rookie.gate, rookie.quests.offered);
    assert_eq!(hell(&rookie, DUNGEON), Some(false));
    let no = rookie.told_no(challenge.clone());
    assert!(no.contains("Grandis"), "{no}");
    drop(rookie);

    let mut bot = enter("robot");
    assert_eq!(hell(&bot, DUNGEON), Some(true));
    bot.cleared = None;
    bot.send(challenge);
    let inside = |b: &Bot| matches!(b.place.as_ref().unwrap().kind, PlaceKind::Dungeon { hell: true, .. });
    bot.until("enter Hell Mode", 10, inside, nothing);
    bot.until("pay a stone", 5, |b| b.carries(STONE) == 1, nothing);
    let thing = |b: &Bot, index: i32| {
        let same = |c: &&ActorCard| matches!(c.look, Look::Object { index: i } if i == index);
        b.known.values().filter(same).find_map(|c| b.actors.get(&c.id)).copied()
    };
    bot.explore(|b| thing(b, GATE).is_some());
    println!("{:?} after {:?}", bot.place, bot.rooms);
    let fiend = |b: &Bot| b.known.values().find(|c| matches!(c.look, Look::Monster { index: FIEND, .. })).cloned();
    let strike = |b: &Bot| {
        let Some(gate) = thing(b, GATE) else { return Control::default() };
        let me = b.me().unwrap();
        let (dx, dy) = (gate.pos[0] - me.pos[0], gate.pos[1] - me.pos[1]);
        let presses = if dx.abs() < 90.0 && dy.abs() < 14.0 { vec![Press::Attack] } else { vec![] };
        let far = b.toward(gate.pos[0] - 70.0 * dx.signum(), gate.pos[1], [12.0, 8.0]);
        if presses.is_empty() { far } else { Control { x: dx.signum() as i8, presses, ..Control::default() } }
    };
    bot.until("break the gate", 150, |b| fiend(b).is_some(), strike);
    let blaze = fiend(&bot).unwrap();
    println!("{blaze:?}");
    assert!(matches!(blaze.look, Look::Monster { rank: 2, .. }));
    let eye = |b: &Bot| b.carries(EYE) > 0 || b.drops.values().any(|d| matches!(d.what, Loot::Item(EYE)));
    bot.until("beat the fiend", 200, eye, |b| b.fight(&[]));
    println!("{:?}, said {:?}", bot.drops, bot.said);
    bot.until("have the doors open", 90, |b| b.open, |b| b.fight(&[]));
    server.stop();
}

#[test]
fn a_beginner_frees_seria() {
    const TUTORIAL: i32 = 10000;
    let (server, _database) = server("tutorial");
    let mut bot = Bot::new(&server);
    bot.send(ToServer::Register { name: "robot".into(), password: "hunter22".into() });
    bot.enter_the_game();
    assert!(bot.told_no(ToServer::Wake).contains("not in a dungeon"));
    let nothing = |_: &Bot| Control::default();
    let there = |b: &Bot| matches!(b.place.as_ref().unwrap().kind, PlaceKind::Dungeon { dungeon: TUTORIAL, .. });
    bot.send(ToServer::Tutorial);
    let come = |b: &Bot| b.refused.is_empty().then_some(there(b)).unwrap_or_else(|| panic!("{:?}", b.refused));
    bot.until("come to the clearing", 10, come, nothing);
    let goblins = |b: &Bot| -> Vec<ActorFrame> {
        let foe = |c: &&ActorCard| matches!(c.look, Look::Monster { .. });
        let mut all: Vec<_> = b.known.values().filter(foe).filter_map(|c| b.actors.get(&c.id)).copied().collect();
        all.sort_by_key(|a| a.id);
        all
    };
    bot.until("see the goblins", 10, |b| goblins(b).len() == 4, nothing);

    // They sleep until one is ready, and then come.
    let places = |b: &Bot| goblins(b).iter().map(|g| g.pos).collect::<Vec<_>>();
    let before = places(&bot);
    let until = Instant::now() + Duration::from_secs(6);
    bot.until("wait", 10, |_| Instant::now() > until, nothing);
    assert_eq!(places(&bot), before);
    bot.send(ToServer::Wake);
    bot.until("see them come", 20, |b| places(b) != before, nothing);
    bot.until("beat them", 90, |b| b.open, |b| b.fight(&[]));
    assert!(bot.told_no(ToServer::Tutorial).contains("Finish"));
    bot.send(ToServer::LeaveDungeon);
    bot.until("be back in town", 10, |b| !there(b), nothing);
    server.stop();
}
