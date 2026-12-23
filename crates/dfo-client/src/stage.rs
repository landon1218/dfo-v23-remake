//! The place one is in: backdrops, ground, scenery, people and doors.

use crate::{
    assets::{Assets, Ink, Picture},
    paint::{Band, Painter, Spot},
};
use anyhow::Result;
use dfo_data::{Ani, CELL, Layer, Map, Npc, Object, SKY, TILE_COLUMNS, Tile};
use dfo_protocol::PlaceKind;
use godot::prelude::*;
use std::rc::Rc;

/// The original's screen.
pub const VIEW: Vector2 = Vector2::new(640.0, 480.0);

struct Scenery {
    ani: Rc<Ani>,
    band: Band,
    /// Percent of the ground's speed that this scrolls at.
    scroll: f32,
    pos: [f32; 3],
    /// Repeated from side to side at this distance, and how far it moves up and down.
    sky: Option<[f32; 2]>,
}

/// The Behemoth flies up and down between the clouds, once in so many seconds. How far the sky
/// moves by it is in the files, but not how fast: this is a guess.
const FLIGHT: f64 = 120.0;

struct Backdrop {
    ani: Rc<Ani>,
    band: Band,
    scroll: f32,
    /// Drawn over the things in its band rather than under them.
    above: bool,
}

pub struct Person {
    pub index: i32,
    pub npc: Npc,
    pub pos: [f32; 2],
    left: bool,
    ani: Option<Rc<Ani>>,
    /// The safe has another for the best one.
    diamond: Option<Rc<Ani>>,
    /// When they come down from the sky.
    comes: Option<f64>,
    /// What they say in a tower, and since when.
    pub says: Option<(String, f64)>,
}

/// How high those wait who come down at the end of a dungeon, and how long they fall.
const WAITING: f32 = 1000.0;
const FALL_MS: f64 = 700.0;

/// The picture of each safe; the last one is the other animation.
const CHESTS: [usize; 8] = [0, 1, 2, 2, 3, 3, 3, 0];

impl Person {
    /// What stands over their heads.
    pub fn label(&self) -> &str {
        match (&self.diamond, self.npc.field_name.as_str()) {
            (Some(_), _) => "[Storage]",
            (None, "") => &self.npc.name,
            (None, name) => name,
        }
    }

    fn above_ground(&self, clock: f64) -> f32 {
        let part = self.comes.map_or(1.0, |since| ((clock - since) / FALL_MS).clamp(0.0, 1.0)) as f32;
        WAITING * (1.0 - part * part)
    }

    /// How far they reach above their feet.
    pub fn height(&self, assets: &Assets) -> f32 {
        let top = self.ani.as_ref().and_then(|ani| {
            let f = ani.frames.first()?;
            let (name, frame) = f.image.as_ref()?;
            Some(-(f.pos[1] + assets.picture(name, *frame, Ink::Plain)?.offset.y))
        });
        top.filter(|h| *h > 0.0).unwrap_or(100.0)
    }
}

/// The fire one rests at after a dungeon: object 48026.
struct Camp {
    pos: [f32; 2],
    lit: f64,
    /// For the first second, then for good.
    kindling: Vec<Rc<Ani>>,
    burning: Vec<Rc<Ani>>,
}

const CAMP_FIRE: i32 = 48_026;
const KINDLING_MS: f64 = 1000.0;

/// One side of a room that has a door.
struct Door {
    pos: [f32; 2],
    to_boss: bool,
    /// Animation, when it shows (0 always, 1 closed, 2 open) and its picture number.
    parts: Vec<(Rc<Ani>, i32, [u32; 2])>,
}

