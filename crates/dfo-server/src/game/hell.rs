//! Hell Mode: one room of a dungeon is another, where a gate holds a fiend back. Which dungeons, which room, the
//! gate, its keepers, the fiend, how many Tokens one may use, the quests, the stones and most of what fiends leave behind
//! are the original's. That the leader pays the stone for everyone, that the room always is the sealed one then, and that
//! every fiend leaves a Cosmo Eye are ours.

use super::*;
use crate::rules::Group;
use anyhow::ensure;
use dfo_data::{Hell, Reward};

/// Blaze, Miasma, Nightshade and Dark Steel.
const FIENDS: std::ops::RangeInclusive<i32> = 1050..=1053;
/// The world maps of the Sky Tower, the Behemoth and Aphelia, and the stone each asks for. The quests open them in turn.
const AREAS: [(&[i32], i32); 3] = [(&[3], 4150), (&[4], 4151), (&[5, 11], 4152)];
/// The coloured stone in the ground that the original's unfinished lists give to two of the fiends.
const COSMO_EYE: i32 = 3216;
/// A fiend counts for as much as a named monster.
const NAMED: usize = 2;

impl Run {
    pub(super) fn sealed(&self, cell: [usize; 2]) -> Option<Hell> {
        self.hell.filter(|h| h.cell == cell)
    }
}

impl Game {
    /// Which of the areas a dungeon is in, if it has a sealed room.
    fn hell_area(&self, dungeon: i32) -> Option<usize> {
        self.dungeons.get(&dungeon)?.hell?;
        let on = |map: &i32| self.world_maps.get(map).is_some_and(|all| all.iter().any(|(d, _)| *d == dungeon));
        AREAS.iter().position(|(maps, _)| maps.iter().any(on))
    }

    /// `None` if the dungeon has no Hell Mode, or else whether this character may enter it.
    pub(super) fn hell_open(&self, save: &Save, dungeon: i32) -> Option<bool> {
        let area = self.hell_area(dungeon)?;
        let challenge = |n: &&i32| self.quests.get(n).is_some_and(|q| matches!(q.reward, Reward::HellChallenge));
        Some(save.quests_done.iter().filter(challenge).count() > area)
    }

    /// The room that is another, and the stone it costs.
    pub(super) fn ask_for_hell(&self, leader: Conn, index: i32) -> Result<(Hell, i32)> {
        let play = self.playing(leader)?;
        let dungeon = self.dungeons.get(&index).context("There is no such dungeon.")?;
        let (hell, area) = dungeon.hell.zip(self.hell_area(index)).context("There is no Hell Mode here.")?;
        ensure!(
            self.hell_open(&play.save, index) == Some(true),
            "Finish Grandis' quest for this area to enter Hell Mode."
        );
        let stone = AREAS[area].1;
        if self.have(leader, stone) == 0 {
            bail!("Hell Mode here needs 1 {}.", self.store.get(stone)?.name());
        }
        Ok((hell, stone))
    }

    /// Something comes out of what was opened: a fiend behind its gate counts for more than others.
    pub(super) fn rank_of_what_comes_out(monster: i32) -> usize {
        if FIENDS.contains(&monster) { NAMED } else { 0 }
    }

    /// What only fiends leave.
    pub(super) fn fiend_loot(&mut self, at: Where, pos: [f32; 2], monster: i32, level: u32) {
        let Where::Run(run, _) = at else { return };
        let Some(difficulty) = self.runs.get(&run).map(|r| usize::from(r.difficulty)) else { return };
        if !FIENDS.contains(&monster) {
            return;
        }
        let mut fallen = vec![COSMO_EYE];
        let rolls = self.rules.hell.roll(level, difficulty, &mut self.rng);
        if let Ok(loot) = self.loot.read() {
            let rng = &mut self.rng;
            let found = rolls.into_iter().filter_map(|(levels, rarity)| loot.pick(Group::Equipment, levels, rarity, rng));
            fallen.extend(found);
        }
        for (i, item) in fallen.into_iter().filter(|i| self.store.get(*i).is_ok()).collect::<Vec<_>>().into_iter().enumerate() {
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            self.drop(at, [pos[0] + side * 24.0 * i.div_ceil(2) as f32, pos[1] + 14.0], Loot::Item(item), None);
        }
    }

    /// How many Tokens were used and may be, where they are counted: by everyone for themselves in Hell Mode, and by
    /// all of the party together in a few dungeons.
    pub(super) fn coins(&self, run: &Run, me: Id) -> (u32, Option<u32>) {
        if let Some(most) = run.dungeon.coins {
            return (run.gains.values().map(|g| g.tokens).sum(), Some(most));
        }
        (run.gains.get(&me).map_or(0, |g| g.tokens), run.hell.map(|h| h.coins))
    }

    pub(super) fn check_coins(&self, conn: Conn) -> Result<()> {
        let play = self.playing(conn)?;
        let Where::Run(run, _) = play.at else { return Ok(()) };
        let Some(run) = self.runs.get(&run) else { return Ok(()) };
        if let (used, Some(most)) = self.coins(run, play.me)
            && used >= most
        {
            let who = if run.dungeon.coins.is_some() { "A party" } else { "In Hell Mode one" };
            bail!("{who} can use no more than {most} Tokens here.");
        }
        Ok(())
    }
}
