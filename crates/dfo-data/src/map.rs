use crate::{Content, Maze, name, resolve, tag_name};
use anyhow::Result;
use dfo_formats::{Token, normalize_path};
use std::collections::BTreeMap;

/// A tile is a strip of 14 columns of walkability cells.
pub const TILE_COLUMNS: usize = 14;
/// Cell width and depth in pixels.
pub const CELL: [f32; 2] = [16.0, 12.0];
/// Ground and backdrop pictures start this far above y = 0.
pub const SKY: f32 = 120.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    Close,
    Normal,
    Bottom,
    CloseBack,
    MiddleBack,
    DistantBack,
}

impl Layer {
    pub(crate) fn parse(token: &Token) -> Option<Self> {
        Some(match name(token)?.as_str() {
            "close" => Self::Close,
            "normal" => Self::Normal,
            "bottom" => Self::Bottom,
            "closeback" => Self::CloseBack,
            "middleback" => Self::MiddleBack,
            "distantback" => Self::DistantBack,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone)]
pub struct Tile {
    pub image: Option<(String, u32)>,
    pub extended: bool,
    /// Rows of [`TILE_COLUMNS`] cells. 0: walkable, 1: only fliers pass, 2: blocked.
    pub pass: Vec<u8>,
}

impl Tile {
    pub fn load(content: &Content, file: &str) -> Result<Self> {
        let s = content.script(file)?;
        let image = s.get("image").unwrap_or_default();
        let pass: Vec<u8> = s.numbers("pass type").unwrap_or_default().iter().map(|&v| v as u8).collect();
        let file = image.first().and_then(Token::as_str).filter(|p| !p.is_empty());
        let frame = image.get(1).and_then(Token::as_i64).unwrap_or(0) as u32;
        Ok(Self {
            image: file.map(|p| (normalize_path(p), frame)),
            extended: tag_name(&s, "tile type").as_deref() == Some("extended"),
            pass,
        })
    }

    /// Cells outside the tile's rows are blocked.
    pub fn cell(&self, column: usize, row: usize) -> u8 {
        self.pass.get(row * TILE_COLUMNS + column).copied().unwrap_or(2)
    }
}

/// An animation placed on the map.
#[derive(Debug, Clone)]
pub struct Prop {
    pub ani: String,
    pub layer: Layer,
    pub pos: [f32; 3],
}

#[derive(Debug, Clone)]
pub struct MapMonster {
    pub index: i32,
    /// The level is an offset from the dungeon's level rather than absolute.
    pub relative_level: bool,
    pub level: i32,
    pub pos: [f32; 3],
    /// `fixed` (one), `half` or `ratio` of the party size.
    pub count: String,
    /// `normal`, `champion`, `super champion` or `boss`.
    pub rank: String,
}

/// Someone the computer plays, against the players or with them.
#[derive(Debug, Clone, PartialEq)]
pub struct MapFighter {
    pub index: i32,
    pub pos: [f32; 3],
    pub friend: bool,
    pub boss: bool,
}

/// What a `special passive object` gives away once it is broken.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Inside {
    /// How often to try for something of one of the dungeon's own lists, and for anything at all.
    Items { list: i32, own: u32, any: u32 },
    /// Another object, such as a fairy or a cloud of poison.
    Object { index: i32, level: u32, chance: f32 },
    Monster { index: i32, level: u32, chance: f32 },
}

#[derive(Debug, Clone)]
pub struct MapObject {
    pub index: i32,
    pub pos: [f32; 3],
    pub inside: Vec<Inside>,
}

/// Each has its place and how many rows follow; a row is a word and five numbers.
fn special_objects(tokens: &[Token]) -> Vec<MapObject> {
    let mut found: Vec<MapObject> = Vec::new();
    let mut place = Vec::new();
    let mut at = 0;
    while let Some(token) = tokens.get(at) {
        at += 1;
        if let Some(n) = token.as_f64() {
            place.push(n as f32);
            if place.len() == 5 {
                found.push(MapObject { index: place[0] as i32, pos: xyz(&place[1..]), inside: Vec::new() });
                place.clear();
            }
            continue;
        }
        let values: Vec<f32> = numbers(&tokens[at..tokens.len().min(at + 5)]);
        at += values.len();
        let (Some(kind), Some(object), &[a, b, c, d, ..]) = (name(token), found.last_mut(), values.as_slice()) else {
            continue;
        };
        let tries = |n: f32| n.max(0.0) as u32;
        // The last two read like "3 in 10"; without a second number it is certain.
        let (level, chance) = (b.max(1.0) as u32, if d > 0.0 { (c / d).min(1.0) } else { 1.0 });
        object.inside.extend(match kind.as_str() {
            "item" => Some(Inside::Items { list: a as i32, own: tries(b), any: tries(c) }),
            "trap" => Some(Inside::Object { index: a as i32, level, chance }),
            "monster" => Some(Inside::Monster { index: a as i32, level, chance }),
            _ => None,
        });
    }
    found
}

#[derive(Debug, Clone)]
pub struct MoveArea {
    /// x, y, width, height.
    pub rect: [f32; 4],
    /// Town and area, or `None` for a dungeon gate.
    pub to: Option<(i32, i32)>,
}

#[derive(Debug, Clone)]
pub struct Map {
    pub name: String,
    pub kind: String,
    /// Doors this room has (see [`crate::RIGHT`]…), for dungeon rooms.
    pub doors: Option<u8>,
    pub dungeons: Vec<i32>,
    pub tiles: Vec<String>,
    pub extended_tiles: Vec<String>,
    /// Scroll speed in percent of the ground, for far, middle and near layers.
    pub scroll: [f32; 3],
    /// Repeating backdrops: animation, layer, drawn above the layer's objects.
    pub backgrounds: Vec<(String, Layer, bool)>,
    /// Left, right, up, down.
    pub gates: Option<[[f32; 2]; 4]>,
    pub sounds: Vec<String>,
    pub props: Vec<Prop>,
    pub monsters: Vec<MapMonster>,
    /// `[monster condition]`: where one of those stands who guard the way to the boss, in a run that puts one here.
    pub guards: Vec<MapMonster>,
    pub fighters: Vec<MapFighter>,
    /// In a tower: how many `[appearance point]`s whoever turns up here may have together, and where they stand: the
    /// middle of a place and how far from it.
    pub strangers: Option<(u32, Vec<[f32; 3]>)>,
    /// A picture that announces the floor of a tower.
    pub story: Option<String>,
    pub objects: Vec<MapObject>,
    /// Index, facing left, position.
    pub npcs: Vec<(i32, bool, [f32; 2])>,
    pub move_areas: Vec<MoveArea>,
    /// Town ground the player may stand on.
    pub walk_rects: Vec<[f32; 4]>,
    /// Dungeon starting zone (x, y, width, height) if specified.
    pub start_area: Option<[f32; 4]>,
}

fn is_file(token: &Token) -> bool {
    token.as_str().is_some_and(|s| !s.starts_with('['))
}

/// Split a block into rows, starting a new one wherever `starts` matches.
fn rows(body: &[Token], starts: impl Fn(&[Token]) -> bool) -> Vec<&[Token]> {
    let heads: Vec<usize> = (0..body.len()).filter(|&i| starts(&body[i..])).collect();
    (0..heads.len()).map(|r| &body[heads[r]..heads.get(r + 1).copied().unwrap_or(body.len())]).collect()
}

fn numbers(tokens: &[Token]) -> Vec<f32> {
    tokens.iter().filter_map(|t| Some(t.as_f64()? as f32)).collect()
}

fn xyz(v: &[f32]) -> [f32; 3] {
    [0, 1, 2].map(|i| v.get(i).copied().unwrap_or(0.0))
}

fn monsters(body: &[Token]) -> Vec<MapMonster> {
    let head = |t: &[Token]| {
        t.len() >= 10 && t[..8].iter().all(|v| v.as_f64().is_some()) && t[8..10].iter().all(|v| v.as_str().is_some())
    };
    let read = |r: &&[Token]| {
        let v = numbers(&r[..8]);
        MapMonster {
            index: v[0] as i32,
            relative_level: v[1] != 0.0,
            level: v[2] as i32,
            pos: xyz(&v[3..]),
            count: name(&r[8]).unwrap_or_default(),
            rank: name(&r[9]).unwrap_or_default(),
        }
    };
    rows(body, head).iter().map(read).collect()
}

const PEOPLE: &str = "remake/people.etc";

impl Map {
    pub fn load(content: &Content, file: &str) -> Result<Self> {
        let s = content.script(file)?;
        let block = |tag: &str| s.block(tag).unwrap_or_default();
        let files = |tag: &str| -> Vec<String> {
            block(tag).iter().filter_map(Token::as_str).map(|f| resolve(file, f)).collect()
        };
        let backgrounds = rows(block("background animation"), |t| is_file(&t[0]));
        let props = rows(block("animation"), |t| is_file(&t[0]));
        let mut npcs = rows(block("npc"), |t| t.len() >= 4 && t[0].as_i64().is_some() && t[1].as_str().is_some());
        // People the original has, but puts nowhere.
        let ours = content.exists(PEOPLE).then(|| content.script(PEOPLE)).transpose()?;
        let ours = ours.as_ref().and_then(|o| o.block("people")).unwrap_or_default();
        let ours = rows(ours, |t| t.len() >= 5 && is_file(&t[0]));
        let here = normalize_path(file);
        npcs.extend(ours.iter().filter(|r| r[0].as_str().is_some_and(|m| normalize_path(m) == here)).map(|r| &r[1..]));
        let gates = s.numbers("pathgate pos").filter(|g| g.len() >= 8);
        let scroll = ["far sight scroll", "middle sight scroll", "near sight scroll"];
        Ok(Self {
            name: content.tag_text(&s, "map name"),
            kind: tag_name(&s, "type").unwrap_or_default(),
            // The first letter is the room's shape; the rest say which doors players may come in by.
            doors: s.str("greed").and_then(|g| g.trim().bytes().next()).and_then(|c| c.checked_sub(b'A')),
            dungeons: block("dungeon").iter().filter_map(|t| Some(t.as_i64()? as i32)).collect(),
            tiles: files("tile"),
            extended_tiles: files("extended tile"),
            scroll: scroll.map(|tag| s.f64(tag).unwrap_or(100.0) as f32),
            backgrounds: backgrounds
                .iter()
                .filter_map(|r| {
                    let above = r.get(2).and_then(name).as_deref() == Some("upper");
                    Some((resolve(file, r[0].as_str()?), Layer::parse(r.get(1)?)?, above))
                })
                .collect(),
            gates: gates.map(|g| std::array::from_fn(|i| [g[i * 2] as f32, g[i * 2 + 1] as f32])),
            sounds: block("sound").iter().filter_map(Token::as_str).map(str::to_owned).collect(),
            props: props
                .iter()
                .filter_map(|r| {
                    let layer = Layer::parse(r.get(1)?)?;
                    Some(Prop { ani: resolve(file, r[0].as_str()?), layer, pos: xyz(&numbers(&r[2..])) })
                })
                .collect(),
            monsters: monsters(block("monster")),
            guards: monsters(block("monster condition")),
            fighters: rows(block("ai character"), |t| {
                t.len() >= 6 && t[..4].iter().all(|v| v.as_f64().is_some()) && t[4..6].iter().all(|v| v.as_str().is_some())
            })
            .iter()
            .map(|r| MapFighter {
                index: r[0].as_i64().unwrap_or(0) as i32,
                pos: xyz(&numbers(&r[1..4])),
                friend: name(&r[4]).as_deref() == Some("character"),
                boss: name(&r[5]).as_deref() == Some("boss"),
            })
            .collect(),
            objects: numbers(block("passive object"))
                .chunks_exact(4)
                .map(|v| MapObject { index: v[0] as i32, pos: xyz(&v[1..]), inside: Vec::new() })
                .chain(special_objects(block("special passive object")))
                .collect(),
            npcs: npcs
                .iter()
                .filter_map(|r| {
                    let at = numbers(&r[2..]);
                    Some((r[0].as_i64()? as i32, name(&r[1])? == "left", [*at.first()?, *at.get(1)?]))
                })
                .collect(),
            move_areas: numbers(block("town movable area"))
                .chunks_exact(6)
                .map(|v| MoveArea {
                    rect: [v[0], v[1], v[2], v[3]],
                    to: (v[4] >= 0.0).then_some((v[4] as i32, v[5] as i32)),
                })
                .collect(),
            walk_rects: numbers(block("virtual movable area"))
                .chunks_exact(4)
                .map(|v| [v[0], v[1], v[2], v[3]])
                .collect(),
            strangers: s.i64("apc random point").filter(|n| *n > 0).map(|points| {
                let places = s.numbers("monster spawn pos").unwrap_or_default();
                let places = places.get(1..).unwrap_or_default().chunks_exact(3);
                (points as u32, places.map(|p| [p[0] as f32, p[1] as f32, p[2] as f32]).collect())
            }),
            story: s.str("map loading image path").map(normalize_path).map(|p| match p.strip_prefix("sprite/") {
                Some(inside) => inside.to_owned(),
                None => p,
            }),
            // The floors of towers were made like arenas.
            start_area: s
                .numbers("dungeon start area")
                .filter(|v| v.len() >= 4)
                .or_else(|| s.numbers("pvp start area").filter(|v| v.len() >= 4))
                .map(|v| [v[0] as f32, v[1] as f32, v[2] as f32, v[3] as f32]),
        })
    }
}

/// Which rooms a dungeon is built from.
#[derive(Debug, Clone, Default)]
pub struct MapIndex {
    /// Dungeon, whether it is for a boss, doors, file.
    fits: Vec<(i32, bool, u8, String)>,
    /// By number: whether it is for a boss, and the file.
    numbers: BTreeMap<i32, (bool, String)>,
}

impl MapIndex {
    /// Reads every listed map, which takes a moment, so keep the result.
    pub fn load(content: &Content) -> Result<Self> {
        let (mut fits, mut numbers) = (Vec::new(), BTreeMap::new());
        for (number, path) in content.list("map/map.usa.lst")?.into_iter().filter(|(_, p)| content.exists(p)) {
            let map = Map::load(content, &path)?;
            let boss = map.kind == "boss";
            if let Some(doors) = map.doors {
                fits.extend(map.dungeons.iter().map(|&d| (d, boss, doors, path.clone())));
            }
            numbers.insert(number, (boss, path));
        }
        Ok(Self { fits, numbers })
    }

