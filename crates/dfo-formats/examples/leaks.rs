//! Run before publishing: is anything out of the game's scripts in the files git would publish?
//! Compares whole lines, and fails if a file has more than a few in common with one script.
//! Usage: git ls-files | leaks <Script.pvf>

use dfo_formats::Pvf;
use rayon::prelude::*;
use std::{
    collections::{BTreeMap, HashMap},
    io::BufRead,
};

/// Short lines, such as a tag, are the same everywhere.
const LONG: usize = 24;
const MANY: usize = 3;

fn tidy(line: &str) -> String {
    line.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let archive = std::env::args().nth(1).unwrap_or_else(|| "client/game/Script.pvf".into());
    let mut ours: HashMap<String, Vec<String>> = HashMap::new();
    let mut files = 0;
    for file in std::io::stdin().lock().lines() {
        let file = file?;
        files += 1;
        let Ok(text) = std::fs::read_to_string(&file) else {
            println!("not text: {file}");
            continue;
        };
        for line in text.lines().map(tidy).filter(|l| l.len() >= LONG) {
            let places = ours.entry(line).or_default();
            if places.last() != Some(&file) {
                places.push(file.clone());
            }
        }
    }
    let pvf = Pvf::open(&archive)?;
    let found: Vec<(String, String, String)> = pvf
        .entries()
        .par_iter()
        .flat_map_iter(|entry| {
            let text = pvf.text(&entry.path).unwrap_or_default();
            let lines: Vec<String> = text.lines().map(tidy).filter(|l| ours.contains_key(l)).collect();
            let of = |line: String| ours[&line].clone().into_iter().map(move |f| (f, line.clone()));
            lines.into_iter().flat_map(of).map(|(f, line)| (f, entry.path.clone(), line)).collect::<Vec<_>>()
        })
        .collect();
    println!("{files} files, {} lines, {} scripts read", ours.len(), pvf.entries().len());
    let mut pairs: BTreeMap<(&str, &str), Vec<&str>> = BTreeMap::new();
    for (file, script, line) in &found {
        let lines = pairs.entry((file, script)).or_default();
        if !lines.contains(&line.as_str()) {
            lines.push(line);
        }
    }
    let mut seen = std::collections::BTreeSet::new();
    for lines in pairs.values() {
        seen.extend(lines.iter().copied());
    }
    println!("{} lines of ours are also in a script:", seen.len());
    seen.iter().take(40).for_each(|l| println!("  {}", l.chars().take(140).collect::<String>()));
    let copied: Vec<_> = pairs.iter().filter(|(_, lines)| lines.len() > MANY).collect();
    for ((file, script), lines) in &copied {
        println!("COPIED? {file} has {} lines of {script}", lines.len());
    }
    if copied.is_empty() { Ok(()) } else { Err("look at these before publishing".into()) }
}
