//! Takes what the remake needs out of a player's own DFO V23 (English) folder.
//! None of it comes with the remake: no game files, no game.

use anyhow::{Context, Result, bail};
use dfo_formats::{Packs, Pvf};
use std::{
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
};

const HELP: &str = "dfo-setup GAME_FOLDER OUT_FOLDER
  Copies the scripts, pictures, sounds and music of DFO V23 (English).";

/// Folders the remake reads, and the kind of file it wants from each.
const FOLDERS: [(&str, &str); 3] = [("ImagePacks2", "npk"), ("SoundPacks", "npk"), ("Music", "ogg")];
const FILES: [&str; 2] = ["Script.pvf", "audio.xml"];
/// Only the English release has this list of classes.
const ENGLISH: &str = "character/character.usa.lst";
/// How many scripts the release has that the remake was made with.
const SCRIPTS: usize = 99_483;

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let [from, to] = &args[..] else { bail!("{HELP}") };
    let game = find(from, 3).with_context(|| {
        format!("there is no DFO game in {}: no Script.pvf beside ImagePacks2, SoundPacks and Music", from.display())
    })?;
    println!("Found the game in {}", game.display());
    check(&game)?;
    let wanted = wanted(&game)?;
    let total: u64 = wanted.iter().map(|(_, size)| size).sum();
    println!("Taking {} files, {} MB", wanted.len(), total / 1_000_000);
    take(&game, to, &wanted, total)?;
    // Reading the copy proves it is whole.
    check(to)?;
    println!("Done. The remake no longer needs the original folder.");
    Ok(())
}

fn is_game(dir: &Path) -> bool {
    FILES.iter().all(|f| dir.join(f).is_file()) && FOLDERS.iter().all(|(d, _)| dir.join(d).is_dir())
}

/// People may choose the folder around the game's.
fn find(dir: &Path, depth: u32) -> Option<PathBuf> {
    if is_game(dir) {
        return Some(dir.to_owned());
    }
    let inside = fs::read_dir(dir).ok().filter(|_| depth > 0)?;
    inside.flatten().map(|e| e.path()).filter(|p| p.is_dir()).find_map(|p| find(&p, depth - 1))
}

/// Is this the right release, and can all of it be read?
fn check(game: &Path) -> Result<()> {
    let scripts = Pvf::open(game.join("Script.pvf")).context("Script.pvf cannot be read: is this DFO V23?")?;
    if scripts.find(ENGLISH).is_none() {
        bail!("this is not the English release: its scripts lack {ENGLISH}");
    }
    if scripts.entries().len() != SCRIPTS {
        println!("Note: this release has {} scripts, not {SCRIPTS} like V23. Some things may not work.", scripts.entries().len());
    }
    Packs::sprites(game).context("the pictures (ImagePacks2) cannot be read")?;
    Packs::sounds(game).context("the sounds (SoundPacks) cannot be read")?;
    Ok(())
}

/// Every file to take, relative to the game's folder, and its size.
fn wanted(game: &Path) -> Result<Vec<(PathBuf, u64)>> {
    let mut list: Vec<PathBuf> = FILES.iter().map(PathBuf::from).collect();
    for (folder, kind) in FOLDERS {
        for entry in fs::read_dir(game.join(folder))? {
            let name = entry?.file_name();
            if Path::new(&name).extension().and_then(OsStr::to_str).is_some_and(|e| e.eq_ignore_ascii_case(kind)) {
                list.push(Path::new(folder).join(name));
            }
        }
    }
    list.sort();
    list.into_iter().map(|file| Ok((file.clone(), fs::metadata(game.join(file))?.len()))).collect()
}

fn take(game: &Path, to: &Path, wanted: &[(PathBuf, u64)], total: u64) -> Result<()> {
    fs::create_dir_all(to)?;
    // Keeps Godot from importing the music as part of the project.
    fs::write(to.join(".gdignore"), "")?;
    for (folder, _) in FOLDERS {
        fs::create_dir_all(to.join(folder))?;
    }
    let (mut done, mut told) = (0, 0);
    for (file, size) in wanted {
        let target = to.join(file);
        // A setup that was interrupted goes on where it was.
        if !fs::metadata(&target).is_ok_and(|m| m.len() == *size) {
            let part = target.with_extension("part");
            fs::copy(game.join(file), &part)
                .and_then(|_| fs::rename(&part, &target))
                .with_context(|| format!("cannot copy {} (is the disk full?)", file.display()))?;
        }
        done += size;
        let percent = done * 100 / total.max(1);
        if percent >= told + 10 {
            told = percent;
            println!("  {percent}%");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_game_inside_and_takes_only_what_is_needed() {
        let root = std::env::temp_dir().join(format!("dfo-setup-{}", std::process::id()));
        let game = root.join("Games/DFO");
        for (folder, _) in FOLDERS {
            fs::create_dir_all(game.join(folder)).unwrap();
        }
        for (file, text) in [("Script.pvf", "scripts"), ("audio.xml", "tags"), ("DFO.exe", "no"), ("Music/a.ogg", "song"),
            ("Music/a.txt", "no"), ("ImagePacks2/b.NPK", "pictures")]
        {
            fs::write(game.join(file), text).unwrap();
        }
        assert_eq!(find(&root, 3), Some(game.clone()));
        assert_eq!(find(&root, 1), None);

        let list = wanted(&game).unwrap();
        let names: Vec<_> = list.iter().map(|(f, _)| f.to_string_lossy().replace('\\', "/")).collect();
        assert_eq!(names, ["ImagePacks2/b.NPK", "Music/a.ogg", "Script.pvf", "audio.xml"]);

        let out = root.join("out");
        take(&game, &out, &list, 23).unwrap();
        // Half a file from an earlier try is replaced; a whole one is left alone.
        fs::write(out.join("Music/a.ogg"), "so").unwrap();
        fs::write(out.join("audio.xml"), "mine").unwrap();
        take(&game, &out, &list, 23).unwrap();
        assert_eq!(fs::read_to_string(out.join("Music/a.ogg")).unwrap(), "song");
        assert_eq!(fs::read_to_string(out.join("audio.xml")).unwrap(), "mine");
        assert!(is_game(&out) && !out.join("DFO.exe").exists() && !out.join("Music/a.txt").exists());
        fs::remove_dir_all(root).unwrap();
    }
}
