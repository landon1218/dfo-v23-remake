//! Walking over a script's tokens one piece at a time.

use dfo_formats::Token;

pub(crate) struct Cursor<'a> {
    pub rest: &'a [Token],
}

/// A value an action or AI script gives to something.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Number(f32),
    /// From the first up to, but not including, the second.
    Between(f32, f32),
    OneOf(Vec<f32>),
    Variable(String),
    /// The clock, in milliseconds.
    Now,
}

impl Default for Value {
    fn default() -> Self {
        Self::Number(0.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compare {
    Less,
    AtMost,
    Equal,
    Unequal,
    AtLeast,
    More,
}

impl Compare {
    pub fn parse(text: &str) -> Option<Self> {
        Some(match text.trim().trim_start_matches('%') {
            "<" => Self::Less,
            "<=" | "=<" => Self::AtMost,
            "=" | "==" => Self::Equal,
            "!=" | "<>" => Self::Unequal,
            ">=" | "=>" => Self::AtLeast,
            ">" => Self::More,
            _ => return None,
        })
    }

    pub fn holds(self, a: f32, b: f32) -> bool {
        match self {
            Self::Less => a < b,
            Self::AtMost => a <= b,
            Self::Equal => a == b,
            Self::Unequal => a != b,
            Self::AtLeast => a >= b,
            Self::More => a > b,
        }
    }
}

impl<'a> Cursor<'a> {
    pub fn new(rest: &'a [Token]) -> Self {
        Self { rest }
    }

    pub fn next(&mut self) -> Option<&'a Token> {
        let (first, rest) = self.rest.split_first()?;
        self.rest = rest;
        Some(first)
    }

    /// The next tag's name, if a tag is next.
    pub fn tag(&self) -> Option<&'a str> {
        match self.rest.first()? {
            Token::Tag(name) => Some(name),
            _ => None,
        }
    }

    pub fn take_tag(&mut self, name: &str) -> bool {
        let found = self.tag() == Some(name);
        if found {
            self.next();
        }
        found
    }

    pub fn take_number(&mut self) -> Option<f32> {
        let v = self.rest.first()?.as_f64()?;
        self.next();
        Some(v as f32)
    }

    pub fn take_str(&mut self) -> Option<&'a str> {
        let v = self.rest.first()?.as_str()?;
        self.next();
        Some(v)
    }

    pub fn numbers(&mut self) -> Vec<f32> {
        std::iter::from_fn(|| self.take_number()).collect()
    }

    /// The next numbers, with zeros for any that are missing.
    pub fn array<const N: usize>(&mut self) -> [f32; N] {
        let all = self.numbers();
        std::array::from_fn(|i| all.get(i).copied().unwrap_or(0.0))
    }

    pub fn int(&mut self) -> i32 {
        self.take_number().unwrap_or(0.0) as i32
    }

    pub fn value(&mut self) -> Option<Value> {
        match self.rest.first()? {
            Token::Str(name) => {
                self.next();
                Some(Value::Variable(name.clone()))
            }
            Token::Tag(tag) if tag == "random" => {
                self.next();
                Some(Value::Between(self.take_number()?, self.take_number()?))
            }
            Token::Tag(tag) if tag == "random select" => {
                self.next();
                let all = self.numbers();
                if matches!(self.rest.first(), Some(Token::Close(c)) if c == "random select") {
                    self.next();
                }
                Some(Value::OneOf(all))
            }
            Token::Tag(tag) if tag == "get time" => {
                self.next();
                Some(Value::Now)
            }
            _ => self.take_number().map(Value::Number),
        }
    }

    pub fn values<const N: usize>(&mut self) -> [Value; N] {
        std::array::from_fn(|_| self.value().unwrap_or_default())
    }

    /// `[>=]` or `` `>=` ``.
    pub fn compare(&mut self) -> Option<Compare> {
        let text = match self.rest.first()? {
            Token::Tag(t) | Token::Str(t) => t,
            _ => return None,
        };
        let found = Compare::parse(text)?;
        self.next();
        Some(found)
    }

    pub fn closes(&self, name: &str) -> bool {
        self.rest.iter().any(|t| matches!(t, Token::Close(n) if n == name))
    }

    /// Everything up to the matching `[/name]`, which is stepped over. The
    /// opening tag has been taken already. A few shipped blocks are never
    /// closed; those end where the script does.
    pub fn block(&mut self, name: &str) -> Cursor<'a> {
        let end = self.rest.iter().position(|t| matches!(t, Token::Close(n) if n == name));
        let body = &self.rest[..end.unwrap_or(self.rest.len())];
        self.rest = end.map_or(&[], |e| &self.rest[e + 1..]);
        Cursor::new(body)
    }
}
