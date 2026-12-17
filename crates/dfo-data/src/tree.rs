//! `.ai` scripts: trees of questions that end in a number. Each monster has one
//! for what to do after a hit, where to go, which attack to use and how to move.

use crate::{
    Content,
    action::{Kind, Side},
    cursor::{Compare, Cursor},
    name, resolve,
};
use anyhow::{Result, ensure};
use dfo_formats::Token;

#[derive(Debug, Clone, Default)]
pub struct Tree {
    pub nodes: Vec<Node>,
    /// Questions this reader does not know; they are answered with no.
    pub unknown: Vec<String>,
}

#[derive(Debug, Clone)]
pub enum Node {
    Answer(f32),
    /// Player-like fighters answer with the name of a key script.
    Keys(String),
    Ask { ask: Ask, yes: Vec<Node>, no: Vec<Node>, after: Vec<Node> },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Amount {
    /// More or less than this share of the whole.
    Percent(f32),
    Points(f32),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Ask {
    /// Attack `n` is not ready.
    Cooling(u8),
    /// The target is within front, back, up, down.
    Inside([f32; 4]),
    /// Between far and near on each side: front, back, up, down.
    Around([f32; 8]),
    /// Front, back, up and down as in `Inside`, then the highest and lowest height.
    InBox([f32; 6]),
    /// Rolls a number for `Last`; always goes on.
    Roll(f32, f32),
    Chance(f32, f32),
    Last(Compare, f32),
    TargetDistance(Compare, f32),
    /// Numbers of states are in `docs/PARITY.md`.
    TargetState(u8),
    MyState(u8),
    MyAttack(u8),
    /// Asked right after an attack of one's own touched someone.
    Struck(bool),
    /// Asked right after being hit.
    Hit(bool),
    Hp(Compare, Amount),
    Mp(Compare, Amount),
    /// Lost this percentage of health since the last time it was asked.
    HpFell(f32),
    Level(f32, f32),
    /// A fellow fighter gave this order.
    Command(Compare, f32),
    /// The first rule of attack `n`'s script that is switched on.
    Enabled(u8, usize),
    /// Took more than this damage in the last two seconds.
    Hurt(f32),
    /// How many are within front, back, up, down; becomes `Last`.
    Number { area: [f32; 4], side: Option<Side>, kind: Option<Kind>, index: i32 },
    MyStatus(String),
    TargetStatus(String),
    FaceTarget,
    FollowMonster(i32),
    Never,
}

impl Tree {
    pub fn load(content: &Content, file: &str) -> Result<Self> {
        let mut tree = Self::default();
        tree.nodes = read_file(content, &dfo_formats::normalize_path(file), 0, &mut tree.unknown)?;
        Ok(tree)
    }
}

/// Some scripts put their tags in backticks.
fn plain(tokens: Vec<Token>) -> Vec<Token> {
    let tag = |t: Token| {
        let inner = t.as_str().and_then(|s| s.trim().strip_prefix('[')?.strip_suffix(']')).map(str::to_lowercase);
        match inner {
            Some(s) => s.strip_prefix('/').map_or_else(|| Token::Tag(s.clone()), |s| Token::Close(s.to_owned())),
            None => t,
        }
    };
    tokens.into_iter().map(tag).collect()
}

fn read_file(content: &Content, file: &str, depth: usize, unknown: &mut Vec<String>) -> Result<Vec<Node>> {
    ensure!(depth < 16, "{file} imports itself");
    let tokens = plain(content.script(file)?.tokens);
    let mut reader = Reader { content, file, depth, unknown };
    reader.nodes(&mut Cursor::new(&tokens))
}

struct Reader<'a> {
    content: &'a Content,
    file: &'a str,
    depth: usize,
    unknown: &'a mut Vec<String>,
}

impl Reader<'_> {
    /// Nodes up to the end of the branch they are in.
    fn nodes(&mut self, c: &mut Cursor) -> Result<Vec<Node>> {
        let mut out = Vec::new();
        while let Some(token) = c.rest.first() {
            match token {
                Token::Tag(t) if t == "true" || t == "false" => break,
                Token::Close(t) if t == "think" || t == "thik" => break,
                _ => {}
            }
            c.next();
            let Token::Tag(tag) = token else { continue };
            match tag.as_str() {
                "return" | "retrun" => out.push(Node::Answer(c.take_number().unwrap_or(-1.0))),
                "return str" => out.push(Node::Keys(c.take_str().unwrap_or_default().to_owned())),
                "import ai" => {
                    let file = resolve(self.file, c.take_str().unwrap_or_default());
                    if self.content.exists(&file) {
                        out.extend(read_file(self.content, &file, self.depth + 1, self.unknown)?);
                    } else {
                        self.unknown.push(format!("missing {file}"));
                    }
                }
                "think" => out.push(self.think(c)?),
                _ => {}
            }
        }
        Ok(out)
    }

