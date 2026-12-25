//! Other forms a fighter can take: attacks of its own for one sub-class, or another body altogether. The original has
//! them in its code. Ours are the files in `remake/form/`.

use crate::Content;
use anyhow::Result;
use dfo_formats::{Script, Token};

#[derive(Debug, Clone, Default)]
pub struct Form {
    /// Another body: nothing that is worn shows, and whatever has no motion here just stands.
    pub whole: bool,
    /// What is played instead of which motion: another of its own motions such as `etc 9`, or a file.
    pub motions: Vec<(String, String)>,
    /// Files of the light that lies over them.
    pub lights: Vec<(String, String)>,
    /// Which of the `[etc attack info]` each attack uses.
    pub attacks: Vec<(String, usize)>,
    /// From which frame of each attack the next one can follow.
    pub combo_frames: Vec<usize>,
    /// The only skills there are in it, besides buffs. All of them if this is empty.
    pub skills: Vec<String>,
    /// So many shadows do what it did so many ms ago, each so much later than the one before.
    pub shadows: Option<(u32, f32)>,
    /// The weapon in hand does not show.
    pub bare_hands: bool,
    /// A running attack that meets nobody does not make it fall over.
    pub sure_footed: bool,
}

impl Form {
    pub fn load(content: &Content, name: &str) -> Result<Self> {
        Ok(Self::read(&content.script(&format!("remake/form/{name}.etc"))?))
    }

    fn read(s: &Script) -> Self {
        let pairs = |tag: &str| -> Vec<(String, Token)> {
            let block = s.block(tag).unwrap_or_default();
            block.chunks_exact(2).filter_map(|p| Some((p[0].as_str()?.to_owned(), p[1].clone()))).collect()
        };
        let files = |tag| pairs(tag).into_iter().filter_map(|(k, v)| Some((k, v.as_str()?.to_owned()))).collect();
        let attacks = pairs("attack info").into_iter().filter_map(|(k, v)| Some((k, v.as_i64()?.max(0) as usize)));
        let skills = s.block("skill").unwrap_or_default();
        Self {
            whole: s.numbers("whole").is_some_and(|n| n.first() == Some(&1.0)),
            motions: files("motion"),
            lights: files("light"),
            attacks: attacks.collect(),
            combo_frames: s.numbers("combo frames").unwrap_or_default().iter().map(|&n| n as usize).collect(),
            shadows: s.numbers("shadows").and_then(|n| Some((*n.first()? as u32, *n.get(1)? as f32))),
            bare_hands: s.numbers("bare hands").is_some_and(|n| n.first() == Some(&1.0)),
            sure_footed: s.numbers("sure footed").is_some_and(|n| n.first() == Some(&1.0)),
            skills: skills.iter().filter_map(|t| Some(t.as_str()?.to_owned())).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_form() {
        let text = "[whole] 1\n[motion]\n`attack 0` `a.ani`\n`etc 100` `b.ani`\n[/motion]\n[attack info]\n`attack 0` 16\n\
                    [/attack info]\n[combo frames] 3 4\n[skill]\n`backstep`\n[/skill]\n";
        let form = Form::read(&Script::parse(text));
        assert!(form.whole);
        assert_eq!(form.motions[1], ("etc 100".to_owned(), "b.ani".to_owned()));
        assert_eq!((form.attacks[0].1, form.combo_frames.len(), form.skills.len()), (16, 2, 1));
    }
}
