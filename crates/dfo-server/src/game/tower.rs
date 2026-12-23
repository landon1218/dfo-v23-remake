//! Towers: one floor above the other, where people of any level fight as equals. The floors, what is said on them, how
//! much one recovers on the stairs, what one wins and the tables that make all equal are the original's. Its files do
//! not say where invitations come from, so that is ours.

use super::{services::Source, *};
use crate::rules::Group;
use dfo_data::{Fighter, MapFighter, Tower, fighter_list};

/// Chance in percent that whatever falls outside of a tower leaves an invitation to one.
const INVITATION: f32 = 1.0;
/// How near the stairs up one has to stand. They are in the way of the gate itself.
pub(super) const STAIRS: [f32; 2] = [150.0, 60.0];

/// The maps of all floors and of the sealed rooms of Hell Mode, by their numbers.
pub(super) fn floors(dungeons: &BTreeMap<i32, Arc<Dungeon>>, maps: &dfo_data::List) -> BTreeMap<i32, String> {
    let all = dungeons.values().filter_map(|d| d.tower.as_ref()).flat_map(|t| t.floors.iter());
    let sealed = dungeons.values().filter_map(|d| Some(&d.hell.as_ref()?.map));
    all.chain(sealed).filter_map(|map| Some((*map, maps.get(map)?.clone()))).collect()
}

impl Run {
    fn tower(&self) -> Option<Arc<Tower>> {
        self.dungeon.tower.clone()
    }

    /// The level that things won here are for. A tower takes everybody as they are.
    pub(super) fn level_for(&self, player: u32) -> u32 {
        let level = self.dungeon.basis_level;
        if self.dungeon.tower.is_some() { level.min(player) } else { level }
    }
}

impl Game {
    /// Everyone needs an invitation of their own.
    pub(super) fn check_tickets(&self, members: &[Conn], dungeon: &Dungeon) -> Result<()> {
        let Some((item, count, _)) = dungeon.tower.as_ref().and_then(|t| t.ticket) else { return Ok(()) };
        for &member in members {
            if self.have(member, item) < count {
                let goods = self.store.get(item)?;
                let who = self.playing(member)?.save.name.clone();
                bail!("{who} needs {count} {} to enter {}.", goods.name(), dungeon.name);
            }
        }
        Ok(())
    }

    pub(super) fn take_ticket(&mut self, conn: Conn, dungeon: &Dungeon) {
        let ticket = dungeon.tower.as_ref().and_then(|t| t.ticket);
        if let (Some((item, count, true)), Ok(play)) = (ticket, self.playing_mut(conn)) {
            play.save.bag.spend(item, count);
        }
    }

    /// Those who may turn up where a map leaves it to chance, and what each of them counts for.
    fn strangers(&mut self) -> Vec<(i32, u32)> {
        if self.strangers.is_none() {
            let content = &self.library.content;
            let list = fighter_list(content).unwrap_or_default();
            let known = list.iter().filter_map(|(index, file)| {
                let points = Fighter::load(content, file).ok()?.points;
                (points > 0).then_some((*index, points))
            });
            self.strangers = Some(known.collect());
        }
        self.strangers.clone().unwrap_or_default()
    }

    /// Fill a floor with as many of them as its places and points allow.
    pub(super) fn draw_strangers(&mut self, map: &Map) -> Vec<MapFighter> {
        let Some((mut points, places)) = map.strangers.clone() else { return Vec::new() };
        let mut all = self.strangers();
        let mut drawn = Vec::new();
        for [x, y, varies] in places {
            all.retain(|(_, worth)| *worth <= points);
            if all.is_empty() {
                break;
            }
            let (index, worth) = all.swap_remove(self.rng.below(all.len() as u32) as usize);
            points -= worth;
            let pos = [x + self.rng.between(-varies, varies), y + self.rng.between(-varies, varies), 0.0];
            drawn.push(MapFighter { index, pos, friend: false, boss: false });
        }
        drawn
    }

    /// Everyone is on a new floor.
    pub(super) fn floor_begins(&mut self, run: u32, cell: [usize; 2], first: bool) {
        let Some(tower) = self.runs.get(&run).and_then(Run::tower) else { return };
        let (at, floor) = (Where::Run(run, cell), cell[0] + 1);
        let players: Vec<Conn> = self.scenes.get(&at).map(|s| s.players.values().copied().collect()).unwrap_or_default();
        for conn in players {
            let awakening = self.playing(conn).ok().and_then(|p| Some(self.class(p.save.job).ok()?.awakening()));
            if let Some(actor) = self.actor(conn) {
                let recovery = if first { 0.0 } else { tower.recovery(floor) };
                actor.climb(recovery, tower.cooldowns, &awakening.unwrap_or_default());
            }
            self.send_sheet(conn);
        }
        self.tower_speaks(at, &tower, floor, false);
    }