    fn think(&mut self, c: &mut Cursor) -> Result<Node> {
        let end = c.rest.iter().position(|t| match t {
            Token::Tag(t) => matches!(t.as_str(), "true" | "false" | "think" | "return" | "return str" | "import ai"),
            Token::Close(t) => matches!(t.as_str(), "think" | "thik"),
            _ => false,
        });
        let (asked, rest) = c.rest.split_at(end.unwrap_or(c.rest.len()));
        c.rest = rest;
        let ask = ask(&mut Cursor::new(asked)).unwrap_or_else(|| {
            self.unknown.push(asked.first().map_or_else(String::new, |t| format!("{t:?}")));
            Ask::Never
        });
        let (mut yes, mut no, mut after) = (Vec::new(), Vec::new(), Vec::new());
        while !c.rest.is_empty() {
            if c.take_tag("true") {
                yes.extend(self.nodes(c)?);
            } else if c.take_tag("false") {
                no.extend(self.nodes(c)?);
            } else if matches!(c.rest.first(), Some(Token::Close(_))) {
                c.next();
                break;
            } else {
                after.extend(self.nodes(c)?);
            }
        }
        Ok(Node::Ask { ask, yes, no, after })
    }
}

/// `` `%>=` 50 `` or `` `>=` 100 ``.
fn amount(c: &mut Cursor) -> Option<(Compare, Amount)> {
    let percent = matches!(c.rest.first()?, Token::Str(s) if s.trim().starts_with('%'));
    let how = c.compare()?;
    let n = c.take_number()?;
    Some((how, if percent { Amount::Percent(n) } else { Amount::Points(n) }))
}

/// A state by number or name.
fn state(c: &mut Cursor) -> Option<u8> {
    if let Some(n) = c.take_number() {
        return Some(n as u8);
    }
    Some(match c.take_str()? {
        "sit" => 1,
        "down" => 4,
        "jump" => 6,
        "jump attack" => 7,
        "hold" => 9,
        _ => return None,
    })
}

fn ask(c: &mut Cursor) -> Option<Ask> {
    let tag = c.tag()?;
    c.next();
    Some(match tag {
        "void" => return void(c),
        "last result" => Ask::Last(c.compare()?, c.take_number()?),
        "target distance" | "distance" => Ask::TargetDistance(c.compare()?, c.take_number()?),
        "target state" => Ask::TargetState(state(c)?),
        "my state" | "state" => {
            c.compare();
            Ask::MyState(state(c)?)
        }
        "my attack" => Ask::MyAttack(c.int() as u8),
        "attack success" => Ask::Struck(c.int() != 0),
        "hit" => Ask::Hit(c.int() != 0),
        "hp" => {
            let (how, n) = amount(c)?;
            Ask::Hp(how, n)
        }
        "mp" => {
            let (how, n) = amount(c)?;
            Ask::Mp(how, n)
        }
        "my hp down" => {
            c.take_str();
            Ask::HpFell(c.take_number()?)
        }
        "my level" => {
            c.take_str();
            Ask::Level(c.take_number()?, c.take_number()?)
        }
        "command" => Ask::Command(c.compare()?, c.take_number()?),
        "my active status" => Ask::MyStatus(c.next().and_then(name).unwrap_or_default()),
        "target active status" => Ask::TargetStatus(c.next().and_then(name).unwrap_or_default()),
        "check target direction" => Ask::FaceTarget,
        "set friend monster" | "set target monster" => Ask::FollowMonster(c.int()),
        _ => return None,
    })
}

fn void(c: &mut Cursor) -> Option<Ask> {
    Some(match c.take_str()?.trim() {
        "is the skill in cooltime()" => Ask::Cooling(c.int().clamp(0, 255) as u8),
        "is target in attack area()" => Ask::Inside(c.array()),
        "is target in attack area_surround()" => Ask::Around(c.array()),
        "is target in attack area_box()" => Ask::InBox(c.array()),
        "get random()" => Ask::Roll(c.take_number()?, c.take_number()?),
        "check random()" => Ask::Chance(c.take_number()?, c.take_number()?),
        "is attack action enable()" => Ask::Enabled(c.int().clamp(0, 255) as u8, c.int().max(0) as usize),
        "damage check()" => Ask::Hurt(c.take_number()?),
        "enemy number of in attack area()" => {
            Ask::Number { area: c.array(), side: Some(Side::Enemy), kind: None, index: -1 }
        }
        "number of in attack area()" => {
            let area = c.array();
            let side = match c.take_str()? {
                "enemy" => Some(Side::Enemy),
                "friend" => Some(Side::Mine),
                _ => None,
            };
            let kind = match c.take_str()? {
                "monster" => Some(Kind::Monster),
                "character" => Some(Kind::Character),
                "apc" => Some(Kind::Companion),
                "passive object" => Some(Kind::Object),
                _ => None,
            };
            Ask::Number { area, side, kind, index: c.take_number().unwrap_or(-1.0) as i32 }
        }
        _ => return None,
    })
}
