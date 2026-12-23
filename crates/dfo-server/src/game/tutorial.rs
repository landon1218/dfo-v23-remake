//! The original's playable tutorial: a clearing where goblins have caught Seria. They sleep until whoever learns is
//! ready, or strikes one. That one is alone there, does not tire, and leaves unharmed.

use super::*;
use anyhow::ensure;

pub(super) const TUTORIAL: i32 = 10000;

impl Game {
    pub(super) fn tutorial(&mut self, conn: Conn) -> Result<()> {
        let play = self.playing(conn)?;
        let (at, me) = (play.at, play.me);
        ensure!(matches!(at, Where::Town(..)), "Finish this dungeon first.");
        ensure!(play.party.is_none(), "Leave your party first.");
        let dungeon = self.dungeons.get(&TUTORIAL).context("There is no tutorial.")?.clone();
        let run = self.fresh_id();
        let start = [0, 0];
        let new = Run {
            index: TUTORIAL,
            dungeon,
            difficulty: 0,
            maze: 0,
            // Nobody waits at its end.
            boss: [usize::from(u8::MAX); 2],
            maps: HashMap::new(),
            started: self.tick,
            cleared: false,
            tally: Tally::default(),
            gains: BTreeMap::new(),
            turned: BTreeMap::new(),
            duel: None,
            hell: None,
            plan: super::layout::Plan::default(),
            said: Default::default(),
        };
        self.runs.insert(run, new);
        self.plan(run);
        if let Err(e) = self.open_cell(run, start) {
            self.tidy(Where::Run(run, start));
            return Err(e);
        }
        if let Some(scene) = self.scenes.get_mut(&Where::Run(run, start)) {
            scene.room.asleep = true;
        }
        if let Some(actor) = self.take_out(at, me) {
            self.arrive_in_cell(conn, run, start, None, actor);
        }
        self.tidy(at);
        Ok(())
    }

    /// The goblins notice whoever is there.
    pub(super) fn wake(&mut self, conn: Conn) -> Result<()> {
        let at = self.playing(conn)?.at;
        let Where::Run(run, _) = at else { bail!("You are not in a dungeon.") };
        ensure!(self.is_tutorial(run), "Nobody sleeps here.");
        if let Some(scene) = self.scenes.get_mut(&at) {
            scene.room.asleep = false;
        }
        Ok(())
    }

    pub(super) fn is_tutorial(&self, run: u32) -> bool {
        self.runs.get(&run).is_some_and(|r| r.index == TUTORIAL)
    }
}
