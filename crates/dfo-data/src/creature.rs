use crate::{Content, List, resolve};
use anyhow::{Context, Result};
use dfo_formats::{Script, Token};

/// The small companion of whoever wears one.
#[derive(Debug, Clone, Default)]
pub struct Creature {
    pub name: String,
    pub stay: String,
    /// Those that fly have none and only ever hover.
    pub walk: Option<String>,
    pub run: Option<String>,
    /// How it answers when it is called.
    pub response: Option<String>,
    pub response_sound: Option<String>,
    /// Pictures under and over it, as it stays, walks, runs and answers.
    pub under: [Option<String>; 4],
    pub over: [Option<String>; 4],
    /// How far above the ground it flies, 0 for those on foot.
    pub height: f32,
    /// Pixels a second along x and y.
    pub speed: [f32; 2],
    /// It looks where it goes.
    pub turns: bool,
    /// Moves its picture in the bag.
    pub shift: [f32; 2],
    /// Its skill and its greater one.
    pub skills: [CreatureSkill; 2],
    /// Numbers that only code gives a meaning.
    pub numbers: Vec<f32>,
    /// What only its own skill has it say.
    pub words: Vec<String>,
    /// It hatches or grows up at the first of these and learns nothing after the second.
    pub levels: [u8; 2],
    /// Levels of its owner above this one make it no stronger.
    pub owner_most: u8,
    /// What it grows into, from which level on, and whether that takes a quest.
    pub grows: Option<(i32, u8, bool)>,
    /// Which of the red, blue and green artifacts it can wear.
    pub artifacts: [bool; 3],
}

#[derive(Debug, Clone, Default)]
pub struct CreatureSkill {
    pub name: String,
    pub text: String,
    /// It does something of its own accord rather than on command.
    pub passive: bool,
    /// How long it has to rest, in milliseconds.
    pub rest: f32,
    /// See `Raising::mana`.
    pub mana: f32,
    pub from_level: u8,
    /// In percent.
    pub piercing: f32,
    /// Pairs of what it is at the first level and at the last.
    pub values: Vec<f32>,
}

impl CreatureSkill {
    /// Its numbers at a level from 1 to `most`.
    pub fn at(&self, level: u8, most: u8) -> Vec<f32> {
        let share = f32::from(level.max(1) - 1) / f32::from(most.max(2) - 1);
        self.values.chunks(2).map(|pair| pair[0] + (pair[pair.len() - 1] - pair[0]) * share.min(1.0)).collect()
    }

    /// Its description with the numbers filled in.
    pub fn told(&self, level: u8, most: u8) -> String {
        let mut parts = self.text.split("%d");
        let mut told = parts.next().unwrap_or_default().to_owned();
        let values = self.at(level, most);
        // Where a number is written out instead, it is the first: how long something lasts.
        let written = values.len().saturating_sub(self.text.matches("%d").count());
        for (part, value) in parts.zip(values.into_iter().skip(written).chain(std::iter::repeat(0.0))) {
            told += &format!("{}{part}", value.abs().round());
        }
        told.replace("%%%%", "%").replace("%%", "%")
    }
}

/// Things that creatures do are played by objects of these numbers: twice the species, and one more for the greater
/// skill.
pub const PERFORMERS: i32 = 1_000_000;

/// Add them to the list of objects. Their files are the creatures', with a word that says which skill is meant.
pub fn add_performers(content: &Content, objects: &mut List) {
    let Ok(species) = content.list("creature/creature.usa.lst") else { return };
    for (index, file) in &species {
        for (over, word) in [(0, "#skill"), (1, "#overskill")] {
            objects.insert(PERFORMERS + index * 2 + over, format!("{file}{word}"));
        }
    }
}

fn word<'a>(s: &'a Script, tag: &str) -> Option<&'a str> {
    s.get(tag)?.first().and_then(Token::as_str).map(str::trim).filter(|w| !w.is_empty())
}

