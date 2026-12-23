//! What the interface needs to know about quests. Their texts come from the files;
//! only how far one is with them comes from the server.

use super::{DfoGame, on_screen};
use crate::{assets::Assets, stage::Person};
use dfo_data::{Goal, Grade, Quest, Reward, Speaker, Target, who_says};
use dfo_protocol::{PlaceKind, ToServer};
use godot::prelude::*;

/// Colours of names by how far below the player's level a quest is (the original's code at 00540e70).
const NAMES: [(u32, [u8; 3]); 4] = [(3, [255, 50, 50]), (7, [255, 213, 3]), (12, [62, 181, 2]), (u32::MAX, [170, 170, 170])];
/// Pictures of `npcquest.img`: the light, and after it the sign itself.
mod sign {
    pub const DONE: i32 = 8;
    pub const JOB_CHANGE: i32 = 6;
    pub const AWAKENING: i32 = 16;
    pub const CREATURE: i32 = 18;
    pub const DAILY: i32 = 26;
    pub const EVENT: i32 = 20;
    pub const EPIC: i32 = 0;
    pub const NEW_EPIC: i32 = 24;
    pub const ORDINARY: i32 = 2;
    pub const NEW_ORDINARY: i32 = 22;
}

/// The little picture that says what sort of quest it is, in `quest_tag.img`.
fn tag(q: &Quest) -> i32 {
    match (&q.reward, q.grade) {
        _ if q.event => 9,
        (Reward::Class(_), _) => 4,
        (Reward::CreatureEvolution(_), _) => 8,
        (_, Grade::Daily) => 11,
        (_, Grade::Epic) => 0,
        (_, Grade::Achievement) => 7,
        (_, Grade::Repeat) => 2,
        _ => 1,
    }
}

impl DfoGame {
    fn is_new(&self, quest: i32) -> bool {
        !self.quests_seen.contains(&quest)
    }

    /// The sign over someone who has something to do with quests (00496890).
    fn sign(&self, assets: &Assets, person: &Person) -> Option<i32> {
        let done = |s: &&dfo_protocol::QuestState| s.ready && assets.quest(s.quest).is_some_and(|q| q.taker == person.index);
        if self.sheet.quests.iter().any(|s| done(&s)) {
            return Some(sign::DONE);
        }
        let offers: Vec<_> = self.quests.offered.iter().filter_map(|n| Some((*n, assets.quest(*n)?))).collect();
        let here: Vec<_> = offers.iter().filter(|(_, q)| q.giver == person.index).collect();
        if here.is_empty() {
            return None;
        }
        // With something old among them, only the long story and what is for today show.
        let fresh = here.iter().all(|(_, q)| q.levels.0 + 10 >= self.sheet.level);
        let any = |wanted: &dyn Fn(&Quest) -> bool| here.iter().any(|(_, q)| wanted(q));
        let new = |wanted: &dyn Fn(&Quest) -> bool| here.iter().any(|(n, q)| wanted(q) && self.is_new(*n));
        let epic = |q: &Quest| q.grade == Grade::Epic;
        let ordinary = |q: &Quest| matches!(q.grade, Grade::Common | Grade::Repeat);
        match () {
            _ if fresh && any(&|q| q.event) => Some(sign::EVENT),
            _ if fresh && any(&|q| matches!(q.reward, Reward::Class(_))) => Some(sign::JOB_CHANGE),
            _ if fresh && any(&|q| matches!(q.reward, Reward::Awakening(_))) => Some(sign::AWAKENING),
            _ if fresh && any(&|q| matches!(q.reward, Reward::CreatureEvolution(_))) => Some(sign::CREATURE),
            _ if any(&|q| q.grade == Grade::Daily) => Some(sign::DAILY),
            _ if any(&epic) => Some(if new(&epic) { sign::NEW_EPIC } else { sign::EPIC }),
            _ if new(&ordinary) => Some(sign::NEW_ORDINARY),
            _ if fresh => Some(sign::ORDINARY),
            _ => None,
        }
    }

    /// Whoever a quest is about is not in town until they are found.
    pub(super) fn miss_people(&mut self) {
        let Some(assets) = self.assets.clone() else { return };
        let town = matches!(self.place.as_ref().map(|p| &p.kind), Some(PlaceKind::Town { .. }));
        let under_way = self.sheet.quests.iter().filter(|s| town && !s.ready);
        let who: Vec<i32> = under_way.filter_map(|s| assets.quest(s.quest)?.missing).collect();
        if let Some(stage) = &mut self.stage {
            stage.miss(&who);
        }
    }

    /// Words as they are said, one line after the other.
    pub(super) fn speech(&self, words: &str, own: Speaker) -> Array<VarDictionary> {
        who_says(words, own).iter().map(|l| self.line(l)).collect()
    }

