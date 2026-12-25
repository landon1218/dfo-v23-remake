//! A room: ground, fighters and the fixed-rate step that moves them and settles hits.

use crate::{
    actor::{Actor, Id, State, Swing, overlap},
    ai::Mind,
    body::{Library, Motion, Sort},
    code::{Cast, NATURE},
    gear::Blow,
    rules::{Damage, GRAVITY, Rng, damage, hit_stun_ms},
    score::{Feats, OVERKILL},
    script::{Arrival, NEUTRAL, NO_SIDE},
    status::Status,
};
use anyhow::{Context, Result};
use dfo_data::{
    AttackInfo, Box3, CELL, Clause, Content, DamageType, Direction, Effect, Element, End, Equality, Happening, HitKind,
    Map, Moment, Object, Pass, Reaction, Strike, TILE_COLUMNS, Tile, WeaponHit, Wear,
};
use serde::{Deserialize, Serialize};
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BinaryHeap, HashMap, HashSet},
    f32::consts::{PI, TAU},
    sync::{Arc, Mutex},
};

pub const TICKS_PER_SECOND: u32 = 60;
pub const TICK: f32 = 1.0 / TICKS_PER_SECOND as f32;

/// Where fighters may stand.
#[derive(Debug, Clone, Default)]
pub struct Ground {
    columns: usize,
    rows: usize,
    cells: Vec<u8>,
    /// Towns list rectangles (x, y, width, height) instead of cells.
    areas: Vec<[f32; 4]>,
}

impl Ground {
    pub fn load(content: &Content, map: &Map) -> Result<Self> {
        let tiles = map.tiles.iter().map(|t| Tile::load(content, t)).collect::<Result<Vec<_>>>()?;
        let below = map.extended_tiles.iter().map(|t| Tile::load(content, t)).collect::<Result<Vec<_>>>()?;
        let height = |t: Option<&Tile>| t.map_or(0, |t| t.pass.len().div_ceil(TILE_COLUMNS));
        // Extended tiles fill further rows of the same width under the main ones.
        let mut bands = vec![(&tiles[..], height(tiles.first()))];
        bands.extend(below.chunks(tiles.len().max(1)).map(|band| (band, height(band.first()))));
        let (columns, rows) = (tiles.len() * TILE_COLUMNS, bands.iter().map(|(_, rows)| rows).sum());
        let mut cells = Vec::with_capacity(columns * rows);
        for (band, rows) in bands {
            for row in 0..rows {
                for column in 0..columns {
                    cells.push(band.get(column / TILE_COLUMNS).map_or(2, |t| t.cell(column % TILE_COLUMNS, row)));
                }
            }
        }
        Ok(Self { columns, rows, cells, areas: map.walk_rects.clone() })
    }

    /// A plain floor for tests.
    pub fn open(width: f32, depth: f32) -> Self {
        Self { areas: vec![[0.0, 0.0, width, depth]], ..Self::default() }
    }

    pub fn width(&self) -> f32 {
        self.columns as f32 * CELL[0]
    }

    pub fn depth(&self) -> f32 {
        self.rows as f32 * CELL[1]
    }

    pub fn fits(&self, at: [f32; 2], reach: [f32; 2], flying: bool) -> bool {
        if !self.areas.is_empty() {
            let inside = |r: &[f32; 4]| at[0] >= r[0] && at[1] >= r[1] && at[0] <= r[0] + r[2] && at[1] <= r[1] + r[3];
            return self.areas.iter().any(inside);
        }
        if self.columns == 0 || self.rows == 0 {
            return false;
        }
        if at[0] - reach[0] < 0.0
            || at[0] + reach[0] > self.width()
            || at[1] - reach[1] < 0.0
            || at[1] + reach[1] > self.depth()
        {
            return false;
        }
        let span = |axis: usize, count: usize| {
            let cell = |v: f32| (v / CELL[axis]).floor().clamp(0.0, count.saturating_sub(1) as f32) as usize;
            cell(at[axis] - reach[axis])..=cell(at[axis] + reach[axis])
        };
        let limit = u8::from(flying);
        span(1, self.rows).all(|row| span(0, self.columns).all(|col| self.cells[row * self.columns + col] <= limit))
    }
}

impl Ground {
    /// The closest place to `at` where something this wide can stand.
    pub fn nearest_free(&self, at: [f32; 2], reach: [f32; 2]) -> [f32; 2] {
        if self.fits(at, reach, false) {
            return at;
        }
        let far = |p: &[f32; 2]| (p[0] - at[0]).hypot(p[1] - at[1]);
        if !self.areas.is_empty() {
            let into = |r: &[f32; 4]| [at[0].clamp(r[0], r[0] + r[2]), at[1].clamp(r[1], r[1] + r[3])];
            return self.areas.iter().map(into).min_by(|a, b| far(a).total_cmp(&far(b))).unwrap_or(at);
        }
        let start = [
            at[0].clamp(reach[0], (self.width() - reach[0]).max(reach[0])),
            at[1].clamp(reach[1], (self.depth() - reach[1]).max(reach[1])),
        ];
        // Outwards in rings, one cell at a time.
        let max_ring = (self.columns.max(self.rows) as i32).max(60);
        for ring in 0..=max_ring {
            let around = (-ring..=ring).flat_map(|i| [[i, -ring], [i, ring], [-ring, i], [ring, i]]);
            let spots = around.map(|[x, y]| [start[0] + x as f32 * CELL[0], start[1] + y as f32 * CELL[1]]);
            let free = spots.filter(|p| self.fits(*p, reach, false));
            if let Some(spot) = free.min_by(|a, b| far(a).total_cmp(&far(b))) {
                return spot;
            }
        }
        start
    }

    /// Whether one gets there without turning. That is no straight line: one walks both ways at once, as far as the
    /// shorter one goes, and then along what is left of the longer one.
    fn clear(from: [f32; 2], to: [f32; 2], free: &dyn Fn([f32; 2]) -> bool) -> bool {
        // As fast as one walks across and in depth, in steps too small to jump over a corner.
        const PACE: [f32; 2] = [5.0, 4.0];
        let mut at = from;
        while at != to {
            (0..2).for_each(|i| at[i] += (to[i] - at[i]).clamp(-PACE[i], PACE[i]));
            if !free(at) {
                return false;
            }
        }
        true
    }

    /// Corners to walk around on the way to a place, ending there or as near as possible.
    pub fn path(&self, from: [f32; 2], to: [f32; 2], reach: [f32; 2], flying: bool) -> Vec<[f32; 2]> {
        self.path_around(&[], from, to, reach, flying)
    }

