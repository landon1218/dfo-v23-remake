//! `audio.xml`: the names scripts use for sounds, and the files behind them.

use anyhow::{Context, Result};
use std::{collections::HashMap, path::Path};

#[derive(Debug, Clone, PartialEq)]
pub enum Sound {
    /// One file, in the sound packs or, for music, in the client's `Music` folder.
    File { path: String, music: bool },
    /// One of these, by weight.
    Random(Vec<(String, f32)>),
    /// All of these: tag, delay and its random extra in seconds.
    Group(Vec<(String, f32, f32)>),
}

#[derive(Debug, Default)]
pub struct AudioTags(HashMap<String, Sound>);

/// `NAME="value"` pairs of one tag.
fn attributes(tag: &str) -> HashMap<&str, &str> {
    let mut out = HashMap::new();
    let mut rest = tag;
    while let Some((key, after)) = rest.split_once('=') {
        let Some((value, next)) = after.trim_start().strip_prefix('"').and_then(|v| v.split_once('"')) else { break };
        out.insert(key.split_whitespace().last().unwrap_or_default(), value);
        rest = next;
    }
    out
}

impl AudioTags {
    pub fn load(client: impl AsRef<Path>) -> Result<Self> {
        let file = client.as_ref().join("audio.xml");
        let bytes = std::fs::read(&file).with_context(|| file.display().to_string())?;
        Ok(Self::parse(&String::from_utf8_lossy(&bytes)))
    }

    fn parse(text: &str) -> Self {
        let mut sounds = HashMap::new();
        let mut open: Option<(String, Sound)> = None;
        for tag in text.split('<').skip(1).filter_map(|t| t.split('>').next()) {
            let kind = tag.split_whitespace().next().unwrap_or_default();
            let of = attributes(tag);
            let number = |key: &str, default: f32| of.get(key).and_then(|v| v.parse().ok()).unwrap_or(default);
            match (kind, of.get("ID")) {
                ("EFFECT" | "AMBIENT" | "MUSIC", Some(id)) => {
                    let path = of.get("FILE").copied().unwrap_or_default().replace('\\', "/").to_lowercase();
                    sounds.insert(id.to_uppercase(), Sound::File { path, music: kind == "MUSIC" });
                }
                ("RANDOM", Some(id)) => open = Some((id.to_uppercase(), Sound::Random(Vec::new()))),
                ("GROUP", Some(id)) => open = Some((id.to_uppercase(), Sound::Group(Vec::new()))),
                ("ITEM", _) => {
                    let item = of.get("TAG").copied().unwrap_or_default().to_uppercase();
                    match &mut open {
                        Some((_, Sound::Random(list))) => list.push((item, number("PROB", 1.0))),
                        Some((_, Sound::Group(list))) => {
                            list.push((item, number("DELAY", 0.0), number("DELAY_RANGE", 0.0)));
                        }
                        _ => {}
                    }
                }
                ("/RANDOM" | "/GROUP", _) => sounds.extend(open.take()),
                _ => {}
            }
        }
        Self(sounds)
    }

    pub fn get(&self, tag: &str) -> Option<&Sound> {
        self.0.get(&tag.to_uppercase())
    }

    /// Follow a tag to one file. `roll` is 0 to 1 and decides between random choices.
    pub fn file(&self, tag: &str, roll: f32) -> Option<(&str, bool)> {
        let mut sound = self.get(tag)?;
        for _ in 0..4 {
            let next = match sound {
                Sound::File { path, music } => return Some((path, *music)),
                Sound::Group(list) => &list.first()?.0,
                Sound::Random(list) => {
                    let mut left = roll * list.iter().map(|(_, p)| p).sum::<f32>();
                    let pick = list.iter().find(|(_, p)| {
                        left -= p;
                        left <= 0.0
                    });
                    &pick.or(list.last())?.0
                }
            };
            sound = self.get(next)?;
        }
        None
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_random_tags() {
        let tags = AudioTags::parse(
            r#"<EFFECT ID="A" FILE="sounds\A.wav"/><MUSIC ID="M" FILE="music\m.ogg" LOOP_DELAY="0"/>
               <RANDOM ID="R"><ITEM TAG="A" PROB="50"/><ITEM TAG="M" PROB="50"/></RANDOM>
               <GROUP ID="G"><ITEM TAG="R" DELAY="1.5"/></GROUP>"#,
        );
        assert_eq!(tags.file("a", 0.0), Some(("sounds/a.wav", false)));
        assert_eq!(tags.file("R", 0.2), Some(("sounds/a.wav", false)));
        assert_eq!(tags.file("G", 0.9), Some(("music/m.ogg", true)));
        assert_eq!(tags.file("nothing", 0.0), None);
    }
}
