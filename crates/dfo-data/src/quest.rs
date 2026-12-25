//! Quests: who gives them, what they ask for and what they pay.

use crate::{
    Content, List, name,
    stackable::counted,
    tag_name,
    things::{Speaker, who_says},
};
use anyhow::{Context, Result, bail};
use dfo_formats::{Script, Token};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Grade {
    /// Can be done over and over.
    Repeat,
    Common,
    Epic,
    Achievement,
    /// Once a day.
    Daily,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Goal {
    /// Hand over these. Item 0 is gold.
    Bring(Vec<(i32, u32)>),
    /// Finish a dungeon at this difficulty or above; `None` is any.
    Clear { dungeon: Option<i32>, difficulty: Option<u8>, how: Feat },
    Hunt(Vec<Prey>),
    /// Win a certain room, with these characters still alive in it.
    Room { map: i32, rescue: Vec<i32> },
    Meet(i32),
    /// Reach a rank in fights between players.
    Rank(i32),
}

/// What to watch while finishing a dungeon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feat {
    Any,
    Seconds(u32),
    /// Be hit no more often than this.
    Hits(u32),
    Technique(u32),
    Style(u32),
    NoToken,
    /// 1 is alone, more is at least so many.
    Party(u32),
    Score(u32),
}

/// Who has to fall.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Target {
    /// Any monster at all.
    Anyone,
    Monster(i32),
    /// One of those who fight like players.
    Character(i32),
    Object(i32),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Prey {
    pub who: Target,
    pub dungeon: Option<i32>,
    /// Or above; `None` is any.
    pub difficulty: Option<u8>,
    pub count: u32,
}

/// Where a quest's things are found.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Find {
    /// Who has it, or `None` if it is for finishing the dungeon.
    pub who: Option<Target>,
    pub dungeon: Option<i32>,
    /// Exactly this one.
    pub difficulty: Option<u8>,
    pub item: i32,
    pub count: u32,
    /// Percent.
    pub chance: u32,
    /// Nobody gets more than this.
    pub most: Option<u32>,
}

/// A room that takes the place of another while on the quest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Apparition {
    pub dungeon: i32,
    pub difficulty: Option<u8>,
    pub map: i32,
    pub chance: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Reward {
    /// Item 0 is gold, whose amount follows from the quest's level; see [`QuestRules::gold`].
    Items(Vec<(i32, u32)>),
    /// Become this sub-class.
    Class(i32),
    Awakening(i32),
    HellChallenge,
    /// The creature along becomes one of this kind.
    CreatureEvolution(i32),
    ExpertJob(i32),
}

/// Something said in a dungeon to whoever is on the quest.
#[derive(Debug, Clone, PartialEq)]
pub struct Said {
    pub map: i32,
    /// Once the room is won, not on coming in.
    pub won: bool,
    /// Or above.
    pub difficulty: u8,
    pub lines: Vec<(Speaker, String)>,
}

