//! Accounts and characters in one SQLite file.

use anyhow::{Context, Result, bail};
use argon2::{
    Argon2, PasswordHash, PasswordHasher, PasswordVerifier,
    password_hash::{SaltString, rand_core::OsRng},
};
use rusqlite::{Connection, OptionalExtension, params};
use crate::bag::{Bag, read_worn};
use dfo_protocol::Item;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

/// Everything remembered about a character. Stored as JSON so that adding a
/// field later only needs `#[serde(default)]`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Save {
    pub name: String,
    pub job: i32,
    #[serde(default)]
    pub grow_type: u8,
    #[serde(default)]
    pub awakened: bool,
    #[serde(default)]
    pub exp: i64,
    #[serde(default)]
    pub gold: i64,
    pub town: i32,
    pub area: i32,
    /// Slot name to item.
    #[serde(default, deserialize_with = "read_worn")]
    pub worn: BTreeMap<String, Item>,
    #[serde(default)]
    pub bag: Bag,
    /// To get up again in a dungeon, and the day they were last handed out.
    #[serde(default)]
    pub tokens: u32,
    #[serde(default)]
    pub token_day: u64,
    /// Victory points.
    #[serde(default)]
    pub medals: u32,
    /// Which of the safes one has.
    #[serde(default)]
    pub safe: u8,
    #[serde(default)]
    pub skills: BTreeMap<u16, u8>,
    #[serde(default)]
    pub skill_points: u32,
    /// Dungeon to the highest difficulty beaten.
    #[serde(default)]
    pub cleared: BTreeMap<i32, u8>,
    /// Dungeon and difficulty to the best style, technique and loss.
    #[serde(default)]
    pub records: BTreeMap<String, [f32; 3]>,
    /// Quests one is on, and what was counted for each thing they ask for.
    #[serde(default)]
    pub quests: BTreeMap<i32, Vec<u32>>,
    #[serde(default)]
    pub quests_done: BTreeSet<i32>,
    /// Daily quests and the day they were last done.
    #[serde(default)]
    pub quest_days: BTreeMap<i32, u64>,
    /// Cash shop currency (starts at 2,000 NX and is earned through gameplay).
    #[serde(default)]
    pub nx: u32,
    /// Whether the character has received their initial 2,000 NX seed.
    #[serde(default)]
    pub nx_seeded: bool,
    /// Friend character names.
    #[serde(default)]
    pub friends: Vec<String>,
    /// Blocked character names.
    #[serde(default)]
    pub blocked: Vec<String>,
}

pub struct Db(Connection);

fn name_is_fine(name: &str, shortest: usize, longest: usize) -> bool {
    let length = name.chars().count();
    (shortest..=longest).contains(&length) && name.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-')
}

impl Db {
    pub fn open(path: &Path) -> Result<Self> {
        Self::prepare(Connection::open(path).with_context(|| path.display().to_string())?)
    }

    pub fn in_memory() -> Result<Self> {
        Self::prepare(Connection::open_in_memory()?)
    }

