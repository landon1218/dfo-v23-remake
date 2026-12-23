//! Pictures that slide in when somebody uses an awakening skill: `etc/ultimateskillcutscene.etc`.

use crate::Content;
use anyhow::{Context, Result};
use dfo_formats::{Script, Token};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub struct CutIn {
    pub ani: String,
    /// Mirrored for whoever looks to the left.
    pub turns: bool,
    /// Milliseconds since it began, and where it is on the screen by then.
    way: Vec<(f32, [f32; 2])>,
}

impl CutIn {
    /// By class and skill. Those meant for broadcast matches only are left out.
    pub fn all(content: &Content) -> Result<BTreeMap<(i32, u16), Self>> {
        let script = content.script("etc/ultimateskillcutscene.etc")?;
        let begins = |t: &Token| matches!(t, Token::Tag(n) if n == "skill index");
        let mut all = BTreeMap::new();
        for (i, _) in script.tokens.iter().enumerate().filter(|(_, t)| begins(t)) {
            let rest = &script.tokens[i + 1..];
            let end = rest.iter().position(begins).unwrap_or(rest.len());
            // The tag itself belongs to it.
            let s = Script::of(&script.tokens[i..i + 1 + end]);
            if s.i64("onair only") == Some(1) {
                continue;
            }
            let numbers = |tag: &str| s.numbers(tag).with_context(|| format!("a cut-in has no [{tag}]"));
            let [job, skill] = numbers("skill index")?[..] else { continue };
            let one = Self {
                ani: s.str("ani file").context("a cut-in has no picture")?.to_lowercase(),
                turns: s.i64("flip type") == Some(1),
                way: way(&numbers("start position")?, &numbers("move dir")?),
            };
            all.insert((job as i32, skill as u16), one);
        }
        Ok(all)
    }

    /// Where it is, until it is over.
    pub fn at(&self, ms: f32) -> Option<[f32; 2]> {
        let next = self.way.iter().position(|(t, _)| *t > ms)?;
        let ((t0, a), (t1, b)) = (self.way[next.checked_sub(1)?], self.way[next]);
        let share = (ms - t0) / (t1 - t0);
        Some([a[0] + (b[0] - a[0]) * share, a[1] + (b[1] - a[1]) * share])
    }
}

/// Rows say where to and how many pixels to go in a tenth of a second. Where it already is, that is how long to stay.
fn way(start: &[f64], rows: &[f64]) -> Vec<(f32, [f32; 2])> {
    let mut at = [start.first().copied().unwrap_or(0.0) as f32, start.get(1).copied().unwrap_or(0.0) as f32];
    let mut ms = 0.0;
    let mut way = vec![(ms, at)];
    for [x, y, number] in rows.as_chunks().0 {
        let (to, number) = ([*x as f32, *y as f32], *number as f32);
        let far = (to[0] - at[0]).hypot(to[1] - at[1]);
        ms += if far == 0.0 { number } else { far / number.max(1.0) * 100.0 };
        at = to;
        way.push((ms, at));
    }
    way
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_comes_stays_and_leaves() {
        let way = way(&[-400.0, 480.0], &[0.0, 480.0, 500.0, 0.0, 480.0, 800.0, -400.0, 480.0, 500.0]);
        let one = CutIn { ani: String::new(), turns: true, way };
        assert_eq!(one.at(0.0), Some([-400.0, 480.0]));
        assert_eq!(one.at(40.0), Some([-200.0, 480.0]));
        assert_eq!(one.at(500.0), Some([0.0, 480.0]));
        assert_eq!(one.at(920.0), Some([-200.0, 480.0]));
        assert_eq!(one.at(960.0), None);
    }
}