    /// Every map that fits a cell, best matches only: a boss cell takes ordinary
    /// rooms when the dungeon has no boss room of that shape, and the reverse.
    pub fn rooms(&self, dungeon: i32, doors: u8, boss: bool) -> Vec<&str> {
        let find = |boss: bool| -> Vec<&str> {
            let fits = self.fits.iter().filter(|r| (r.0, r.1, r.2) == (dungeon, boss, doors));
            fits.map(|r| r.3.as_str()).collect()
        };
        let exact = find(boss);
        if exact.is_empty() { find(!boss) } else { exact }
    }

    /// Every map there may be at a place of a maze: those it asks for, or else whichever fit.
    pub fn at(&self, dungeon: i32, maze: &Maze, cell: [usize; 2], boss: bool) -> Vec<&str> {
        let file = |n: &i32| self.numbers.get(n);
        let named: Vec<&str> = maze.wants(cell, boss).iter().filter_map(file).map(|(_, f)| f.as_str()).collect();
        if !named.is_empty() {
            return named;
        }
        // Where the boss can be, they mostly say which rooms there are when it is not; a few name its own there too.
        let own = maze.wants(cell, false).iter().filter_map(file).filter(|(of_boss, _)| boss && *of_boss);
        let own: Vec<&str> = own.map(|(_, f)| f.as_str()).collect();
        if own.is_empty() { self.rooms(dungeon, maze.door(cell[0], cell[1]), boss) } else { own }
    }
}
