//! Using skills by typing directions and then a key, as the `[command]` of each skill says.

use crate::actor::TYPED;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    Up,
    Down,
    Left,
    Right,
}

/// The key that ends a command.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Trigger {
    Attack,
    Jump,
    Skill,
    Buff,
}

/// Directions count for this long after the one before. A guess.
const WINDOW_MS: f32 = 400.0;

/// A command as its file writes it, such as `(DOWN), (UP), (SKILL)` or `(DOWN) & (JUMP)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Typed {
    pub ways: Vec<Way>,
    pub trigger: Trigger,
    /// The last direction has to be down still.
    pub holds: bool,
}

impl Typed {
    pub fn read(words: &[String]) -> Option<Self> {
        let (mut ways, mut trigger, mut holds) = (Vec::new(), None, false);
        for word in words {
            holds |= word.contains('&');
            let word: String = word.chars().filter(char::is_ascii_alphabetic).collect();
            match word.to_ascii_uppercase().as_str() {
                "UP" => ways.push(Way::Up),
                "DOWN" => ways.push(Way::Down),
                "LEFT" => ways.push(Way::Left),
                "RIGHT" => ways.push(Way::Right),
                "ATTACK" => trigger = Some(Trigger::Attack),
                "JUMP" => trigger = Some(Trigger::Jump),
                "SKILL" => trigger = Some(Trigger::Skill),
                "BUFF" => trigger = Some(Trigger::Buff),
                _ => {}
            }
        }
        Some(Self { ways, trigger: trigger?, holds })
    }
}

/// The directions pressed lately.
#[derive(Debug, Clone, Default)]
pub struct Strokes {
    /// Each with the time since the next one, or since then for the last.
    lately: VecDeque<(Way, f32)>,
    down: Vec<Way>,
    /// How the fighter stood when the first of them was pressed.
    began_left: bool,
}

impl Strokes {
    pub fn pass(&mut self, ms: f32) {
        if let Some(last) = self.lately.back_mut() {
            last.1 += ms;
            if last.1 > WINDOW_MS {
                self.lately.clear();
            }
        }
    }

    /// The directions that are down now, and which way the fighter stands.
    pub fn hold(&mut self, x: i8, y: i8, left: bool) {
        if self.lately.is_empty() {
            self.began_left = left;
        }
        let across = [(-1, Way::Left), (1, Way::Right)].into_iter().filter(|(n, _)| *n == x);
        let deep = [(-1, Way::Up), (1, Way::Down)].into_iter().filter(|(n, _)| *n == y);
        let down: Vec<Way> = across.chain(deep).map(|(_, way)| way).collect();
        for way in &down {
            if !self.down.contains(way) {
                self.lately.push_back((*way, 0.0));
            }
        }
        while self.lately.len() > 8 {
            self.lately.pop_front();
        }
        self.down = down;
    }

    /// The skills that this key now means, of those known with their commands: the ones with the most directions, the
    /// last known first, and 0 for the rest. `left` is how the fighter stands, since `(RIGHT)` is ahead for everyone.
    /// Directions also turn it, so how it stood at first and where it was sent last are as good. That is a guess.
    pub fn skills<'a>(
        &self,
        known: impl Iterator<Item = (u16, &'a [String])>,
        trigger: Trigger,
        left: bool,
    ) -> Option<[u16; TYPED]> {
        let sent = self.lately.iter().rev().find_map(|(way, _)| match way {
            Way::Left => Some(true),
            Way::Right => Some(false),
            _ => None,
        });
        let fits = |typed: &Typed| {
            [left, self.began_left, sent.unwrap_or(left)].into_iter().any(|left| self.fits(typed, trigger, left))
        };
        let typed = known.filter_map(|(skill, command)| Some((Typed::read(command)?, skill)));
        let typed: Vec<(Typed, u16)> = typed.filter(|(t, _)| fits(t)).collect();
        let most = typed.iter().map(|(t, _)| (t.ways.len(), t.holds)).max()?;
        // Attacks and jumps are not skills by themselves.
        if most.0 == 0 && matches!(trigger, Trigger::Attack | Trigger::Jump) {
            return None;
        }
        let mut skills = [0; TYPED];
        let same = typed.iter().rev().filter(|(t, _)| (t.ways.len(), t.holds) == most);
        skills.iter_mut().zip(same).for_each(|(place, (_, skill))| *place = *skill);
        Some(skills)
    }

