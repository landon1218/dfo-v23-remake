//! Finds sprites (and sounds) by their script name across all of a client's packs.

use crate::{Error, Img, Npk, Result, normalize_path};
use std::{collections::HashMap, path::Path};

/// Where the trimmed picture sits on its canvas, and its pixels.
#[derive(Debug, Clone)]
pub struct Sprite {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub canvas: [u32; 2],
    pub rgba: Vec<u8>,
}

pub struct Packs {
    packs: Vec<Npk>,
    index: HashMap<String, (usize, usize)>,
    prefix: &'static str,
}

impl Packs {
    /// Scripts leave out the leading `sprite/` that names in the packs have.
    pub fn sprites(client: impl AsRef<Path>) -> Result<Self> {
        Self::open(&client.as_ref().join("ImagePacks2"), "sprite/")
    }

    pub fn sounds(client: impl AsRef<Path>) -> Result<Self> {
        Self::open(&client.as_ref().join("SoundPacks"), "")
    }

    fn open(dir: &Path, prefix: &'static str) -> Result<Self> {
        let io = |source| Error::Io { path: dir.display().to_string(), source };
        let mut files = Vec::new();
        for file in std::fs::read_dir(dir).map_err(io)? {
            let path = file.map_err(io)?.path();
            if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("npk")) {
                files.push(path);
            }
        }
        files.sort();
        let packs = files.iter().map(Npk::open).collect::<Result<Vec<_>>>()?;
        let mut index = HashMap::new();
        for (p, pack) in packs.iter().enumerate() {
            for (e, entry) in pack.entries().iter().enumerate() {
                index.entry(normalize_path(&entry.name)).or_insert((p, e));
            }
        }
        Ok(Self { packs, index, prefix })
    }

    pub fn len(&self) -> usize {
        self.index.len()
    }

    pub fn is_empty(&self) -> bool {
        self.index.is_empty()
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.index.keys().map(String::as_str)
    }

    pub fn contains(&self, name: &str) -> bool {
        self.index.contains_key(&format!("{}{}", self.prefix, normalize_path(name)))
    }

    pub fn data(&self, name: &str) -> Result<&[u8]> {
        let key = format!("{}{}", self.prefix, normalize_path(name));
        let &(pack, entry) = self.index.get(&key).ok_or_else(|| Error::NotFound(key.clone()))?;
        self.packs[pack].data(&self.packs[pack].entries()[entry])
    }

    pub fn img(&self, name: &str) -> Result<Img<'_>> {
        Img::parse(self.data(name)?)
    }

    pub fn sprite(&self, name: &str, frame: usize) -> Result<Sprite> {
        let img = self.img(name)?;
        let picture = img.picture(frame).ok_or_else(|| Error::NotFound(format!("{name} #{frame}")))?;
        let rgba = img.rgba(picture)?;
        Ok(Sprite {
            x: picture.x,
            y: picture.y,
            width: picture.width,
            height: picture.height,
            canvas: [picture.canvas_width, picture.canvas_height],
            rgba,
        })
    }
}
