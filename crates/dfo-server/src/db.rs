//! Accounts and characters in one SQLite file.

use anyhow::{Context, Result, bail};
use argon2::{
    Argon2, PasswordHash, PasswordHasher, PasswordVerifier,
    password_hash::{SaltString, rand_core::OsRng},
};
use rusqlite::{Connection, OptionalExtension, params};
use crate::{
    bag::{Bag, read_worn},
    game::guild::Fellowship,
};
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
    /// What one has won in duels, and how many one has won and lost.
    #[serde(default)]
    pub duel_points: i64,
    #[serde(default)]
    pub duels: [u32; 2],
    /// How many one has lost in a row.
    #[serde(default)]
    pub duels_lost_running: u8,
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
    /// The hardest difficulty of each dungeon one may try. Without an entry it is the one after the last beaten.
    #[serde(default)]
    pub opened: BTreeMap<i32, u8>,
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
    /// At least so many places in the safe, whichever step that is.
    #[serde(default)]
    pub safe_places: u16,
    /// Stats raised for good, by books and stones.
    #[serde(default)]
    pub grown: BTreeMap<String, f64>,
    /// Unix times: until then dungeons teach more, or one is weak from a defeat.
    #[serde(default)]
    pub learning_until: u64,
    #[serde(default)]
    pub weak_until: u64,
    /// Rooms entered on this day.
    #[serde(default)]
    pub tired: u32,
    #[serde(default)]
    pub tired_day: u64,
    /// Has learned skills that only a contract allows.
    #[serde(default)]
    pub ahead: bool,
    /// What one calls one's creatures, by what they are.
    #[serde(default)]
    pub creature_names: BTreeMap<i32, String>,
    /// One's craft besides fighting, 1 for the Enchanter's, and how much one has learned of it.
    #[serde(default)]
    pub craft: u8,
    #[serde(default)]
    pub craft_exp: u32,
}

impl Save {
    /// The hardest difficulty of a dungeon one may try, from 0 to 3.
    pub fn open_to(&self, dungeon: i32) -> u8 {
        let beaten = || self.cleared.get(&dungeon).map_or(0, |beaten| (beaten + 1).min(3));
        self.opened.get(&dungeon).copied().unwrap_or_else(beaten)
    }
}

