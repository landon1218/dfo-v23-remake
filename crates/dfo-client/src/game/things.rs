//! What single pieces are like: how good, sealed or amplified they are, and all that players do with them.

use super::{DfoGame, power_lines, title};
use crate::{assets::Assets, effects::Shot};
use dfo_data::{CONTRACT_LEVELS, Choice, ContractKind, Element, Equipment, Goods, Powers, Service};
use dfo_protocol::{GuildStep, Item, Letter, Offer, ToServer, Trade, TradeStep, nx_item_price};
use godot::prelude::*;
use std::rc::Rc;

pub(super) fn item_info(i: &Item) -> VarDictionary {
    let emblems: PackedInt32Array = i.emblems.iter().map(|e| i32::from(*e)).collect();
    vdict! {
        "index" => i.index, "count" => i.count, "wear" => i.wear, "upgrade" => i.upgrade, "quality" => i.quality,
        "ability" => i.ability, "option" => i.option, "plan" => i.plan, "emblems" => &emblems, "open" => i.open,
        "sealed" => i.sealed, "until" => i64::from(i.until), "exp" => i.exp, "food" => i.food, "card" => i.card,
    }
}

/// A stat and what is added to it, which the client puts in words like those of the piece itself.
fn stat_line(stat: &str, n: f64) -> Variant {
    varray![&GString::from(stat), n].to_variant()
}

fn choice_line(assets: &Assets, choice: &Choice) -> Variant {
    match choice {
        Choice::Stat(stat, n) => stat_line(stat, f64::from(*n)),
        Choice::Skill { job, skill, levels } => {
            let powers = Powers { levels: vec![(job.clone(), *skill, *levels)], ..Powers::default() };
            let line = power_lines(assets, &powers).get(0);
            line.unwrap_or_else(|| GString::from(&title(job))).to_variant()
        }
    }
}

/// What a monster card gives to gear it is put into, and the gear it is for.
fn card_info(assets: &Assets, index: i32) -> Option<VarDictionary> {
    let goods = assets.item(index)?;
    let Goods::Stackable(s) = &*goods else { return None };
    let Some(Service::Card { slots, stats, element }) = &s.service else { return None };
    let mut lines: VarArray = stats.0.iter().map(|(stat, n)| stat_line(stat, f64::from(*n))).collect();
    if *element != Element::None {
        lines.push(&GString::from(&format!("{element:?} Elemental Attack")).to_variant());
    }
    let slots: PackedStringArray = slots.iter().map(GString::from).collect();
    Some(vdict! { "index" => index, "name" => &GString::from(&s.name), "lines" => &lines, "slots" => &slots })
}

pub(super) fn trade_info(trade: Option<&Trade>) -> VarDictionary {
    let Some(trade) = trade else { return VarDictionary::new() };
    let side = |o: &Offer| {
        let things = o.items.iter().map(|(place, item)| {
            let mut info = item_info(item);
            info.set("place", *place);
            info
        });
        vdict! {
            "items" => &things.collect::<Array<VarDictionary>>(), "gold" => o.gold,
            "locked" => o.locked, "agreed" => o.agreed,
        }
    };
    vdict! { "with" => &GString::from(&trade.with), "mine" => &side(&trade.mine), "theirs" => &side(&trade.theirs) }
}

pub(super) fn letter_info(l: &Letter) -> VarDictionary {
    vdict! {
        "id" => l.id, "from" => &GString::from(&l.from), "text" => &GString::from(&l.text), "gold" => l.gold,
        "item" => &l.item.as_ref().map(item_info).unwrap_or_default(), "sent" => l.sent as i64,
    }
}

impl DfoGame {
    fn worn_kind(&self, index: i32) -> Option<(Rc<Assets>, Rc<Goods>)> {
        let assets = self.assets.clone()?;
        let goods = assets.item(index)?;
        Some((assets, goods))
    }

    pub(super) fn gear(&self, index: i32) -> Option<(Rc<Assets>, Equipment)> {
        let (assets, goods) = self.worn_kind(index)?;
        if let Goods::Equipment(e) = &*goods { Some((assets, (**e).clone())) } else { None }
    }