pub struct Stage {
    pub map: Map,
    pub people: Vec<Person>,
    /// Those who only turn up in a dungeon once it is cleared. The original keeps them in the
    /// sky until then. Source: client 0050e140.
    visitors: Vec<Person>,
    /// Those who are not in town because of a quest.
    missing: Vec<Person>,
    camp: Option<Camp>,
    pub size: Vector2,
    /// Rows of tiles below the first, which only show by moving down.
    more_rows: usize,
    tiles: Vec<(Rc<Picture>, Vector2)>,
    backdrops: Vec<Backdrop>,
    scenery: Vec<Scenery>,
    doors: Vec<Door>,
    /// When the doors opened, in milliseconds on the game's clock.
    pub open_since: Option<f64>,
    /// The same for nobody keeping the door to the boss shut.
    pub boss_since: Option<f64>,
}

pub fn band(layer: Layer) -> Band {
    match layer {
        Layer::DistantBack => Band::Distant,
        Layer::MiddleBack => Band::Middle,
        Layer::Bottom => Band::Floor,
        Layer::CloseBack => Band::Back,
        Layer::Normal => Band::Stand,
        Layer::Close => Band::Near,
    }
}

impl Stage {
    pub fn load(assets: &Assets, path: &str, kind: &PlaceKind) -> Result<Self> {
        let map = Map::load(&assets.content, path)?;
        let [far, middle, near] = map.scroll;
        let scroll = |layer: Layer| match layer {
            Layer::DistantBack => far,
            Layer::MiddleBack => middle,
            Layer::Close => near,
            _ => 100.0,
        };
        let (mut tiles, width) = (Vec::new(), TILE_COLUMNS as f32 * CELL[0]);
        let mut top = -SKY;
        let mut bottom: f32 = 0.0;
        let rows = std::iter::once(&map.tiles[..]).chain(map.extended_tiles.chunks(map.tiles.len().max(1)));
        for row in rows {
            let mut depth: f32 = 0.0;
            for (i, file) in row.iter().enumerate() {
                let tile = Tile::load(&assets.content, file)?;
                depth = depth.max(tile.pass.len().div_ceil(TILE_COLUMNS) as f32 * CELL[1]);
                let picture = tile.image.and_then(|(name, frame)| assets.picture(&name, frame, Ink::Plain));
                tiles.extend(picture.map(|p| (p, Vector2::new(i as f32 * width, top))));
            }
            bottom += depth;
            top = bottom;
        }
        let mut scenery = Vec::new();
        for p in &map.props {
            let (band, scroll) = (band(p.layer), scroll(p.layer));
            scenery.extend(assets.ani(&p.ani).map(|ani| Scenery { ani, band, scroll, pos: p.pos, sky: None }));
        }
        for o in &map.objects {
            // Anything that does something comes from the server instead.
            let Some(object) = assets.object(o.index).filter(Object::is_scenery) else { continue };
            let (band, scroll) = (band(object.layer), scroll(object.layer));
            let load = |a: &String| assets.content.exists(a).then(|| assets.ani(a)).flatten();
            let sky = match (object.layer, &object.numbers[..]) {
                (Layer::DistantBack | Layer::MiddleBack, &[every, height]) if every > 0 => Some([every as f32, height as f32]),
                _ => None,
            };
            // The clouds are several pictures.
            let more = object.etc_anis.iter().flatten().filter(|_| sky.is_some());
            let anis = object.ani.iter().chain(more).filter_map(load);
            scenery.extend(anis.map(|ani| Scenery { ani, band, scroll, pos: o.pos, sky }));
        }
        let backdrop = |(ani, layer, above): &(String, Layer, bool)| {
            Some(Backdrop { ani: assets.ani(ani)?, band: band(*layer), scroll: scroll(*layer), above: *above })
        };
        let person = |&(index, left, pos): &(i32, bool, [f32; 2])| {
            let npc = assets.npc(index)?;
            let ani = npc.ani.as_ref().and_then(|a| assets.ani(a));
            // The script has it where the name belongs.
            let safe = npc.roles.iter().any(|(role, _)| role == "item storage");
            let diamond = if safe { assets.ani(&format!("npc/{}", npc.field_name.to_lowercase())) } else { None };
            Some(Person { index, npc, pos, left, ani, diamond, comes: None, says: None })
        };
        // Whoever keeps a tower is there from the start.
        let dungeon = match kind {
            PlaceKind::Dungeon { dungeon, .. } => assets.dungeon(*dungeon).is_none_or(|d| d.tower.is_none()),
            PlaceKind::Town { .. } | PlaceKind::Duel { .. } => false,
        };
        let people = map.npcs.iter().filter_map(person);
        let (visitors, people) = people.partition(|p| dungeon && (1000..2000).contains(&p.index));
        let size = Vector2::new((map.tiles.len() as f32 * width).max(VIEW.x), bottom.max(VIEW.y - SKY));
        Ok(Self {
            size,
            more_rows: map.extended_tiles.len() / map.tiles.len().max(1),
            backdrops: map.backgrounds.iter().filter_map(backdrop).collect(),
            people,
            visitors,
            missing: Vec::new(),
            camp: None,
            doors: doors(assets, &map, kind),
            open_since: match kind {
                PlaceKind::Dungeon { open: true, .. } => Some(f64::NEG_INFINITY),
                _ => None,
            },
            boss_since: match kind {
                PlaceKind::Dungeon { barred: true, .. } => None,
                _ => Some(f64::NEG_INFINITY),
            },
            tiles,
            scenery,
            map,
        })
    }