    fn fits(&self, typed: &Typed, trigger: Trigger, left: bool) -> bool {
        let turn = |way: Way| match way {
            Way::Left if left => Way::Right,
            Way::Right if left => Way::Left,
            way => way,
        };
        {
            let n = typed.ways.len();
            let lately: Vec<Way> = self.lately.iter().map(|(way, _)| turn(*way)).collect();
            let held = !typed.holds || typed.ways.last().is_some_and(|w| self.down.iter().any(|d| turn(*d) == *w));
            // Of two held keys, only one was the last.
            typed.trigger == trigger && held && (lately.ends_with(&typed.ways) || typed.holds && n == 1)
        }
    }

    /// A command that was used is over.
    pub fn clear(&mut self) {
        self.lately.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(text: &str) -> Typed {
        let words: Vec<String> = text.split(' ').map(str::to_owned).collect();
        Typed::read(&words).unwrap()
    }

    #[test]
    fn reads_commands() {
        let upper = typed("(SKILL)");
        assert_eq!((upper.ways.len(), upper.trigger, upper.holds), (0, Trigger::Skill, false));
        let guard = typed("(DOWN), (UP), (BUFF)");
        assert_eq!((guard.ways, guard.trigger), (vec![Way::Down, Way::Up], Trigger::Buff));
        assert!(typed("(DOWN) & (JUMP)").holds);
    }

    #[test]
    fn directions_are_forgotten() {
        let mut s = Strokes::default();
        s.hold(0, 1, false);
        s.hold(0, 0, false);
        s.pass(100.0);
        s.hold(0, -1, false);
        assert_eq!(s.lately.len(), 2);
        s.pass(WINDOW_MS + 1.0);
        assert!(s.lately.is_empty());
    }

    #[test]
    fn finds_what_was_typed() {
        let known: Vec<(u16, Vec<String>)> = [
            (1, "(SKILL)"),
            (2, "(RIGHT) & (SKILL)"),
            (3, "(LEFT), (DOWN), (RIGHT), (SKILL)"),
            (4, "(UP), (RIGHT), (LEFT), (SKILL)"),
            (5, "(SKILL)"),
            (6, "(UP), (ATTACK)"),
            (7, "(ATTACK)"),
        ]
        .map(|(n, text)| (n, text.split(' ').map(str::to_owned).collect()))
        .into();
        // Each way is let go again, but for the last. It stands facing `left` all the while.
        let after = |ways: &[(i8, i8)], trigger: Trigger, left: bool| {
            let mut s = Strokes::default();
            for (i, (x, y)) in ways.iter().enumerate() {
                s.hold(*x, *y, left);
                s.pass(50.0);
                if i + 1 < ways.len() {
                    s.hold(0, 0, left);
                }
            }
            s.skills(known.iter().map(|(n, c)| (*n, c.as_slice())), trigger, left)
        };
        use Trigger::{Attack, Skill};
        assert_eq!(after(&[], Skill, false), Some([5, 1, 0, 0]));
        assert_eq!(after(&[(1, 0)], Skill, false), Some([2, 0, 0, 0]));
        assert_eq!(after(&[(-1, 0)], Skill, true), Some([2, 0, 0, 0]));
        assert_eq!(after(&[(-1, 0), (0, 1), (1, 0)], Skill, false), Some([3, 0, 0, 0]));
        assert_eq!(after(&[(1, 0), (0, 1), (-1, 0)], Skill, true), Some([3, 0, 0, 0]));
        assert_eq!(after(&[(0, -1), (1, 0), (-1, 0)], Skill, false), Some([4, 0, 0, 0]));
        assert_eq!(after(&[(0, -1)], Attack, false), Some([6, 0, 0, 0]));
        assert_eq!(after(&[], Attack, false), None);
    }
}