    /// Something goes up over a town and bursts.
    pub(super) fn fireworks(&mut self, pos: [f32; 3], ani: &str, sound: &str) {
        let Some(ani) = self.assets.as_ref().and_then(|a| a.ani(ani)) else { return };
        self.effects.shot(Shot::new(ani, pos, false, self.clock));
        self.play_sound(sound.into());
    }
}

#[godot_api(secondary)]
impl DfoGame {
    /// What makes this one piece different from others of its kind, as `sheet` describes it.
    #[func]
    fn piece(&self, item: VarDictionary) -> VarDictionary {
        let number = |key: &str| item.get(key).and_then(|v| v.try_to::<i64>().ok()).unwrap_or(0);
        let Some((assets, mut e)) = self.gear(number("index") as i32) else { return VarDictionary::new() };
        let (upgrade, ability) = (number("upgrade") as u8, number("ability") as u8);
        let quality = item.get("quality").map_or(50, |_| number("quality")) as u8;
        let known = item.get("quality").is_some();
        if known {
            e.at_quality(quality);
        }
        let mut stats = VarDictionary::new();
        for (stat, value) in &e.stats.0 {
            match e.ranges.get(stat) {
                Some((best, worst)) if best != worst => {
                    stats.set(&GString::from(stat), Vector2::new(*worst as f32, *best as f32));
                }
                _ => stats.set(&GString::from(stat), *value),
            }
        }
        let grade = ["Inferior", "Weak", "Ordinary", "Superior", "Master"][usize::from(quality / 20).min(4)];
        let two = !e.ranges.is_empty() || e.slot == "title name";
        let mut lines = VarArray::new();
        if let Some(choice) = usize::from(number("option") as u8).checked_sub(1).and_then(|i| e.choices.get(i)) {
            lines.push(&choice_line(&assets, choice));
        }
        let mut sockets = VarArray::new();
        if let Some(plan) = usize::from(number("plan") as u8).checked_sub(1).and_then(|i| e.plans.get(i)) {
            let set = item.get("emblems").and_then(|v| v.try_to::<PackedInt32Array>().ok()).unwrap_or_default();
            for (i, letter) in plan.sockets.iter().take(2).enumerate() {
                let index = set.get(i).unwrap_or(0);
                let name = assets.item(index).map(|g| g.name().to_owned()).unwrap_or_default();
                sockets.push(&vdict! {
                    "letter" => &GString::from(&letter.to_string()), "index" => index, "name" => &GString::from(&name),
                });
                if let Some(Goods::Stackable(s)) = assets.item(index).as_deref()
                    && let Some(Service::Emblem { stats, levels, .. }) = &s.service
                {
                    let powers = Powers { levels: levels.clone(), ..Powers::default() };
                    stats.0.iter().for_each(|(stat, n)| lines.push(&stat_line(stat, f64::from(*n))));
                    power_lines(&assets, &powers).as_slice().iter().for_each(|line| lines.push(&line.to_variant()));
                }
            }
        }
        let grown = assets.amplify.worth(&e, ability, upgrade).map(|(stat, n)| stat_line(stat, f64::from(n)));
        vdict! {
            "stats" => &stats, "grade" => if two && known { grade } else { "" }, "lines" => &lines, "sockets" => &sockets,
            "ability" => &grown.unwrap_or_default(),
            "sealed" => e.attach == "sealing" && item.get("open").and_then(|v| v.try_to::<bool>().ok()) != Some(true),
            "card" => &card_info(&assets, number("card") as i32).unwrap_or_default(),
            "candles" => assets.reseal.candles(e.grade, e.rarity, number("sealed") as u8),
            "seals" => e.attach == "sealing",
        }
    }

