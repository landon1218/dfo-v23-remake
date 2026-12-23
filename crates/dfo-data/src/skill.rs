use crate::{Content, tag_name};
use anyhow::Result;
use dfo_formats::{Script, Token, normalize_path};

/// Numbers that can differ between dungeons, PvP and the other modes.
#[derive(Debug, Clone, Default)]
pub struct SkillMode {
    /// At level 1 and at the maximum level.
    pub mp: [f32; 2],
    pub cooldown_ms: [f32; 2],
    /// How long one stands and prepares.
    pub casting_ms: [f32; 2],
    /// Time before it can first be used in a dungeon.
    pub start_cooldown_ms: [f32; 2],
    /// Item, and how many each use takes at the first and the last level.
    pub item: Option<(i32, u32, u32)>,
    pub static_data: Vec<f32>,
    /// One row per skill level.
    pub levels: Vec<Vec<f32>>,
}

#[derive(Debug, Clone)]
pub struct Skill {
    pub name: String,
    pub explain: String,
    pub active: bool,
    pub max_level: u32,
    pub max_level_by_job: Vec<u32>,
    pub jobs: Vec<u32>,
    pub required_level: u32,
    pub required_level_step: u32,
    pub cost: u32,
    pub required_skills: Vec<(i32, i32)>,
    pub magical: bool,
    /// `[skill class]`: which of the class's kinds of skill, such as Nen for the Fighter.
    pub class: u32,
    /// Else its own code starts the cooldown later.
    pub cools_itself: bool,
    pub icons: Vec<(String, u32)>,
    /// Directional input, e.g. `["(UP)", "&", "(SKILL)"]`.
    pub command: Vec<String>,
    pub dungeon: SkillMode,
    pub pvp: Option<SkillMode>,
}

/// Values of `[tag]`, whether or not it has a closing tag.
fn values<'a>(s: &'a Script, tag: &str) -> &'a [Token] {
    s.block(tag).or_else(|| s.get(tag)).unwrap_or_default()
}

/// A script without some of its blocks.
fn outside(s: &Script, blocks: &[&str]) -> Script {
    let mut inside: Option<&str> = None;
    let mut keeps = |token: &Token| match (token, inside) {
        (Token::Tag(tag), None) if blocks.contains(&tag.as_str()) => {
            inside = blocks.iter().copied().find(|b| b == tag);
            false
        }
        (Token::Close(tag), Some(block)) if tag == block => {
            inside = None;
            false
        }
        _ => inside.is_none(),
    };
    Script { tokens: s.tokens.iter().filter(|t| keeps(t)).cloned().collect() }
}

impl SkillMode {
    /// What a mode does not say holds for both and is at the top level.
    fn parse(tokens: &[Token], top: &Script) -> Self {
        let s = Script { tokens: tokens.to_vec() };
        let floats = |tag: &str| -> Vec<f32> {
            let own = values(&s, tag);
            let found = if own.is_empty() { values(top, tag) } else { own };
            found.iter().filter_map(|t| Some(t.as_f64()? as f32)).collect()
        };
        let pair = |tag: &str| {
            let v = floats(tag);
            let first = v.first().copied().unwrap_or(0.0);
            [first, v.get(1).copied().unwrap_or(first)]
        };
        let info = floats("level info");
        let columns = info.first().map_or(0, |&n| n.max(0.0) as usize);
        Self {
            mp: pair("consume mp"),
            cooldown_ms: pair("cool time"),
            casting_ms: pair("casting time"),
            start_cooldown_ms: pair("start cool time"),
            item: match floats("consume item")[..] {
                [item, first, last, ..] => Some((item as i32, first as u32, last as u32)),
                _ => None,
            },
            static_data: floats("static data"),
            levels: if columns == 0 { vec![] } else { info[1..].chunks_exact(columns).map(<[f32]>::to_vec).collect() },
        }
    }
}

impl Skill {
    /// The highest level that someone of this class and level can have.
    pub fn most(&self, grow_type: usize, level: u32) -> u32 {
        let class = self.max_level_by_job.get(grow_type).copied().unwrap_or(self.max_level).min(self.max_level);
        let Some(beyond) = level.checked_sub(self.required_level) else { return 0 };
        class.min(1 + beyond.checked_div(self.required_level_step).unwrap_or(class))
    }

    pub fn load(content: &Content, file: &str) -> Result<Self> {
        let s = content.script(file)?;
        let top = outside(&s, &["dungeon", "pvp"]);
        let ints = |tag: &str| -> Vec<i32> {
            values(&s, tag).iter().filter_map(|t| Some(t.as_i64()? as i32)).collect()
        };
        let counts = |tag: &str| -> Vec<u32> { ints(tag).iter().map(|&v| v.max(0) as u32).collect() };
        let first = |tag: &str, default: u32| counts(tag).first().copied().unwrap_or(default);
        Ok(Self {
            name: content.tag_text(&s, "name"),
            explain: content.tag_text(&s, "explain"),
            active: tag_name(&s, "type").as_deref() == Some("active"),
            max_level: first("maximum level", 1),
            max_level_by_job: counts("growtype maximum level"),
            jobs: counts("skill fitness growtype"),
            required_level: first("required level", 1),
            required_level_step: first("required level range", 0),
            cost: first("purchase cost", 0),
            required_skills: ints("pre required skill").chunks_exact(2).map(|p| (p[0], p[1])).collect(),
            cools_itself: first("auto cooltime apply", 1) != 0,
            magical: tag_name(&s, "weapon effect type").as_deref() == Some("magical"),
            class: first("skill class", 0),
            icons: values(&s, "icon")
                .windows(2)
                .filter_map(|w| Some((normalize_path(w[0].as_str()?), w[1].as_i64()? as u32)))
                .collect(),
            command: values(&s, "command")
                .iter()
                .filter_map(|t| match t {
                    Token::Word(word) => Some(word.clone()),
                    _ => None,
                })
                .collect(),
            dungeon: SkillMode::parse(s.block("dungeon").unwrap_or_default(), &top),
            pvp: s.block("pvp").filter(|b| !b.is_empty()).map(|b| SkillMode::parse(b, &top)),
        })
    }
}