/// Something on its way to a character.
#[derive(Debug, Clone, PartialEq)]
pub struct Post {
    pub from: String,
    pub text: String,
    pub gold: i64,
    pub item: Option<Item>,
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
                 name TEXT NOT NULL UNIQUE COLLATE NOCASE, save TEXT NOT NULL, deleted INTEGER NOT NULL DEFAULT 0);
             CREATE TABLE IF NOT EXISTS contracts (
                 account INTEGER NOT NULL REFERENCES accounts(id), kind TEXT NOT NULL, until INTEGER NOT NULL,
                 PRIMARY KEY (account, kind));
             CREATE TABLE IF NOT EXISTS mail (
                 id INTEGER PRIMARY KEY, character INTEGER NOT NULL REFERENCES characters(id), sender TEXT NOT NULL,
                 text TEXT NOT NULL, gold INTEGER NOT NULL, item TEXT, sent INTEGER NOT NULL);
             CREATE INDEX IF NOT EXISTS mail_of ON mail (character);
             CREATE TABLE IF NOT EXISTS guilds (
                 id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE COLLATE NOCASE, save TEXT NOT NULL);",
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

    /// Who has at least so many duel points.
    pub fn duelists(&self, least: i64) -> Result<Vec<(i64, i64)>> {
        let mut query = self.0.prepare(
            "SELECT id, json_extract(save, '$.duel_points') AS points FROM characters WHERE deleted = 0 AND points >= ?1",
        )?;
        let rows = query.query_map([least], |r| Ok((r.get(0)?, r.get(1)?)))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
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

    // ---- contracts, which count for all characters of an account ----

    pub fn sign(&self, account: i64, kind: &str, until: u64) -> Result<()> {
        self.0.execute(
            "INSERT INTO contracts (account, kind, until) VALUES (?1, ?2, ?3)
             ON CONFLICT (account, kind) DO UPDATE SET until = excluded.until",
            params![account, kind, until as i64],
        )?;
        Ok(())
    }

    pub fn contracts(&self, account: i64) -> Result<Vec<(String, u64)>> {
        let mut query = self.0.prepare("SELECT kind, until FROM contracts WHERE account = ?1")?;
        let rows = query.query_map([account], |r| Ok((r.get(0)?, r.get::<_, i64>(1)?.max(0) as u64)))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    // ---- guilds ----

    pub fn guilds(&self) -> Result<Vec<(i64, Fellowship)>> {
        let mut query = self.0.prepare("SELECT id, save FROM guilds")?;
        let rows = query.query_map([], |r| Ok((r.get(0)?, r.get::<_, String>(1)?)))?;
        rows.map(|row| row.map_err(Into::into).and_then(|(id, save)| Ok((id, serde_json::from_str(&save)?)))).collect()
    }

    pub fn found_guild(&self, guild: &Fellowship) -> Result<i64> {
        if !name_is_fine(&guild.name, 2, 16) {
            bail!("Guild names need 2 to 16 letters, digits, - or _.");
        }
        let sql = "INSERT INTO guilds (name, save) VALUES (?1, ?2) ON CONFLICT DO NOTHING";
        if self.0.execute(sql, params![guild.name, serde_json::to_string(guild)?])? == 0 {
            bail!("There already is a guild called {}.", guild.name);
        }
        Ok(self.0.last_insert_rowid())
    }

    pub fn store_guild(&self, id: i64, guild: &Fellowship) -> Result<()> {
        self.0.execute("UPDATE guilds SET save = ?2 WHERE id = ?1", params![id, serde_json::to_string(guild)?])?;
        Ok(())
    }

    pub fn end_guild(&self, id: i64) -> Result<()> {
        self.0.execute("DELETE FROM guilds WHERE id = ?1", [id])?;
        Ok(())
    }

    // ---- mail ----

    /// Number and proper name of a character.
    pub fn find(&self, name: &str) -> Result<Option<(i64, String)>> {
        let mut query = self.0.prepare("SELECT id, name FROM characters WHERE name = ?1 AND deleted = 0")?;
        Ok(query.query_row([name], |r| Ok((r.get(0)?, r.get(1)?))).optional()?)
    }

    pub fn post(&self, to: i64, post: &Post, sent: u64) -> Result<()> {
        let item = post.item.as_ref().map(serde_json::to_string).transpose()?;
        self.0.execute(
            "INSERT INTO mail (character, sender, text, gold, item, sent) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![to, post.from, post.text, post.gold, item, sent as i64],
        )?;
        Ok(())
    }

    /// Sender and character's letters with their numbers and when they were sent, the newest first.
    pub fn mail(&self, character: i64) -> Result<Vec<(i64, Post, u64)>> {
        let mut query = self.0.prepare(
            "SELECT id, sender, text, gold, item, sent FROM mail WHERE character = ?1 ORDER BY id DESC LIMIT 100",
        )?;
        let rows = query.query_map([character], |r| {
            let item: Option<String> = r.get(4)?;
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, item, r.get::<_, i64>(5)?.max(0) as u64))
        })?;
        rows.map(|row| {
            let (id, from, text, gold, item, sent) = row?;
            let item = item.map(|i| serde_json::from_str(&i)).transpose()?;
            Ok((id, Post { from, text, gold, item }, sent))
        })
        .collect()
    }

    /// Take out what came with a letter. The letter itself stays.
    pub fn empty(&self, character: i64, letter: i64) -> Result<()> {
        let sql = "UPDATE mail SET gold = 0, item = NULL WHERE id = ?1 AND character = ?2";
        self.0.execute(sql, params![letter, character])?;
        Ok(())
    }

    pub fn burn(&self, character: i64, letter: i64) -> Result<()> {
        self.0.execute("DELETE FROM mail WHERE id = ?1 AND character = ?2", params![letter, character])?;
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
        db.sign(me, "weapon", 50).unwrap();
        db.sign(me, "weapon", 90).unwrap();
        assert_eq!(db.contracts(me).unwrap(), [("weapon".to_owned(), 90)]);
        let post = Post { from: "You".into(), text: "Here.".into(), gold: 5, item: Some(Item::new(27000, 1)) };
        assert_eq!(db.find("SLAY").unwrap(), Some((id, "Slay".into())));
        db.post(id, &post, 7).unwrap();
        let mail = db.mail(id).unwrap();
        assert_eq!(mail, [(mail[0].0, post, 7)]);
        db.empty(id + 1, mail[0].0).unwrap();
        assert_eq!(db.mail(id).unwrap()[0].1.gold, 5, "it is not theirs");
        db.empty(id, mail[0].0).unwrap();
        assert_eq!((db.mail(id).unwrap()[0].1.gold, db.mail(id).unwrap()[0].1.item), (0, None));
        db.burn(id, mail[0].0).unwrap();
        assert!(db.mail(id).unwrap().is_empty());
        assert!(db.delete(me + 1, id).is_err());
        db.delete(me, id).unwrap();
        assert!(db.characters(me).unwrap().is_empty());
    }
}
