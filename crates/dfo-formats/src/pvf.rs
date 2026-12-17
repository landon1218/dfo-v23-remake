//! `Script.pvf`: an encrypted archive of plain-text scripts in CP949.
//!
//! Every 32-bit word is stored as `rol32(w, 6) ^ key`. The directory has its
//! own key and each file carries one.

use crate::{Error, Result, bytes::Reader, map_file, normalize_path, script::Script};
use std::{borrow::Cow, collections::HashMap, path::Path};

#[derive(Debug, Clone)]
pub struct Entry {
    /// Path as stored, with its original case.
    pub path: String,
    pub size: usize,
    key: u32,
    offset: usize,
}

pub struct Pvf {
    map: memmap2::Mmap,
    data_start: usize,
    pub guid: String,
    entries: Vec<Entry>,
    by_path: HashMap<String, usize>,
}

fn decrypt(data: &[u8], key: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len());
    for word in data.chunks_exact(4) {
        let w = u32::from_le_bytes(word.try_into().unwrap());
        out.extend_from_slice(&(w ^ key).rotate_right(6).to_le_bytes());
    }
    out
}

pub fn decode_text(raw: &[u8]) -> Cow<'_, str> {
    encoding_rs::EUC_KR.decode_without_bom_handling(raw).0
}

impl Pvf {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let map = map_file(path.as_ref())?;
        let mut r = Reader::new(&map, "PVF header");
        let guid_len = r.len()?;
        if !(1..256).contains(&guid_len) {
            return Err(Error::Invalid { what: "PVF", detail: format!("guid length {guid_len}") });
        }
        let guid = String::from_utf8_lossy(r.take(guid_len)?).into_owned();
        r.u32()?; // archive revision
        let (tree_len, tree_key, count) = (r.len()?, r.u32()?, r.len()?);
        let tree = decrypt(r.take(tree_len)?, tree_key);
        let data_start = r.pos;

        let mut t = Reader::new(&tree, "PVF directory");
        let mut entries = Vec::with_capacity(count);
        let mut by_path = HashMap::with_capacity(count);
        for _ in 0..count {
            t.u32()?; // path hash
            let path_len = t.len()?;
            let path = decode_text(t.take(path_len)?).into_owned();
            let (size, key, offset) = (t.len()?, t.u32()?, t.len()?);
            by_path.insert(normalize_path(&path), entries.len());
            entries.push(Entry { path, size, key, offset });
        }
        Ok(Self { map, data_start, guid, entries, by_path })
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn find(&self, path: &str) -> Option<&Entry> {
        self.by_path.get(&normalize_path(path)).map(|&i| &self.entries[i])
    }

    pub fn read_entry(&self, entry: &Entry) -> Result<Vec<u8>> {
        let start = self.data_start + entry.offset;
        let stored = entry.size.next_multiple_of(4);
        let raw = self.map.get(start..start + stored);
        let mut out = decrypt(raw.ok_or(Error::Truncated { what: "PVF file", at: start })?, entry.key);
        out.truncate(entry.size);
        Ok(out)
    }

    pub fn read(&self, path: &str) -> Result<Vec<u8>> {
        self.read_entry(self.find(path).ok_or_else(|| Error::NotFound(path.to_owned()))?)
    }

    pub fn text(&self, path: &str) -> Result<String> {
        Ok(decode_text(&self.read(path)?).into_owned())
    }

    pub fn script(&self, path: &str) -> Result<Script> {
        Ok(Script::parse(&self.text(path)?))
    }
}
