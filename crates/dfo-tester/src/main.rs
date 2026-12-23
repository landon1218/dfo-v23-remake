//! Custom game testing and 1:1 DFO V23 parity verification tool.
//!
//! Subcommands:
//!   dfo-tester audit  [class|all] [--strict]
//!   dfo-tester skills [class|all] [--only N,M] [--json FILE] [--md FILE]
//!   dfo-tester parity
//!   dfo-tester dungeon [class|all]
//!   dfo-tester quests
//!   dfo-tester all    [--json FILE] [--md FILE]

mod audit;
mod dungeon;
mod parity;
mod quests;
mod skills;

use anyhow::{Result, bail};
use dfo_data::{AudioTags, Content};
use dfo_sim::Library;
use std::{path::PathBuf, sync::Arc};

pub const CLASSES: &[(i32, &str, &str)] = &[
    (0, "swordman", "Slayer"),
    (1, "fighter", "Fighter"),
    (2, "gunner", "Gunner"),
    (3, "mage", "Mage"),
    (4, "priest", "Priest"),
    (5, "atgunner", "Female Gunner"),
];

pub struct Env {
    pub root: PathBuf,
    pub client: PathBuf,
    pub content: Arc<Content>,
    pub library: Arc<Library>,
    pub audio: AudioTags,
}

impl Env {
    pub fn open() -> Result<Self> {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let client = std::env::var_os("DFO_CLIENT").map_or_else(|| root.join("client/game"), PathBuf::from);
        let content = Arc::new(Content::open(&client, vec![root.join("content")])?);
        let library = Arc::new(Library::new(content.clone())?);
        let audio = AudioTags::load(&client)?;
        Ok(Self { root, client, content, library, audio })
    }
}

pub fn select_classes(arg: Option<&str>) -> Result<Vec<(i32, &'static str, &'static str)>> {
    let Some(arg) = arg else { return Ok(CLASSES.to_vec()) };
    let low = arg.to_lowercase();
    if low == "all" {
        return Ok(CLASSES.to_vec());
    }
    let found: Vec<_> = CLASSES
        .iter()
        .copied()
        .filter(|(id, folder, label)| {
            id.to_string() == low
                || *folder == low
                || label.to_lowercase() == low
                || (low == "slayer" && *id == 0)
                || (low == "fgunner" && *id == 5)
        })
        .collect();
    if found.is_empty() {
        bail!("unknown class '{arg}' (use all, 0..5, swordman/slayer, fighter, gunner, mage, priest, atgunner)");
    }
    Ok(found)
}

fn flag_value(args: &[String], flag: &str) -> Option<String> {
    args.windows(2).find(|w| w[0] == flag).map(|w| w[1].clone())
}

fn has_flag(args: &[String], flag: &str) -> bool {
    args.iter().any(|a| a == flag)
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else {
        eprintln!(
            "DFO V23 Remake Custom Tester\n\
             Usage:\n  \
               dfo-tester audit   [class|all] [--strict]\n  \
               dfo-tester skills  [class|all] [--only 1,2] [--json out.json] [--md out.md]\n  \
               dfo-tester parity\n  \
               dfo-tester dungeon [class|all]\n  \
               dfo-tester quests\n  \
               dfo-tester all     [--json out.json] [--md out.md]"
        );
        std::process::exit(2);
    };
    let rest = &args[1..];
    let first_pos = rest.first().filter(|a| !a.starts_with("--")).map(String::as_str);
    let env = Env::open()?;

    match cmd {
        "audit" => {
            let classes = select_classes(first_pos)?;
            let ok = audit::run(&env, &classes, has_flag(rest, "--strict"))?;
            if !ok {
                std::process::exit(1);
            }
        }
        "skills" => {
            let classes = select_classes(first_pos)?;
            let only = flag_value(rest, "--only").map(|s| {
                s.split(',').filter_map(|n| n.trim().parse::<u16>().ok()).collect::<Vec<_>>()
            });
            let ok = skills::run(
                &env,
                &classes,
                only.as_deref(),
                flag_value(rest, "--json").as_deref(),
                flag_value(rest, "--md").as_deref(),
            )?;
            if !ok {
                std::process::exit(1);
            }
        }
        "parity" => {
            let ok = parity::run(&env)?;
            if !ok {
                std::process::exit(1);
            }
        }
        "quests" => {
            if !quests::run(&env)? {
                std::process::exit(1);
            }
        }
        "dungeon" => {
            let classes = select_classes(first_pos)?;
            let ok = dungeon::run(&env, &classes)?;
            if !ok {
                std::process::exit(1);
            }
        }
        "all" => {
            let classes = CLASSES.to_vec();
            let a = audit::run(&env, &classes, false)?;
            let s = skills::run(
                &env,
                &classes,
                None,
                flag_value(rest, "--json").as_deref(),
                flag_value(rest, "--md").as_deref(),
            )?;
            let p = parity::run(&env)?;
            if !(a && s && p) {
                std::process::exit(1);
            }
        }
        other => bail!("unknown command '{other}'"),
    }
    Ok(())
}
