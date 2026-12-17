//! What one hears from a fighter. The original keeps these sound tags in its
//! code, so they live in our own content: `[voice]` of a class file, and
//! `remake/monster/voices.etc` for monsters.

use crate::Content;
use dfo_formats::{Script, Token};
use std::collections::HashMap;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Voices(HashMap<String, String>);

/// The columns of the monsters' list.
const COLUMNS: [&str; 5] = ["talk", "hurt", "die", "attack", "find"];

impl Voices {
    /// The sound tag for one of the things a class file or the monsters' list names.
    pub fn get(&self, when: &str) -> Option<&str> {
        self.0.get(when).map(String::as_str)
    }

    pub fn of_class(class: &Script) -> Self {
        let block = class.block("voice").unwrap_or_default();
        let pair = |w: &[Token]| Some((w[0].as_str()?.to_owned(), w[1].as_str()?.to_owned()));
        Self(block.chunks_exact(2).filter_map(pair).collect())
    }

    /// By monster number.
    pub fn of_monsters(content: &Content) -> HashMap<i32, Self> {
        let script = content.script("remake/monster/voices.etc").unwrap_or_default();
        let rows = script.block("voices").unwrap_or_default().chunks_exact(1 + COLUMNS.len());
        let row = |row: &[Token]| {
            let tag = |(when, t): (&&str, &Token)| Some(((*when).to_owned(), t.as_str().filter(|t| !t.is_empty())?.to_owned()));
            Some((row[0].as_i64()? as i32, Self(COLUMNS.iter().zip(&row[1..]).filter_map(tag).collect())))
        };
        rows.filter_map(row).collect()
    }
}
