//! Typed game content, read from the original `Script.pvf` plus any number of
//! mod folders.
//!
//! A mod folder mirrors the archive's layout with the same text format. A file
//! in it replaces the original at that path, or adds a new one; a `.lst` file
//! in it adds to (or re-points) the original list instead of replacing it. So
//! a new class is a new `.chr`, its animations and one line in a list.

mod action;
mod amplify;
mod ani;
mod attack;
mod audio;
mod cash;
mod character;
mod creature;
mod cursor;
mod cutin;
mod duel;
mod emoticon;
mod enchant;
mod guild;
mod dungeon;
mod equipment;
mod fighter;
mod form;
mod goods;
mod gun;
mod lessons;
mod manners;
mod map;
mod monster;
mod particle;
mod powers;
mod quest;
mod region;
mod service;
mod skill;
mod stackable;
mod tables;
mod things;
mod scrap;
mod tree;
mod upgrade;
mod voices;

pub use action::{
    Action, Clause, Command, Deed, Facing, Happening, Kind, Order, Origin, Place, Rank, Side, Spawn, Switch, Term, Trigger,
    Who,
};
pub use amplify::{ABILITIES, Amplify};
pub use ani::{Ani, AniFrame, Box3, DamageType, GraphicEffect};
pub use attack::{AttackInfo, Direction, Element, HitKind, Reaction, Strike};
pub use audio::{AudioTags, Sound};
pub use cash::{CashShop, Sale};
pub use character::{Character, Growth, Stats, WeaponHit};
pub use creature::{Around, Creature, CreatureSkill, Occasion, PERFORMERS, Raising, Chatter, add_performers};
pub use cursor::{Compare, Value};
pub use cutin::CutIn;
pub use duel::{Arena, Duels};
pub use emoticon::Emoticon;
pub use enchant::{ENCHANTING, Enchanting};
pub use lessons::{Lesson, Lessons};
pub use manners::Manners;
pub use guild::{GuildRules, GuildSkill};
pub use dungeon::{Climber, DOWN, Dungeon, Equality, Evening, Hell, LEFT, Maze, RIGHT, Tower, TowerLine, TowerRewards, Town, TownArea, UP, WorldMap};
pub use equipment::{Choice, EquipLayer, Equipment, Plan, fill_image_name};
pub use fighter::{Cue, Fighter, Key, KeyStep, Keys, Line, Until, fighter_list, unanswered};
pub use form::Form;
pub use goods::{Goods, GoodsList, Tab};
pub use gun::Gun;
pub use map::{CELL, Layer, Inside, Map, MapFighter, MapIndex, MapMonster, MapObject, MoveArea, Prop, SKY, TILE_COLUMNS, Tile};
pub use monster::{Leap, Looks, MindFiles, Minds, Monster, Range, TARGETING, Throw};
pub use particle::{Change, Landing, Particle, Path as TravelPath, Thrown, Travel};
pub use powers::{Answer, Moment, Only, Outcome, Powers, SkillChange, SkillPart, Whom};
pub use quest::{Apparition, Episode, Feat, Find, Goal, Grade, Prey, Quest, QuestLetter, QuestRules, Reward, Said, Target, quest_list};
pub use region::{MapPart, MapWorld, RegionMap, portraits};
pub use service::{CANDLE, CONTRACT_LEVELS, Composer, Contract, ContractKind, Draw, Lucky, Prize, Reseal, Service};
pub use skill::{Skill, SkillMode};
pub use stackable::{Effect, Prices, Shop, Stackable};
pub use tables::{Difficulty, MonsterBase, StatusTimes, Tables};
pub use things::{Dialog, End, Homing, Npc, Object, Pass, Speaker, Speech, Wear, who_says};
pub use tree::{Amount, Ask, Node, Tree};
pub use scrap::Scraps;
pub use upgrade::{Attempt, Aura, Failure, Raise, Shine, Upgrades};
pub use voices::Voices;