    /// What this item does besides changing a fighter: its name, whether it needs something to be used on,
    /// and of recipes what goes in and what comes out. Empty if there is nothing.
    #[func]
    fn service(&self, index: i32) -> VarDictionary {
        let Some((assets, goods)) = self.worn_kind(index) else { return VarDictionary::new() };
        let Goods::Stackable(s) = &*goods else { return VarDictionary::new() };
        let Some(service) = &s.service else { return VarDictionary::new() };
        let name = match service {
            Service::Craft { .. } => "craft",
            Service::Open { pot: true, .. } => "pot",
            Service::Open { .. } => "box",
            Service::Shout => "shout",
            Service::Compose => "compose",
            Service::Reseal => "reseal",
            Service::Reroll => "reroll",
            Service::Amplify { .. } => "amplify",
            Service::Purify => "purify",
            Service::Emblem { .. } => "emblem",
            Service::ForgetSkills => "forget",
            Service::Contract(_) => "contract",
            Service::Enchant { .. } => "enchant",
            Service::Card { .. } => "card",
            _ => "other",
        };
        let mut out = vdict! { "name" => name, "target" => service.wants_target() };
        if let Service::Craft { needs, makes } = service {
            let needs = needs.iter().map(|(item, count)| vdict! { "index" => *item, "count" => *count });
            out.set("needs", &needs.collect::<Array<VarDictionary>>());
            out.set("makes", makes.0);
            out.set("count", makes.1);
        }
        if let Service::Enchant { card, needs, level } = service {
            let needs = needs.iter().map(|(item, count)| vdict! { "index" => *item, "count" => *count });
            out.set("needs", &needs.collect::<Array<VarDictionary>>());
            out.set("level", *level);
            out.set("card", &card_info(&assets, *card).unwrap_or_default());
        }
        if let Service::Card { .. } = service {
            out.set("card", &card_info(&assets, index).unwrap_or_default());
        }
        out
    }

    /// How often a scroll works on a piece of gear, in percent, if one is an Enchanter.
    #[func]
    fn enchanting_chance(&self, scroll: i32, gear: i32) -> f32 {
        let (Some((assets, e)), Some(scroll)) = (self.gear(gear), self.worn_kind(scroll)) else { return 0.0 };
        let Goods::Stackable(s) = &*scroll.1 else { return 0.0 };
        let Some(Service::Enchant { card, .. }) = &s.service else { return 0.0 };
        let Some(class) = assets.class(self.my_job()) else { return 0.0 };
        let rarity = assets.item(*card).map_or(0, |c| if let Goods::Stackable(c) = &*c { c.rarity } else { 0 });
        assets.enchanting.chance(self.sheet.craft.1, &e, rarity, &class.job, self.sheet.grow_type)
    }

    /// The ways to buy a piece of clothing, and the abilities one can choose from.
    #[func]
    fn clothing(&self, index: i32) -> VarDictionary {
        let Some((assets, e)) = self.gear(index) else { return VarDictionary::new() };
        let whole = nx_item_price(dfo_data::Tab::Avatar, e.rarity) as f32;
        let plans = e.plans.iter().enumerate().map(|(i, p)| {
            let share = e.plan(i as u8 + 1).map_or(1.0, |(_, share)| share);
            let letters: PackedStringArray = p.sockets.iter().map(|c| GString::from(&c.to_string())).collect();
            vdict! {
                "days" => p.days, "price" => ((whole * share).ceil() as u32).max(1), "sockets" => &letters,
            }
        });
        let choices: VarArray = e.choices.iter().map(|c| choice_line(&assets, c)).collect();
        vdict! { "plans" => &plans.collect::<Array<VarDictionary>>(), "choices" => &choices }
    }

    /// Running contracts and the like: what they are and when they end, in Unix time.
    #[func]
    fn blessings(&self) -> Array<VarDictionary> {
        let mut out = Array::new();
        let mut add = |name: &str, text: String, until: i64| {
            out.push(&vdict! { "name" => name, "text" => &GString::from(&text), "until" => until });
        };
        for &(kind, until) in &self.sheet.contracts {
            let (name, what) = match ContractKind::ALL.get(usize::from(kind)) {
                Some(ContractKind::Weapon) => ("weapon", format!("Weapons up to {CONTRACT_LEVELS} levels above yours")),
                Some(ContractKind::Armor) => ("armor", format!("Armor up to {CONTRACT_LEVELS} levels above yours")),
                Some(ContractKind::Jewel) => ("jewel", format!("Accessories up to {CONTRACT_LEVELS} levels above yours")),
                Some(ContractKind::Skill) => ("skill", format!("Skills up to {CONTRACT_LEVELS} levels above yours")),
                _ => ("perks", "Carry 50% more; 2 more tokens a day; gold for each level; 10% of candles back".into()),
            };
            add(name, what, until as i64);
        }
        if self.sheet.learning > 0 {
            add("learning", "Dungeons give twice the experience".into(), self.sheet.learning as i64);
        }
        out
    }

