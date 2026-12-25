//! What some dungeons ask for: a ticket, guards that have to fall first, a quest for rooms of its own, few Tokens.

mod bot;

use bot::*;
use dfo_data::{Content, Dungeon, Goal, Quest, Tables};
use dfo_protocol::*;
use dfo_sim::{Control, State};
use std::{path::PathBuf, sync::Arc};

/// Every dungeon with something out of the ordinary, by number.
fn dungeons(content: &Content, which: impl Fn(&Dungeon) -> bool) -> Vec<(i32, Dungeon)> {
    let list = content.list("dungeon/dungeon.usa.lst").unwrap();
    let load = |(n, path): (i32, String)| Some((n, Dungeon::load(content, &path).ok()?));
    list.into_iter().filter_map(load).filter(|(_, d)| which(d)).collect()
}

/// Somebody experienced at the gate that leads to this dungeon, with this in the bag and on these quests.
fn visitor(dungeon: i32, bag: &str, quests: &str, difficulty: u8, seed: u32) -> Bot {
    visitor_with(vec![root().join("content")], dungeon, bag, quests, difficulty, seed)
}

fn visitor_with(changes: Vec<PathBuf>, dungeon: i32, bag: &str, quests: &str, difficulty: u8, seed: u32) -> Bot {
    visitor_at((90_000_000, SWORD), changes, dungeon, bag, quests, difficulty, seed)
}

fn visitor_at((exp, sword): (i64, i32), changes: Vec<PathBuf>, dungeon: i32, bag: &str, quests: &str, difficulty: u8, seed: u32) -> Bot {
    let open = || Arc::new(Content::open(client(), changes.clone()).unwrap());
    let content = open();
    let (town, area) = gates(&content)[&dungeon];
    let on = |q: &i32| !quests.contains(&format!("\"{q}\""));
    let done: Vec<i32> = content.list("quest/quest.usa.lst").unwrap().into_keys().filter(on).collect();
    let save = format!(
        r#"{{"name":"Hero","job":0,"exp":{exp},"town":{town},"area":{area},"tokens":50,"quests_done":{done:?},"quests":{{{quests}}},
        "opened":{{"{dungeon}":{difficulty}}},"bag":[{bag}],"worn":{{"weapon":{{"index":{sword},"count":1,"wear":0,"upgrade":12}}}}}}"#
    );
    let mut bot = Bot::over(Wire::near(content, &save, seed), open());
    bot.enter_the_game();
    bot.walk_to(None);
    bot
}

fn nothing(_: &Bot) -> Control {
    Control::default()
}

fn layout(b: &Bot) -> usize {
    let PlaceKind::Dungeon { maze, .. } = b.place.as_ref().unwrap().kind else { panic!("in town") };
    maze as usize
}

#[test]
fn some_dungeons_take_a_ticket() {
    let content = Content::open(client(), vec![]).unwrap();
    let all = gates(&content);
    let asking = dungeons(&content, |d| d.ticket.is_some() && d.tower.is_none());
    let asking: Vec<_> = asking.into_iter().filter(|(n, _)| all.contains_key(n)).collect();
    assert!(asking.len() >= 2, "{asking:?}");
    for (dungeon, about) in asking {
        let (item, count, taken) = about.ticket.unwrap();
        let enter = ToServer::EnterDungeon { dungeon, difficulty: 0, hell: false };
        let no = visitor(dungeon, "", "", 0, 1).told_no(enter);
        assert!(no.contains("needs") && no.contains(&about.name), "{dungeon}: {no}");
        let mut bot = visitor(dungeon, &format!("[{item},{}]", count + 1), "", 0, 1);
        bot.enter_at(dungeon, 0);
        let left = if taken { 1 } else { count + 1 };
        bot.until("hand over the ticket", 5, |b| b.carries(item) == left, nothing);
    }
}