use anyhow::{Context, Result, bail};
use dfo_formats::{Pvf, Script, Token, normalize_path};
use std::{
    collections::{BTreeMap, HashMap},
    path::{Path, PathBuf},
    sync::OnceLock,
};

/// Index number to script path, relative to the archive root.
pub type List = BTreeMap<i32, String>;

pub struct Content {
    pvf: Pvf,
    mods: Vec<PathBuf>,
    strings: OnceLock<HashMap<(u32, String), String>>,
}

impl Content {
    /// Later mods win over earlier ones.
    pub fn open(client: impl AsRef<Path>, mods: Vec<PathBuf>) -> Result<Self> {
        for dir in &mods {
            if !dir.is_dir() {
                bail!("mod folder not found: {}", dir.display());
            }
        }
        Ok(Self { pvf: Pvf::open(client.as_ref().join("Script.pvf"))?, mods, strings: OnceLock::new() })
    }

    pub fn pvf(&self) -> &Pvf {
        &self.pvf
    }

    fn mod_files<'a>(&'a self, path: &'a str) -> impl DoubleEndedIterator<Item = PathBuf> + 'a {
        self.mods.iter().map(move |dir| dir.join(path)).filter(|file| file.is_file())
    }

    pub fn exists(&self, path: &str) -> bool {
        let path = normalize_path(path);
        self.mod_files(&path).next().is_some() || self.pvf.find(&path).is_some()
    }

    pub fn text(&self, path: &str) -> Result<String> {
        let path = normalize_path(path);
        if let Some(file) = self.mod_files(&path).next_back() {
            return std::fs::read_to_string(&file).with_context(|| file.display().to_string());
        }
        Ok(self.pvf.text(&path)?)
    }

    pub fn script(&self, path: &str) -> Result<Script> {
        Ok(Script::parse(&self.text(path)?))
    }

    /// Read a `.lst` whose paths are relative to its own folder. Mods add to it: with lines like its own, or with
    /// ``[from] `other.lst` first last ... [/from]``, which takes what the game itself has under these numbers in
    /// another list of the same folder.
    pub fn list(&self, path: &str) -> Result<List> {
        let path = normalize_path(path);
        let mut texts = Vec::new();
        if self.pvf.find(&path).is_some() {
            texts.push(self.pvf.text(&path)?);
        }
        for file in self.mod_files(&path) {
            texts.push(std::fs::read_to_string(&file).with_context(|| file.display().to_string())?);
        }
        if texts.is_empty() {
            bail!("list not found: {path}");
        }
        let mut list = List::new();
        for text in texts {
            let script = Script::parse(&text);
            for pair in script.tokens.windows(2) {
                if let [Token::Int(index), Token::Str(file)] = pair {
                    list.insert(*index as i32, resolve(&path, file));
                }
            }
            for part in script.blocks("from") {
                let other = part.first().and_then(Token::as_str).with_context(|| format!("{path}: from which list?"))?;
                let other = resolve(&path, other);
                let theirs = Script::parse(&self.pvf.text(&other)?);
                let numbers: Vec<i64> = part.iter().filter_map(Token::as_i64).collect();
                let wanted = |n: &i64| numbers.chunks_exact(2).any(|r| (r[0]..=r[1]).contains(n));
                for pair in theirs.tokens.windows(2) {
                    if let [Token::Int(index), Token::Str(file)] = pair
                        && wanted(index)
                    {
                        list.insert(*index as i32, resolve(&other, file));
                    }
                }
            }
        }
        Ok(list)
    }

    fn strings(&self) -> &HashMap<(u32, String), String> {
        self.strings.get_or_init(|| {
            let mut all = HashMap::new();
            for (table, path) in self.list("string.usa.lst").unwrap_or_default() {
                let mut texts: Vec<String> = self.pvf.text(&path).into_iter().collect();
                texts.extend(self.mod_files(&path).filter_map(|file| std::fs::read_to_string(file).ok()));
                for line in texts.iter().flat_map(|text| text.lines()) {
                    if let Some((key, value)) = line.split_once('>').filter(|_| !line.starts_with("//")) {
                        all.insert((table as u32, key.trim().to_owned()), value.to_owned());
                    }
                }
            }
            all
        })
    }