    /// Words to read, with the names of those who break in.
    fn story(&self, words: &str, own: Speaker) -> GString {
        let read = |(who, text): (Speaker, String)| if who == own { text } else { format!("{}: {text}", self.name_of(who)) };
        let lines: Vec<String> = who_says(words, own).into_iter().map(read).collect();
        GString::from(&lines.join("\n"))
    }

    /// What has to be done, part by part: in words, and how many.
    fn parts(&self, assets: &Assets, q: &Quest) -> Vec<(String, u32)> {
        let mut parts = self.plain_parts(assets, q);
        for (part, label) in parts.iter_mut().zip(&q.labels) {
            part.0 = label.trim().to_owned();
        }
        parts
    }

    fn plain_parts(&self, assets: &Assets, q: &Quest) -> Vec<(String, u32)> {
        match &q.goal {
            Goal::Bring(things) => {
                let name = |item: i32| assets.item(item).map_or_else(|| "Gold".to_owned(), |i| i.name().to_owned());
                things.iter().map(|(item, count)| (name(*item), *count)).collect()
            }
            Goal::Hunt(prey) => {
                let name = |who: Target| match who {
                    Target::Anyone => "Monsters".to_owned(),
                    Target::Monster(n) => assets.monster_name(n),
                    Target::Character(n) => assets.fighter_name(n),
                    Target::Object(n) => assets.object(n).map(|o| o.name).unwrap_or_default(),
                };
                prey.iter().map(|p| (name(p.who), p.count)).collect()
            }
            Goal::Rank(rank) => vec![("Duel Rank".to_owned(), (*rank).max(0) as u32)],
            _ => vec![(String::new(), 1)],
        }
    }
}

fn things(list: &[(i32, u32)]) -> Array<Vector2i> {
    list.iter().map(|(item, count)| Vector2i::new(*item, *count as i32)).collect()
}

#[godot_api(secondary)]
impl DfoGame {
    #[func]
    fn accept_quest(&mut self, quest: i32) {
        self.tell(&ToServer::AcceptQuest { quest });
    }

    #[func]
    fn finish_quest(&mut self, quest: i32, choice: u8) {
        self.tell(&ToServer::FinishQuest { quest, choice });
    }

    #[func]
    fn abandon_quest(&mut self, quest: i32) {
        self.tell(&ToServer::AbandonQuest { quest });
    }

    /// Tell the server about a conversation, which some quests ask for.
    #[func]
    fn talk_to(&mut self, npc: i32) {
        self.tell(&ToServer::Talk { npc });
        let Some(assets) = self.assets.clone() else { return };
        let theirs = |n: &&i32| assets.quest(**n).is_some_and(|q| q.giver == npc);
        let seen: Vec<i32> = self.quests.offered.iter().filter(theirs).copied().collect();
        self.quests_seen.extend(seen);
    }

    /// Quests one is on: number, how many of each thing, and whether all is done.
    #[func]
    fn active_quests(&self) -> Array<VarDictionary> {
        let one = |s: &dfo_protocol::QuestState| {
            let progress: PackedInt32Array = s.progress.iter().map(|n| *n as i32).collect();
            vdict! { "quest" => s.quest, "progress" => &progress, "ready" => s.ready }
        };
        self.sheet.quests.iter().map(one).collect()
    }

    /// All currently available quests across the world (Epic first, then level desc).
    #[func]
    fn offered_quests(&self) -> PackedInt32Array {
        let Some(assets) = &self.assets else { return PackedInt32Array::new() };
        let mut offered: Vec<_> = self.quests.offered.iter().filter_map(|n| Some((*n, assets.quest(*n)?))).collect();
        offered.sort_by_key(|(n, q)| (q.grade != Grade::Epic, std::cmp::Reverse(q.levels.0), *n));
        offered.into_iter().map(|(n, _)| n).collect()
    }

    /// All completed quest IDs.
    #[func]
    fn completed_quests(&self) -> PackedInt32Array {
        self.quests.done.iter().copied().collect()
    }

    /// What one can talk about with somebody: quests done for them, offered by them, and
    /// still to be done for them. The long story comes first.
    #[func]
    fn quests_with(&self, npc: i32) -> VarDictionary {
        let Some(assets) = &self.assets else { return VarDictionary::new() };
        let taken = |ready: bool| -> PackedInt32Array {
            let theirs = |n: i32| assets.quest(n).is_some_and(|q| q.taker == npc);
            self.sheet.quests.iter().filter(|s| s.ready == ready && theirs(s.quest)).map(|s| s.quest).collect()
        };
        let mut offered: Vec<_> = self.quests.offered.iter().filter_map(|n| Some((*n, assets.quest(*n)?))).collect();
        offered.retain(|(_, q)| q.giver == npc);
        offered.sort_by_key(|(n, q)| (q.grade != Grade::Epic, std::cmp::Reverse(q.levels.0), *n));
        let offered: PackedInt32Array = offered.into_iter().map(|(n, _)| n).collect();
        vdict! { "ready" => &taken(true), "offered" => &offered, "waiting" => &taken(false) }
    }

