use crate::{Content, name, path, resolve};
use anyhow::Result;
use dfo_formats::{Script, Token, normalize_path};
use std::{collections::BTreeMap, sync::Arc};

/// Door bits of a room, as encoded in `[greed]` letters (`A` = none … `P` = all).
pub const RIGHT: u8 = 1;
pub const UP: u8 = 2;
pub const LEFT: u8 = 4;
pub const DOWN: u8 = 8;

/// One of the layouts a dungeon can take.
#[derive(Debug, Clone, Default)]
pub struct Maze {
    /// Columns, rows.
    pub size: [usize; 2],
    /// One door mask per room, row by row.
    pub doors: Vec<u8>,
    pub starts: Vec<[usize; 2]>,
    pub bosses: Vec<[usize; 2]>,
    /// Only for those on this quest, at this difficulty or above.
    pub quest: Option<(i32, Option<u8>)>,
    /// `[map specification]`: the maps one of which is at a place, unless the boss is there.
    pub fixed: Vec<([usize; 2], Vec<i32>)>,
    /// `[boss map specification]`: the same for where the boss is.
    pub fixed_boss: Vec<([usize; 2], Vec<i32>)>,
    /// So many of these things have to be broken to finish it, besides whoever is in the last room.
    pub breaks: Option<(i32, u32)>,
}

impl Maze {
    /// The numbers of the maps it wants here, if it does.
    pub fn wants(&self, cell: [usize; 2], boss: bool) -> &[i32] {
        let listed = if boss { &self.fixed_boss } else { &self.fixed };
        listed.iter().find(|(at, _)| *at == cell).map_or(&[], |(_, maps)| maps)
    }

    pub fn door(&self, x: usize, y: usize) -> u8 {
        if x < self.size[0] { self.doors.get(y * self.size[0] + x).copied().unwrap_or(0) } else { 0 }
    }
}

/// Something said on a floor of a tower.
#[derive(Debug, Clone, PartialEq)]
pub struct TowerLine {
    pub floor: usize,
    /// One of those the computer plays, or nobody for whoever keeps the tower.
    pub by: Option<i32>,
    pub text: String,
    /// Once the floor is beaten, instead of at its start.
    pub after: bool,
}

/// Whom one of a tower's tables is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Climber {
    Player,
    /// Played by the computer.
    Fighter,
    Monster,
}

/// What everyone's numbers are multiplied by, for people of any level to meet as equals. In this order, as the scripts
/// say: damage, defense, health, strength, vitality, intelligence, spirit, fixed physical damage, all physical damage,
/// fixed magical damage, all magical damage, and the damage of status effects.
pub type Evening = [f32; 12];

/// A tower: rooms one above the other, each a map of its own.
#[derive(Debug, Clone, Default)]
pub struct Tower {
    /// The number of each floor's map, from the ground up.
    pub floors: Vec<i32>,
    /// First and last floor, and the percentage of health and mana one gets back on the way there.
    recovery: Vec<(usize, usize, f32)>,
    pub lines: Vec<TowerLine>,
    /// The most things to win.
    pub prizes: u32,
    pub rewards: TowerRewards,
    /// Whether what falls leaves things behind as usual.
    pub loot: bool,
    /// How much of their cooldowns skills that take cubes, and those of the Awakening, begin a floor with.
    pub cooldowns: [Option<f32>; 2],
    pub equality: Arc<Equality>,
}

/// What makes people of any level equals.
#[derive(Debug, Clone, Default)]
pub struct Equality {
    /// By whom they are for, and then by level.
    pub evenings: [Vec<Evening>; 3],
    /// The share that whoever is in the air is spared, and for those with no more than so many percent of their health
    /// left another one. Only duels know this.
    pub airborne: f32,
    pub cornered: Vec<(f32, f32)>,
}

impl Equality {
    pub fn evening(&self, who: Climber, level: u32) -> Option<&Evening> {
        let table = &self.evenings[who as usize];
        table.get((level.max(1) as usize - 1).min(table.len().max(1) - 1))
    }