/// The script of an object that looks and strikes like a creature using a skill.
pub(crate) fn performer(content: &Content, file: &str, skill: &str) -> Result<Script> {
    let s = content.script(file)?;
    let over = skill == "overskill";
    let place = |tag: &str| word(&s, tag).map(|w| format!("`{w}`"));
    let list = |tag: &str| -> Vec<&str> {
        s.block(tag).unwrap_or_default().iter().filter_map(Token::as_str).map(str::trim).collect()
    };
    let name = if over { "over skill" } else { "skill" };
    // Passive ones have no motion for it.
    let motion = place(&format!("{name} motion")).or_else(|| place("basic motion")).context("it has no animation")?;
    let mut text =
        format!("[width] 20 20\n[layer] `[normal]`\n[pass type] `[pass all]`\n[basic motion] {motion}\n");
    let attacks = list("attack info");
    if let Some(own) = attacks.get(usize::from(over)).filter(|a| !a.is_empty()) {
        text += &format!("[attack info] `{own}`\n");
    }
    let mut block = |tag: &str, words: &[&str]| {
        let words: Vec<String> = words.iter().map(|w| format!("`{w}`")).collect();
        text += &format!("[{tag}] {} [/{tag}]\n", words.join(" "));
    };
    block("etc attack info", &attacks);
    block("etc motion", &list("etc motion"));
    let sides = [("under", -1), ("over", 1)];
    let pictures: Vec<String> = sides
        .iter()
        .filter_map(|(side, layer)| Some(format!("{} {layer}", place(&format!("{name} {side} effect"))?)))
        .collect();
    if !pictures.is_empty() {
        text += &format!("[add object effect] {} [/add object effect]\n", pictures.join(" "));
    }
    Ok(Script::parse(&text))
}

impl Creature {
    pub fn load(content: &Content, file: &str) -> Result<Self> {
        let s = content.script(file)?;
        let number = |tag: &str| s.f64(tag).unwrap_or(0.0) as f32;
        let ani = |tag: &str| Some(resolve(file, word(&s, tag)?)).filter(|p| content.exists(p));
        let numbers = |tag: &str| -> Vec<f32> {
            s.block(tag).or_else(|| s.get(tag)).unwrap_or_default().iter().filter_map(Token::as_f64).map(|n| n as f32).collect()
        };
        // Straight and slanting for x, then the same for y.
        let speed = numbers("move speed");
        let words = s.block("skill string").unwrap_or_default();
        let words: Vec<String> = words.iter().map(|t| content.display(t).unwrap_or_default()).collect();
        let piercing = numbers("piercing");
        let skill = |over: usize| {
            let tag = ["skill", "over skill"][over];
            CreatureSkill {
                name: words.get(over * 2).cloned().unwrap_or_default(),
                text: words.get(over * 2 + 1).cloned().unwrap_or_default(),
                passive: word(&s, &format!("{tag} type")).is_some_and(|k| k.contains("passive")),
                rest: number(&format!("{tag} recovery time")),
                mana: number(&format!("{tag} mp")),
                from_level: if over == 1 { number("learn overskill level") as u8 } else { 1 },
                piercing: piercing.get(over * 2).copied().unwrap_or(0.0),
                values: numbers(&format!("{tag} level values")),
            }
        };
        let sides = |side: &str| {
            ["basic", "walk", "run", "response"].map(|motion| ani(&format!("{motion} {side} effect")))
        };
        let next = s.i64("evolution creature id").unwrap_or(0) as i32;
        let slots: Vec<&str> = s.block("artifact slot").unwrap_or_default().iter().filter_map(Token::as_str).collect();
        Ok(Self {
            name: content.tag_text(&s, "name"),
            stay: ani("basic motion").context("it has no animation")?,
            walk: ani("walk motion"),
            run: ani("run motion"),
            response: ani("response motion"),
            response_sound: word(&s, "response sound tag").map(str::to_owned),
            under: sides("under"),
            over: sides("over"),
            height: number("floating height"),
            speed: [speed.first().copied().unwrap_or(286.0), speed.get(2).copied().unwrap_or(114.0)],
            turns: s.i64("direction correct").unwrap_or(1) != 0,
            shift: [number("revision x"), number("revision y")],
            skills: [skill(0), skill(1)],
            numbers: numbers("int data"),
            words: s.block("string data").unwrap_or_default().iter().filter_map(|t| content.display(t)).collect(),
            levels: [number("start level").max(1.0) as u8, s.f64("max level").unwrap_or(50.0) as u8],
            owner_most: s.f64("parent max level").unwrap_or(50.0) as u8,
            grows: (next > 0).then(|| (next, number("evolution level") as u8, number("evolution quest") == 1.0)),
            artifacts: ["red", "blue", "green"].map(|c| slots.contains(&c)),
        })
    }

