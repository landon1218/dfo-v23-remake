use crate::{Content, name, path, resolve};
use anyhow::Result;
use dfo_formats::{Script, Token, normalize_path};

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
}

impl Maze {
    pub fn door(&self, x: usize, y: usize) -> u8 {
        if x < self.size[0] { self.doors.get(y * self.size[0] + x).copied().unwrap_or(0) } else { 0 }
    }
}

#[derive(Debug, Clone)]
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
            let Some(size) = m.numbers("size").filter(|v| v.len() >= 2) else { continue };
            // Every room is the same letter twice.
            let letters = m.str("greed").unwrap_or_default().bytes().filter(|c| (b'A'..=b'P').contains(c));
            mazes.push(Maze {
                size: [size[0] as usize, size[1] as usize],
                doors: letters.step_by(2).map(|c| c - b'A').collect(),
                starts: cells("start map"),
                bosses: cells("boss map"),
            });
        }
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