/// A letter that has to do with a quest.
#[derive(Debug, Clone, PartialEq)]
pub struct QuestLetter {
    /// It comes with the quest's end, or else on reaching the level for it.
    pub after: bool,
    pub title: String,
    pub text: String,
    /// Item 0 is gold, and here it is as much as it says.
    pub items: Vec<(i32, u32)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Quest {
    pub name: String,
    pub grade: Grade,
    /// The letter that decides how much it pays.
    pub difficulty: Option<char>,
    /// Who has it, and whom to tell when it is done.
    pub giver: i32,
    pub taker: i32,
    /// Nobody offers it: withdrawn, or part of an event.
    pub withdrawn: bool,
    pub event: bool,
    /// Classes, some with the only sub-class it is for. None is everyone.
    pub jobs: Vec<(String, Option<i32>)>,
    pub grow_type: Option<i32>,
    pub levels: (u32, u32),
    /// All of any one of these must be done before.
    pub after: Vec<Vec<i32>>,
    /// Cannot be had along with these.
    pub against: Vec<i32>,
    /// Handed over on accepting it.
    pub gives: Vec<(i32, u32)>,
    pub goal: Goal,
    pub finds: Vec<Find>,
    pub apparition: Option<Apparition>,
    pub reward: Reward,
    /// One of these comes on top.
    pub choices: Vec<(i32, u32)>,
    /// What there is instead for those who have done all, or any, of some older quests.
    pub instead: Option<(Vec<i32>, bool, Vec<(i32, u32)>)>,
    pub gold_percent: i64,
    /// Leads to a sub-class or an awakening.
    pub job_change: bool,
    /// The kind of creature it is for, and the level it must have reached.
    pub creature: Option<(i32, u8)>,
    /// Otherwise one cannot give it up inside of a dungeon, nor once it is done, as the words of some of them say.
    pub can_give_up: bool,
    /// It only counts for those who are on their own.
    pub alone: bool,
    /// The quest one gets by itself once this one is finished. Its number is one too high in every file that has one,
    /// as if the list had been shorter when they were written: TN-1 names TN-3, which asks for TN-2.
    pub next: Option<i32>,
    /// What its giver says.
    pub offer: String,
    /// What to do, in short.
    pub task: String,
    /// What is said once it is done.
    pub thanks: String,
    /// What its parts are called, for those that have a name of their own.
    pub labels: Vec<String>,
    pub said: Vec<Said>,
    pub letter: Option<QuestLetter>,
    /// This person is not in town as long as it lasts.
    pub missing: Option<i32>,
}

fn ints(tokens: &[Token]) -> Vec<i32> {
    tokens.iter().map_while(Token::as_i64).map(|n| n as i32).collect()
}

/// Scripts write -1 for "any".
fn some(number: i32) -> Option<i32> {
    (number >= 0).then_some(number)
}

fn hard(number: i32) -> Option<u8> {
    some(number).map(|n| n as u8)
}

fn target(kind: i32, index: i32) -> Target {
    match kind {
        _ if index < 0 => Target::Anyone,
        2 => Target::Character(index),
        3 => Target::Object(index),
        _ => Target::Monster(index),
    }
}

impl Quest {
    /// Whether it can be done with these dungeons, items and rooms. Some of the data is for places that are not in the game.
    pub fn possible(&self, there: impl Fn(i32) -> bool, exists: impl Fn(i32) -> bool, room: impl Fn(i32) -> bool) -> bool {
        let there = |dungeon: Option<i32>| dungeon.is_none_or(&there);
        match &self.goal {
            Goal::Bring(things) => things.iter().filter(|(item, _)| *item != 0).all(|(item, _)| {
                let mut places = self.finds.iter().filter(|f| f.item == *item).peekable();
                exists(*item) && (places.peek().is_none() || places.any(|f| there(f.dungeon)))
            }),
            Goal::Clear { dungeon, .. } => there(*dungeon),
            Goal::Hunt(prey) => prey.iter().all(|p| there(p.dungeon)),
            Goal::Room { map, .. } => room(*map),
            Goal::Meet(_) | Goal::Rank(_) => true,
        }
    }

    pub fn load(content: &Content, file: &str) -> Result<Self> {
        let s = content.script(file)?;
        let int = |tag: &str| s.i64(tag).map(|n| n as i32);
        // Closing tags are missing here and there.
        let block = |tag: &str| s.block(tag).or_else(|| s.get(tag)).unwrap_or_default();
        let list = |tag: &str| ints(block(tag));
        let grade = match tag_name(&s, "grade").as_deref() {
            Some("normaly repeat") => Grade::Repeat,
            Some("common unique") => Grade::Common,
            Some("epic") => Grade::Epic,
            Some("achievement") => Grade::Achievement,
            Some("daily") => Grade::Daily,
            other => bail!("unknown grade {other:?}"),
        };
        let giver = int("npc index").context("nobody gives it")?;
        let levels = ints(s.get("level").unwrap_or_default());
        let difficulty = s.str("difficulty").and_then(|d| d.trim().chars().next());
        let instead = block("collision reward int data");
        let instead = instead.iter().position(|t| name(t).is_some()).map(|i| {
            let (before, rest) = instead.split_at(i);
            let before: Vec<i32> = ints(before).into_iter().filter(|q| *q >= 0).collect();
            (before, name(&rest[0]).as_deref() == Some("and"), counted(&rest[1..]))
        });
        let mut finds = Vec::new();
        for (tag, size) in [("clear reward item", 6), ("monster reward item", 7), ("enemy reward item", 8)] {
            for block in s.blocks(tag) {
                finds.extend(ints(block).chunks_exact(size).map(|n| find(n)));
            }
        }
        let first = list("reward int data").first().copied().unwrap_or(0);
        let reward = match tag_name(&s, "reward type").as_deref() {
            Some("grow type") => Reward::Class(first),
            Some("awakening type") => Reward::Awakening(first),
            Some("hell challenge") => Reward::HellChallenge,
            Some("creature evolution") => Reward::CreatureEvolution(first),
            Some("expert job") => Reward::ExpertJob(first),
            _ => Reward::Items(counted(block("reward int data"))),
        };
        let job_change = int("job change quest").unwrap_or(0);
        let can_give_up = int("cant giveup") != Some(1);
        let task = content.tag_text(&s, "condition message");
        // Seven of those one cannot give up have nothing but their words to say so.
        let alone = !can_give_up && ["alone", "on your own"].iter().any(|word| task.contains(word));
        Ok(Self {
            name: content.tag_text(&s, "name"),
            grade,
            difficulty,
            giver,
            taker: int("complete npc index").and_then(some).unwrap_or(giver),
            withdrawn: int("exposed by npc") == Some(0),
            event: int("event") == Some(1),
            jobs: classes(&s),
            grow_type: int("grow type").and_then(some),
            levels: (
                levels.first().map_or(1, |l| (*l).max(1) as u32),
                levels.get(1).map_or(u32::MAX, |l| (*l).max(1) as u32),
            ),
            after: s.blocks("pre required quest").map(ints).filter(|b| !b.is_empty()).collect(),
            against: list("collision quest"),
            gives: counted(block("depend give item")),
            goal: goal(&s, &list("int data"))?,
            finds,
            apparition: match *ints(s.get("appear map").unwrap_or_default()) {
                [dungeon, difficulty, map, chance, ..] if map >= 0 => {
                    Some(Apparition { dungeon, difficulty: hard(difficulty), map, chance: chance.max(0) as u32 })
                }
                _ => None,
            },
            reward,
            choices: counted(block("reward selection int data")),
            instead,
            gold_percent: s.i64("gold multiple").unwrap_or(100),
            job_change: matches!(job_change, 1 | 2),
            creature: int("creature kind").filter(|k| job_change >= 10 && *k > 0).map(|k| (k, int("creature level").unwrap_or(1).max(1) as u8)),
            can_give_up,
            alone,
            next: int("relation quest").and_then(some).map(|n| n - 1),
            offer: content.tag_text(&s, "depend message"),
            task,
            thanks: content.tag_text(&s, "solve message"),
            labels: block("substitutive names").iter().filter_map(|t| content.display(t)).collect(),
            said: s.blocks("dialog").filter_map(|t| Said::read(content, t, giver)).collect(),
            letter: int("mail time").map(|when| QuestLetter {
                after: when == 1,
                title: content.tag_text(&s, "mail title"),
                text: content.tag_text(&s, "mail contents"),
                items: counted(block("mail enclose")),
            }),
            missing: int("delete npc index").and_then(some),
        })
    }

