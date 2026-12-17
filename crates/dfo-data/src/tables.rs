use crate::Content;
use anyhow::{Result, ensure};

/// What a level gives every monster, before its own `[ability category]` percentages.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MonsterBase {
    pub strength: f64,
    pub vitality: f64,
    pub intelligence: f64,
    pub spirit: f64,
    pub hp: f64,
    pub mp: f64,
    pub physical_attack: f64,
    pub physical_defense: f64,
    pub magical_attack: f64,
    pub magical_defense: f64,
}

/// Changes per dungeon difficulty. `add` fields are added, `rate` fields multiply.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Difficulty {
    pub add_warlike: f64,
    pub add_sight: f64,
    pub rate_hp: f64,
    pub rate_attack_speed: f64,
    pub add_move_speed: f64,
    pub add_status_resistance: f64,
    pub rate_attack: f64,
    pub rate_defense: f64,
    pub add_hit_recovery: f64,
}

#[derive(Debug, Clone)]
pub struct Tables {
    /// Level 1 first.
    pub monsters: Vec<MonsterBase>,
    /// Normal, expert, master, king.
    pub difficulty: [Difficulty; 4],
    /// Total experience needed to leave level 1, 2, 3…
    pub exp: Vec<i64>,
}

impl Tables {
    pub fn load(content: &Content) -> Result<Self> {
        let numbers = |path: &str| -> Result<Vec<f64>> {
            Ok(content.script(path)?.tokens.iter().filter_map(|t| t.as_f64()).collect())
        };
        let rows = numbers("monster/monsterbaseparameter.tbl")?;
        ensure!(rows.len() % 11 == 0, "monster base table has {} numbers", rows.len());
        let monsters = rows
            .chunks_exact(11)
            .enumerate()
            .map(|(i, r)| {
                ensure!(r[0] == (i + 1) as f64, "monster base table: level {} at row {}", r[0], i + 1);
                Ok(MonsterBase {
                    strength: r[1],
                    vitality: r[2],
                    intelligence: r[3],
                    spirit: r[4],
                    hp: r[5],
                    mp: r[6],
                    physical_attack: r[7],
                    physical_defense: r[8],
                    magical_attack: r[9],
                    magical_defense: r[10],
                })
            })
            .collect::<Result<_>>()?;
        let d = numbers("monster/monsterapcdifficultybonus.tbl")?;
        ensure!(d.len() >= 44, "difficulty table has {} numbers", d.len());
        let difficulty = std::array::from_fn(|i| {
            let row = |r: usize| d[r * 4 + i];
            Difficulty {
                add_warlike: row(0),
                add_sight: row(1),
                rate_hp: row(4),
                rate_attack_speed: row(5),
                add_move_speed: row(6),
                add_status_resistance: row(7),
                rate_attack: row(8),
                rate_defense: row(9),
                add_hit_recovery: row(10),
            }
        });
        let exp = numbers("character/exptable.tbl")?.iter().map(|&v| v as i64).collect();
        Ok(Self { monsters, difficulty, exp })
    }

    pub fn monster(&self, level: u32) -> MonsterBase {
        self.monsters[(level.max(1) as usize - 1).min(self.monsters.len() - 1)]
    }

    /// The level a total amount of experience amounts to.
    pub fn level_for(&self, exp: i64) -> u32 {
        self.exp.iter().take_while(|&&need| need <= exp).count() as u32 + 1
    }
}