    /// The world position of the screen's corner before it first follows someone. At the bottom: the backdrops of tall
    /// rooms begin where the screen does once one has walked up to the wall, and above them there is nothing.
    pub fn corner(&self) -> Vector2 {
        Vector2::new(0.0, self.more_rows as f32 * 120.0 - SKY)
    }

    /// Move the screen's corner just enough to keep `focus` near the middle, within the map.
    /// Source: client 00484a30, 00486aa0 and 004869d0.
    pub fn follow(&self, camera: Vector2, focus: [f32; 2]) -> Vector2 {
        let x = camera.x.clamp(focus[0] - 370.0, focus[0] - 270.0);
        let y = (camera.y + SKY).clamp(focus[1] - 240.0, focus[1] - 160.0);
        let lowest = self.more_rows as f32 * 120.0;
        Vector2::new(x.clamp(0.0, self.size.x - VIEW.x).round(), y.clamp(0.0, lowest).round() - SKY)
    }

    /// Only these are away.
    pub fn miss(&mut self, who: &[i32]) {
        self.people.append(&mut self.missing);
        self.missing = self.people.extract_if(.., |p| who.contains(&p.index)).collect();
    }

    /// Light the fire in front of `host`, and let the visitors come to it.
    pub fn camp(&mut self, assets: &Assets, host: [f32; 2], left: bool, clock: f64) {
        let Some(object) = assets.object(CAMP_FIRE).filter(|_| self.camp.is_none()) else { return };
        let x = host[0] + if left { -80.0 } else { 80.0 };
        let pos = [x.clamp(200.0, (self.size.x - 200.0).max(200.0)), host[1]];
        // In order: the flames and the wood turning up, then wood, flames and their light.
        let part = |i: usize| object.etc_anis.get(i).cloned().flatten().and_then(|file| assets.ani(&file));
        let kindling = object.ani.as_ref().and_then(|file| assets.ani(file)).into_iter().chain(part(0)).collect();
        self.camp = Some(Camp { pos, lit: clock, kindling, burning: [3, 1, 2].into_iter().filter_map(part).collect() });
        for (i, mut person) in self.visitors.drain(..).enumerate() {
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            person.pos = [pos[0] + 100.0 * side, pos[1]];
            person.left = side > 0.0;
            person.comes = Some(clock);
            self.people.push(person);
        }
    }

    pub fn has_fire(&self) -> bool {
        self.camp.is_some()
    }

