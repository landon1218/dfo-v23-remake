//! Which rooms a run is made of, who guards the way to its boss, and who comes along with the players.

use super::{CHARACTERS, Conn, Game, MONSTERS, Run, Where, inside_of};
use anyhow::{Result, bail};
use dfo_data::{Dungeon, Map, Maze};
use dfo_protocol::ToClient;
use dfo_sim::Id;
use std::collections::BTreeMap;

/// What a run is going to be like, settled as it begins.
#[derive(Default)]
pub(super) struct Plan {
    /// Place to map.
    rooms: BTreeMap<[usize; 2], String>,
    /// Which of the boss' guards stand where.
    guards: BTreeMap<[usize; 2], Vec<i32>>,
    /// How many of each still have to fall.
    to_fall: BTreeMap<i32, u32>,
    /// What has to be broken to finish it, and how many more of it.
    pub(super) to_break: Option<(i32, u32)>,
    /// Those of the players' side who go with them from room to room.
    company: Vec<Id>,
}

impl Run {
    /// Whether the way to the boss is still shut.
    pub(super) fn barred(&self) -> bool {
        self.plan.to_fall.values().any(|n| *n > 0)
    }

    pub(super) fn planned(&self, cell: [usize; 2]) -> Option<&String> {
        self.plan.rooms.get(&cell)
    }

    pub(super) fn guards(&self, cell: [usize; 2]) -> &[i32] {
        self.plan.guards.get(&cell).map_or(&[], Vec::as_slice)
    }

    /// Whether the last room being empty is what finishes it.
    pub(super) fn ends_with_boss(&self) -> bool {
        self.plan.to_break.is_none()
    }
}

impl Game {
    /// Which mazes to choose from: those for a quest that somebody here is on, or else those for everyone.
    pub(super) fn layouts(&self, members: &[Conn], dungeon: &Dungeon, difficulty: u8, suits: impl Fn(&Maze) -> bool) -> Vec<usize> {
        let on = |quest: i32| {
            members.iter().any(|c| self.quest_states(*c).iter().any(|s| s.quest == quest && !s.ready))
        };
        let wanted = |m: &Maze| m.quest.is_some_and(|(quest, least)| difficulty >= least.unwrap_or(0) && on(quest));
        let which = |fits: &dyn Fn(&Maze) -> bool| -> Vec<usize> {
            (0..dungeon.mazes.len()).filter(|i| suits(&dungeon.mazes[*i]) && fits(&dungeon.mazes[*i])).collect()
        };
        let of_quest = which(&wanted);
        if of_quest.is_empty() { which(&|m| m.quest.is_none()) } else { of_quest }
    }

    /// Choose every room, and where the guards are.
    pub(super) fn plan(&mut self, run: u32) {
        let Some(r) = self.runs.get(&run).filter(|r| r.dungeon.tower.is_none()) else { return };
        let (index, dungeon, boss) = (r.index, r.dungeon.clone(), r.boss);
        let maze = &dungeon.mazes[r.maze];
        let places = (0..maze.size[1]).flat_map(|y| (0..maze.size[0]).map(move |x| [x, y]));
        // The clearing of the tutorial has no doors at all.
        let used = |c: &[usize; 2]| maze.door(c[0], c[1]) != 0 || maze.starts.contains(c);
        let mut places: Vec<[usize; 2]> = places.filter(used).collect();
        // The rest do without the maps that are asked for by number.
        places.sort_by_key(|c| maze.wants(*c, *c == boss).is_empty());
        let mut plan = Plan { to_break: maze.breaks.filter(|(_, n)| *n > 0), ..Plan::default() };
        for cell in places {
            let rooms = self.maps.at(index, maze, cell, cell == boss);
            // Do not show the same map twice while there are others.
            let unused: Vec<&str> = rooms.iter().copied().filter(|m| !plan.rooms.values().any(|used| used == m)).collect();
            let from = if unused.is_empty() { rooms } else { unused };
            if let Some(map) = from.get(self.rng.below(from.len().max(1) as u32) as usize) {
                plan.rooms.insert(cell, (*map).to_owned());
            }
        }
        if !dungeon.guards.is_empty() {
            self.post_guards(&dungeon, &mut plan);
        }
        if let Some(r) = self.runs.get_mut(&run) {
            r.plan = plan;
        }
    }

