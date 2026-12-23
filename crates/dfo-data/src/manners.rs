//! Words the original does not let one be called (`etc/slangname.etc`), and those its chat blots out
//! (`etc/slanglist.etc`).

use crate::Content;
use anyhow::Result;
use dfo_formats::Token;

#[derive(Debug, Clone, Default)]
pub struct Manners {
    /// In small letters.
    names: Vec<String>,
    /// Signs one cannot hide such a word behind.
    skip: Vec<char>,
    /// What a word looks like, `*` being anything, and what is shown instead.
    chat: Vec<(Vec<char>, String)>,
}

impl Manners {
    pub fn load(content: &Content) -> Result<Self> {
        let s = content.script("etc/slangname.etc")?;
        let words = |tokens: &[Token]| -> Vec<String> { tokens.iter().filter_map(Token::as_str).map(str::to_string).collect() };
        let names = words(s.block("slang").unwrap_or_default());
        let names = names.iter().map(|w| w.trim().to_lowercase()).filter(|w| !w.is_empty()).collect();
        let skip = s.block("one byte skip char").unwrap_or_default().iter().filter_map(Token::as_f64);
        let skip = skip.filter_map(|n| char::from_u32(n as u32)).collect();
        let s = content.script("etc/slanglist.etc")?;
        let chat = words(s.block("slang").unwrap_or_default());
        let chat = chat.chunks_exact(2).map(|w| (w[0].to_lowercase().chars().collect(), w[1].clone())).collect();
        Ok(Self { names, skip, chat })
    }

    /// Whether something may be called so. The shortest words, like "gm", only count as whole names: the script
    /// does not say so, but "Magma" is no insult.
    pub fn allows(&self, name: &str) -> bool {
        let bare: String = name.to_lowercase().chars().filter(|c| !self.skip.contains(c)).collect();
        !self.names.iter().any(|w| if w.chars().count() < 4 { bare == *w } else { bare.contains(w.as_str()) })
    }

    /// The same text with bad words blotted out.
    pub fn clean(&self, text: &str) -> String {
        let one = |word: &str| {
            let small: Vec<char> = word.to_lowercase().chars().collect();
            let bad = self.chat.iter().find(|(like, _)| matches(like, &small));
            bad.map_or(word, |(_, instead)| instead).to_string()
        };
        text.split(' ').map(one).collect::<Vec<_>>().join(" ")
    }
}

/// Whether a word looks like `like`, in which `*` stands for any letters or none.
fn matches(like: &[char], word: &[char]) -> bool {
    match like.split_first() {
        None => word.is_empty(),
        Some(('*', rest)) => (0..=word.len()).any(|n| matches(rest, &word[n..])),
        Some((first, rest)) => word.split_first().is_some_and(|(c, word)| c == first && matches(rest, word)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stars_stand_for_anything() {
        let ok = |like: &str, word: &str| matches(&like.chars().collect::<Vec<_>>(), &word.chars().collect::<Vec<_>>());
        assert!(ok("*bad*", "bad") && ok("*bad*", "verybadword") && ok("b*d", "bd") && ok("b*d", "blood"));
        assert!(!ok("bad", "badly") && !ok("*bad", "badly") && !ok("b*d", "bade") && !ok("*bad*", "bd"));
    }
}