    /// What is left of a blow.
    pub fn mercy(&self, airborne: bool, health: f32) -> f32 {
        let steps = self.cornered.iter().filter(|(percent, _)| health <= *percent);
        let share = steps.map(|(_, share)| *share).fold(0.0, f32::max);
        (1.0 - share) * if airborne { 1.0 - self.airborne } else { 1.0 }
    }
}

/// What climbing is worth, from `etc/deathtower.etc`.
#[derive(Debug, Clone, Default)]
pub struct TowerRewards {
    /// Up to which of a hundred a prize is gold, a thing, and experience.
    pub kinds: [f32; 3],
    /// How many times the usual gold.
    pub gold: f32,
    /// For each floor, what experience counts for there and how many prizes one has by then.
    pub exp: Vec<f32>,
    pub cards: Vec<u32>,
    /// What the experience for a fighter and for a monster is multiplied by.
    pub fighter: f32,
    pub monster: f32,
}

impl TowerRewards {
    fn load(content: &Content) -> Self {
        let Ok(s) = content.script("etc/deathtower.etc") else { return Self { fighter: 1.0, monster: 1.0, ..Self::default() } };
        let row = |tag: &str| -> Vec<f32> {
            s.block(tag).unwrap_or_default().iter().filter_map(Token::as_f64).map(|n| n as f32).collect()
        };
        let one = |tag: &str| s.f64(tag).unwrap_or(1.0) as f32;
        let kinds = s.numbers("reward item prob").unwrap_or_default();
        Self {
            kinds: std::array::from_fn(|i| kinds.get(i).copied().unwrap_or(0.0) as f32),
            gold: one("reward gold weight"),
            exp: row("reward exp weight"),
            cards: row("reward card num").into_iter().map(|n| n as u32).collect(),
            fighter: one("apc exp weight"),
            monster: one("monster exp weight"),
        }
    }

    /// How many more prizes there are for beating this floor, counted from 1.
    pub fn prizes_on(&self, floor: usize) -> u32 {
        let by = |floor: usize| floor.checked_sub(1).and_then(|i| self.cards.get(i).or(self.cards.last())).copied().unwrap_or(0);
        by(floor).saturating_sub(by(floor.saturating_sub(1)))
    }
}

impl Tower {
    fn load(content: &Content, s: &Script) -> Option<Self> {
        let numbers = |tag: &str| -> Vec<f64> { s.block(tag).unwrap_or_default().iter().filter_map(Token::as_f64).collect() };
        let maps = numbers("death tower map indexes");
        let rows = maps.get(1..)?.chunks_exact(2);
        let most = maps[0] as usize;
        let floors: BTreeMap<usize, i32> = rows.map(|r| (r[0] as usize, r[1] as i32)).filter(|(n, _)| *n <= most).collect();
        let lines = s.all("tower dialog").filter_map(|t| {
            let text = content.display(t.get(1)?)?;
            // Who says it stands before it: `<apc::605>`.
            let said = text.trim_start().strip_prefix("<apc::").and_then(|t| t.split_once('>'));
            let (by, text) = said.map_or((-1, text.as_str()), |(by, text)| (by.parse().unwrap_or(-1), text));
            Some(TowerLine {
                floor: t[0].as_i64()? as usize,
                by: Some(by).filter(|n| *n > 1),
                text: text.trim().to_owned(),
                after: t.get(2)?.as_str()? == "on complete",
            })
        });
        let (resets, shares) = (
            s.numbers("tower high skill initial cool time").unwrap_or_default(),
            s.numbers("tower high skill initial cool time rate").unwrap_or_default(),
        );
        let tables = ["tower equalization", "tower apc equalization", "tower monster equalization"];
        Some(Self {
            floors: floors.into_values().collect(),
            recovery: s
                .blocks("tower recovery")
                .map(|t| t.iter().filter_map(Token::as_f64).collect::<Vec<_>>())
                .filter(|t| t.len() >= 3)
                .map(|t| (t[0] as usize, t[1] as usize, t[2] as f32))
                .collect(),
            lines: lines.collect(),
            prizes: s.i64("tower max clear item num").unwrap_or(0).max(0) as u32,
            rewards: TowerRewards::load(content),
            loot: s.i64("tower item drop").unwrap_or(1) != 0,
            cooldowns: std::array::from_fn(|i| {
                let share = shares.get(i).copied().unwrap_or(0.0) as f32;
                resets.get(i).is_some_and(|n| *n != 0.0).then_some(share)
            }),
            equality: Arc::new(Equality { evenings: tables.map(|tag| evenings(s, tag)), ..Equality::default() }),
        })
    }