    /// Signs over people's heads: the middle of the lower edge, and the picture's number.
    #[func]
    fn quest_signs(&self) -> Array<VarDictionary> {
        let (Some(assets), Some(stage)) = (&self.assets, &self.stage) else { return Array::new() };
        let one = |p: &Person| {
            let frame = self.sign(assets, p)?;
            let at = on_screen([p.pos[0], p.pos[1], 0.0], self.camera) - Vector2::new(0.0, p.height(assets) + 4.0);
            Some(vdict! { "at" => at, "frame" => frame })
        };
        stage.people.iter().filter_map(one).collect()
    }

    /// Everything the interface shows about a quest, for someone of the player's level.
    #[func]
    fn quest(&self, index: i32) -> VarDictionary {
        let Some(assets) = &self.assets else { return VarDictionary::new() };
        let Some(q) = assets.quest(index) else { return VarDictionary::new() };
        let level = self.sheet.level;
        let below = level.saturating_sub(q.levels.0);
        let [r, g, b] = NAMES.iter().find(|(under, _)| below < *under).map_or([170; 3], |(_, c)| *c);
        let done = |n: &i32| self.quests.done.contains(n);
        let instead = q.instead.as_ref().filter(|(before, all, _)| {
            if *all { before.iter().all(done) } else { before.iter().any(done) }
        });
        let given = match (&q.reward, instead) {
            (Reward::Items(_), Some((.., items))) => items.as_slice(),
            (Reward::Items(items), None) => items.as_slice(),
            _ => &[],
        };
        let gold = if given.iter().any(|(item, _)| *item == 0) { assets.quest_rules.gold(&q, level) } else { 0 };
        let given: Vec<(i32, u32)> = given.iter().filter(|(item, _)| *item != 0).copied().collect();
        let mut parts: Array<VarDictionary> = Array::new();
        for (text, count) in self.parts(assets, &q) {
            parts.push(&vdict! { "text" => &GString::from(&text), "count" => count });
        }
        let episode = assets.episodes.iter().find_map(|e| {
            let i = e.quests.iter().position(|n| *n == index)?;
            let part = if e.part > 0 { format!("{}_{}", e.number, e.part) } else { e.number.to_string() };
            Some(format!("[EP {part}] {} ({}/{})", q.name, i + 1, e.quests.len()))
        });
        let taker = assets.npc(q.taker);
        let (by, to) = (Speaker::Npc(q.giver), Speaker::Npc(q.taker));
        let giver = assets.npc(q.giver);
        let face = taker.as_ref().and_then(|n| n.tiny_face.clone());
        let giver_face = giver.as_ref().and_then(|n| n.tiny_face.clone());
        let grade_name = match (&q.reward, q.grade) {
            _ if q.event => "event",
            (Reward::Class(_), _) => "adv",
            (Reward::Awakening(_), _) => "awaken",
            (_, Grade::Epic) => "epic",
            (_, Grade::Repeat) => "repeat",
            (_, Grade::Daily) => "daily",
            (_, Grade::Achievement) => "achievement",
            _ => "general",
        };
        let nx_reward: u32 = if q.grade == Grade::Epic || matches!(q.reward, Reward::Class(_) | Reward::Awakening(_)) {
            100
        } else {
            50
        };
        vdict! {
            "name" => &GString::from(&q.name), "title" => &GString::from(episode.as_ref().unwrap_or(&q.name)),
            "level" => q.levels.0, "color" => Color::from_rgba8(r, g, b, 255), "tag" => tag(&q),
            "grade" => grade_name,
            "giver" => q.giver, "taker" => q.taker,
            "giver_name" => &GString::from(giver.as_ref().map_or("", |n| n.name.as_str())),
            "giver_face" => &self.icon(giver_face.as_ref()),
            "taker_name" => &GString::from(taker.as_ref().map_or("", |n| n.name.as_str())), "face" => &self.icon(face.as_ref()),
            "offer" => &self.story(&q.offer, by), "task" => &GString::from(&q.task), "thanks" => &self.story(&q.thanks, to),
            "offer_lines" => &self.speech(&q.offer, by), "thanks_lines" => &self.speech(&q.thanks, to),
            "can_give_up" => q.can_give_up, "parts" => &parts,
            "exp" => assets.quest_rules.exp(&q, level), "gold" => gold, "nx" => nx_reward,
            "given" => &things(&given), "choices" => &things(&q.choices),
        }
    }
}