    fn prepare(db: Connection) -> Result<Self> {
        db.execute_batch(
            "PRAGMA busy_timeout = 5000;
             PRAGMA journal_mode = WAL;
             PRAGMA foreign_keys = ON;
             CREATE TABLE IF NOT EXISTS accounts (
                 id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE COLLATE NOCASE, password TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS characters (
                 id INTEGER PRIMARY KEY, account INTEGER NOT NULL REFERENCES accounts(id),
                 name TEXT NOT NULL UNIQUE COLLATE NOCASE, save TEXT NOT NULL, deleted INTEGER NOT NULL DEFAULT 0);",
        )?;
        Ok(Self(db))
    }

    pub fn register(&self, name: &str, password: &str) -> Result<i64> {
        if !name_is_fine(name, 3, 20) {
            bail!("Account names need 3 to 20 letters, digits, - or _.");
        }
        if password.chars().count() < 4 {
            bail!("The password needs at least 4 characters.");
        }
        let taken = self.0.query_row("SELECT 1 FROM accounts WHERE name = ?1", [name], |_| Ok(())).optional()?;
        if taken.is_some() {
            bail!("That account name is taken.");
        }
        let salt = SaltString::generate(&mut OsRng);
        let hash = Argon2::default().hash_password(password.as_bytes(), &salt).map_err(|e| anyhow::anyhow!("{e}"))?;
        self.0.execute("INSERT INTO accounts (name, password) VALUES (?1, ?2)", params![name, hash.to_string()])?;
        Ok(self.0.last_insert_rowid())
    }

    pub fn login(&self, name: &str, password: &str) -> Result<i64> {
        let row: Option<(i64, String)> = self
            .0
            .query_row("SELECT id, password FROM accounts WHERE name = ?1", [name], |r| Ok((r.get(0)?, r.get(1)?)))
            .optional()?;
        let good = row.filter(|(_, hash)| {
            PasswordHash::new(hash)
                .is_ok_and(|h| Argon2::default().verify_password(password.as_bytes(), &h).is_ok())
        });
        good.map(|(id, _)| id).context("Wrong account name or password.")
    }

    pub fn characters(&self, account: i64) -> Result<Vec<(i64, Save)>> {
        let mut query =
            self.0.prepare("SELECT id, save FROM characters WHERE account = ?1 AND deleted = 0 ORDER BY id")?;
        let rows = query.query_map([account], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
        rows.map(|row| {
            let (id, save) = row?;
            Ok((id, serde_json::from_str(&save).with_context(|| format!("character {id}"))?))
        })
        .collect()
    }

    pub fn create(&self, account: i64, save: &Save) -> Result<i64> {
        if !name_is_fine(&save.name, 2, 16) {
            bail!("Character names need 2 to 16 letters, digits, - or _.");
        }
        let taken = self.0.query_row("SELECT 1 FROM characters WHERE name = ?1", [&save.name], |_| Ok(()));
        if taken.optional()?.is_some() {
            bail!("That character name is taken.");
        }
        self.0.execute(
            "INSERT INTO characters (account, name, save) VALUES (?1, ?2, ?3)",
            params![account, save.name, serde_json::to_string(save)?],
        )?;
        Ok(self.0.last_insert_rowid())
    }

    pub fn store(&self, id: i64, save: &Save) -> Result<()> {
        self.0.execute("UPDATE characters SET save = ?2 WHERE id = ?1", params![id, serde_json::to_string(save)?])?;
        Ok(())
    }

    /// Hidden rather than erased, so a mistake can be undone in the file.
    pub fn delete(&self, account: i64, id: i64) -> Result<()> {
        let hidden = self.0.execute(
            "UPDATE characters SET deleted = 1 WHERE id = ?1 AND account = ?2 AND deleted = 0",
            params![id, account],
        )?;
        if hidden == 0 {
            bail!("That character is not yours.");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accounts_and_characters() {
        let db = Db::in_memory().unwrap();
        let me = db.register("Tester", "secret").unwrap();
        assert!(db.register("tester", "other").is_err(), "names ignore case");
        assert!(db.register("a b", "secret").is_err());
        assert_eq!(db.login("TESTER", "secret").unwrap(), me);
        assert!(db.login("Tester", "wrong").is_err() && db.login("nobody", "secret").is_err());

        let mut save: Save = serde_json::from_str(r#"{"name":"Slay","job":0,"town":1,"area":0}"#).unwrap();
        let id = db.create(me, &save).unwrap();
        assert!(db.create(me, &save).is_err());
        save.gold = 50;
        save.worn.insert("weapon".into(), Item::new(27000, 1));
        db.store(id, &save).unwrap();
        assert_eq!(db.characters(me).unwrap(), [(id, save)]);
        let old = r#"{"name":"Old","job":0,"town":1,"area":0,"worn":{"weapon":27900},"bag":[[27000,1]]}"#;
        let old: Save = serde_json::from_str(old).unwrap();
        assert_eq!((old.worn["weapon"], &old.bag.waiting[..]), (Item::new(27900, 1), &[Item::new(27000, 1)][..]));
        assert!(db.delete(me + 1, id).is_err());
        db.delete(me, id).unwrap();
        assert!(db.characters(me).unwrap().is_empty());
    }
}
