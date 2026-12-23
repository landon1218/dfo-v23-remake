//! Faces one shows by writing their names. The words are those of `etc/emoticontypetags.etc`; which animation belongs
//! to which row is only in the original's program, so that is read off the pictures.

use crate::Content;
use anyhow::Result;
use dfo_formats::Token;

/// In the order of the rows.
const FACES: [&str; 25] = [
    "thank", "fear", "question", "lol", "oops", "agree", "satisfy", "insult", "sorry", "shy", "discontent", "love",
    "disappoint", "tired", "yawning", "sigh", "angry", "letsgo", "hi", "bye", "think", "cry", "overeat", "handclap",
    "npcskillicon",
];

/// What to write, and the animation it shows.
#[derive(Debug, Clone, PartialEq)]
pub struct Emoticon {
    pub tags: Vec<String>,
    pub ani: String,
}

impl Emoticon {
    pub fn all(content: &Content) -> Result<Vec<Self>> {
        let s = content.script("etc/emoticontypetags.etc")?;
        let words: Vec<&str> = s.block("emoticon tag").unwrap_or_default().iter().filter_map(Token::as_str).collect();
        let rows = words.split(|w| *w == "$END").filter(|row| !row.is_empty());
        let one = |(tags, face): (&[&str], &str)| Self {
            tags: tags.iter().map(|t| t.to_lowercase()).collect(),
            ani: format!("common/emoticon/{face}.ani"),
        };
        Ok(rows.zip(FACES).map(one).collect())
    }

    /// The first of these faces that the text asks for.
    pub fn in_text<'a>(all: &'a [Self], text: &str) -> Option<&'a Self> {
        let find = |word: &str| all.iter().find(|e| e.tags.iter().any(|t| t.eq_ignore_ascii_case(word)));
        text.split_whitespace().find_map(find)
    }
}
