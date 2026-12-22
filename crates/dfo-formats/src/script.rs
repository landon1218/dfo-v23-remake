//! The script text grammar shared by every content file.
//!
//! A script is a flat run of tokens. `[tag]` opens a section that lasts until
//! the next tag; some sections also have a matching `[/tag]`. Values are
//! numbers, `` `strings` ``, `<2::name_120>` string-table references and, in
//! skill commands, bare words such as `(UP)` and `&`.

use std::str::FromStr;

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    /// `[attack type]`, without the brackets and lower-cased.
    Tag(String),
    /// `[/attack type]`, without the brackets and slash.
    Close(String),
    Int(i64),
    Float(f64),
    Str(String),
    /// `<table::key>`
    Ref(u32, String),
    Word(String),
}

impl Token {
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Self::Int(v) => Some(*v as f64),
            Self::Float(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Self::Int(v) => Some(*v),
            Self::Float(v) => Some(*v as i64),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::Str(s) => Some(s),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Script {
    pub tokens: Vec<Token>,
}

fn number(text: &str) -> Option<Token> {
    if !text.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '+' | '-' | '.')) {
        return None;
    }
    if let Some(hex) = text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
        return i64::from_str_radix(hex, 16).ok().map(Token::Int);
    }
    if let Ok(v) = i64::from_str(text) {
        return Some(Token::Int(v));
    }
    f64::from_str(text).ok().filter(|v| v.is_finite()).map(Token::Float)
}

fn reference(body: &str) -> Option<Token> {
    let (table, key) = body.split_once("::")?;
    Some(Token::Ref(table.trim().parse().ok()?, key.trim().to_owned()))
}

impl Script {
    /// Never fails: malformed text (a handful of shipped files have stray
    /// characters) comes through as [`Token::Word`].
    pub fn parse(text: &str) -> Self {
        let mut tokens = Vec::new();
        let mut rest = text;
        while let Some(c) = rest.chars().next() {
            if c.is_whitespace() || c == '\0' || c == '\u{feff}' {
                rest = &rest[c.len_utf8()..];
                continue;
            }
            if rest.starts_with("//") {
                rest = &rest[rest.find('\n').unwrap_or(rest.len())..];
                continue;
            }
            if let Some(body) = rest.strip_prefix("/*") {
                // An unterminated comment hides the rest of the file.
                rest = body.find("*/").map_or("", |end| &body[end + 2..]);
                continue;
            }
            match c {
                '`' => {
                    let body = &rest[1..];
                    let end = body.find('`').unwrap_or(body.len());
                    tokens.push(Token::Str(body[..end].to_owned()));
                    rest = body.get(end + 1..).unwrap_or("");
                    continue;
                }
                '[' => {
                    let line = &rest[1..rest.find('\n').unwrap_or(rest.len())];
                    if let Some(end) = line.find(']') {
                        let name = line[..end].trim().to_lowercase();
                        tokens.push(match name.strip_prefix('/') {
                            Some(name) => Token::Close(name.trim().to_owned()),
                            None => Token::Tag(name),
                        });
                        rest = &rest[end + 2..];
                        continue;
                    }
                }
                '<' => {
                    let line = &rest[1..rest.find('\n').unwrap_or(rest.len())];
                    if let Some(end) = line.find('>') {
                        let body = &line[..end];
                        tokens.push(reference(body).unwrap_or_else(|| Token::Word(format!("<{body}>"))));
                        rest = &rest[end + 2..];
                        continue;
                    }
                }
                _ => {}
            }
            let first = c.len_utf8();
            let stop = |ch: char| ch.is_whitespace() || matches!(ch, '`' | '[' | ']' | '<' | '>');
            let mut end = rest[first..].find(stop).map_or(rest.len(), |i| first + i);
            if let Some(comment) = rest[..end].find("//").or_else(|| rest[..end].find("/*")) {
                end = comment.max(first);
            }
            let word = &rest[..end];
            tokens.push(number(word).unwrap_or_else(|| Token::Word(word.to_owned())));
            rest = &rest[end..];
        }
        Self { tokens }
    }

