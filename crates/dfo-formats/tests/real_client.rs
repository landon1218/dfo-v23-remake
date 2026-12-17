//! Read every file the original client ships. Set `DFO_CLIENT` to another
//! client folder to check that one instead.

use dfo_formats::{Frame, Img, Npk, Pvf, Script, Token};
use rayon::prelude::*;
use std::{path::PathBuf, sync::atomic::{AtomicUsize, Ordering::Relaxed}};

fn client() -> PathBuf {
    std::env::var_os("DFO_CLIENT").map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../client/game"),
        PathBuf::from,
    )
}

fn packs(folder: &str) -> Vec<PathBuf> {
    let dir = client().join(folder);
    let files = std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    files.map(|f| f.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "npk")).collect()
}

#[test]
fn every_script_parses() {
    let pvf = Pvf::open(client().join("Script.pvf")).unwrap();
    assert_eq!(pvf.entries().len(), 99_483);
    let tokens = AtomicUsize::new(0);
    pvf.entries().par_iter().for_each(|entry| {
        let raw = pvf.read_entry(entry).unwrap();
        assert_eq!(raw.len(), entry.size, "{}", entry.path);
        tokens.fetch_add(Script::parse(&dfo_formats::pvf::decode_text(&raw)).tokens.len(), Relaxed);
    });
    println!("{} tokens", tokens.into_inner());

    let swordman = pvf.script("character/swordman/swordman.chr").unwrap();
    assert_eq!(swordman.str("job"), Some("[swordman]"));
    assert_eq!(swordman.f64("hp max"), Some(180.0));
    assert_eq!(swordman.f64("jump power"), Some(430.0));
    let upper = pvf.script("Character\\Swordman\\AttackInfo\\UpperSlash.atk").unwrap();
    assert_eq!(upper.str("damage reaction"), Some("[down]"));
    assert!(matches!(upper.tokens[0], Token::Tag(_)));
}

#[test]
fn every_sprite_frame_decodes() {
    let (images, pictures, links) = (AtomicUsize::new(0), AtomicUsize::new(0), AtomicUsize::new(0));
    packs("ImagePacks2").par_iter().for_each(|path| {
        let npk = Npk::open(path).unwrap();
        npk.entries().par_iter().for_each(|entry| {
            let img = Img::parse(npk.data(entry).unwrap()).unwrap_or_else(|e| panic!("{}: {e}", entry.name));
            images.fetch_add(1, Relaxed);
            for (i, frame) in img.frames.iter().enumerate() {
                match frame {
                    Frame::Picture(p) => {
                        let rgba = img.rgba(p).unwrap_or_else(|e| panic!("{} #{i}: {e}", entry.name));
                        assert_eq!(rgba.len(), (p.width * p.height * 4) as usize);
                        pictures.fetch_add(1, Relaxed);
                    }
                    Frame::Link(_) => {
                        assert!(img.picture(i).is_some(), "{} #{i}: dangling link", entry.name);
                        links.fetch_add(1, Relaxed);
                    }
                }
            }
        });
    });
    assert_eq!(images.into_inner(), 23_487);
    assert_eq!((pictures.into_inner(), links.into_inner()), (2_644_764, 290_194));
}

#[test]
fn every_sound_pack_opens() {
    let mut count = 0;
    for path in packs("SoundPacks") {
        let npk = Npk::open(&path).unwrap();
        for entry in npk.entries() {
            let data = npk.data(entry).unwrap();
            assert!(data.starts_with(b"RIFF") || data.starts_with(b"OggS"), "{}", entry.name);
            count += 1;
        }
    }
    println!("{count} sounds");
    assert!(count > 1000);
}