    /// English text for a string or a `<table::key>` reference.
    pub fn display(&self, token: &Token) -> Option<String> {
        match token {
            Token::Str(text) => Some(unescape(text)),
            Token::Ref(table, key) => self.strings().get(&(*table, key.clone())).map(|t| unescape(t)),
            _ => None,
        }
    }

    pub fn tag_text(&self, script: &Script, tag: &str) -> String {
        script.get(tag).and_then(|v| self.display(v.first()?)).unwrap_or_default()
    }
}

/// Text in scripts writes line breaks as `\n`, and sometimes a needless backslash before quotes.
fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match (c, chars.peek()) {
            ('\\', Some('n')) => {
                out.truncate(out.trim_end_matches(' ').len());
                out.push('\n');
                chars.next();
                while chars.next_if_eq(&' ').is_some() {}
            }
            ('\\', Some('\'' | '"')) => {}
            _ => out.push(c),
        }
    }
    out
}

/// Resolve `file` against the folder that holds the script `from`.
pub fn resolve(from: &str, file: &str) -> String {
    let file = normalize_path(file.trim());
    let mut parts: Vec<&str> = from.split('/').collect();
    parts.pop();
    for part in file.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    parts.join("/")
}

/// The file behind a picture's name. Pictures of worn things name the thing's file; numbers for the holes in an image's
/// name come after a `#`.
pub fn real_file(picture: &str) -> String {
    match picture.split_once('#') {
        _ if picture.starts_with("worn/") => {
            let file = picture.split_once("/equipment/").map_or("", |(_, file)| file.trim_end_matches(".ani"));
            format!("equipment/{file}")
        }
        Some((file, _)) => format!("{file}.ani"),
        None => picture.to_owned(),
    }
}

/// Scripts spell the same class `at gunner` and `atgunner`.
pub fn normalize_job(job: &str) -> String {
    job.to_lowercase().replace([' ', '_'], "")
}

/// `` `[no element]` `` without the quotes and brackets.
pub fn name(token: &Token) -> Option<String> {
    Some(token.as_str()?.trim().trim_start_matches('[').trim_end_matches(']').to_lowercase())
}

pub(crate) fn tag_name(script: &Script, tag: &str) -> Option<String> {
    name(script.get(tag)?.first()?)
}

/// Every string of a `[tag] ... [/tag]` block, as paths next to `from`.
/// Empty entries stay as `None` because code refers to them by position.
pub(crate) fn paths(script: &Script, from: &str, tag: &str) -> Vec<Option<String>> {
    let values = script.block(tag).or_else(|| script.get(tag)).unwrap_or_default();
    let strings = values.iter().filter_map(Token::as_str);
    strings.map(|s| (!s.trim().is_empty()).then(|| resolve(from, s))).collect()
}

pub(crate) fn path(script: &Script, from: &str, tag: &str) -> Option<String> {
    script.str(tag).filter(|s| !s.trim().is_empty()).map(|s| resolve(from, s))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unescapes_text() {
        assert_eq!(unescape(r"That\'s one \n two\n\n three"), "That's one\ntwo\n\nthree");
    }

    #[test]
    fn resolves_relative_paths() {
        let stay = resolve("monster/goblin/goblin.mob", "Animation_Goblin\\Stay.ani");
        assert_eq!(stay, "monster/goblin/animation_goblin/stay.ani");
        assert_eq!(resolve("a/b/c.map", "../x/./y.til"), "a/x/y.til");
        assert_eq!(resolve("top.lst", "A/B.str"), "a/b.str");
    }
}