    // ---- doing things with them ----

    #[func]
    fn use_on(&mut self, place: u16, on: u16) {
        self.tell(&ToServer::UseOn { place, on });
    }

    #[func]
    fn enchant(&mut self, scroll: u16, on: u16) {
        self.tell(&ToServer::Enchant { scroll, on });
    }

    #[func]
    fn craft(&mut self, place: u16, count: u32) {
        self.tell(&ToServer::Craft { place, count });
    }

    #[func]
    fn produce(&mut self, recipe: i32, count: u32) {
        self.tell(&ToServer::Produce { recipe, count });
    }

    #[func]
    fn compose(&mut self, place: u16, first: u16, second: u16, option: u8) {
        self.tell(&ToServer::Compose { place, pair: [first, second], option });
    }

    #[func]
    fn draw_avatar(&mut self, place: u16) {
        self.tell(&ToServer::DrawAvatar { place });
    }

    #[func]
    fn shout(&mut self, place: u16, text: GString) {
        self.tell(&ToServer::Shout { place, text: text.to_string() });
    }

    #[func]
    fn recover(&mut self) {
        self.tell(&ToServer::Recover);
    }

    #[func]
    fn travel(&mut self, town: i32) {
        self.tell(&ToServer::Travel { town });
    }

    #[func]
    fn command_creature(&mut self, over: bool) {
        let Some(pos) = self.me().and_then(|f| f.pet.as_ref()).map(|p| p.place()) else { return };
        self.tell(&ToServer::Creature { over, pos });
    }

    /// The creature one has along, for the gauge and the bag: what it is called, how far it is from its next level,
    /// how hungry it is, and its skills with the share of their rest that is over, or -1 before it knows them.
    #[func]
    fn creature(&self) -> VarDictionary {
        let worn = self.sheet.worn.iter().find(|(slot, _)| slot == "creature").map(|(_, item)| item.index);
        let (Some(pet), Some(index), Some(assets)) = (&self.sheet.creature, worn, &self.assets) else {
            return VarDictionary::new();
        };
        let Some(creature) = assets.creature(index) else { return VarDictionary::new() };
        let [from, now, to] = pet.exp;
        let mut info = vdict! {
            "index" => index, "name" => &GString::from(&pet.name), "level" => pet.level, "food" => pet.food,
            "exp" => if to > from { (now - from) as f32 / (to - from) as f32 } else { 1.0 },
        };
        let passed = (self.clock - self.sheet_came) as f32;
        let skills = [0, 1].map(|i| {
            let left = pet.rest[i].map(|ms| (ms - passed).max(0.0));
            left.map_or(-1.0, |ms| 1.0 - (ms / creature.skills[i].rest.max(1.0)).min(1.0))
        });
        info.set("skill", skills[0]);
        info.set("over", skills[1]);
        info
    }

    /// The skills a creature knows or will learn: name, what it does, and at which level it knows it. `item` is one
    /// of the bag or worn.
    #[func]
    fn creature_skills(&self, item: VarDictionary) -> Array<VarDictionary> {
        let get = |key: &str| item.get(key).and_then(|v| v.try_to::<i32>().ok()).unwrap_or(0);
        let (Some(assets), Some(creature)) = (&self.assets, self.assets.as_ref().and_then(|a| a.creature(get("index")))) else {
            return Array::new();
        };
        let level = assets.raising.level(get("exp").max(0) as u32, &creature);
        let one = |i: usize| {
            let skill = &creature.skills[i];
            // At first its numbers are those it will have once it learns it.
            let told = skill.told(level.max(skill.from_level), creature.levels[1]);
            vdict! {
                "name" => &GString::from(&skill.name), "text" => &GString::from(&told), "passive" => skill.passive,
                "from" => skill.from_level, "knows" => creature.knows(i == 1, level), "level" => level,
                "rest" => skill.rest / 1000.0,
            }
        };
        (0..2).filter(|i| !creature.skills[*i].name.is_empty()).map(one).collect()
    }