    /// One way up, and none back.
    fn maze(&self) -> Maze {
        let most = self.floors.len().max(1);
        Maze {
            size: [most, 1],
            doors: (0..most).map(|i| if i + 1 < most { RIGHT } else { 0 }).collect(),
            starts: vec![[0, 0]],
            bosses: vec![[most - 1, 0]],
            ..Maze::default()
        }
    }

    /// Floors count from 1.
    pub fn recovery(&self, floor: usize) -> f32 {
        self.recovery.iter().find(|(from, to, _)| (*from..=*to).contains(&floor)).map_or(0.0, |(.., percent)| *percent)
    }

}

/// One of the tables: a row for each level.
pub(crate) fn evenings(s: &Script, tag: &str) -> Vec<Evening> {
    let tokens = s.block(tag).unwrap_or_default();
    let numbers: Vec<f32> = tokens.iter().filter_map(Token::as_f64).map(|n| n as f32).collect();
    numbers.chunks_exact(12).map(|r| std::array::from_fn(|i| r[i])).collect()
}

#[derive(Debug, Clone, Default)]
pub struct Dungeon {
    pub name: String,
    pub explain: String,
    pub min_level: u32,
    pub basis_level: u32,
    pub title: Option<String>,
    pub mazes: Vec<Maze>,
    /// `[monster difficulty bonus]`: rows of Normal, Expert, Master, King.
    pub difficulty: Vec<[f64; 4]>,
    /// Passive objects used as gates.
    pub gates: Vec<i32>,
    /// Shown while loading.
    pub cutscene: Option<(String, u32)>,
    /// Room pictures for the minimap: eight for each set of doors, see [`Maze::doors`].
    pub minimap: Option<String>,
    /// The sign on the world map: its pictures, and the corner of the chosen one.
    pub sign: Option<(String, [i32; 2])>,
    /// What its barrels and chests may hold: the number of the list, then items and their chances out of 10000.
    pub hidden: Vec<(i32, Vec<(i32, u32)>)>,
    pub tower: Option<Arc<Tower>>,
    pub hell: Option<Hell>,
    /// What one needs to get in, how many, and whether it is used up.
    pub ticket: Option<(i32, u32, bool)>,
    /// How many Tokens a party may use, where that is limited.
    pub coins: Option<u32>,
    /// Who has to fall before the way to the boss opens: which monster, how many of it there are, and how many have to.
    pub guards: Vec<(i32, u32, u32)>,
}

/// What is different in Hell Mode: one room is another, where a fiend is sealed away.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hell {
    /// How many Tokens each player may use.
    pub coins: u32,
    /// The number of the room's map, and where it is.
    pub map: i32,
    pub cell: [usize; 2],
}

impl Hell {
    /// Some have only a part of this and are not finished.
    fn read(s: &Script) -> Option<Self> {
        s.i64("hell dungeon").filter(|n| *n == 1)?;
        let place = s.numbers("seal door pos")?;
        let &[x, y, ..] = place.as_slice() else { return None };
        let map = s.i64("seal door map index").filter(|n| *n >= 0)? as i32;
        let coins = s.i64("hell coin limit").unwrap_or(3).max(0) as u32;
        (x >= 0.0 && y >= 0.0).then_some(Self { coins, map, cell: [x as usize, y as usize] })
    }
}

