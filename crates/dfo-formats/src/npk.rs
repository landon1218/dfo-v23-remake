//! `.npk`: a flat pack of `.img` sprites or sound files with scrambled names.

use crate::{Error, Result, bytes::Reader, map_file, pvf::decode_text};
use std::path::Path;

const MAGIC: &[u8] = b"NeoplePack_Bill\0";
const NAME_LEN: usize = 256;

#[derive(Debug, Clone)]
pub struct Entry {
    pub name: String,
    offset: usize,
    size: usize,
}

pub struct Npk {
    map: memmap2::Mmap,
    entries: Vec<Entry>,
}

fn name_key(i: usize) -> u8 {
    const HEAD: &[u8] = b"puchikon@neople dungeon and fighter ";
    HEAD.get(i).copied().unwrap_or_else(|| b"DNF"[(i - HEAD.len()) % 3])
}

impl Npk {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let map = map_file(path.as_ref())?;
        let mut r = Reader::new(&map, "NPK index");
        if r.take(MAGIC.len())? != MAGIC {
            return Err(Error::Invalid { what: "NPK", detail: "wrong signature".into() });
        }
        let count = r.len()?;
        let mut entries = Vec::with_capacity(count.min(r.remaining() / (NAME_LEN + 8)));
        for _ in 0..count {
            let (offset, size) = (r.len()?, r.len()?);
            let raw = r.take(NAME_LEN)?;
            let name: Vec<u8> =
                raw.iter().enumerate().map(|(i, b)| b ^ name_key(i)).take_while(|&b| b != 0).collect();
            entries.push(Entry { name: decode_text(&name).into_owned(), offset, size });
        }
        Ok(Self { map, entries })
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn data(&self, entry: &Entry) -> Result<&[u8]> {
        let end = entry.offset.checked_add(entry.size);
        end.and_then(|end| self.map.get(entry.offset..end))
            .ok_or(Error::Truncated { what: "NPK entry", at: entry.offset })
    }
}
