//! What the original teaches beginners: the steps of the tutorial and advice at certain moments
//! (`etc/tutorialinfo.etc`), a book of them (`etc/tutorialbook.etc`), tips while loading (`etc/tutorialtip.etc`) and
//! in dungeons (`etc/tutorialdungeontip.etc`). When each step begins is only in the original's program.

use crate::{
    Content,
    things::{Speaker, who_says},
};
use anyhow::Result;
use dfo_formats::{Script, Token};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Lesson {
    pub title: String,
    /// Whether it stands at the lower edge.
    pub low: bool,
    /// Who says what, for everyone or for each class; 0 is the player.
    pub words: Vec<Vec<(Speaker, String)>>,
}

impl Lesson {
    pub fn lines(&self, job: usize) -> &[(Speaker, String)] {
        self.words.get(job).or(self.words.first()).map_or(&[], Vec::as_slice)
    }
}

#[derive(Debug, Clone, Default)]
pub struct Lessons {
    pub steps: BTreeMap<i32, Lesson>,
    /// Title and explanation.
    pub book: Vec<(String, String)>,
    /// From which level on, title and text.
    pub loading: Vec<(u32, String, String)>,
    /// One dungeon in so many shows a tip, up to this level and for so long.
    pub rate: u32,
    pub most_level: u32,
    pub ms: f32,
    pub tips: Vec<String>,
}

impl Lessons {
    pub fn load(content: &Content) -> Result<Self> {
        let text = |t: Option<&Token>| t.and_then(|t| content.display(t)).unwrap_or_default();
        let step = |tokens: &[Token]| {
            let number = |i: usize| tokens.get(i).and_then(Token::as_i64);
            let words = tokens.iter().skip(4).map(|t| who_says(&text(Some(t)), Speaker::You));
            let words: Vec<_> = words.filter(|w| !w.is_empty()).collect();
            // The last ones have no words yet.
            (!words.is_empty()).then_some(())?;
            Some((number(0)? as i32, Lesson { title: text(tokens.get(3)), low: number(1) == Some(1), words }))
        };
        let info = content.script("etc/tutorialinfo.etc")?;
        let book = content.script("etc/tutorialbook.etc")?;
        let page = |(title, words): (&[Token], &[Token])| (text(title.first()), text(words.first()));
        let loading = content.script("etc/tutorialtip.etc")?;
        let begins = |t: &Token| matches!(t, Token::Tag(n) if n == "no");
        let tips = loading.tokens.split(begins).map(Script::of).filter_map(|s| {
            let one = |tag: &str| text(s.get(tag).and_then(<[Token]>::first));
            Some((s.i64("level")? as u32, one("title"), one("content").replace("\\n", " ").replace('\n', " ")))
        });
        let inside = content.script("etc/tutorialdungeontip.etc")?;
        Ok(Self {
            steps: info.blocks("tutorial info").filter_map(step).collect(),
            book: book.all("title").zip(book.all("explain")).map(page).collect(),
            loading: tips.collect(),
            rate: inside.i64("rate").unwrap_or(5) as u32,
            most_level: inside.i64("level").unwrap_or(0) as u32,
            ms: inside.f64("time").unwrap_or(5000.0) as f32,
            tips: inside.get("tip").unwrap_or_default().iter().map(|t| text(Some(t))).filter(|t| !t.is_empty()).collect(),
        })
    }
}