    #[func]
    fn name_creature(&mut self, name: GString) {
        self.tell(&ToServer::NameCreature { name: name.to_string() });
    }

    #[func]
    fn whisper(&mut self, to: GString, text: GString) {
        self.tell(&ToServer::Whisper { to: to.to_string(), text: text.to_string() });
    }

    // ---- trading ----

    #[func]
    fn ask_trade(&mut self, name: GString) {
        self.tell(&ToServer::Trade(TradeStep::Ask { name: name.to_string() }));
    }

    #[func]
    fn answer_trade(&mut self, from: GString, accept: bool) {
        self.tell(&ToServer::Trade(TradeStep::Answer { from: from.to_string(), accept }));
    }

    #[func]
    fn challenge(&mut self, name: GString) {
        self.tell(&ToServer::Challenge { name: name.to_string() });
    }

    #[func]
    fn answer_challenge(&mut self, from: GString, accept: bool) {
        self.tell(&ToServer::AnswerChallenge { from: from.to_string(), accept });
    }

    // ---- guilds ----

    /// Everything about one's guild, or nothing without one.
    #[func]
    fn guild(&self) -> VarDictionary {
        let Some(g) = &self.guild else { return VarDictionary::new() };
        let members: Array<VarDictionary> = g
            .members
            .iter()
            .map(|m| {
                vdict! {
                    "name" => &GString::from(&m.name), "job" => m.job, "grow_type" => m.grow_type, "level" => m.level,
                    "rank" => m.rank, "memo" => &GString::from(&m.memo), "online" => m.place.is_some(),
                    "place" => &GString::from(m.place.as_deref().unwrap_or_default()), "seen" => m.seen as i64,
                }
            })
            .collect();
        let lessons: Array<VarDictionary> = g
            .lessons
            .iter()
            .map(|l| {
                let gives = |n: usize| PackedFloat32Array::from(l.gives[n].as_slice());
                vdict! {
                    "skill" => l.skill, "name" => &GString::from(&l.name), "explain" => &GString::from(&l.explain),
                    "file" => &GString::from(&l.icon.0), "frame" => l.icon.1, "level" => l.level, "most" => l.most,
                    "now" => &gives(0), "then" => &gives(1), "points" => l.points, "gold" => l.gold,
                    "required" => l.required,
                }
            })
            .collect();
        vdict! {
            "name" => &GString::from(&g.name), "mark" => g.mark, "level" => g.level, "exp" => g.exp, "need" => g.need,
            "price" => g.price, "points" => g.points, "fits" => g.fits, "notice" => &GString::from(&g.notice),
            "rank" => g.rank, "letter" => g.letter, "won" => g.wars[0], "lost" => g.wars[1], "members" => &members, "lessons" => &lessons,
        }
    }

    /// Gold to found one.
    #[func]
    fn guild_price(&self) -> i64 {
        self.assets.as_ref().map_or(0, |a| a.guild_price)
    }

    #[func]
    fn look_at_guild(&mut self) {
        self.tell(&ToServer::Guild(GuildStep::Look));
    }

    #[func]
    fn found_guild(&mut self, name: GString, mark: u8) {
        self.tell(&ToServer::Guild(GuildStep::Found { name: name.to_string(), mark }));
    }

    #[func]
    fn invite_to_guild(&mut self, name: GString) {
        self.tell(&ToServer::Guild(GuildStep::Invite { name: name.to_string() }));
    }

    #[func]
    fn answer_guild(&mut self, accept: bool) {
        self.tell(&ToServer::Guild(GuildStep::Answer { accept }));
    }

    #[func]
    fn leave_guild(&mut self) {
        self.tell(&ToServer::Guild(GuildStep::Leave));
    }

    #[func]
    fn expel_from_guild(&mut self, name: GString) {
        self.tell(&ToServer::Guild(GuildStep::Expel { name: name.to_string() }));
    }

    #[func]
    fn rank_in_guild(&mut self, name: GString, rank: u8) {
        self.tell(&ToServer::Guild(GuildStep::Rank { name: name.to_string(), rank }));
    }

    #[func]
    fn set_guild_memo(&mut self, text: GString) {
        self.tell(&ToServer::Guild(GuildStep::Memo { text: text.to_string() }));
    }

