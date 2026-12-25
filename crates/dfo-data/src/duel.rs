//! Duels: where players fight each other, for how long, what makes them equals and what each rank takes. From
//! `etc/pvp_ref.etc`, `etc/pvpmapbasicdata.etc` and the PvP part of `etc/etcparameter.etc`.

use crate::{Climber, Content, Equality, dungeon::evenings};
use anyhow::Result;
use dfo_formats::Token;
use std::sync::Arc;

/// Somewhere to fight.
#[derive(Debug, Clone)]
pub struct Arena {
    pub number: i32,
    pub map: String,
    /// The fewest and the most who fit.
    pub players: [usize; 2],
    /// Where those begin who fight for themselves, and where each of two sides does: corner and size.
    pub all: [f32; 4],
    pub sides: [[f32; 4]; 2],
    /// Its large and its small picture in `interface/pvp.img`.
    pub pictures: [u32; 2],
    /// Only for the deathmatch, in which nobody stays down.
    pub deathmatch: bool,
    /// Tournaments are held here too.
    pub tournament: bool,
}

#[derive(Debug, Clone)]
pub struct Duels {
    /// The points that each rank from the first on takes.
    ranks: Vec<i64>,
    /// How long an ordinary duel, a deathmatch and one bout of a relay take, and the same in a tournament.
    pub ms: f32,
    pub deathmatch_ms: f32,
    pub relay_ms: f32,
    pub tournament_ms: f32,
    /// In the order in which one chooses among them.
    pub arenas: Vec<Arena>,
    /// Whom the computer plays for practice: their picture in `interface/pvp/pvp_practice_apc.img` and their number.
    pub partners: Vec<(u32, i32)>,
    pub equality: Arc<Equality>,
    /// How much of their cooldowns skills that take cubes, and those of the Awakening, begin with.
    pub waits: [Option<f32>; 2],
    /// From this rank on one's place among everybody counts, and how many share each of the titles, the highest first.
    titles_from: u8,
    titles: Vec<usize>,
    /// Whoever has this rank or a higher one loses so many points a day.
    fades: (u8, i64),
    /// For those who lost once, twice and three times in a row, in percent: chance of critical hits, of blows that miss
    /// them and of missing themselves, and how much more their blows may do, at most and at least.
    comforts: Vec<[f32; 5]>,
}

/// The first of the titles above all ranks: God of War, Overlord, Lesser Overlord, Master and Expert, from the top.
const TITLES: u8 = 30;