    /// Whether it knows its skill, or its greater one, at this level.
    pub fn knows(&self, over: bool, level: u8) -> bool {
        let skill = &self.skills[usize::from(over)];
        // Some have words for one skill only, and those of the card game for none.
        (!over || !skill.name.is_empty()) && level >= skill.from_level
    }
}

/// What all of them have in common.
#[derive(Debug, Clone)]
pub struct Raising {
    /// Experience that each level after the first takes, in all.
    pub levels: Vec<u32>,
    /// Being out takes one point of being fed in so many seconds, and resting gives one in so many.
    pub hunger_s: f32,
    pub rest_s: f32,
    /// For `strength` and `mana`.
    damage: [f32; 7],
    mana: [f32; 3],
    /// Between two things it says for no reason, in seconds: in town and in a dungeon.
    pub chatter_s: [[f32; 2]; 2],
    /// It does not answer again for so long after it was called.
    pub answer_ms: f32,
}

impl Raising {
    pub fn load(content: &Content) -> Result<Self> {
        let s = content.script("creature/common/creaturecommon.cre")?;
        let block = |tag: &str| -> Vec<f32> {
            s.block(tag).unwrap_or_default().iter().filter_map(Token::as_f64).map(|n| n as f32).collect()
        };
        let pair = |tag: &str| {
            let n = s.numbers(tag).unwrap_or_default();
            [0, 1].map(|i| n.get(i).copied().unwrap_or(5.0) as f32)
        };
        let number = |tag: &str| s.f64(tag).with_context(|| format!("no {tag}")).map(|n| n as f32);
        let levels = content.script("creature/exptable.tbl")?;
        Ok(Self {
            levels: levels.tokens.iter().filter_map(Token::as_i64).map(|n| n as u32).collect(),
            hunger_s: number("second per fill point spend")?,
            rest_s: number("second per fill point charge")?,
            damage: block("damage").try_into().ok().context("no damage")?,
            mana: block("mana").try_into().ok().context("no mana")?,
            chatter_s: [pair("ambient in room list"), pair("ambient in main game")],
            answer_ms: number("response delay")?,
        })
    }

    pub fn level(&self, exp: u32, creature: &Creature) -> u8 {
        let level = 1 + self.levels.iter().take_while(|&&e| e <= exp).count().min(200) as u8;
        level.clamp(creature.levels[0], creature.levels[1].max(creature.levels[0]))
    }

    /// All the experience that it takes to be at this level.
    pub fn exp(&self, level: u8) -> u32 {
        level.checked_sub(2).and_then(|i| self.levels.get(usize::from(i))).copied().unwrap_or(0)
    }

    /// What its and its owner's level come to, as the file explains.
    fn both(level: u8, owner: u32, creature: &Creature) -> f32 {
        f32::from(level) * 0.4 + owner.min(u32::from(creature.owner_most)) as f32 * 1.6
    }

    /// Its attack, which its blows have so many percent of, and its strength, in the place of a fighter's.
    pub fn strength(&self, level: u8, owner: u32, creature: &Creature) -> (f32, f32) {
        let l = Self::both(level, owner, creature);
        let [a, b, c, d, ..] = self.damage;
        (a + b * l, c + d * l)
    }

    /// What a skill takes of its owner's mana.
    pub fn mana(&self, skill: &CreatureSkill, level: u8, owner: u32, creature: &Creature) -> f32 {
        let [a, b, c] = self.mana;
        skill.mana * 0.01 * (a + b * Self::both(level, owner, creature)) / c
    }
}

/// When a creature says something because of what happened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Occasion {
    Named,
    Called,
    Taken,
    LevelUp,
    OwnerLevelUp,
    Grown,
    Starved,
    Rested,
    RestedOver,
    UsesOver,
    WaitsForOver,
}

/// What is going on around it, for what it says for no reason.
#[derive(Debug, Clone, Copy, Default)]
pub struct Around {
    pub dungeon: bool,
    pub town: i32,
    pub food: u8,
    pub enemies: bool,
    pub hits: u32,
    /// The rank so far, with F as 0.
    pub rank: u8,
}

