//! Duels: where players fight each other, for how long, what makes them equals and what each rank takes. From
//! `etc/pvp_ref.etc`, `etc/pvpmapbasicdata.etc` and the PvP part of `etc/etcparameter.etc`.

use crate::{Climber, Content, Equality, dungeon::evenings};
use anyhow::Result;
use dfo_formats::Token;
use std::sync::Arc;

/// Somewhere to fight.
#[derive(Debug, Clone)]
pub struct Arena {
    pub map: String,
    /// The fewest and the most who fit.
    pub players: [usize; 2],
    /// Where each side begins: corner and size.
    pub sides: [[f32; 4]; 2],
}

#[derive(Debug, Clone)]
pub struct Duels {
    /// The points that each rank from the first on takes.
    ranks: Vec<i64>,
    pub ms: f32,
    pub arenas: Vec<Arena>,
    pub equality: Arc<Equality>,
    /// How much of their cooldowns skills that take cubes, and those of the Awakening, begin with.
    pub waits: [Option<f32>; 2],
}

impl Duels {
    pub fn load(content: &Content) -> Result<Self> {
        let (rules, places) = (content.script("etc/pvp_ref.etc")?, content.script("etc/pvpmapbasicdata.etc")?);
        let etc = content.script("etc/etcparameter.etc")?;
        let list = content.list("map/map.usa.lst")?;
        let floats = |tokens: &[Token]| -> Vec<f32> { tokens.iter().filter_map(Token::as_f64).map(|n| n as f32).collect() };
        let ranks = floats(rules.block("pvp experience").unwrap_or_default());
        // Number, large and small picture, and whether it is for the deathmatch, for tournaments, and for everyone.
        let ordinary = |t: &[Token]| {
            let row = floats(t);
            (row.len() >= 6 && row[3] == 0.0 && row[5] != 0.0).then(|| row[0] as i32)
        };
        let arena = |number: i32| {
            let map = list.get(&number).filter(|m| content.exists(m))?;
            let s = content.script(map).ok()?;
            let players = s.numbers("player number").filter(|n| n.len() >= 2)?;
            // The whole of it first, for those who fight for themselves.
            let areas = floats(s.get("pvp start area")?);
            let area = |i: usize| -> Option<[f32; 4]> { areas.get(i * 4..i * 4 + 4)?.try_into().ok() };
            Some(Arena { map: map.clone(), players: [players[0] as usize, players[1] as usize], sides: [area(1)?, area(2)?] })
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
        let waits = floats(etc.get("pvp high skill initial cool time rate").unwrap_or_default());
        Ok(Self {
            ranks: ranks.chunks_exact(2).map(|r| r[1] as i64).collect(),
            ms: rules.f64("pvp normal battle time").unwrap_or(180_000.0) as f32,
            arenas: places.blocks("pvp map basic data").filter_map(ordinary).filter_map(arena).collect(),
            equality: Arc::new(equality),
            waits: std::array::from_fn(|i| waits.get(i).copied()),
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
}
