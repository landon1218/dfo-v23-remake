//! Static and compile-time audit of all skills and passive objects across all 6 classes.

use crate::Env;
use anyhow::Result;
use dfo_sim::Programs;
use std::{collections::BTreeSet, fs, path::Path};

const CRAFT_SKILLS: &[&str] = &[
    "disjointitem",
    "compoundcraft",
    "compoundweaving",
    "compoundmachine",
    "compoundchemistry",
    "enchant",
];

fn walk_rhai(dir: &Path, root: &Path, out: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk_rhai(&path, root, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rhai") {
            if let Ok(rel) = path.strip_prefix(root) {
                out.push(rel.to_string_lossy().replace('\\', "/"));
            }
        }
    }
}

pub fn run(env: &Env, classes: &[(i32, &str, &str)], strict: bool) -> Result<bool> {
    let programs = Programs::default();
    let mut compile_errors = Vec::new();
    let mut missing_actives = 0usize;

    // 1. Compile every skill & passive object Rhai file under content/remake/.
    let content_root = env.root.join("content");
    let mut all_scripts = Vec::new();
    walk_rhai(&content_root.join("remake/skill"), &content_root, &mut all_scripts);
    walk_rhai(&content_root.join("remake/passiveobject"), &content_root, &mut all_scripts);
    all_scripts.sort();

    let mut compiled = 0usize;
    for rel in &all_scripts {
        if rel.ends_with("/common.rhai") {
            continue;
        }
        match programs.compile(&env.content, rel) {
            Ok(_) => compiled += 1,
            Err(e) => compile_errors.push(format!("{rel}: {e:#}")),
        }
    }

    println!("=== DFO V23 SCRIPT AUDIT ===");
    println!("Compiled {compiled} Rhai programs, {} compile errors.", compile_errors.len());
    for err in &compile_errors {
        println!("  COMPILE ERROR: {err}");
    }

    // 2. Per-class skill coverage.
    println!(
        "\n{:<14} {:>5} {:>6} {:>6} {:>6} {:>9} {:>10}",
        "Class", "Total", "Own", "Common", "Cancel", "TodoAct", "TodoClassPas"
    );
    println!("{}", "-".repeat(66));

    let common_dir = content_root.join("remake/skill/common");
    let common_names: BTreeSet<String> = fs::read_dir(&common_dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.path().file_stem().and_then(|s| s.to_str()).map(str::to_lowercase))
        .collect();

    for &(job, folder, label) in classes {
        let body = env.library.player(job, 0, 1, &[])?;
        let list = env.library.skill_list(&body.name)?;
        let (mut own, mut com, mut cancel, mut todo_act, mut todo_pas) = (0, 0, 0, Vec::new(), Vec::new());

        for (&idx, path) in &list {
            let Ok(skill) = env.library.skill(path) else { continue };
            let stem = path.trim_end_matches(".skl").rsplit('/').next().unwrap_or(path).to_lowercase();
            let own_path = format!("remake/skill/{folder}/{stem}.rhai");
            let gunner_path = format!("remake/skill/gunner/{stem}.rhai");
            let has_program = env.content.exists(&own_path)
                || (folder == "atgunner" && env.content.exists(&gunner_path));

            if has_program {
                own += 1;
            } else if common_names.contains(&stem) {
                com += 1;
            } else if stem.starts_with("cancel") {
                cancel += 1;
            } else if CRAFT_SKILLS.contains(&stem.as_str()) {
                // Non-combat profession/craft passives.
            } else if skill.active {
                todo_act.push((idx, stem, skill.name.clone()));
            } else {
                todo_pas.push((idx, stem, skill.name.clone()));
            }
        }
        missing_actives += todo_act.len();
        println!(
            "{:<14} {:>5} {:>6} {:>6} {:>6} {:>9} {:>10}",
            label,
            list.len(),
            own,
            com,
            cancel,
            todo_act.len(),
            todo_pas.len()
        );
        if !todo_act.is_empty() {
            let preview: Vec<_> = todo_act.iter().take(8).map(|(i, s, _)| format!("{i}:{s}")).collect();
            let more = if todo_act.len() > 8 { format!(" (+{} more)", todo_act.len() - 8) } else { String::new() };
            println!("   missing active: {}{more}", preview.join(", "));
        }
    }

    Ok(compile_errors.is_empty() && (!strict || missing_actives == 0))
}