/// Only those who are on the quest see the rooms made for it, and only if it is hard enough.
#[test]
fn rooms_for_a_quest_are_for_those_on_it() {
    let content = Content::open(client(), vec![]).unwrap();
    let (all, quests) = (gates(&content), content.list("quest/quest.usa.lst").unwrap());
    let own = |d: &Dungeon| {
        let of = |q: Option<(i32, Option<u8>)>| q.filter(|(q, least)| least.unwrap_or(0) > 0 && quests.contains_key(q));
        d.mazes.iter().find_map(|m| of(m.quest))
    };
    let some = dungeons(&content, |d| own(d).is_some() && d.ticket.is_none());
    let some: Vec<_> = some.into_iter().filter(|(n, _)| all.contains_key(n)).take(4).collect();
    assert_eq!(some.len(), 4);
    for (dungeon, about) in some {
        let (quest, least) = own(&about).unwrap();
        let least = least.unwrap();
        let mine = format!(r#""{quest}":[0]"#);
        let sees = |quests: &str, difficulty: u8, seed: u32| {
            let mut bot = visitor(dungeon, "", quests, least, seed);
            bot.enter_at(dungeon, difficulty);
            about.mazes[layout(&bot)].quest.map(|(q, _)| q)
        };
        for seed in 1..4 {
            assert_eq!(sees(&mine, least, seed), Some(quest), "dungeon {dungeon}");
            assert_eq!(sees("", least, seed), None, "dungeon {dungeon} without quest {quest}");
            assert_eq!(sees(&mine, least - 1, seed), None, "dungeon {dungeon} for quest {quest} too easy");
        }
    }
}

/// Nobody gets to the boss before its guards have fallen, not even who stands before its door.
#[test]
fn guards_keep_the_boss_shut_in() {
    let content = Content::open(client(), vec![]).unwrap();
    let all = gates(&content);
    let guarded = dungeons(&content, |d| !d.guards.is_empty());
    let guarded: Vec<i32> = guarded.into_iter().map(|(n, _)| n).filter(|n| all.contains_key(n)).collect();
    assert!(!guarded.is_empty());
    let sword = sharpen(&content, 10);
    for dungeon in guarded {
        // Which side of this room leads to the boss.
        let side = |b: &Bot| {
            let PlaceKind::Dungeon { cell, boss, doors, .. } = b.place.as_ref()?.kind else { return None };
            let off = [0, 1].map(|i| i32::from(boss[i]) - i32::from(cell[i]));
            let side = [[-1, 0], [1, 0], [0, -1], [0, 1]].iter().position(|d| *d == off)?;
            (doors & [dfo_data::LEFT, dfo_data::RIGHT, dfo_data::UP, dfo_data::DOWN][side] != 0).then_some(side)
        };
        // In some rooms gatekeepers let nobody come near it; where there are none one is told.
        let keeper = |c: &ActorCard| matches!(c.look, Look::Object { index: 30397 | 30398 });
        let told = |b: &Bot| b.notices.iter().any(|n| n.contains("stays shut"));
        // On the way there one may beat all of the guards, or the last monster while standing in another door, and then
        // there is nothing to see.
        let find = |seed: u32| {
            let mut bot = visitor_with(vec![root().join("content"), sword.clone()], dungeon, "", "", 0, seed);
            bot.enter_at(dungeon, 0);
            assert!(bot.barred, "dungeon {dungeon}");
            bot.explore(|b| b.open && side(b).is_some() || !b.barred);
            if !bot.barred {
                return None;
            }
            let here = bot.place.clone();
            let [x, y] = bot.map.as_ref().unwrap().gates.unwrap()[side(&bot).unwrap()];
            bot.notices.clear();
            let kept = bot.known.values().any(keeper);
            let end = bot.wire.seconds() + 20.0;
            let over = |b: &Bot| told(b) || b.wire.seconds() > end || b.place != here;
            bot.until("stand before it", 60, over, |b| b.toward(x, y, [2.0, 2.0]));
            let Some(PlaceKind::Dungeon { cell, boss, .. }) = bot.place.as_ref().map(|p| &p.kind) else { panic!("left") };
            assert!(cell != boss, "dungeon {dungeon}: {}", bot.situation());
            (bot.place == here).then_some((bot, kept))
        };
        let (bot, kept) = (1..12).find_map(find).unwrap_or_else(|| panic!("dungeon {dungeon}: always too soon to tell"));
        assert!(kept || told(&bot), "dungeon {dungeon}: {}", bot.situation());
        println!("dungeon {dungeon}: gatekeepers {kept}, {:?}", bot.notices);
    }
    std::fs::remove_dir_all(sword).unwrap();
}

/// Where a party can use only so many Tokens, the next is refused and not taken, and one can still go back to town.
#[test]
fn tokens_run_out_where_they_are_few() {
    let content = Content::open(client(), vec![]).unwrap();
    let all = gates(&content);
    let few = dungeons(&content, |d| d.coins.is_some());
    let (dungeon, about) = few.into_iter().find(|(n, _)| all.contains_key(n)).unwrap();
    let ticket = about.ticket.map_or(String::new(), |(item, count, _)| format!("[{item},{count}]"));
    let mut bot = visitor(dungeon, &ticket, "", 0, 1);
    bot.enter_at(dungeon, 0);
    let (most, had) = (about.coins.unwrap(), bot.sheet.tokens);
    let down = |b: &Bot| b.me().is_some_and(|me| me.state == State::Dead);
    // `until` asks for a Token by itself whenever the fighter is down.
    let refused = |b: &Bot| down(b) && b.refused.iter().any(|r| r.contains("no more than"));
    // Whoever fights might win, so this one only goes to them.
    let foe = |b: &Bot| b.actors.values().find(|a| matches!(b.known.get(&a.id).map(|c| &c.look), Some(Look::Monster { .. }))).map(|a| a.pos);
    bot.until("fall for good", 900, refused, |b| foe(b).map_or(Control::default(), |[x, y, _]| b.toward(x, y, [30.0, 5.0])));
    println!("dungeon {dungeon}: {:?}, {} of {had} Tokens left", bot.refused.last(), bot.sheet.tokens);
    assert_eq!(bot.sheet.tokens, had - most);
    bot.leave_the_dungeon();
}

/// People have something to say to those on a quest: on coming into a room, or once it is won.
#[test]
fn words_are_said_to_those_on_a_quest() {
    let content = Content::open(client(), vec![]).unwrap();
    let (quests, sword) = (content.list("quest/quest.usa.lst").unwrap(), sharpen(&content, 10));
    // Quest, dungeon and difficulty.
    for (quest, dungeon, difficulty) in [(4307, 11, 3), (4007, 141, 2), (4007, 141, 1), (3906, 60, 1)] {
        let about = Quest::load(&content, &quests[&quest]).unwrap();
        let counts = if let Goal::Hunt(prey) = &about.goal { prey.len() } else { 1 };
        let mine = format!(r#""{quest}":{:?}"#, vec![0; counts]);
        let mut bot = visitor_with(vec![root().join("content"), sword.clone()], dungeon, "", &mine, difficulty, 1);
        bot.enter_at(dungeon, difficulty);
        bot.explore(|b| b.overheard.len() == about.said.len() || b.cleared.is_some());
        let due: Vec<(i32, u8)> = (0..).zip(&about.said).filter(|(_, s)| s.difficulty <= difficulty).map(|(i, _)| (quest, i)).collect();
        println!("quest {quest} in dungeon {dungeon} at {difficulty}: {:?}", bot.overheard);
        assert_eq!(bot.overheard, due, "quest {quest} in dungeon {dungeon}");
    }
    std::fs::remove_dir_all(sword).unwrap();
}

/// Some letters come on reaching a level.
#[test]
fn letters_come_with_a_level() {
    let content = Content::open(client(), vec![]).unwrap();
    let exp = Tables::load(&content).unwrap().exp[32] - 1;
    let mut bot = visitor_at((exp, 27900), vec![root().join("content")], 1, "", "", 0, 1);
    assert_eq!((bot.sheet.level, bot.mail.len()), (33, 0));
    bot.enter_at(1, 0);
    bot.explore(|b| !b.mail.is_empty() && b.sheet.level > 33);
    println!("level {}: {:?}", bot.sheet.level, bot.mail);
    assert_eq!((bot.sheet.level, bot.mail.len(), bot.mail[0].gold), (34, 1, 100));
    assert!(bot.mail[0].from.contains("Ophelia") && !bot.mail[0].text.is_empty());
}

/// Whoever is beaten has ten seconds for a Token. After that, with nobody left to go on, they are back in town.
#[test]
fn whoever_stays_down_is_brought_back_to_town() {
    let content = vec![root().join("content")];
    let mut bot = visitor_at((0, SWORD), content, 1, "", "", 3, 1);
    bot.stays_down = true;
    bot.enter_at(1, 3);
    let hurry = |b: &Bot| b.fight(&[]);
    let down = |b: &Bot| b.me().is_some_and(|me| me.state == State::Dead) && b.down.is_some();
    bot.until("be beaten", 240, down, |b| if b.known.len() > 1 { nothing(b) } else { hurry(b) });
    assert_eq!(bot.down, Some(Down { ms: 10_000, used: 0, most: None }));
    let tokens = bot.sheet.tokens;

    // In time one gets up again, and the count begins anew with the next fall.
    bot.send(ToServer::Revive);
    bot.until("get up", 5, |b| b.me().is_some_and(|me| me.state != State::Dead), nothing);
    bot.until("have paid", 5, |b| b.sheet.tokens == tokens - 1, nothing);
    bot.down = None;
    bot.until("be beaten again", 240, down, nothing);
    assert_eq!(bot.down.map(|d| d.used), Some(1));
    let fell = bot.wire.seconds();
    bot.until("be back in town", 15, |b| matches!(b.place.as_ref().map(|p| &p.kind), Some(PlaceKind::Town { .. })), nothing);
    let waited = bot.wire.seconds() - fell;
    assert!((9.5..11.5).contains(&waited), "{waited} s");
    bot.until("feel it", 5, |b| b.sheet.weak.0 > 0.0, nothing);
}

/// Some quests cannot be given up inside of a dungeon.
#[test]
fn some_quests_have_to_be_seen_through() {
    let content = Content::open(client(), vec![root().join("content")]).unwrap();
    let list = content.list("quest/quest.usa.lst").unwrap();
    let load = |(n, path): (&i32, &String)| Some((*n, Quest::load(&content, path).ok()?));
    let kept: Vec<(i32, Quest)> = list.iter().filter_map(load).filter(|(_, q)| !q.can_give_up).collect();
    let alone: Vec<i32> = kept.iter().filter(|(_, q)| q.alone).map(|(n, _)| *n).collect();
    println!("{} cannot be given up, {alone:?} count only alone", kept.len());
    assert!(kept.len() == 12 && alone.len() == 6, "{} and {alone:?}", kept.len());
    let all = gates(&content);
    let (n, dungeon) = kept.iter().find_map(|(n, q)| match &q.goal {
        Goal::Clear { dungeon: Some(d), .. } if all.contains_key(d) => Some((*n, *d)),
        _ => None,
    }).unwrap();
    let mut bot = visitor(dungeon, "", &format!(r#""{n}":[0]"#), 0, 1);
    bot.enter_at(dungeon, 0);
    let no = bot.told_no(ToServer::AbandonQuest { quest: n });
    assert!(no.contains("inside of a dungeon"), "{no}");
    let mut bot = visitor(dungeon, "", &format!(r#""{n}":[1]"#), 0, 1);
    let no = bot.told_no(ToServer::AbandonQuest { quest: n });
    assert!(no.contains("once it is done"), "{no}");
    let mut bot = visitor(dungeon, "", &format!(r#""{n}":[0]"#), 0, 1);
    bot.send(ToServer::AbandonQuest { quest: n });
    bot.until("be rid of it", 5, |b| b.quest(n).is_none(), nothing);
}
