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
    /// By `[ability table]`: 0 everyone, 1 the summoned, 2 the War Rooms, 3 the Chaos dungeons; each level (the dungeon's
    /// number for the last two) with what it gives, lowest first.
    pub monsters: [Vec<(u32, MonsterBase)>; 4],
    /// Normal, expert, master, king.
    pub difficulty: [Difficulty; 4],
    /// Total experience needed to leave level 1, 2, 3…
    pub exp: Vec<i64>,
    /// How long status effects given by level alone last (`etc/activestatustable_ex.etc`).
    pub statuses: StatusTimes,
    /// What the weight of what one wears is multiplied by, and how much slower each kilogram of that makes one.
    pub burden: [f64; 2],
    /// Percent that each point of the summoner's intelligence adds to the physical and magical attack, health and mana
    /// of what they summon.
    pub summoned: [f64; 4],
    /// The share of poison, fire, bleeding and stone between players.
    pub ailing_players: f64,
    /// How fast traps work at each difficulty (`etc/difficultpenalty.etc`).
    pub trap_rate: [f64; 4],
}

/// `[active status duration]` in seconds, `[active status power 1]` as the seconds at level 1 and at
/// `[active status max level]`, in the original's order of statuses.
#[derive(Debug, Clone, Default)]
pub struct StatusTimes {
    pub max_level: f64,
    pub duration: Vec<f64>,
    pub power: Vec<[f64; 2]>,
}

impl StatusTimes {
    fn load(content: &Content) -> Self {
        let Ok(s) = content.script("etc/activestatustable_ex.etc") else { return Self::default() };
        let numbers =
            |tag: &str| -> Vec<f64> { s.get(tag).unwrap_or_default().iter().filter_map(|t| t.as_f64()).collect() };
        Self {
            max_level: numbers("active status max level").first().copied().unwrap_or(150.0),
            duration: numbers("active status duration"),
            power: numbers("active status power 1").as_chunks::<2>().0.to_vec(),
        }
    }

    /// Milliseconds that status number `status` lasts at `level` when nothing else says (code 008b97f0):
    /// a fixed time for some, for the others a straight line from level 1 to the highest (008b9110, 008adcb0).
    pub fn ms(&self, status: usize, level: f64) -> f64 {
        let seconds = match status {
            0 | 2 | 4 | 6 | 9 | 11 | 12 | 13 => self.duration.get(status).copied().unwrap_or(0.0),
            14 => 0.0,
            _ => {
                let Some(&[low, high]) = self.power.get(status) else { return 0.0 };
                let (at, top) = (level - 1.0, self.max_level - 1.0);
                if at >= top {
                    high
                } else if at < 1.0 {
                    low
                } else {
                    (high - low) * at / top + low
                }
            }
        };
        (seconds * 1000.0).max(0.0)
    }
}

impl Tables {
    pub fn load(content: &Content) -> Result<Self> {
        let numbers = |path: &str| -> Result<Vec<f64>> {
            Ok(content.script(path)?.tokens.iter().filter_map(|t| t.as_f64()).collect())
        };
        let strengths = |of: &str| -> Result<Vec<(u32, MonsterBase)>> {
            let rows = numbers(&format!("monster/{of}monsterbaseparameter.tbl"))?;
            ensure!(!rows.is_empty() && rows.len() % 11 == 0, "the {of} monster table has {} numbers", rows.len());
            let row = |r: &[f64]| {
                let base = MonsterBase {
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
                };
                (r[0] as u32, base)
            };
            let rows: Vec<_> = rows.chunks_exact(11).map(row).collect();
            ensure!(rows.is_sorted_by_key(|r| r.0), "the {of} monster table is out of order");
            Ok(rows)
        };
        let monsters = [strengths("")?, strengths("summon")?, strengths("warroom")?, strengths("chaos")?];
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
        let etc = content.script("etc/etcparameter.etc")?;
        let several = |tag: &str| etc.numbers(tag).unwrap_or_default();
        let traps = content.script("etc/difficultpenalty.etc").ok().and_then(|s| s.numbers("common trap explosion"));
        let (burden, summoned) = (several("equipment weight constant"), several("summoned monster status up rate"));
        Ok(Self {
            monsters,
            difficulty,
            exp,
            statuses: StatusTimes::load(content),
            burden: std::array::from_fn(|i| burden.get(i).copied().unwrap_or(0.0)),
            summoned: std::array::from_fn(|i| summoned.get(i).copied().unwrap_or(0.0)),
            ailing_players: etc.f64("active status user to user damage rate").unwrap_or(1.0),
            trap_rate: std::array::from_fn(|i| {
                traps.as_ref().and_then(|t| t.get(i)).filter(|n| **n > 0.0).map_or(1.0, |n| n / 100.0)
            }),
        })
    }

    pub fn monster(&self, level: u32) -> MonsterBase {
        self.strength(0, level)
    }

    /// The same out of one of the other tables. A level beyond them gets the nearest there is.
    pub fn strength(&self, table: usize, level: u32) -> MonsterBase {
        let rows = &self.monsters[table.min(self.monsters.len() - 1)];
        rows[rows.partition_point(|r| r.0 <= level).max(1) - 1].1
    }

    /// The level a total amount of experience amounts to.
    pub fn level_for(&self, exp: i64) -> u32 {
        self.exp.iter().take_while(|&&need| need <= exp).count() as u32 + 1
    }
}

#[cfg(test)]
mod tests {
    use super::StatusTimes;

    #[test]
    fn status_time_by_level() {
        // Stun: 1 s at level 1, 30 s at the highest level, a straight line between; poison: a fixed 7 s.
        let mut times = StatusTimes { max_level: 150.0, duration: vec![0.0; 18], power: vec![[0.0, 0.0]; 18] };
        times.power[3] = [1.0, 30.0];
        times.duration[2] = 7.0;
        assert_eq!(times.ms(3, 1.0), 1000.0);
        assert_eq!(times.ms(3, 150.0), 30000.0);
        assert!((times.ms(3, 75.5) - 15500.0).abs() < 1.0);
        assert_eq!(times.ms(2, 40.0), 7000.0);
    }
}