/// `[boss room entrance condition]`: a word, how many kinds there are, and three numbers for each.
fn guards(s: &Script) -> Vec<(i32, u32, u32)> {
    let Some(numbers) = s.numbers("boss room entrance condition") else { return Vec::new() };
    let rows = numbers.get(1..).unwrap_or_default().chunks_exact(3);
    rows.map(|r| (r[0] as i32, r[1] as u32, r[2] as u32)).collect()
}

/// `[special passive object item]`: list, a number nobody explains, how many rows, and the rows.
fn hidden_items(numbers: &[f64]) -> Vec<(i32, Vec<(i32, u32)>)> {
    let mut lists = Vec::new();
    let mut rest = numbers;
    while let &[list, _, count, ref more @ ..] = rest {
        let long = (count.max(0.0) as usize * 2).min(more.len());
        lists.push((list as i32, more[..long].chunks_exact(2).map(|r| (r[0] as i32, r[1] as u32)).collect()));
        rest = &more[long..];
    }
    lists
}

impl Dungeon {
    pub fn load(content: &Content, file: &str) -> Result<Self> {
        let s = content.script(file)?;
        let is_maze = |t: &Token| matches!(t, Token::Tag(t) if t == "maze info");
        let heads: Vec<usize> = (0..s.tokens.len()).filter(|&i| is_maze(&s.tokens[i])).collect();
        let mut mazes = Vec::new();
        for (n, &head) in heads.iter().enumerate() {
            let end = heads.get(n + 1).copied().unwrap_or(s.tokens.len());
            let m = Script { tokens: s.tokens[head + 1..end].to_vec() };
            let cells = |tag: &str| -> Vec<[usize; 2]> {
                let values = m.block(tag).unwrap_or_default();
                let v: Vec<usize> = values.iter().filter_map(|t| Some(t.as_i64()? as usize)).collect();
                v.chunks_exact(2).map(|c| [c[0], c[1]]).collect()
            };
            // A place, then the maps.
            let fixed = |tag: &str| -> Vec<([usize; 2], Vec<i32>)> {
                let rows = m.blocks(tag).map(|b| b.iter().filter_map(|t| Some(t.as_i64()? as i32)).collect::<Vec<_>>());
                rows.filter(|r| r.len() > 2).map(|r| ([r[0] as usize, r[1] as usize], r[2..].to_vec())).collect()
            };
            // The first number has only one meaning so far.
            let quest = m.numbers("quest connection").filter(|q| q.len() >= 3);
            // The other condition there is, `[clear map]`, only ever names the room of the boss.
            let breaks = m.block("clear condition").and_then(|b| Script { tokens: b.to_vec() }.numbers("destroy object"));
            let Some(size) = m.numbers("size").filter(|v| v.len() >= 2) else { continue };
            // Every room is the same letter twice.
            let letters = m.str("greed").unwrap_or_default().bytes().filter(|c| (b'A'..=b'P').contains(c));
            mazes.push(Maze {
                size: [size[0] as usize, size[1] as usize],
                doors: letters.step_by(2).map(|c| c - b'A').collect(),
                starts: cells("start map"),
                bosses: cells("boss map"),
                quest: quest.map(|q| (q[1] as i32, u8::try_from(q[2] as i32).ok())),
                fixed: fixed("map specification"),
                fixed_boss: fixed("boss map specification"),
                breaks: breaks.filter(|b| b.len() >= 2).map(|b| (b[0] as i32, b[1] as u32)),
            });
        }
        let tower = Tower::load(content, &s).filter(|t| !t.floors.is_empty());
        mazes.extend(tower.iter().map(Tower::maze));
        let bonus = s.block("monster difficulty bonus").unwrap_or_default();
        let bonus: Vec<f64> = bonus.iter().filter_map(Token::as_f64).collect();
        Ok(Self {
            name: content.tag_text(&s, "name"),
            explain: content.tag_text(&s, "explain"),
            min_level: s.i64("minimum required level").unwrap_or(1) as u32,
            basis_level: s.i64("basis level").unwrap_or(1) as u32,
            title: path(&s, file, "entering title"),
            mazes,
            difficulty: bonus.chunks_exact(4).map(|r| [r[0], r[1], r[2], r[3]]).collect(),
            gates: s.numbers("pathgate object").unwrap_or_default().iter().map(|&v| v as i32).collect(),
            cutscene: picture(&s, "cutscene image"),
            minimap: s.str("minimap image").map(normalize_path),
            sign: s.get("worldmap info").and_then(|t| {
                let number = |i: usize| Some(t.get(i)?.as_i64()? as i32);
                Some((normalize_path(t.get(4)?.as_str()?), [number(2)?, number(3)?]))
            }),
            hidden: {
                let tokens = s.block("special passive object item").unwrap_or_default();
                hidden_items(&tokens.iter().filter_map(Token::as_f64).collect::<Vec<_>>())
            },
            tower: tower.map(Arc::new),
            hell: Hell::read(&s),
            ticket: s
                .numbers("required item")
                .filter(|t| t.len() >= 3)
                .map(|t| (t[0] as i32, t[1] as u32, t[2] != 0.0)),
            coins: s.i64("coin limit").and_then(|n| u32::try_from(n).ok()),
            guards: guards(&s),
        })
    }
}

