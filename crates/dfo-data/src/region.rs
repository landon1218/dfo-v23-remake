//! Maps of whole regions with their towns (`region/minimap/*.mm`), and the large portraits of people.

use crate::{Content, name, things::Speaker};
use anyhow::{Context, Result};
use dfo_formats::{Script, Token, normalize_path};
use std::collections::HashMap;

type Picture = (String, u32);

/// A part of a town, as a rectangle in it and one on the region's map: left, top, right, bottom.
#[derive(Debug, Clone)]
pub struct MapPart {
    pub town: i32,
    pub area: i32,
    /// 0 an ordinary one, 1 a gate, 2 for fishing, 3 a pub, 4 before a dungeon.
    pub kind: i32,
    pub real: [f32; 4],
    pub drawn: [f32; 4],
    /// Who stands where in it.
    pub people: Vec<(i32, [f32; 2])>,
}

/// The entrance to a group of dungeons.
#[derive(Debug, Clone)]
pub struct MapWorld {
    pub index: i32,
    pub levels: (i32, i32),
    pub at: [f32; 2],
}

#[derive(Debug, Clone)]
pub struct RegionMap {
    pub map: Picture,
    pub back: Picture,
    pub parts: Vec<MapPart>,
    pub worlds: Vec<MapWorld>,
    /// People who teach a class its skills, by the class's number.
    pub teachers: HashMap<i32, i32>,
}

fn rect<const N: usize>(script: &Script, tag: &str) -> Option<[f32; N]> {
    let numbers = script.numbers(tag)?;
    let first: Vec<f32> = numbers.iter().take(N).map(|&n| n as f32).collect();
    first.try_into().ok()
}

fn picture(script: &Script, tag: &str) -> Option<Picture> {
    let v = script.get(tag)?;
    Some((normalize_path(v.first()?.as_str()?), v.get(1)?.as_i64()? as u32))
}

impl RegionMap {
    pub fn load(content: &Content, file: &str) -> Result<Self> {
        let s = content.script(file)?;
        let mut parts = Vec::new();
        for town in s.blocks("town") {
            let index = Script::of(town).i64("index").context("a town without a number")? as i32;
            for area in Script::of(town).blocks("area").map(Script::of) {
                let (Some(real), Some(drawn)) = (rect(&area, "real rect"), rect(&area, "project rect")) else { continue };
                let numbers = area.all("npc").map(|t| t.iter().filter_map(Token::as_f64).collect::<Vec<_>>());
                let people = numbers.filter(|n| n.len() >= 3).map(|n| (n[0] as i32, [n[1] as f32, n[2] as f32]));
                parts.push(MapPart {
                    town: index,
                    area: area.i64("index").unwrap_or(0) as i32,
                    kind: area.i64("type").unwrap_or(0) as i32,
                    real,
                    drawn,
                    people: people.collect(),
                });
            }
        }
        let world = |t: &[Token]| {
            let one = Script::of(t);
            let levels: [f32; 2] = rect(&one, "level")?;
            Some(MapWorld {
                index: one.i64("index")? as i32,
                levels: (levels[0] as i32, levels[1] as i32),
                at: rect(&one, "point")?,
            })
        };
        let teacher = |t: &[Token]| {
            let one = Script::of(t);
            Some((one.i64("index")? as i32, one.i64("skill")? as i32))
        };
        Ok(Self {
            map: picture(&s, "map").context("no map")?,
            back: picture(&s, "background").context("no background")?,
            worlds: s.blocks("world").filter_map(world).collect(),
            teachers: s.blocks("npc").filter_map(teacher).collect(),
            parts,
        })
    }

    /// Every region that has a map.
    pub fn list(content: &Content) -> Vec<Self> {
        ["arad", "heaven"].iter().filter_map(|n| Self::load(content, &format!("region/minimap/{n}.mm")).ok()).collect()
    }
}

/// The large portrait of everyone who has one (`etc/dialogwindowimageindex.etc`). Some fighters
/// have none of their own there but -2: they look like players.
pub fn portraits(content: &Content) -> HashMap<Speaker, Picture> {
    let Ok(s) = content.script("etc/dialogwindowimageindex.etc") else { return HashMap::new() };
    let mut all = HashMap::new();
    let kinds: [(&str, fn(i32) -> Speaker); 3] =
        [("npc", Speaker::Npc), ("apc", Speaker::Fighter), ("monster", Speaker::Monster)];
    for (kind, who) in kinds {
        let tokens = s.get(&format!("{kind} image index pair")).unwrap_or_default();
        let Some(file) = tokens.first().and_then(name_of) else { continue };
        let numbers: Vec<i64> = tokens[1..].iter().filter_map(Token::as_i64).collect();
        let drawn = numbers.as_chunks::<2>().0.iter().filter(|p| p[1] >= 0);
        all.extend(drawn.map(|p| (who(p[0] as i32), (file.clone(), p[1] as u32))));
    }
    all
}

fn name_of(token: &Token) -> Option<String> {
    token.as_str().map(normalize_path).or_else(|| name(token))
}
