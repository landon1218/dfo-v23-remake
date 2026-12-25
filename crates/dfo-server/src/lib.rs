//! The authoritative game server.

pub mod bag;
pub mod db;
pub mod game;
pub mod net;
pub mod rules;

use anyhow::{Context, Result, bail};
use dfo_data::Content;
use dfo_sim::Library;
use std::{
    net::TcpListener,
    path::PathBuf,
    sync::{Arc, RwLock},
    thread,
};

pub struct Config {
    pub address: String,
    /// The original client, for its game data.
    pub client: PathBuf,
    /// Our own files first, then mods; later ones win.
    pub content: Vec<PathBuf>,
    pub database: PathBuf,
    /// Days in dungeons end, as they did in the original.
    pub fatigue: bool,
}

pub fn start(config: Config) -> Result<net::Server> {
    if !config.client.join("Script.pvf").is_file() {
        bail!("no Script.pvf in {:?}: that should be the original client's folder", config.client);
    }
    let listener = TcpListener::bind(&config.address).with_context(|| format!("cannot use {}", config.address))?;
    let content = Arc::new(Content::open(&config.client, config.content)?);
    let loot = Arc::new(RwLock::new(rules::LootTable::default()));
    let (fill, files) = (loot.clone(), content.clone());
    // Thousands of items to read; equipment starts dropping once this is done.
    thread::spawn(move || match (rules::LootTable::load(&files), fill.write()) {
        (Ok(table), Ok(mut fill)) => {
            println!("{} items can drop", table.len());
            *fill = table;
        }
        (Err(e), _) => eprintln!("no equipment will drop: {e:#}"),
        _ => {}
    });
    let seed = std::time::UNIX_EPOCH.elapsed()?.subsec_nanos();
    let mut game = game::Game::new(Library::new(content)?, db::Db::open(&config.database)?, loot, seed)?;
    game.fatigue = config.fatigue;
    game.load_partners();
    net::Server::start(listener, game, config.database)
}
