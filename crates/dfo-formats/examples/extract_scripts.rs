//! Write every script as UTF-8 text so the content can be searched.
//! Usage: extract_scripts <Script.pvf> <output folder>

use dfo_formats::{Pvf, normalize_path, pvf::decode_text};
use std::path::{Component, PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let [_, archive, out] = &args[..] else { return Err("usage: extract_scripts <Script.pvf> <folder>".into()) };
    let pvf = Pvf::open(archive)?;
    for entry in pvf.entries() {
        let path = PathBuf::from(normalize_path(&entry.path));
        if !path.components().all(|c| matches!(c, Component::Normal(_))) {
            return Err(format!("unsafe path {}", entry.path).into());
        }
        let target = PathBuf::from(out).join(path);
        std::fs::create_dir_all(target.parent().unwrap())?;
        let raw = pvf.read_entry(entry)?;
        if raw.contains(&0) {
            std::fs::write(target, raw)?;
        } else {
            std::fs::write(target, decode_text(&raw).replace('\r', ""))?;
        }
    }
    println!("{} files", pvf.entries().len());
    Ok(())
}