    /// `safe` is which safe one has.
    pub fn paint(
        &self,
        assets: &Assets,
        painter: &mut Painter,
        camera: Vector2,
        clock: f64,
        safe: u8,
        show_shadows: bool,
        hovered_npc: i32,
    ) {
        let ms = clock as f32;
        for b in &self.backdrops {
            let width = b.ani.frames.first().and_then(|f| f.image.as_ref()).and_then(|(name, frame)| {
                let p = assets.picture(name, *frame, Ink::Plain)?;
                Some((p.offset.x + p.size.x).max(1.0))
            });
            let Some(width) = width else { continue };
            // Whole pixels, or there are gaps; and one more on the left for pictures that begin further right.
            let mut x = -(camera.x * b.scroll / 100.0).rem_euclid(width).ceil() - width;
            // Those that drift to the left leave room on the right.
            let drift = b.ani.frames.iter().map(|f| f.pos[0]).fold(0.0, f32::min);
            while x + drift < VIEW.x {
                let depth = if b.above { f32::MAX } else { f32::MIN };
                let spot = Spot::new(b.band, depth, Vector2::new(x, -SKY - camera.y));
                painter.play(assets, &b.ani, ms, true, &[], spot);
                x += width;
            }
        }
        for (picture, at) in &self.tiles {
            let at = *at - camera;
            if at.x < VIEW.x && at.x + picture.size.x > 0.0 {
                painter.picture(picture, Spot::new(Band::Ground, at.y, at));
            }
        }
        let up = 0.5 - 0.5 * (clock / 1000.0 / FLIGHT * std::f64::consts::TAU).cos() as f32;
        for s in &self.scenery {
            let x = s.pos[0] - camera.x * s.scroll / 100.0;
            if let Some([every, height]) = s.sky {
                let y = (s.pos[1] - s.pos[2] - camera.y - height * up).round();
                // These move by one such distance to the left before they begin anew.
                let mut x = x.rem_euclid(every).round() - every;
                while x < VIEW.x + every {
                    painter.play(assets, &s.ani, ms, true, &[], Spot::new(s.band, s.pos[1], Vector2::new(x, y)));
                    x += every;
                }
                continue;
            }
            if (-400.0..VIEW.x + 400.0).contains(&x) {
                let at = Vector2::new(x, s.pos[1] - s.pos[2] - camera.y);
                painter.play(assets, &s.ani, ms, true, &[], Spot::new(s.band, s.pos[1], at));
            }
        }
        for p in &self.people {
            let Some(ani) = &p.ani else { continue };
            let at = Vector2::new(p.pos[0], p.pos[1]) - camera;
            let spot = Spot { left: p.left, ..Spot::new(Band::Stand, p.pos[1], at) };
            let z = if p.comes.is_some() { p.above_ground(clock) } else { 0.0 };
            if let Some(diamond) = &p.diamond {
                let which = usize::from(safe).min(CHESTS.len() - 1);
                let ani = if which == CHESTS.len() - 1 { diamond } else { ani };
                if show_shadows {
                    painter.shadow(assets, ani, CHESTS[which], &[], Spot { band: Band::Shadow, ..spot });
                }
                if p.index == hovered_npc {
                    let edge = Color::from_rgba(0.35, 1.0, 0.25, 0.92);
                    for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                        painter.ani(
                            assets,
                            ani,
                            CHESTS[which],
                            &[],
                            Spot { at: at + Vector2::new(dx, dy), tint: edge, ink: Some(Ink::Shape), depth: spot.depth - 0.05, ..spot },
                        );
                    }
                }
                painter.ani(assets, ani, CHESTS[which], &[], spot);
                continue;
            }
            if show_shadows
                && let Some((frame, _)) = crate::paint::frame_at(ani, ms, true)
            {
                painter.shadow(assets, ani, frame, &[], Spot { band: Band::Shadow, ..spot });
            }
            let drawn = Spot { at: at - Vector2::new(0.0, z), ..spot };
            if p.index == hovered_npc {
                let edge = Color::from_rgba(0.35, 1.0, 0.25, 0.92);
                for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                    painter.play(
                        assets,
                        ani,
                        ms,
                        true,
                        &[],
                        Spot { at: drawn.at + Vector2::new(dx, dy), tint: edge, ink: Some(Ink::Shape), depth: drawn.depth - 0.05, ..drawn },
                    );
                }
            }
            painter.play(assets, ani, ms, true, &[], drawn);
        }
        self.paint_camp(assets, painter, camera, clock);
        for d in &self.doors {
            let at = Vector2::new(d.pos[0], d.pos[1]) - camera;
            // The way to the boss may stay shut for longer.
            let open = if d.to_boss { self.open_since.zip(self.boss_since).map(|(a, b)| a.max(b)) } else { self.open_since };
            for (i, (ani, when, number)) in d.parts.iter().enumerate() {
                let since = match (when, open) {
                    (0, _) => Some(ms),
                    (1, None) => Some(ms),
                    (2, Some(opened)) => Some((clock - opened).min(1e9) as f32),
                    _ => None,
                };
                let Some(since) = since else { continue };
                let spot = Spot::new(Band::Back, d.pos[1] + i as f32 * 0.01, at);
                // An opening door stays on its last frame.
                let once = *when == 2 && !ani.looped;
                if !painter.play(assets, ani, since, !once, number, spot) {
                    painter.ani(assets, ani, ani.frames.len().saturating_sub(1), number, spot);
                }
            }
        }
    }
}