fn picture(s: &Script, tag: &str) -> Option<(String, u32)> {
    let t = s.get(tag)?;
    Some((normalize_path(t.first()?.as_str()?), t.get(1).and_then(Token::as_i64).unwrap_or(0) as u32))
}

/// A `.wdm`: what one sees when choosing a dungeon.
#[derive(Debug, Clone)]
pub struct WorldMap {
    pub name: String,
    pub image: Option<(String, u32)>,
    /// Dungeons, and the quest that reveals each.
    pub dungeons: Vec<(i32, Option<i32>)>,
}

impl WorldMap {
    pub fn load(content: &Content, file: &str) -> Result<Self> {
        let s = content.script(file)?;
        let rows = s.block("dungeon").unwrap_or_default();
        let rows: Vec<i32> = rows.iter().filter_map(|t| Some(t.as_i64()? as i32)).collect();
        Ok(Self {
            name: content.tag_text(&s, "name"),
            image: picture(&s, "map image"),
            dungeons: rows.chunks_exact(2).map(|r| (r[0], Some(r[1]).filter(|&q| q >= 0))).collect(),
        })
    }
}

#[derive(Debug, Clone)]
pub struct TownArea {
    pub index: i32,
    pub map: String,
    /// `normal`, `gate`, `fishing place`, `pub` or `dungeon gate`.
    pub kind: String,
    /// What follows the kind: an arrival point for a `gate`, a world map for a `dungeon gate`.
    pub numbers: Vec<i32>,
}

#[derive(Debug, Clone)]
pub struct Town {
    pub name: String,
    /// Dungeon to clear before entering.
    pub required_dungeon: Option<i32>,
    pub areas: Vec<TownArea>,
}

impl Town {
    pub fn load(content: &Content, file: &str) -> Result<Self> {
        let s = content.script(file)?;
        let areas = s.blocks("area").filter_map(|a| {
            let kinds = ["normal", "gate", "fishing place", "pub", "dungeon gate"];
            let at = a.iter().position(|t| name(t).is_some_and(|n| kinds.contains(&n.as_str())));
            Some(TownArea {
                index: a.first()?.as_i64()? as i32,
                map: resolve("map/", a.get(1)?.as_str()?),
                kind: at.and_then(|i| name(&a[i])).unwrap_or_default(),
                numbers: a[at.unwrap_or(a.len())..].iter().filter_map(|t| Some(t.as_i64()? as i32)).collect(),
            })
        });
        Ok(Self {
            name: content.tag_text(&s, "name"),
            required_dungeon: s.i64("dungeon what must be cleared").filter(|&d| d >= 0).map(|d| d as i32),
            areas: areas.collect(),
        })
    }
}