/// A line, and the tags it stands in with what is written after them.
type Line = (Vec<(String, Option<Token>)>, String);

/// The lines of one kind of creature.
#[derive(Debug, Clone, Default)]
pub struct Chatter(Vec<Line>);

impl Chatter {
    pub fn load(content: &Content, file: &str) -> Result<Self> {
        let s = content.script(file)?;
        let mut open: Vec<(String, Option<Token>)> = Vec::new();
        let mut lines = Vec::new();
        for (i, token) in s.tokens.iter().enumerate() {
            match token {
                Token::Tag(tag) => {
                    let more = s.tokens.get(i + 1).filter(|t| t.as_f64().or(t.as_str().map(|_| 0.0)).is_some());
                    open.push((tag.clone(), more.cloned()));
                }
                Token::Close(tag) => {
                    if let Some(at) = open.iter().rposition(|(o, _)| o == tag) {
                        open.truncate(at);
                    }
                }
                Token::Ref(..) => lines.extend(content.display(token).map(|text| (open.clone(), text))),
                _ => {}
            }
        }
        lines.retain(|(_, text)| !text.trim().is_empty());
        Ok(Self(lines))
    }

    /// Lines that fit an occasion, and in how many percent of the cases one is said.
    pub fn on(&self, occasion: Occasion, dungeon: bool) -> (Vec<&str>, f32) {
        let tag = match occasion {
            Occasion::Named => "renamed",
            Occasion::Called => "call the name",
            Occasion::Taken => "equip",
            Occasion::LevelUp => "level up",
            Occasion::OwnerLevelUp => "character level up",
            Occasion::Grown => "evolution",
            Occasion::Starved => "none feed",
            Occasion::Rested => "skill gauge full",
            Occasion::RestedOver => "over skill gauge full",
            Occasion::UsesOver => "using overskill",
            Occasion::WaitsForOver => "over skill waiting",
        };
        let place = if dungeon { "main game" } else { "room list" };
        let mut chance = 100.0;
        let mut said = Vec::new();
        for (when, text) in &self.0 {
            let has = |t: &str| when.iter().any(|(w, _)| w == t);
            if has("trigger") && has(place) && has(tag) {
                let rolled = when.iter().find(|(w, _)| w == "pop random").and_then(|(_, n)| n.as_ref()?.as_f64());
                chance = rolled.unwrap_or(100.0) as f32;
                said.push(text.as_str());
            }
        }
        (said, chance)
    }

    /// What it could say for no reason. Hunger comes before everything else.
    pub fn idle(&self, now: Around) -> Vec<&str> {
        let fits = |(tag, more): &(String, Option<Token>)| {
            let number = more.as_ref().and_then(Token::as_f64).unwrap_or(0.0);
            let rank = more.as_ref().and_then(Token::as_str).map_or(0, rank);
            match tag.as_str() {
                "ambient" => true,
                "room list" => !now.dungeon,
                "main game" => now.dungeon,
                "in elven gard" => now.town == 1,
                "in alfhlyra" => now.town == 4,
                "in stom pass" => now.town == 5,
                "fill point under" => f64::from(now.food) < number,
                "enemies alive" => now.enemies,
                "enemies destroyed" => !now.enemies,
                "hits over" => f64::from(now.hits) > number,
                "hits under" => f64::from(now.hits) < number,
                "rank over" => now.rank >= rank,
                "rank under" => now.rank < rank,
                _ => false,
            }
        };
        let hungry = |when: &[(String, Option<Token>)]| when.iter().any(|(w, _)| w == "fill point under");
        let fitting = self.0.iter().filter(|(when, _)| when.iter().all(fits));
        let (starving, other): (Vec<_>, Vec<_>) = fitting.partition(|(when, _)| hungry(when));
        let said = if starving.is_empty() { other } else { starving };
        said.into_iter().map(|(_, text)| text.as_str()).collect()
    }
}

fn rank(word: &str) -> u8 {
    let word = word.trim().to_lowercase();
    ["f", "e", "d", "c", "b", "a", "s", "ss", "sss"].iter().position(|r| *r == word).unwrap_or(0) as u8
}