impl Stage {
    fn paint_camp(&self, assets: &Assets, painter: &mut Painter, camera: Vector2, clock: f64) {
        let Some(camp) = &self.camp else { return };
        let since = clock - camp.lit;
        let parts = if since < KINDLING_MS { &camp.kindling } else { &camp.burning };
        let at = Vector2::new(camp.pos[0], camp.pos[1]) - camera;
        for (i, ani) in parts.iter().enumerate() {
            painter.play_on(assets, ani, since as f32, &[], Spot::new(Band::Stand, camp.pos[1] + i as f32 * 0.01, at));
        }
    }
}

/// `[pathgate object]` lists left, right, up and down doors: each ordinary, then to
/// the boss; left and right also have a plain wall.
fn doors(assets: &Assets, map: &Map, kind: &PlaceKind) -> Vec<Door> {
    let &PlaceKind::Dungeon { dungeon, maze, cell, doors, boss, .. } = kind else { return Vec::new() };
    let (Some(dungeon), Some(gates)) = (assets.dungeon(dungeon), map.gates) else { return Vec::new() };
    if dungeon.mazes.len() <= usize::from(maze) {
        return Vec::new();
    }
    let [x, y] = cell;
    let sides = [
        (dfo_data::LEFT, [x.wrapping_sub(1), y], 0, Some(2)),
        (dfo_data::RIGHT, [x + 1, y], 3, Some(5)),
        (dfo_data::UP, [x, y.wrapping_sub(1)], 6, None),
        (dfo_data::DOWN, [x, y + 1], 8, None),
    ];
    let mut out = Vec::new();
    for ((bit, next, first, wall), pos) in sides.into_iter().zip(gates) {
        let object = if doors & bit != 0 { Some(first + usize::from(next == boss)) } else { wall };
        let Some(object) = object.and_then(|i| assets.object(*dungeon.gates.get(i)?)) else { continue };
        out.push(Door { pos, to_boss: next == boss, parts: door_parts(assets, &object) });
    }
    out
}

/// Each file has a pair of numbers: when it shows and which picture set it uses.
fn door_parts(assets: &Assets, object: &Object) -> Vec<(Rc<Ani>, i32, [u32; 2])> {
    let part = |(file, pair): (&Option<String>, &[i32])| {
        let file = file.as_ref().filter(|f| f.ends_with(".ani") && assets.content.exists(f))?;
        // Picture names end in `%d%d`: the tens and the ones.
        let number = pair[1].max(0) as u32;
        Some((assets.ani(file)?, pair[0], [number / 10, number % 10]))
    };
    object.files.iter().zip(object.numbers.chunks_exact(2)).filter_map(part).collect()
}