    /// Each of them in a room of its own that has a place for it, as long as there are enough of those.
    fn post_guards(&mut self, dungeon: &Dungeon, plan: &mut Plan) {
        let content = &self.library.content;
        let posts = plan.rooms.iter().filter_map(|(cell, file)| Some((*cell, Map::load(content, file).ok()?.guards)));
        let posts: Vec<_> = posts.filter(|(_, guards)| !guards.is_empty()).collect();
        for &(monster, count, needed) in &dungeon.guards {
            let mut placed = 0;
            for _ in 0..count {
                let there = |cell: &[usize; 2]| plan.guards.get(cell).map_or(0, Vec::len);
                let fits = |(_, guards): &&(_, Vec<dfo_data::MapMonster>)| guards.iter().any(|g| g.index == monster);
                let fewest = posts.iter().filter(fits).map(|(c, _)| there(c)).min();
                let free: Vec<[usize; 2]> =
                    posts.iter().filter(fits).map(|(c, _)| *c).filter(|c| Some(there(c)) == fewest).collect();
                if let Some(cell) = free.get(self.rng.below(free.len().max(1) as u32) as usize) {
                    plan.guards.entry(*cell).or_default().push(monster);
                    placed += 1;
                }
            }
            plan.to_fall.insert(monster, needed.min(placed));
        }
    }

    /// Someone fell: perhaps the last of those who kept the boss' door shut.
    pub(super) fn guard_fell(&mut self, run: u32, monster: i32) {
        let Some(r) = self.runs.get_mut(&run) else { return };
        let was = r.barred();
        if let Some(left) = r.plan.to_fall.get_mut(&monster) {
            *left = left.saturating_sub(1);
        }
        if !was || r.barred() {
            return;
        }
        let rooms: Vec<Where> = self.scenes.keys().filter(|at| matches!(at, Where::Run(n, _) if *n == run)).copied().collect();
        for at in rooms {
            self.let_by(at, run);
            self.broadcast(at, &ToClient::BossDoorOpens);
            self.broadcast(at, &ToClient::Notice { text: "The door to the boss has opened.".to_owned() });
        }
    }

    /// Those who watch over a door step aside once there is nobody left here and nothing left to do elsewhere.
    pub(super) fn let_by(&mut self, at: Where, run: u32) {
        if self.runs.get(&run).is_some_and(|r| !r.barred())
            && let Some(scene) = self.scenes.get_mut(&at).filter(|s| s.open)
        {
            scene.room.open_gates();
        }
    }

    /// What whoever stands before a door that is shut gets to know.
    pub(super) fn still_barred(&self, run: u32) -> Option<String> {
        let r = self.runs.get(&run)?;
        let left = r.plan.to_fall.iter().filter(|(_, n)| **n > 0);
        let names: Vec<String> =
            left.filter_map(|(n, _)| Some(self.library.monster(*n, 1, 0).ok()?.name.clone())).collect();
        r.barred().then(|| format!("The door to the boss stays shut until these are beaten: {}.", names.join(", ")))
    }

    /// Something broke that may be what the dungeon is about.
    pub(super) fn broke(&mut self, at: Where, run: u32, object: i32) {
        let Some(r) = self.runs.get_mut(&run).filter(|r| !r.cleared) else { return };
        let Some((_, left)) = r.plan.to_break.as_mut().filter(|(wanted, _)| *wanted == object) else { return };
        *left = left.saturating_sub(1);
        if *left == 0 {
            if let Some(scene) = self.scenes.get_mut(&at) {
                scene.room.fell_all(MONSTERS);
            }
            self.finish_run(at, run);
        }
    }

    pub(super) fn comes_along(&mut self, run: u32, id: Id) {
        if let Some(r) = self.runs.get_mut(&run) {
            r.plan.company.push(id);
        }
    }

    /// Take the players' friends into the next room, to the door on this side of it.
    pub(super) fn bring_company(&mut self, from: Where, to: Where, run: u32, by: usize) {
        let company = self.runs.get(&run).map(|r| r.plan.company.clone()).unwrap_or_default();
        for id in company {
            let alive = |s: &super::Scene| s.room.actors.get(&id).is_some_and(|a| a.alive() && a.team == CHARACTERS);
            if !self.scenes.get(&from).is_some_and(alive) {
                continue;
            }
            let Some(mut actor) = self.take_out(from, id) else { continue };
            let Some(scene) = self.scenes.get_mut(&to) else { return };
            let aim = scene.map.gates.map_or([100.0, 250.0], |gates| inside_of(by, gates[by]));
            let spot = super::free_spot(&scene.room.ground, &scene.map, actor.body.reach, [aim[0], aim[1] + 30.0]);
            actor.pos = [spot[0], spot[1], 0.0];
            actor.left = by == super::RIGHT;
            actor.stand();
            scene.enter(actor, 0);
        }
    }

    /// No more than so many Tokens for all of them together, in a few dungeons.
    pub(super) fn check_party_coins(&self, run: &Run) -> Result<()> {
        let used: u32 = run.gains.values().map(|g| g.tokens).sum();
        if let Some(most) = run.dungeon.coins.filter(|most| used >= *most) {
            bail!("A party can use no more than {most} Tokens here.");
        }
        Ok(())
    }
}