    pub(super) fn floor_beaten(&mut self, at: Where, run: u32, cell: [usize; 2]) {
        let Some(tower) = self.runs.get(&run).and_then(Run::tower) else { return };
        let floor = cell[0] + 1;
        self.tower_speaks(at, &tower, floor, true);
        // The original counts the prizes by the floors one has beaten. That one gets each as soon as it is won is ours.
        let prizes = tower.rewards.prizes_on(floor);
        let players: Vec<(Id, Conn)> =
            self.scenes.get(&at).map(|s| s.players.iter().map(|(i, c)| (*i, *c)).collect()).unwrap_or_default();
        for (id, conn) in players {
            let Ok(level) = self.playing(conn).map(|p| p.level) else { continue };
            let Some(level) = self.runs.get(&run).map(|r| r.level_for(level)) else { return };
            for _ in 0..prizes {
                self.tower_prize(run, (id, conn), &tower, floor, level);
            }
        }
    }

    /// Gold, a thing or experience. What the last is worth on the first floor is ours: ten kills.
    fn tower_prize(&mut self, run: u32, (id, conn): (Id, Conn), tower: &Tower, floor: usize, level: u32) {
        let (rewards, kind) = (&tower.rewards, self.rng.between(0.0, 100.0));
        let found = self.runs.get_mut(&run).map_or(0, |r| r.gains(id).found.len());
        let thing = (rewards.kinds[0]..rewards.kinds[1]).contains(&kind) && found < tower.prizes as usize;
        let won = if thing {
            let rolled = (0..20).find_map(|_| self.rules.cards.roll(true, level, 0, &mut self.rng));
            let found = rolled.and_then(|(levels, rarity)| {
                self.loot.read().ok()?.pick(Group::Equipment, levels, rarity, &mut self.rng)
            });
            let Some(found) = found else { return };
            let item = self.fresh(found, 1, Source::Found);
            let name = self.store.get(found).map(|g| g.name().to_owned()).unwrap_or_default();
            if let Err(e) = self.give(conn, item) {
                return self.notice(conn, format!("{name} is lost: {e}"));
            }
            if let Some(r) = self.runs.get_mut(&run) {
                r.gains(id).found.push(found);
            }
            name
        } else if kind < rewards.kinds[1] {
            let gold = (self.rules.gold(level, &mut self.rng) as f32 * rewards.gold) as i64;
            self.earn(conn, gold);
            format!("{gold} gold")
        } else {
            let weight = rewards.exp.get(floor - 1).or(rewards.exp.last()).copied().unwrap_or(1.0);
            let exp = (kill_exp(&self.library.tables, level) * 10.0 * weight) as i64;
            if let Some(r) = self.runs.get_mut(&run) {
                r.gains(id).exp += exp;
            }
            self.gain_exp(conn, exp);
            format!("{exp} experience")
        };
        self.notice(conn, format!("Floor {floor} is yours. You won {won}."));
        self.send_sheet(conn);
    }

    fn tower_speaks(&mut self, at: Where, tower: &Tower, floor: usize, after: bool) {
        let Some(scene) = self.scenes.get(&at) else { return };
        for line in tower.lines.iter().filter(|l| l.floor == floor && l.after == after) {
            let speaker = |a: &&Actor| line.by.is_some() && a.body.role.as_ref().map(|r| r.index) == line.by;
            let by = scene.room.actors.values().find(speaker).map(|a| a.id);
            self.broadcast(at, &ToClient::FloorSays { by, text: line.text.clone() });
        }
    }

    /// What the original says that someone leaves in a tower, and whether anything else is left there.
    pub(super) fn tower_loot(&mut self, at: Where, run: u32, pos: [f32; 2], drops: &[(i32, u32)]) -> bool {
        let Some(tower) = self.runs.get(&run).and_then(Run::tower) else {
            if self.is_tutorial(run) {
                return true;
            }
            let tickets = self.dungeons.values().filter_map(|d| d.tower.as_ref()?.ticket);
            for (item, ..) in tickets.collect::<BTreeSet<_>>() {
                if self.rng.percent(INVITATION) && self.store.get(item).is_ok() {
                    self.drop(at, [pos[0], pos[1] + 10.0], Loot::Item(item), None);
                }
            }
            return true;
        };
        for (i, (item, chance)) in drops.iter().enumerate() {
            if self.rng.percent(*chance as f32 / 100.0) && self.store.get(*item).is_ok() {
                self.drop(at, [pos[0] + 20.0 * i as f32, pos[1]], Loot::Item(*item), None);
            }
        }
        tower.loot
    }
}