    /// Whether someone of this class and level could have it, whatever was done before.
    pub fn suits(&self, job: &str, grow_type: i32, level: u32) -> bool {
        let fits = |(j, grow): &(String, Option<i32>)| {
            crate::normalize_job(j) == crate::normalize_job(job) && grow.is_none_or(|g| g == grow_type)
        };
        (self.jobs.is_empty() || self.jobs.iter().any(fits))
            && self.grow_type.is_none_or(|g| g == grow_type)
            && (self.levels.0..=self.levels.1).contains(&level)
    }
}

impl Said {
    /// 0, whether it is for the end, the room and difficulty for coming in, 0, 0, the room for the
    /// end, and the words. The rooms and difficulties fit what the quests with them ask for.
    fn read(content: &Content, tokens: &[Token], giver: i32) -> Option<Self> {
        let numbers = ints(tokens);
        let at = |i: usize| numbers.get(i).copied().unwrap_or(0);
        let won = at(1) == 1;
        let words = content.display(tokens.get(numbers.len())?)?;
        let map = if won { at(6) } else { at(2) };
        let lines = who_says(&words, Speaker::Npc(giver));
        Some(Self { map, won, difficulty: hard(at(3)).unwrap_or(0), lines }).filter(|s| s.map > 0 && !s.lines.is_empty())
    }
}

/// Who may have it. `[target character]` lists several classes, each with its sub-class; its last
/// number is -1 everywhere.
fn classes(s: &Script) -> Vec<(String, Option<i32>)> {
    if let Some(list) = s.block("target character") {
        let one = |(i, t): (usize, &Token)| Some((name(t)?, list.get(i + 1).and_then(Token::as_i64).and_then(|n| some(n as i32))));
        return list.iter().enumerate().filter_map(one).collect();
    }
    s.get("job").unwrap_or_default().iter().filter_map(name).filter(|j| j != "all").map(|j| (j, None)).collect()
}

/// Who if anyone, dungeon, difficulty, item, count, chance and most.
fn find(n: &[i32]) -> Find {
    let (who, rest) = match n.len() {
        6 => (None, n),
        7 => (Some(target(1, n[0])), &n[1..]),
        _ => (Some(target(n[1], n[0])), &n[2..]),
    };
    Find {
        who,
        dungeon: some(rest[0]),
        difficulty: hard(rest[1]),
        item: rest[2],
        count: rest[3].max(1) as u32,
        chance: rest[4].max(0) as u32,
        most: some(rest[5]).map(|n| n as u32),
    }
}

fn prey(n: &[i32], kind: i32, count: i32) -> Prey {
    Prey { who: target(kind, n[2]), dungeon: some(n[0]), difficulty: hard(n[1]), count: count.max(1) as u32 }
}

fn goal(s: &Script, n: &[i32]) -> Result<Goal> {
    let at = |i: usize| n.get(i).copied().unwrap_or(0);
    let count = |i: usize| at(i).max(0) as u32;
    Ok(match tag_name(s, "type").as_deref() {
        Some("seeking") => {
            let pairs = n.as_chunks::<2>().0.iter();
            Goal::Bring(pairs.map(|[item, count]| (*item, (*count).max(0) as u32)).collect())
        }
        Some("condition under clear") => Goal::Clear {
            dungeon: some(at(0)),
            difficulty: hard(at(1)),
            how: match s.i64("sub type").unwrap_or(6) {
                0 => Feat::Seconds(count(2)),
                1 => Feat::Hits(count(2)),
                2 => Feat::Technique(count(2)),
                3 => Feat::Style(count(2)),
                4 => Feat::NoToken,
                5 => Feat::Party(count(2)),
                6 => Feat::Any,
                7 => Feat::Score(count(2)),
                other => bail!("unknown condition {other}"),
            },
        },
        Some("hunt monster") => Goal::Hunt(
            n.chunks_exact(4)
                .map(|n| prey(n, 1, n[3]))
                .collect(),
        ),
        Some("hunt enemy") => Goal::Hunt(
            n.chunks_exact(5)
                .map(|n| prey(n, n[3], n[4]))
                .collect(),
        ),
        Some("clear map") => Goal::Room { map: at(0), rescue: n.get(1..).unwrap_or_default().to_vec() },
        Some("meet npc") => Goal::Meet(at(0)),
        Some("pvp rank") => Goal::Rank(at(0)),
        other => bail!("unknown kind {other:?}"),
    })
}

/// What quests pay, from `questParameter.etc`.
#[derive(Debug, Clone, Default)]
pub struct QuestRules {
    percent: HashMap<char, i64>,
    /// Percent for those 7 to 11 levels above the quest, and for those even further.
    green: i64,
    grey: i64,
    exp: Vec<i64>,
    gold: Vec<i64>,
}

impl QuestRules {
    pub fn load(content: &Content) -> Result<Self> {
        let s = content.script("quest/questparameter.etc")?;
        let numbers = |tag: &str| -> Vec<i64> {
            s.block(tag).or_else(|| s.get(tag)).unwrap_or_default().iter().map_while(Token::as_i64).collect()
        };
        let letters = s.block("difficulty").unwrap_or_default().as_chunks::<2>().0.iter();
        Ok(Self {
            percent: letters.filter_map(|[l, n]| Some((l.as_str()?.chars().next()?, n.as_i64()?))).collect(),
            green: s.i64("green level penalty").unwrap_or(100),
            grey: s.i64("grey level penalty").unwrap_or(100),
            exp: numbers("exp reward table"),
            gold: numbers("gold reward table"),
        })
    }