    /// The same, past things that stand in the way.
    fn path_around(
        &self,
        things: &[Block],
        from: [f32; 2],
        to: [f32; 2],
        reach: [f32; 2],
        flying: bool,
    ) -> Vec<[f32; 2]> {
        let free = |at: [f32; 2]| self.fits(at, reach, flying) && !things.iter().any(|b| b.touches(at, reach));
        if (!self.areas.is_empty() && things.is_empty()) || Self::clear(from, to, &free) {
            return vec![to];
        }
        let cell = |p: [f32; 2]| [(p[0] / CELL[0]).floor() as i32, (p[1] / CELL[1]).floor() as i32];
        let middle = |c: [i32; 2]| [(c[0] as f32 + 0.5) * CELL[0], (c[1] as f32 + 0.5) * CELL[1]];
        let goal = cell(if flying { to } else { self.nearest_free(to, reach) });
        let start = cell(from);
        let guess = |c: [i32; 2]| {
            let [x, y] = [(c[0] - goal[0]).unsigned_abs(), (c[1] - goal[1]).unsigned_abs()];
            10 * x.max(y) + 4 * x.min(y)
        };
        // One may stand where the middle of the cell is taken, so it begins with those around that one gets to.
        let around = [0, -1, 1].into_iter().flat_map(|y| [0, -1, 1].map(|x| [start[0] + x, start[1] + y]));
        let mut starts: Vec<_> = around.filter(|c| free(middle(*c)) && Self::clear(from, middle(*c), &free)).collect();
        if starts.is_empty() {
            starts.push(start);
        }
        let mut open: BinaryHeap<_> = starts.iter().map(|c| (Reverse(guess(*c)), *c)).collect();
        let mut known: HashMap<[i32; 2], (u32, [i32; 2])> = starts.iter().map(|c| (*c, (0, *c))).collect();
        let mut best = *starts.iter().min_by_key(|c| guess(**c)).expect("there is one at least");
        for _ in 0..3000 {
            let Some((_, at)) = open.pop() else { break };
            if guess(at) < guess(best) {
                best = at;
            }
            if at == goal {
                break;
            }
            let cost = known[&at].0;
            for (x, y) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let next = [at[0] + x, at[1] + y];
                let slants = x != 0 && y != 0;
                let cost = cost + if slants { 14 } else { 10 };
                let shorter = known.get(&next).is_none_or(|(old, _)| cost < *old);
                // Nobody squeezes through between two corners.
                let squeezes = || slants && !free(middle([next[0], at[1]])) && !free(middle([at[0], next[1]]));
                if shorter && free(middle(next)) && !squeezes() {
                    known.insert(next, (cost, at));
                    open.push((Reverse(cost + guess(next)), next));
                }
            }
        }
        let mut cells = vec![best];
        while let Some((_, before)) = cells.last().and_then(|c| known.get(c)).filter(|(cost, _)| *cost > 0) {
            cells.push(*before);
        }
        cells.reverse();
        // Keep only where it has to turn.
        let mut out: Vec<[f32; 2]> = Vec::new();
        let mut at = from;
        for pair in cells.windows(2) {
            if !Self::clear(at, middle(pair[1]), &free) {
                at = middle(pair[0]);
                out.push(at);
            }
        }
        out.push(middle(best));
        out
    }
}

/// Something to see or hear that changes nothing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Show {
    Shake {
        power: f32,
        ms: f32,
    },
    /// Fade in, hold and fade out in ms, strength in percent, colour.
    Flash([f32; 7]),
    Particle {
        file: String,
        pos: [f32; 3],
        left: bool,
    },
    /// An animation that plays once in a place.
    Animation {
        file: String,
        pos: [f32; 3],
        left: bool,
    },
    Sound(String),
    Say(String),
    Tint {
        colour: [f32; 4],
        size: Option<f32>,
        change_ms: f32,
        life_ms: f32,
    },
    Outline(Option<[f32; 4]>),
    /// A circle where something is about to appear.
    Warning {
        at: [f32; 3],
        size: f32,
        ms: f32,
    },
    /// A bar over its head for this long.
    Casting(f32),
    /// One of the sounds of the weapon in hand.
    Swing(u8),
    /// An animation that stays with the fighter, before (from 1) or behind (from -1) its body.
    Attach {
        file: String,
        layer: i8,
        at: [f32; 3],
        /// How fast it plays.
        rate: f32,
        /// Again and again until it is taken off, and not only while the skill goes on.
        stay: bool,
        size: f32,
    },
    /// Take one off, or without a name all that do not stay.
    Detach(String),
    /// Specks that come out of it wherever it goes, for good or until this says stop.
    Pour {
        file: String,
        at: [f32; 3],
        on: bool,
    },
    /// A picture that flies from a place to whoever shows it, with others (numbered from 1) behind it.
    Dart {
        file: String,
        tail: String,
        from: [f32; 3],
        /// How high above the feet it arrives.
        up: f32,
        ms: f32,
        /// How far it swings out of the straight way.
        bow: f32,
    },
    /// A picture that goes round it until it is taken off again.
    Orbit {
        file: String,
        /// Where on the circle it begins, from 0 to 1.
        part: f32,
        radius: f32,
        up: f32,
        /// How long one round takes.
        ms: f32,
    },
    /// It gets dark around everyone, in percent, or light again with 0.
    Dark(f32),
    /// Pictures (numbered from 1) that follow it at this distance in ms until it is gone.
    Trail {
        file: String,
        gap: f32,
    },
    /// It takes another form, or leaves it again; see [`dfo_data::Form`].
    Form {
        name: String,
        on: bool,
    },
}