    /// A part of a script, to look into it like into a whole one.
    pub fn of(part: &[Token]) -> Self {
        Self { tokens: part.to_vec() }
    }

    /// Values following the first `[tag]`, up to the next tag of any kind.
    pub fn get(&self, tag: &str) -> Option<&[Token]> {
        self.all(tag).next()
    }

    /// Values of every `[tag]` section, in file order.
    pub fn all<'a>(&'a self, tag: &str) -> impl Iterator<Item = &'a [Token]> {
        self.tokens.iter().enumerate().filter(move |(_, t)| matches!(t, Token::Tag(n) if n == tag)).map(
            |(i, _)| {
                let rest = &self.tokens[i + 1..];
                let end = rest.iter().position(|t| matches!(t, Token::Tag(_) | Token::Close(_)));
                &rest[..end.unwrap_or(rest.len())]
            },
        )
    }

    /// Everything between `[tag]` and its `[/tag]`, nested tags included.
    pub fn block(&self, tag: &str) -> Option<&[Token]> {
        self.blocks(tag).next()
    }

    pub fn blocks<'a>(&'a self, tag: &str) -> impl Iterator<Item = &'a [Token]> {
        let mut at = 0;
        std::iter::from_fn(move || {
            let open = at + self.tokens[at..].iter().position(|t| matches!(t, Token::Tag(n) if n == tag))?;
            let mut depth = 1;
            for (i, token) in self.tokens.iter().enumerate().skip(open + 1) {
                match token {
                    Token::Tag(n) if n == tag => depth += 1,
                    Token::Close(n) if n == tag => depth -= 1,
                    _ => {}
                }
                if depth == 0 {
                    at = i + 1;
                    return Some(&self.tokens[open + 1..i]);
                }
            }
            at = self.tokens.len();
            None
        })
    }

    pub fn f64(&self, tag: &str) -> Option<f64> {
        self.get(tag)?.first()?.as_f64()
    }

    pub fn i64(&self, tag: &str) -> Option<i64> {
        self.get(tag)?.first()?.as_i64()
    }

    pub fn str(&self, tag: &str) -> Option<&str> {
        self.get(tag)?.first()?.as_str()
    }

    pub fn numbers(&self, tag: &str) -> Option<Vec<f64>> {
        Some(self.get(tag)?.iter().filter_map(Token::as_f64).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_every_token_kind() {
        let s = Script::parse(
            "[Attack Type] `[physic]` // note [x]\r\n[push aside] -30 1.5 0x7F\r\n/* [gone] */\
             [name] <2::name_120>\r\n[command] (UP) & (SKILL) [/command]",
        );
        assert_eq!(s.str("attack type"), Some("[physic]"));
        assert_eq!(s.numbers("push aside").unwrap(), [-30.0, 1.5, 127.0]);
        assert_eq!(s.get("gone"), None);
        assert_eq!(s.get("name").unwrap(), [Token::Ref(2, "name_120".into())]);
        assert_eq!(s.block("command").unwrap().len(), 3);
    }

    #[test]
    fn repeated_and_nested_sections() {
        let s = Script::parse("[area] 0 `a` [pos] 1 [/pos] [/area] [area] 1 [/area] [open] 5");
        assert_eq!(s.blocks("area").count(), 2);
        assert_eq!(s.block("area").unwrap().len(), 5);
        assert_eq!(s.all("area").map(|v| v[0].as_i64().unwrap()).collect::<Vec<_>>(), [0, 1]);
        assert_eq!(s.block("open"), None);
        assert_eq!(s.i64("open"), Some(5));
    }

    #[test]
    fn malformed_text_is_kept_not_lost() {
        assert_eq!(Script::parse("`open").tokens, [Token::Str("open".into())]);
        let words = ["[no", "close"].map(|w| Token::Word(w.into()));
        assert_eq!(Script::parse("[no close\n5").tokens, [&words[..], &[Token::Int(5)]].concat());
        assert_eq!(Script::parse("12//c\n3").tokens, [Token::Int(12), Token::Int(3)]);
        assert_eq!(Script::parse("]").tokens, [Token::Word("]".into())]);
    }
}