    fn pay(&self, table: &[i64], quest: &Quest, level: u32) -> i64 {
        let Some(base) = table.get(quest.levels.0 as usize).or(table.last()) else { return 0 };
        let letter = quest.difficulty.and_then(|d| self.percent.get(&d)).copied().unwrap_or(100);
        let distance = match level.saturating_sub(quest.levels.0) {
            0..7 => 100,
            7..12 => self.green,
            _ => self.grey,
        };
        base * letter / 100 * distance / 100
    }

    /// For someone of this level.
    pub fn exp(&self, quest: &Quest, level: u32) -> i64 {
        self.pay(&self.exp, quest, level)
    }

    pub fn gold(&self, quest: &Quest, level: u32) -> i64 {
        self.pay(&self.gold, quest, level) * quest.gold_percent / 100
    }
}

/// The long story, told in epic quests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Episode {
    pub number: i32,
    /// 0 if the episode has only one.
    pub part: i32,
    pub name: String,
    pub quests: Vec<i32>,
}

impl Episode {
    pub fn list(content: &Content) -> Result<Vec<Self>> {
        let script = content.script("quest/epicquest.usa.lst")?;
        let episode = |block: &[Token]| {
            let s = Script { tokens: block.to_vec() };
            let number = |i: usize| block.get(i).and_then(Token::as_i64).unwrap_or(0) as i32;
            Self {
                number: number(0),
                part: number(1),
                name: content.tag_text(&s, "episode_name"),
                quests: ints(s.block("epic_index").unwrap_or_default()),
            }
        };
        Ok(script.blocks("episode").map(episode).collect())
    }
}

pub fn quest_list(content: &Content) -> Result<List> {
    content.list("quest/quest.usa.lst")
}