    #[func]
    fn set_guild_notice(&mut self, text: GString) {
        self.tell(&ToServer::Guild(GuildStep::Notice { text: text.to_string() }));
    }

    #[func]
    fn set_guild_mark(&mut self, mark: u8) {
        self.tell(&ToServer::Guild(GuildStep::Mark { mark }));
    }

    #[func]
    fn grow_guild(&mut self) {
        self.tell(&ToServer::Guild(GuildStep::Grow));
    }

    #[func]
    fn teach_guild(&mut self, skill: u16) {
        self.tell(&ToServer::Guild(GuildStep::Learn { skill }));
    }

    #[func]
    fn disband_guild(&mut self) {
        self.tell(&ToServer::Guild(GuildStep::Disband));
    }

    #[func]
    fn say_to_guild(&mut self, text: GString) {
        self.tell(&ToServer::Guild(GuildStep::Say { text: text.to_string() }));
    }

    #[func]
    fn write_to_guild(&mut self, text: GString) {
        self.tell(&ToServer::Guild(GuildStep::Write { text: text.to_string() }));
    }

    /// Places in the bag and how many of what lies there.
    #[func]
    fn offer_trade(&mut self, items: VarDictionary, gold: i64) {
        let one = |(place, count): (Variant, Variant)| {
            Some((u16::try_from(place.try_to::<i64>().ok()?).ok()?, u32::try_from(count.try_to::<i64>().ok()?).ok()?))
        };
        let items = items.iter_shared().filter_map(one).collect();
        self.tell(&ToServer::Trade(TradeStep::Offer { items, gold }));
    }

    #[func]
    fn lock_trade(&mut self) {
        self.tell(&ToServer::Trade(TradeStep::Lock));
    }

    #[func]
    fn agree_trade(&mut self) {
        self.tell(&ToServer::Trade(TradeStep::Agree));
    }

    #[func]
    fn cancel_trade(&mut self) {
        self.tell(&ToServer::Trade(TradeStep::Cancel));
    }

    // ---- mail ----

    #[func]
    fn letters(&self) -> Array<VarDictionary> {
        self.letters.iter().map(letter_info).collect()
    }

    #[func]
    fn read_mail(&mut self) {
        self.tell(&ToServer::ReadMail);
    }

    #[func]
    fn send_mail(&mut self, to: GString, text: GString, gold: i64, place: u16, count: u32) {
        self.tell(&ToServer::SendMail { to: to.to_string(), text: text.to_string(), gold, place, count });
    }

    #[func]
    fn take_mail(&mut self, letter: i64) {
        self.tell(&ToServer::TakeMail { letter });
    }

    #[func]
    fn burn_mail(&mut self, letter: i64) {
        self.tell(&ToServer::BurnMail { letter });
    }

    /// The other player under the mouse, by name.
    #[func]
    fn player_at(&self, at: Vector2) -> GString {
        let you = self.place.as_ref().map(|p| p.you);
        let there = |f: &&super::Fighter| {
            let body = Rect2::new(self.on_screen_of(f) - Vector2::new(24.0, 100.0), Vector2::new(48.0, 104.0));
            f.is_player() && Some(f.card.id) != you && body.contains_point(at)
        };
        let found = self.fighters.values().filter(there).max_by(|a, b| self.depth_of(a).total_cmp(&self.depth_of(b)));
        found.map_or(GString::new(), |f| GString::from(&f.card.name))
    }

    /// Another player who is here: name, class and what they wear. Empty if they left.
    #[func]
    fn player_info(&self, name: GString) -> VarDictionary {
        let name = name.to_string();
        let one = self.fighters.values().find(|f| f.is_player() && f.card.name == name);
        let Some(dfo_protocol::Look::Player { job, worn, .. }) = one.map(|f| &f.card.look) else { return VarDictionary::new() };
        let worn: PackedInt32Array = worn.iter().copied().collect();
        vdict! { "name" => &GString::from(&name), "job" => *job, "worn" => &worn }
    }

    /// One's own name, or nothing outside the game.
    #[func]
    fn own_name(&self) -> GString {
        self.me().map_or(GString::new(), |f| GString::from(&f.card.name))
    }
}