/// What a hit leaves to be seen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Spark {
    /// `None` leaves no mark.
    pub cut: Option<bool>,
    pub slant: Slant,
    pub glow: Glow,
    pub blood: bool,
    /// The target was in the middle of its own attack.
    pub counter: bool,
    /// Which way the blow went.
    pub left: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Slant {
    Up,
    #[default]
    Level,
    Down,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Glow {
    #[default]
    None,
    /// Magic without an element.
    Magic,
    Fire,
    Water,
    Dark,
    Light,
}

impl Spark {
    fn new(info: &AttackInfo, weapon: Option<&WeaponHit>, counter: bool, left: bool) -> Self {
        let strike = info.strike.or(weapon.map(|w| if w.cut { Strike::Cut } else { Strike::Blow }));
        Self {
            cut: strike.filter(|s| *s != Strike::Other).map(|s| s == Strike::Cut),
            slant: match info.direction {
                Direction::LiftUp => Slant::Up,
                Direction::Horizon => Slant::Level,
                Direction::Down => Slant::Down,
            },
            glow: match info.element {
                Element::Fire => Glow::Fire,
                Element::Water => Glow::Water,
                Element::Dark => Glow::Dark,
                Element::Light => Glow::Light,
                Element::None if info.kind == HitKind::Magical => Glow::Magic,
                Element::None => Glow::None,
            },
            blood: info.blood || (info.strike.is_none() && weapon.is_some_and(|w| w.blood)),
            counter,
            left,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Event {
    /// `by` is whoever is behind it, also when a bullet or the like of theirs did it (`thrown`).
    Hit {
        by: Id,
        thrown: bool,
        to: Id,
        amount: f32,
        critical: bool,
        at: [f32; 3],
        spark: Spark,
        feats: Feats,
        sound: Option<String>,
    },
    /// Lost health without being hit.
    Hurt {
        to: Id,
        amount: f32,
    },
    Status {
        id: Id,
        status: Status,
        ms: f32,
    },
    /// Health or mana from an item. It comes bit by bit.
    Recovered {
        id: Id,
        mana: bool,
        amount: f32,
    },
    Died {
        id: Id,
        by: Id,
    },
    /// Somebody broke a thing for good. It may be gone or lie there in pieces.
    Broken {
        id: Id,
    },
    /// The skill cannot be used again for this long.
    Cooling {
        id: Id,
        skill: u16,
        ms: f32,
    },
    /// A skill used this up.
    Spent {
        id: Id,
        item: i32,
        count: u32,
    },
    /// What was inside this thing of the map comes out.
    Opened {
        id: Id,
        by: Option<Id>,
    },
    /// The room made or summoned this one.
    Arrived {
        id: Id,
    },
    /// Taken out of the room.
    Gone {
        id: Id,
    },
    Show {
        by: Id,
        show: Show,
    },
}

/// What a creature does, and how well.
#[derive(Debug, Clone, Default)]
pub struct Performance {
    /// The object that plays it.
    pub object: i32,
    /// Its attack, and what stands for a fighter's strength.
    pub strength: (f32, f32),
    pub level: u8,
    /// In percent.
    pub piercing: f32,
    /// What its level makes of the skill, and what is the same at every level.
    pub values: Vec<f32>,
    pub numbers: Vec<f32>,
}

/// Numbers for what the room makes itself, so they never clash with the server's.
const OWN_IDS: Id = 0x8000_0000;
/// How long a dead monster lies there.
const CORPSE_MS: f32 = 5000.0;
/// What hangs higher than this is in nobody's way.
const HEAD: f32 = 100.0;
/// They want a key before they open. Here it is enough to have beaten everyone.
const GATEKEEPERS: [i32; 2] = [30397, 30398];
/// Numbers of the fairies: 20 to 26 and which kind, then how strong it is.
const FAIRIES: std::ops::Range<i32> = 2000..2700;

/// What objects do that skills make and that have no program of their own.
const PLAIN_OBJECT: &str = "remake/passiveobject/plain.rhai";

pub struct Room {
    pub ground: Ground,
    pub actors: BTreeMap<Id, Actor>,
    pub events: Vec<Event>,
    pub tick: u64,
    /// Where summoned monsters and thrown objects are looked up. Without it nothing is made.
    pub library: Option<Arc<Library>>,
    /// Of the dungeon, for what is summoned: 0 to 3.
    pub difficulty: usize,
    /// Where nobody's level counts, what makes them equals.
    pub equality: Option<Arc<Equality>>,
    /// Monsters do nothing until someone strikes one.
    pub asleep: bool,
    pub(crate) arrivals: Vec<Arrival>,
    pub(crate) minds: BTreeMap<Id, Mind>,
    pub(crate) rng: Rng,
    /// Mistakes in programs that were told already.
    pub told: HashSet<String>,
    /// Where the room is while a script has it. Always the same place, so that scripts can keep whom they met.
    pub(crate) door: Arc<Mutex<Option<Room>>>,
    next_id: Id,
}

/// Something in the way of those who cannot pass.
struct Block {
    id: Id,
    pos: [f32; 2],
    reach: [f32; 2],
    pass: Pass,
}

impl Block {
    fn touches(&self, at: [f32; 2], reach: [f32; 2]) -> bool {
        (0..2).all(|i| (at[i] - self.pos[i]).abs() < self.reach[i] + reach[i])
    }

    /// Whether it keeps this one from going there.
    fn stops(&self, id: Id, team: u8, flying: bool) -> bool {
        self.id != id
            && match self.pass {
                Pass::Fliers => !flying,
                Pass::Team(passes) => passes != team,
                Pass::Nobody => true,
                Pass::All => false,
            }
    }
}

impl Room {
    pub fn new(ground: Ground, seed: u32) -> Self {
        Self {
            ground,
            actors: BTreeMap::new(),
            events: Vec::new(),
            tick: 0,
            library: None,
            difficulty: 0,
            equality: None,
            asleep: false,
            arrivals: Vec::new(),
            minds: BTreeMap::new(),
            rng: Rng(seed),
            told: HashSet::new(),
            door: Arc::default(),
            next_id: OWN_IDS,
        }
    }

    /// A room where monsters can summon and throw things.
    pub fn with_library(mut self, library: Arc<Library>, difficulty: usize) -> Self {
        (self.library, self.difficulty) = (Some(library), difficulty);
        self
    }

    pub fn fresh_id(&mut self) -> Id {
        self.next_id += 1;
        self.next_id - 1
    }

    pub(crate) fn clock_ms(&self) -> f32 {
        self.tick as f32 * TICK * 1000.0
    }

    pub fn add(&mut self, mut actor: Actor) {
        if actor.body.habits.is_some() {
            self.minds.insert(actor.id, Mind::new(&mut self.rng));
        }
        if actor.sort() != Sort::Player {
            actor.start_script();
        }
        let by_skill = actor.given.is_some();
        let (learned, given) = actor.given.take().unwrap_or_default();
        actor.be_given(&given);
        let plain =
            || self.library.as_ref().filter(|_| by_skill).and_then(|l| l.programs.get(&l.content, PLAIN_OBJECT));
        if let (Sort::Monster, Some(program)) = (actor.sort(), actor.body.program.clone()) {
            // Beside whatever it does of its own accord, until it falls.
            let always = Cast { left_ms: Some(f32::INFINITY), ..Cast::new(program, None) };
            actor.buffs.insert(NATURE, always);
        } else if let Some(program) = actor.body.program.clone().or_else(plain) {
            let data = if given.is_map() { given } else { rhai::Map::new().into() };
            actor.cast = Some(Cast { data, ..Cast::new(program, learned) });
        }
        let id = actor.id;
        // Whoever comes from another room still wears what it wore there.
        self.events.extend(actor.wears.iter().map(|show| Event::Show { by: id, show: show.clone() }));
        self.actors.insert(id, actor);
        self.apply_passives(id);
    }

    /// Put something into the room that nobody threw, such as a barrel or a trap of the map.
    pub fn place(&mut self, index: i32, level: u32, pos: [f32; 3]) -> Result<Id> {
        let library = self.library.clone().context("the room has no library")?;
        let body = library.object(index, level)?;
        let team = body.object.as_ref().and_then(|o| o.team).map_or(NEUTRAL, |t| t.clamp(0, 255) as u8);
        let id = self.fresh_id();
        let pos = [pos[0], pos[1], pos[2] + body.object.as_ref().map_or(0.0, |o| o.floating_height)];
        let mut actor = Actor::new(id, team, body, pos);
        actor.placed = true;
        self.add(actor);
        Ok(id)
    }

    /// Something comes out of a thing of the map. Only what can be broken stays, and fairies.
    pub fn let_out(&mut self, index: i32, level: u32, pos: [f32; 3]) -> Result<Id> {
        let id = self.place(index, level, pos)?;
        if let Some(a) = self.actors.get_mut(&id) {
            a.placed = a.body.object.as_ref().is_some_and(|o| o.wear.is_some());
        }
        Ok(id)
    }

    /// `owner`'s creature shows what it can do.
    pub fn show_off(&mut self, owner: Id, at: [f32; 3], what: &Performance) -> Result<Id> {
        let library = self.library.clone().context("the room has no library")?;
        let master = self.actors.get(&owner).context("nobody has this creature")?;
        let (team, left, level) = (master.team, master.left, master.stats.level);
        let evened = master.stats.evened;
        let id = self.fresh_id();
        let mut actor = Actor::new(id, team, library.object(what.object, level)?, at);
        (actor.left, actor.master) = (left, Some(owner));
        actor.stats = crate::Stats {
            strength: what.strength.1,
            intelligence: what.strength.1,
            creature: what.strength.0,
            hp_max: actor.stats.hp_max,
            evened,
            ..crate::Stats { level, move_speed: 1000.0, attack_speed: 1000.0, cast_speed: 1000.0, ..Default::default() }
        };
        actor.piercing = 1000.0;
        let list = |of: &[f32]| of.iter().map(|&n| rhai::Dynamic::from(f64::from(n))).collect::<rhai::Array>().into();
        let given: rhai::Map = [
            ("level".into(), rhai::Dynamic::from(i64::from(what.level))),
            ("piercing".into(), rhai::Dynamic::from(f64::from(what.piercing))),
            ("values".into(), list(&what.values)),
            ("numbers".into(), list(&what.numbers)),
        ]
        .into();
        actor.given = Some((None, given.into()));
        self.add(actor);
        self.events.push(Event::Arrived { id });
        Ok(id)
    }

    /// Programs that made a mistake in this room, and in which function.
    pub fn mistakes(&self) -> Vec<String> {
        self.told.iter().cloned().collect()
    }

    pub fn remove(&mut self, id: Id) -> Option<Actor> {
        self.minds.remove(&id);
        self.actors.remove(&id)
    }

    /// Monsters that still have to be beaten.
    pub fn enemies_left(&self, team: u8) -> usize {
        let coming =
            self.arrivals.iter().filter(|a| a.sort != Sort::Object && a.team != team && a.team != NO_SIDE).count();
        let foe = |a: &&Actor| a.by_computer() && a.team != team && a.team != NO_SIDE && a.alive();
        let here = self.actors.values().filter(foe).count();
        here + coming
    }

    pub fn step(&mut self) {
        let dt_ms = TICK * 1000.0;
        self.tick += 1;
        self.welcome(dt_ms);
        self.think(dt_ms);
        self.home_in();
        self.take_aim();
        self.move_all(dt_ms);
        self.fire();
        self.launch();
        self.hold(dt_ms);
        self.throw_by_table();
        self.run_scripts(dt_ms);
        self.run_programs(dt_ms);
        self.run_gear(dt_ms);
        self.settle_hits();
        self.run_ailments(dt_ms);
        self.end_lives(dt_ms);
    }

    /// Whether something stands in the way.
    fn is_solid(a: &Actor) -> bool {
        let clear = |o: &Object| a.let_by || o.wear.as_ref().is_some_and(|w| w.clears && a.worn >= w.stages[1]);
        // A chandelier hangs over everyone's head.
        a.alive() && a.pos[2] < HEAD && a.body.object.as_ref().is_some_and(|o| o.pass != Pass::All && !clear(o))
    }

    /// Where the things that were in something come to lie: at its feet, if it still stands there.
    pub fn beside(&self, id: Id, pos: [f32; 2]) -> [f32; 2] {
        let Some(a) = self.actors.get(&id).filter(|a| Self::is_solid(a)) else { return pos };
        let aside = a.reach[1] + 2.0;
        let mut spots = [aside, -aside].map(|y| [pos[0], pos[1] + y]).into_iter();
        spots.find(|p| self.ground.fits(*p, [1.0, 1.0], false)).unwrap_or(pos)
    }

    /// Where something that falls at `pos` can be picked up: there, or as near to it as anybody can get. `pick` is how
    /// far off one may stand.
    pub fn lands(&self, pos: [f32; 2], pick: [f32; 2]) -> [f32; 2] {
        const WHO: [f32; 2] = [20.0, 5.0];
        const STEP: [f32; 2] = [10.0, 5.0];
        let blocks = self.blocks();
        let stands = |at: [f32; 2]| self.ground.fits(at, WHO, false) && !blocks.iter().any(|b| b.touches(at, WHO));
        let around = |reach: [f32; 2]| {
            let [across, deep] = [0, 1].map(|i| (reach[i] / STEP[i]) as i32);
            (-across..=across).flat_map(move |x| (-deep..=deep).map(move |y| [x as f32 * STEP[0], y as f32 * STEP[1]]))
        };
        let at = |[x, y]: [f32; 2]| [pos[0] + x, pos[1] + y];
        if around(pick).any(|to| stands(at(to))) {
            return pos;
        }
        let near = |a: &[f32; 2], b: &[f32; 2]| a[0].hypot(a[1]).total_cmp(&b[0].hypot(b[1]));
        around([600.0, 400.0]).filter(|to| stands(at(*to))).min_by(near).map_or(pos, at)
    }

    fn blocks(&self) -> Vec<Block> {
        let block = |a: &Actor| Block {
            id: a.id,
            pos: [a.pos[0], a.pos[1]],
            reach: a.reach,
            pass: a.body.object.as_ref().map_or(Pass::All, |o| o.pass),
        };
        self.actors.values().filter(|a| Self::is_solid(a)).map(block).collect()
    }

    /// How this one gets to a place on foot or through the air, around the ground's walls and what stands there. That
    /// the original's monsters walk around things and not only around walls is a guess.
    pub(crate) fn way_for(&self, me: &Actor, to: [f32; 2]) -> Vec<[f32; 2]> {
        let from = [me.pos[0], me.pos[1]];
        let flying = me.airborne() || me.body.floats > 0.0;
        // What one is inside of already does not hold one back.
        let holds = |b: &Block| b.stops(me.id, me.team, flying) && !b.touches(from, me.reach);
        let things: Vec<_> = self.blocks().into_iter().filter(holds).collect();
        self.ground.path_around(&things, from, to, me.reach, me.airborne())
    }

    fn move_all(&mut self, dt_ms: f32) {
        let blocks = self.blocks();
        for actor in self.actors.values_mut() {
            actor.step(TICK);
            let flying = actor.airborne() || actor.body.floats > 0.0;
            let reach = actor.reach;
            let from = [actor.pos[0], actor.pos[1]];
            let frozen = actor.freeze_ms > 0.0;
            let mut go = [0, 1].map(|axis| if frozen { 0.0 } else { actor.vel[axis] * TICK });
            if actor.drift.1 > 0.0 {
                actor.drift.1 -= dt_ms;
                (0..2).for_each(|i| go[i] += actor.drift.0[i] * TICK);
            }
            actor.blocked = false;
            if go == [0.0; 2] {
                continue;
            }
            let object = actor.sort() == Sort::Object;
            if object && !actor.minds_walls() {
                (actor.pos[0], actor.pos[1]) = (from[0] + go[0], from[1] + go[1]);
                continue;
            }
            let (id, team) = (actor.id, actor.team);
            let in_way = |b: &&Block| !object && b.stops(id, team, flying);
            let free = |at: [f32; 2]| {
                // What one is inside of already does not hold one back.
                let walled = blocks.iter().filter(in_way).any(|b| b.touches(at, reach) && !b.touches(from, reach));
                self.ground.fits(at, reach, flying) && !walled
            };
            // As far as a thing lets one go, or nobody would come out between two trees that all but touch.
            let flush = |at: [f32; 2], axis: usize| {
                let mut next = at;
                next[axis] += go[axis];
                let hit = blocks.iter().filter(in_way).filter(|b| b.touches(next, reach) && !b.touches(from, reach));
                let edges = hit.map(|b| b.pos[axis] - (b.reach[axis] + reach[axis]) * go[axis].signum());
                let edge = edges.min_by(|a, b| (a - at[axis]).abs().total_cmp(&(b - at[axis]).abs()))?;
                next[axis] = edge;
                ((edge - at[axis]) * go[axis] > 0.0 && free(next)).then_some(next)
            };
            let stuck = !self.ground.fits(from, reach, flying);
            let escape = stuck.then(|| self.ground.nearest_free(from, reach));
            let mut to = from;
            for axis in 0..2 {
                let mut next = to;
                next[axis] += go[axis];
                // Someone already inside a blocked cell may only move back toward walkable ground,
                // never deeper into walls or outside the map's boundaries.
                let allowed = if free(next) {
                    true
                } else if let Some(goal) = escape {
                    let dist = |p: [f32; 2]| (p[0] - goal[0]).hypot(p[1] - goal[1]);
                    dist(next) < dist(to)
                } else {
                    false
                };
                if allowed {
                    to = next;
                } else if go[axis] != 0.0 {
                    actor.blocked = true;
                    to = flush(to, axis).unwrap_or(to);
                }
            }
            (actor.pos[0], actor.pos[1]) = (to[0], to[1]);
        }
        let blocked = self.actors.values().filter(|a| a.blocked && a.waits_for(Happening::Blocked));
        let blocked: Vec<Id> = blocked.map(|a| a.id).collect();
        blocked.into_iter().for_each(|id| self.happens(id, Happening::Blocked, None));
    }

    /// Objects that steer towards someone.
    fn home_in(&mut self) {
        let homing = |a: &&Actor| a.alive() && a.body.object.as_ref().is_some_and(|o| o.homing.is_some());
        let ids: Vec<Id> = self.actors.values().filter(homing).map(|a| a.id).collect();
        for id in ids {
            let Some(h) = self.actors[&id].body.object.as_ref().and_then(|o| o.homing) else { continue };
            let goal = if h.to_me { self.actors[&id].master } else { self.target_of(id) };
            let goal = goal.and_then(|g| self.actors.get(&g)).map(|g| g.pos);
            let Some(a) = self.actors.get_mut(&id) else { continue };
            let speed = (h.speed + h.acceleration * a.age_ms / 1000.0).max(0.0);
            let ahead = if a.left { PI } else { 0.0 };
            let mut heading = a.heading.unwrap_or(ahead + h.start.to_radians());
            if let Some([x, y, _]) = goal {
                let wanted = (y - a.pos[1]).atan2(x - a.pos[0]);
                let turn = (wanted - heading + PI).rem_euclid(TAU) - PI;
                if turn.abs() <= h.sight.to_radians() {
                    let most = if h.turn > 0.0 { h.turn.to_radians() * TICK } else { f32::INFINITY };
                    heading += turn.clamp(-most, most);
                }
            }
            (a.heading, a.flight) = (Some(heading), None);
            (a.vel[0], a.vel[1]) = (speed * heading.cos(), speed * heading.sin());
            a.left = a.vel[0] < 0.0;
        }
    }

    /// Older monsters list what their attacks throw, and which ones leap.
    fn throw_by_table(&mut self) {
        let mut arrivals = Vec::new();
        let mut leaps = Vec::new();
        for a in self.actors.values().filter(|a| a.freeze_ms <= 0.0) {
            let (State::Attack(n), Some(habits)) = (a.state, a.body.habits.as_ref()) else { continue };
            let reached = |frame: usize| a.run.passed.iter().any(|(f, _)| *f == frame);
            for t in habits.throws.iter().filter(|t| t.attack == usize::from(n) && reached(t.frame)) {
                let pos = [a.pos[0] + t.pos[0] * a.forward(), a.pos[1] + t.pos[1], a.pos[2] + t.pos[2]];
                let arrival = Arrival {
                    skill_level: 0.0,
                    given: None,
                    ms: 0.0,
                    sort: Sort::Object,
                    index: t.object,
                    level: a.stats.level,
                    team: a.team,
                    pos,
                    left: a.left,
                    vel: [0.0; 3],
                    path: None,
                    life_ms: None,
                    by: Some(a.id),
                    shot: None,
                };
                let files: Vec<Option<String>> = if t.direct || t.particles.is_empty() {
                    vec![None; t.count.max(1) as usize]
                } else {
                    t.particles.iter().cloned().map(Some).collect()
                };
                arrivals.extend(files.into_iter().map(|file| (file, arrival.clone())));
            }
            let leap = habits.leaps.iter().find(|l| l.attack == usize::from(n) && reached(l.frames[0]));
            leaps.extend(leap.map(|l| (a.id, l.clone())));
        }
        for (file, arrival) in arrivals {
            match file {
                Some(file) => self.throw_out(&file, arrival),
                None => self.arrivals.push(arrival),
            }
        }
        for (id, leap) in leaps {
            let goal = self.target_of(id).and_then(|t| self.actors.get(&t)).map(|t| t.pos);
            let Some(a) = self.actors.get_mut(&id) else { continue };
            let off = goal.map_or([leap.limit[0] * a.forward(), 0.0], |g| [g[0] - a.pos[0], g[1] - a.pos[1]]);
            let off = [0, 1].map(|i| off[i].clamp(-leap.limit[i].abs(), leap.limit[i].abs()));
            // Up and down again in the time the way takes.
            let up = (2.0 * GRAVITY * leap.height.max(0.0)).sqrt();
            let seconds = if up > 0.0 { 2.0 * up / GRAVITY } else { off[0].abs() / leap.speed.max(1.0) };
            let seconds = seconds.max(TICK);
            a.vel = [off[0] / seconds, off[1] / seconds, up];
            a.lands_still = true;
        }
    }

    fn settle_hits(&mut self) {
        let mut hits = Vec::new();
        for a in self.actors.values().filter(|a| a.freeze_ms <= 0.0 && !a.gone && !a.harmless) {
            let Some(swing) = &a.swing else { continue };
            let cut = |b: &Box3| {
                let wide = swing.reach.map_or(b.size[0], |far| b.size[0].min(far / a.scale - b.pos[0]));
                Box3 { size: [wide, b.size[1], b.size[2]], ..*b }
            };
            let frame = swing.boxes.as_ref().map_or_else(|| a.clip_frame(), |c| c.frames.get(a.frame));
            let boxes = frame.into_iter().flat_map(|f| &f.hits).map(cut);
            let boxes: Vec<_> = boxes.filter(|b| b.size[0] > 0.0).map(|b| a.place(&b)).collect();
            if boxes.is_empty() {
                continue;
            }
            let turncoat = a.turncoat();
            for t in self.actors.values() {
                // A thing's `[attack myself]` is about who made it.
                let wanted = if t.id == a.id || (a.sort() == Sort::Object && self.origin_of(a.id) == t.id) {
                    swing.info.hits_self
                } else if t.team == NO_SIDE {
                    // Struck only by the side of whoever made it.
                    let side = |id: Option<Id>| id.and_then(|id| self.actors.get(&id)).map(|o| o.team);
                    swing.info.hits_enemies && side(t.master) == Some(a.team)
                } else if t.team == a.team {
                    swing.info.hits_friends || turncoat
                } else {
                    swing.info.hits_enemies
                };
                if !wanted || !t.alive() || t.gone || t.untouchable() || swing.done.contains(&t.id) {
                    continue;
                }
                let touched = t.clip_frame().into_iter().flat_map(|f| &f.body).map(|b| t.place(b)).find_map(|body| {
                    let hit = boxes.iter().find(|b| overlap(b, &body))?;
                    // The middle of what the two boxes share.
                    Some([0, 1, 2].map(|i| (hit[i][0].max(body[i][0]) + hit[i][1].min(body[i][1])) / 2.0))
                });
                hits.extend(touched.map(|at| (a.id, t.id, at)));
            }
        }
        for (by, to, at) in hits {
            // Something that stops at the first one it touches may have done so just now.
            if self.actors.get(&by).is_some_and(|a| !a.gone) {
                self.hit(by, to, at);
            }
        }
    }

    /// A barrier of the target's side that stands between it and what strikes it.
    fn barrier_against(&self, by: Id, to: Id) -> Option<Id> {
        let (from, target) = (self.actors.get(&by)?, self.actors.get(&to)?);
        let inside = |b: &Actor, p: [f32; 3]| {
            b.barrier
                .is_some_and(|[wide, _]| (p[0] - b.pos[0]).hypot((p[1] - b.pos[1]) / crate::words::FLAT) <= wide / 2.0)
        };
        let up = |b: &&Actor| b.team == target.team && !b.gone && b.barrier.is_some_and(|[_, hp]| hp > 0.0);
        self.actors.values().filter(up).find(|b| inside(b, target.pos) && !inside(b, from.pos)).map(|b| b.id)
    }

    /// Whoever is behind it in the end: the one who threw it.
    pub(crate) fn origin_of(&self, id: Id) -> Id {
        let mut at = id;
        for _ in 0..8 {
            match self.actors.get(&at).filter(|a| a.sort() == Sort::Object).and_then(|a| a.master) {
                Some(master) => at = master,
                None => break,
            }
        }
        at
    }

    /// Hit someone with one's current attack, wherever they are.
    pub(crate) fn hurt(&mut self, to: Id, by: Id) {
        let target = self.actors.get(&to).filter(|a| a.alive());
        let Some(at) = target.map(|a| [a.pos[0], a.pos[1], a.pos[2] + 40.0]) else { return };
        if let Some(a) = self.actors.get_mut(&by).filter(|a| a.swing.is_none()) {
            a.swing = a.body.attacks.get(&a.motion).cloned().map(Swing::new);
        }
        self.hit(by, to, at);
    }

    fn hit(&mut self, by: Id, to: Id, at: [f32; 3]) {
        if self.is_fairy(by) {
            return self.fairy_touches(by, to);
        }
        let owner = self.origin_of(by);
        self.foresee(to, owner);
        let (Some(attacker), Some(target)) = (self.actors.get(&by), self.actors.get(&to)) else { return };
        let Some(swing) = attacker.swing.clone() else { return };
        let info = &swing.info;
        // Whoever is blinded misses more often.
        let behind = target.left == attacker.left;
        let special = [(behind, target.stats.evasion_behind), (target.attacking(), target.stats.evasion_attacking)];
        let evasion = target.stats.evasion + special.iter().filter(|s| s.0).map(|s| s.1).sum::<f32>();
        let evades = (evasion - attacker.stats.hit_rate) * 0.1 + info.stuck;
        let missed = attacker.blur().max(evades);
        let missed = missed > 0.0 && self.rng.percent(missed.min(95.0));
        let mut info = AttackInfo::clone(info);
        // Blows of the weapon are made of what the weapon is.
        if info.element == Element::None && info.weapon_damage {
            let own = self.actors.get(&owner);
            info.element = match own.map_or(0.0, |a| a.stats.weapon_element) as u8 {
                1 => Element::Fire,
                2 => Element::Water,
                3 => Element::Dark,
                4 => Element::Light,
                _ => own.map(|a| a.body.element).unwrap_or_default(),
            };
        }
        if behind && info.kind != HitKind::IgnoreDefense {
            info.critical += attacker.stats.critical_behind[usize::from(info.kind == HitKind::Magical)];
        }
        let info = &info;
        let Damage { mut amount, critical } = damage(info, swing.boost, &attacker.stats, &target.stats, &mut self.rng);
        let harder = swing.hardness(&target.body.categories);
        if harder != 1.0 {
            amount = (amount * harder).floor();
        }
        if let Some(role) = self.actors.get(&owner).and_then(|o| o.body.role.as_ref()).filter(|_| amount > 0.0) {
            amount = (amount * role.who.damage).max(1.0).floor();
        }
        if let Some([.., most, least]) = self.actors.get(&owner).and_then(|o| o.comfort).filter(|_| amount > 0.0) {
            let more = least + (most - least) * self.rng.below(101) as f32 * 0.01;
            amount = (amount * (1.0 + more * 0.01)).floor();
        }
        if let Some(equality) = self.equality.as_ref().filter(|_| target.sort() == Sort::Player && amount > 0.0) {
            let health = target.hp / target.stats.hp_max.max(1.0) * 100.0;
            amount = (amount * equality.mercy(target.pos[2] >= 1.0, health)).max(1.0).floor();
        }
        // A raised guard helps against what comes from the front.
        let performs = matches!(target.state, State::Skill(..)) && target.left != attacker.left;
        let ward =
            target.cast.as_ref().and_then(|c| c.ward).filter(|_| performs && info.kind != HitKind::IgnoreDefense);
        if let Some([physical, magical]) = ward {
            let share = if info.kind == HitKind::Magical { magical } else { physical };
            amount = (amount * (1.0 - share * 0.01)).max(1.0).floor();
        }
        let weapon = attacker.weapon_hit.as_ref();
        let stop = info.hit_stop.or(weapon.map(|w| w.hit_stop)).unwrap_or(0.0);
        let longer = self.actors.get(&owner).map_or(0.0, |o| o.stats.stun_given);
        let stun = info.hit_delay.or(weapon.map(|w| w.hit_delay)).unwrap_or(1.0) * (1.0 + longer * 0.01);
        let forward = attacker.forward();
        let spark = Spark::new(info, weapon, target.attacking(), attacker.left);
        let feats = Feats {
            aerial: target.state == State::Thrown && target.pos[2] >= 1.0,
            counter: target.attacking(),
            // Which way bullets came from counts, not how the shooter stands.
            behind,
            overkill: target.hp - amount <= -OVERKILL * target.stats.hp_max,
        };
        let variant = self.rng.below(2) as u8;
        let goes_on = attacker.sort() != Sort::Object || attacker.piercing > self.rng.below(1000) as f32;
        let sound = info.hit_sound.clone().or_else(|| attacker.hit_sound.clone());

        if !missed && amount > 0.0 {
            let blow = Blow {
                info: Some(info),
                critical,
                counter: feats.counter,
                behind: feats.behind,
                overkill: feats.overkill,
                skill: None,
            };
            // What gear does as its wearer strikes is not for the creature's blows.
            if attacker.stats.creature == 0.0 {
                amount = self.gear_answers(owner, Moment::Struck, Some(to), &blow).on(amount, 1.0);
            }
            let softer = self.gear_answers(to, Moment::Hurt, Some(owner), &blow);
            amount = softer.on(amount, -1.0);
            self.give_back(owner, to, amount * softer.returns / 100.0);
        }
        // A barrier of the target's side takes what comes from outside it.
        if let Some(guard) = self.barrier_against(by, to).filter(|_| !missed && amount > 0.0) {
            if let Some(attacker) = self.actors.get_mut(&by) {
                attacker.swing.iter_mut().for_each(|s| s.done.push(to));
                attacker.gone |= !goes_on;
            }
            if let Some(g) = self.actors.get_mut(&guard) {
                g.barrier.iter_mut().for_each(|b| b[1] -= amount);
                g.cast.iter_mut().for_each(|c| c.hurt_by.push((owner, amount)));
            }
            return;
        }
        // What gear answered with may have ended the blow already.
        if let Some(attacker) = self.actors.get_mut(&by) {
            attacker.swing.iter_mut().for_each(|s| s.done.push(to));
            if missed {
                return;
            }
            if attacker.sort() != Sort::Object {
                attacker.freeze_ms = attacker.freeze_ms.max(stop);
            }
            attacker.last_struck = Some(to);
            self.asleep = false;
            attacker.last_critical = critical;
            attacker.gone |= !goes_on;
        }
        let Some(target) = self.actors.get_mut(&to) else { return };
        // Things on no side, such as the Nen Master's flowers, count what struck them; they neither fall nor reel.
        if target.team == NO_SIDE {
            *target.notes.entry("struck".to_owned()).or_default() += amount;
            target.freeze_ms = target.freeze_ms.max(stop);
            let thrown = owner != by;
            if amount > 0.0 {
                self.events.push(Event::Hit { by: owner, thrown, to, amount, critical, at, spark, feats, sound });
            }
            return;
        }
        let mut amount = amount;
        if let Some([share, price]) = target.mana_shield.filter(|[_, price]| *price > 0.0) {
            let taken = (amount * share).min(target.mp / price);
            target.mp -= taken * price;
            amount -= taken;
        }
        target.hp -= amount;
        target.freeze_ms = target.freeze_ms.max(stop);
        target.last_attacker = Some(owner);
        target.last_hit = Some((info.kind, info.element));
        target.hit_by_thing = owner != by;
        target.bled = spark.blood;
        target.wounds.push((0.0, amount));
        *target.grudges.entry(owner).or_default() += amount;
        let thrown = owner != by;
        if amount > 0.0 {
            self.events.push(Event::Hit { by: owner, thrown, to, amount, critical, at, spark, feats, sound });
        }
        if let Some(striker) = self.actors.get_mut(&owner).filter(|_| amount > 0.0) {
            striker.combo = (striker.combo.0 + 1, crate::score::COMBO_MS);
        }
        self.object_sound(by, "on attack");
        self.object_sound(to, "on damage");
        self.tell_of_hit(by, owner, to, amount);
        self.happens(by, Happening::Struck, Some(to));
        self.react_to_striking(by, owner);
        let Some(target) = self.actors.get(&to) else { return };
        let target_wears = target.body.object.as_ref().is_some_and(|o| o.wear.is_some());
        if target.hp <= 0.0 {
            self.kill(to, Some(owner));
            let blow = Blow { info: Some(info), critical, overkill: feats.overkill, ..Blow::default() };
            self.gear_answers(owner, Moment::Killed, Some(to), &blow);
            self.gear_answers(to, Moment::Died, Some(owner), &blow);
            return;
        }
        self.happens(to, Happening::Damaged, Some(by));
        if target_wears {
            self.chip(to, owner);
            return;
        }
        if amount > 0.0 {
            self.shock(to);
        }
        if let Some((status, numbers)) = &info.status {
            self.afflict(Some(owner), to, status, numbers);
        }
        // Some answer a hit with an attack instead of reeling from it.
        if ward.is_some() || self.react_to_hit(to) {
            return;
        }
        let Some(target) = self.actors.get_mut(&to).filter(|t| t.alive()) else { return };
        if target.armor() == DamageType::SuperArmor || target.sort() == Sort::Object || target.pinned() {
            return;
        }
        if target.cast.as_ref().is_some_and(|c| c.age_ms < c.casting_ms) && self.rng.percent(target.stats.firm_casting)
        {
            return;
        }
        let down = target.airborne() || target.state == State::Lying;
        match info.reaction {
            Reaction::None => {}
            Reaction::Damage if !down => {
                target.left = forward > 0.0;
                target.flinch(hit_stun_ms(target.stats.hit_recovery, stun), forward, variant);
            }
            _ => {
                target.left = forward > 0.0;
                target.throw(swing.push * forward, swing.lift);
            }
        }
    }

    /// A plain blow of so much, whatever lies between the two, and how it throws its target. For tests and tools.
    pub fn blow(&mut self, by: Id, to: Id, amount: f32, throws: Option<[f32; 2]>) {
        self.tell_of_hit(by, by, to, amount);
        self.drain(to, amount, Some(by));
        if let (Some([push, lift]), Some(a)) = (throws, self.actors.get_mut(&to).filter(|a| a.alive())) {
            a.throw(push, lift);
        }
    }

    pub(crate) fn kill(&mut self, id: Id, by: Option<Id>) {
        let Some(a) = self.actors.get_mut(&id).filter(|a| a.alive()) else { return };
        match a.sort() {
            Sort::Object if a.body.object.as_ref().is_some_and(|o| o.wear.is_some()) => self.crack(id, by),
            Sort::Object => {
                a.gone = true;
                self.events.push(Event::Broken { id });
            }
            _ => {
                a.die();
                if a.by_computer() {
                    // The way fighters lie has no end of its own that one could wait for.
                    let last = if a.motion == Motion::Last { a.clip().duration_ms() + 500.0 } else { 0.0 };
                    a.life_ms = Some(CORPSE_MS.max(last));
                }
                self.events.push(Event::Died { id, by: by.unwrap_or(id) });
                self.speak_last(id, dfo_data::Cue::Die);
            }
        }
    }

    /// A thing of the map was struck: it shows that, and may be a stage nearer to its end.
    fn chip(&mut self, id: Id, by: Id) {
        let Some(a) = self.actors.get_mut(&id) else { return };
        let Some(wear) = a.body.object.as_ref().and_then(|o| o.wear.clone()) else { return };
        a.blows += 1;
        if wear.blows.get(a.worn as usize).is_some_and(|n| a.blows >= *n) {
            self.crack(id, Some(by));
        } else {
            self.splinter(id, &wear, false);
        }
    }

    /// It reaches the next stage of its wear.
    fn crack(&mut self, id: Id, by: Option<Id>) {
        let Some(a) = self.actors.get_mut(&id) else { return };
        let Some(wear) = a.body.object.as_ref().and_then(|o| o.wear.clone()) else { return };
        a.worn += 1;
        let [opens, last] = wear.stages;
        let ends = wear.crumbles && a.worn >= last;
        if ends {
            (a.gone, a.hp) = (true, 0.0);
        } else {
            a.hp = a.stats.hp_max;
            // Programs may know better which picture comes when. Some have fewer pictures than stages, and trees only one, in which they shake.
            let pictures = a.body.object.as_ref().map_or(0, |o| o.etc_anis.iter().take_while(|p| p.is_some()).count());
            let own = a.cast.as_ref().is_some_and(|c| c.program.used("own pictures"));
            if let Some(n) = (pictures as u32).min(a.worn).checked_sub(1).filter(|_| !own) {
                a.begin_custom(n as u8);
            }
        }
        if a.worn == opens {
            self.events.push(Event::Opened { id, by });
        }
        if a.worn == last {
            self.events.push(Event::Broken { id });
        }
        self.splinter(id, &wear, ends);
    }

    fn is_fairy(&self, id: Id) -> bool {
        let object = self
            .actors
            .get(&id)
            .filter(|a| a.sort() == Sort::Object && a.body.object.as_ref().is_some_and(|o| o.wear.is_some()));
        object.is_some_and(|a| FAIRIES.contains(&a.body.index))
    }

    /// The fairies that live in barrels help the first player who touches them. What a fairy does and how well
    /// is in its number; its file has the words for it. How much health it gives, and how
    /// long and how strongly the others work, are guesses.
    fn fairy_touches(&mut self, fairy: Id, to: Id) {
        if self.actors.get(&to).is_none_or(|a| a.sort() != Sort::Player || !a.alive()) {
            return;
        }
        let Some(a) = self.actors.get_mut(&fairy).filter(|a| !a.gone) else { return };
        a.gone = true;
        let (number, pos, left, object) = (a.body.index - FAIRIES.start, a.pos, a.left, a.body.object.clone());
        let Some(wear) = object.and_then(|o| o.wear.clone()) else { return };
        let grade = (number % 10).min(2) as usize;
        let (share, ms) = ([25.0, 50.0, 100.0][grade], [10_000.0, 15_000.0, 20_000.0][grade]);
        let more = |mana| Effect::Recover { mana, percent: true, amount: share, ms: 1.0 };
        let level = [15.0, 25.0, 35.0][grade];
        match number / 100 {
            0 => self.take_effect(to, &more(false)),
            1 => self.take_effect(to, &more(true)),
            2 => [false, true].iter().for_each(|mana| self.take_effect(to, &more(*mana))),
            3 => self.take_effect(to, &Effect::SuperArmor { ms }),
            4 => self.take_effect(to, &Effect::Unbreakable { ms }),
            5 => self.afflict(None, to, "bless", &[1000.0, 0.0, 3.0 * ms, level, level, level, level]),
            _ => self.afflict(None, to, "haste", &[1000.0, 0.0, 3.0 * ms, level, level]),
        }
        let show = wear.remains.map(|file| Show::Animation { file, pos, left });
        self.events.extend(show.map(|show| Event::Show { by: fairy, show }));
    }

    fn splinter(&mut self, id: Id, wear: &Wear, ends: bool) {
        let Some(a) = self.actors.get(&id) else { return };
        let (pos, left, last) = (a.pos, a.left, a.worn >= wear.stages[1]);
        let at = [0, 1, 2].map(|i| pos[i] + wear.from[i]);
        let pick = |of: &[Option<String>; 2]| of[1].clone().filter(|_| last).or(of[0].clone());
        let particle = pick(&wear.particles).map(|file| Show::Particle { file, pos: at, left });
        let sound = pick(&wear.sounds).map(Show::Sound);
        let remains = wear.remains.clone().filter(|_| ends).map(|file| Show::Animation { file, pos, left });
        self.events.extend([particle, sound, remains].into_iter().flatten().map(|show| Event::Show { by: id, show }));
    }

    /// Those who watch over a door step aside once nobody is left to fight.
    pub fn open_gates(&mut self) {
        for a in self.actors.values_mut().filter(|a| a.sort() == Sort::Object && GATEKEEPERS.contains(&a.body.index)) {
            a.let_by = true;
            a.begin_custom(0);
        }
    }

    /// What an object's own file says is heard at some moment.
    pub(crate) fn object_sound(&mut self, id: Id, when: &str) {
        let Some(object) = self.actors.get(&id).and_then(|a| a.body.object.as_ref()) else { return };
        let heard = object.sounds.iter().filter(|(at, _)| at == when);
        self.events.extend(heard.map(|(_, tag)| Event::Show { by: id, show: Show::Sound(tag.clone()) }));
    }

    /// Make everyone of a team fall, without anyone to thank for it.
    pub fn fell_all(&mut self, team: u8) {
        self.arrivals.retain(|a| a.team != team || a.sort == Sort::Object);
        let fall = |a: &&Actor| a.team == team && a.by_computer() && a.alive();
        let ids: Vec<Id> = self.actors.values().filter(fall).map(|a| a.id).collect();
        ids.into_iter().for_each(|id| self.kill(id, None));
    }

    /// Objects and corpses whose time is over.
    fn end_lives(&mut self, dt_ms: f32) {
        let width = self.ground.width();
        let ids: Vec<Id> = self.actors.keys().copied().collect();
        for id in ids {
            let Some(a) = self.actors.get_mut(&id) else { continue };
            // Scripts can set health to nothing without a blow.
            if a.alive() && a.hp <= 0.0 && !a.gone {
                self.kill(id, None);
            }
            let Some(a) = self.actors.get_mut(&id) else { continue };
            if let Some(life) = &mut a.life_ms {
                *life -= dt_ms;
                a.gone |= *life <= 0.0;
            }
            let away = width > 0.0 && !(-1000.0..=width + 1000.0).contains(&a.pos[0]);
            a.gone |= a.sort() == Sort::Object && (away || a.is_over());
            if a.gone {
                self.finish(id);
            }
        }
    }

    fn finish(&mut self, id: Id) {
        self.last_words(id);
        let Some(a) = self.actors.get(&id) else { return };
        let object = a.body.object.clone().filter(|_| a.alive());
        if let Some(object) = object {
            self.object_sound(id, "on destroyobject");
            self.happens(id, Happening::Destroyed, None);
            let Some(a) = self.actors.get_mut(&id) else { return };
            for &index in &object.becomes {
                self.arrivals.push(Arrival {
                    skill_level: 0.0,
                    given: None,
                    ms: 0.0,
                    sort: Sort::Object,
                    index,
                    level: a.stats.level,
                    team: a.team,
                    pos: a.pos,
                    left: a.left,
                    vel: [0.0; 3],
                    path: None,
                    life_ms: None,
                    by: a.master,
                    shot: None,
                });
            }
            if let Some(file) = object.destroy_particle.clone() {
                let show = Show::Particle { file, pos: a.pos, left: a.left };
                self.events.push(Event::Show { by: id, show });
            }
            if a.body.scripts.contains_key(&a.actual(Motion::Last)) {
                // Its last script still has to play.
                (a.gone, a.life_ms, a.flight, a.held, a.hp) = (false, None, None, None, 0.0);
                a.vel = [0.0; 3];
                a.set(State::Dead, Motion::Last);
                return;
            }
        }
        // Everyone in the room may wait for the end of someone.
        let waits = |a: &&Actor| a.id != id && a.waits_for(Happening::SomeoneDestroyed);
        let waiting: Vec<Id> = self.actors.values().filter(waits).map(|a| a.id).collect();
        waiting.into_iter().for_each(|other| self.happens(other, Happening::SomeoneDestroyed, Some(id)));
        let removed = self.remove(id);
        let master = removed.as_ref().and_then(|a| a.master);
        // What a creature threw outlives its performance and is its owner's then.
        if removed.is_some_and(|a| a.stats.creature > 0.0 && a.sort() == Sort::Object) {
            let orphans = self.actors.values_mut().filter(|a| a.master == Some(id));
            orphans.for_each(|a| a.master = master);
            self.arrivals.iter_mut().filter(|a| a.by == Some(id)).for_each(|a| a.by = master);
        }
        self.events.push(Event::Gone { id });
    }
}

impl Actor {
    /// The script that runs now has a rule for this.
    fn waits_for(&self, what: Happening) -> bool {
        let script = self.body.scripts.get(&self.motion);
        script.is_some_and(|s| s.triggers.iter().any(|t| t.clauses.contains(&Clause::On(what))))
    }

    /// In the middle of something meant to hurt.
    fn attacking(&self) -> bool {
        use State::{Attack, Custom, DashAttack, JumpAttack, Shoot, Skill};
        matches!(self.state, Attack(_) | Custom(_) | DashAttack | JumpAttack | Shoot(_) | Skill(..))
    }

    /// Most objects fly through walls; some stop or break there.
    fn minds_walls(&self) -> bool {
        let ends = self.body.object.as_ref().is_some_and(|o| o.ends.contains(&End::Blocked));
        ends || self.waits_for(Happening::Blocked)
    }

    /// Chance in percent to miss because it cannot see.
    fn blur(&self) -> f32 {
        self.ailments.iter().find(|a| a.status == Status::Blind).map_or(0.0, |a| a.power[1])
    }

    /// Confused badly enough to hit its own side.
    pub(crate) fn turncoat(&self) -> bool {
        self.ailments.iter().any(|a| a.status == Status::Confuse && a.power[0] == 1.0)
    }

    /// Held so firmly that hits do not move it.
    pub(crate) fn pinned(&self) -> bool {
        self.held.is_some() || [Status::Freeze, Status::Stone, Status::Hold].into_iter().any(|s| self.has(s))
    }

    /// Whether an object has reached one of its ends.
    fn is_over(&self) -> bool {
        let Some(object) = &self.body.object else { return false };
        let played = self.finished && self.run.then.is_none();
        if self.state == State::Dead {
            return played;
        }
        // A program that wants to know about the end of its motions also says what comes then.
        let played = played && !self.cast.as_ref().is_some_and(|c| c.program.has("over"));
        let reached = |end: &End| match *end {
            End::AnimationOver => played,
            End::After(ms) => self.age_ms >= ms,
            End::Landed => self.age_ms > 50.0 && self.pos[2] <= 0.0,
            End::Blocked => self.blocked,
            End::Struck => self.last_struck.is_some(),
            End::Hit => self.last_attacker.is_some(),
        };
        // Without any, it stays until its animation is over, unless it is something to break.
        let lasts = self.placed || !object.ends.is_empty() || object.hp_max.is_some() || self.life_ms.is_some();
        let flying = self.flight.as_ref().is_some_and(|f| f.path.life_ms > 0.0) || self.held.is_some();
        object.ends.iter().any(reached) || (!lasts && !flying && played)
    }
}