impl Duels {
    pub fn load(content: &Content) -> Result<Self> {
        let (rules, places) = (content.script("etc/pvp_ref.etc")?, content.script("etc/pvpmapbasicdata.etc")?);
        let etc = content.script("etc/etcparameter.etc")?;
        let list = content.list("map/map.usa.lst")?;
        let floats = |tokens: &[Token]| -> Vec<f32> { tokens.iter().filter_map(Token::as_f64).map(|n| n as f32).collect() };
        let ranks = floats(rules.block("pvp experience").unwrap_or_default());
        // Number, large and small picture, and whether it is for the deathmatch, for tournaments, and for everyone.
        let open = |t: &[Token]| {
            let row = floats(t);
            (row.len() >= 6 && row[5] != 0.0).then_some(row)
        };
        let arena = |row: Vec<f32>| {
            let number = row[0] as i32;
            let map = list.get(&number).filter(|m| content.exists(m))?;
            let s = content.script(map).ok()?;
            let players = s.numbers("player number").filter(|n| n.len() >= 2)?;
            // The whole of it first, for those who fight for themselves.
            let areas = floats(s.get("pvp start area")?);
            let area = |i: usize| -> Option<[f32; 4]> { areas.get(i * 4..i * 4 + 4)?.try_into().ok() };
            Some(Arena {
                number,
                map: map.clone(),
                players: [players[0] as usize, players[1] as usize],
                all: area(0)?,
                sides: [area(1)?, area(2)?],
                pictures: [row[1] as u32, row[2] as u32],
                deathmatch: row[3] != 0.0,
                tournament: row[4] != 0.0,
            })
        };
        let table = evenings(&etc, "pvp equalization");
        // What one calls has a share of the health that its master gets.
        let share = etc.f64("pvp slave hp equalization").unwrap_or(1.0) as f32;
        let mut called = table.clone();
        called.iter_mut().for_each(|row| row[2] *= share);
        let mercy = floats(etc.block("pvp defense bonus").unwrap_or_default());
        let mut equality = Equality {
            airborne: mercy.first().copied().unwrap_or(0.0),
            // Two numbers for steering in the air lie between.
            cornered: mercy.get(3..).unwrap_or_default().chunks_exact(2).map(|r| (r[0], r[1])).collect(),
            ..Equality::default()
        };
        equality.evenings[Climber::Player as usize] = table.clone();
        equality.evenings[Climber::Fighter as usize] = table;
        equality.evenings[Climber::Monster as usize] = called;
        let partners = content.script("etc/pvppracticeailist.etc").ok();
        let partners = partners.map(|s| floats(s.block("ai list").unwrap_or_default())).unwrap_or_default();
        let time = |what: &str, or: f64| rules.f64(what).unwrap_or(or) as f32;
        let waits = floats(etc.get("pvp high skill initial cool time rate").unwrap_or_default());
        Ok(Self {
            ranks: ranks.chunks_exact(2).map(|r| r[1] as i64).collect(),
            ms: time("pvp normal battle time", 180_000.0),
            deathmatch_ms: time("pvp deathmatch battle time", 600_000.0),
            relay_ms: time("pvp relay battle time", 120_000.0),
            tournament_ms: time("pvp normal battle time for tournament", 240_000.0),
            arenas: places.blocks("pvp map basic data").filter_map(open).filter_map(arena).collect(),
            partners: partners.chunks_exact(2).map(|r| (r[0] as u32, r[1] as i32)).collect(),
            equality: Arc::new(equality),
            waits: std::array::from_fn(|i| waits.get(i).copied()),
            titles_from: rules.f64("pvp rank rate grade").unwrap_or(f64::from(TITLES)) as u8,
            titles: floats(rules.block("pvp rank rate").unwrap_or_default()).into_iter().map(|n| n as usize).collect(),
            fades: match floats(rules.get("pvp experience loss").unwrap_or_default())[..] {
                [rank, points, ..] => (rank as u8, points as i64),
                _ => (u8::MAX, 0),
            },
            // The first row is for a moment of danger that no file explains.
            comforts: floats(etc.block("pvp serial lose prevetion").unwrap_or_default())
                .chunks_exact(5)
                .skip(1)
                .filter_map(|row| row.try_into().ok())
                .collect(),
        })
    }

    /// From 0 to 29, as the pictures of `interface/pvp_result.img` go.
    pub fn rank(&self, points: i64) -> u8 {
        let most = self.ranks.len().saturating_sub(1);
        self.ranks.iter().filter(|need| points >= **need).count().min(most) as u8
    }

    /// The points at which a rank begins and at which the next one does.
    pub fn span(&self, rank: u8) -> [i64; 2] {
        let of = |rank: usize| rank.checked_sub(1).and_then(|i| self.ranks.get(i)).copied();
        let from = of(rank.into()).unwrap_or(0);
        [from, of(usize::from(rank) + 1).unwrap_or(from).max(from)]
    }

    /// The points from which on one's place among everybody counts.
    pub fn contended(&self) -> i64 {
        self.span(self.titles_from)[0]
    }

    /// The rank, or from 30 to 34 the title of those than whom only so many are better.
    pub fn title(&self, points: i64, better: usize) -> u8 {
        let rank = self.rank(points);
        let place = self.titles.iter().position(|most| better < *most).filter(|_| rank >= self.titles_from);
        place.map_or(rank, |i| TITLES + (self.titles.len() - 1 - i) as u8)
    }

    pub fn fades(&self, points: i64) -> bool {
        self.rank(points) >= self.fades.0
    }

    /// What is left after so many days. Nobody loses the rank itself that way.
    pub fn faded(&self, points: i64, days: u64) -> i64 {
        let (from, loss) = self.fades;
        if self.rank(points) < from { points } else { (points - loss * days.min(10_000) as i64).max(self.span(from)[0]) }
    }

    /// What a duel gives to whoever has lost so many in a row.
    pub fn comfort(&self, lost: u8) -> Option<[f32; 5]> {
        self.comforts.get(usize::from(lost).min(self.comforts.len()).checked_sub(1)?).copied()
    }
}
