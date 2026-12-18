//! Shooting, which takes the place of the Gunner's attacks. How the original
//! does it is written down in `docs/PARITY.md`, "Guns".

use crate::{
    actor::{Actor, Id, Press, State},
    body::{Motion, Sort},
    code::Learned,
    room::{Event, Room, Show},
    rules::Stats,
    script::{Arrival, DEPTH},
};
use anyhow::Result;
use dfo_data::{Content, Equipment, Gun};
use dfo_formats::Script;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Parts of a string of shots on the ground. The last shot is drawn anew.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GunStep {
    Draw,
    Shoot,
    LastDraw,
    LastShot,
    Reload,
}

/// And of shooting in the air, where the hands take turns.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum AirStep {
    #[default]
    Draw,
    Right,
    Left,
    End,
}

/// Counts through the lists of bullets, muzzles and flashes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Aim {
    #[default]
    Level,
    Low,
    Air,
}

/// A gun in the hands of one class.
#[derive(Debug, Clone, Default)]
pub struct GunKit {
    pub gun: Gun,
    /// Ahead and height: where aiming looks from, and for each aim where
    /// bullets leave and what the first hand adds to that.
    shoulder: [f32; 2],
    muzzles: [[f32; 2]; 3],
    first_hand: [[f32; 2]; 3],
    flashes: [String; 3],
}

impl GunKit {
    /// `None` for classes that do not shoot.
    pub fn load(content: &Content, class: &Script, weapon: &Equipment) -> Result<Option<Arc<Self>>> {
        let Some(file) = class.str("guns") else { return Ok(None) };
        let mut gun = Gun::load(content, file, weapon)?;
        let kind = weapon.sub_type as usize;
        let pair = |tag: &str, n: usize| -> [f32; 2] {
            let row = class.numbers(tag).unwrap_or_default();
            [0, 1].map(|i| row.get(n * 2 + i).copied().unwrap_or(0.0) as f32)
        };
        let [draw, delay] = pair("gun rates", 0);
        (gun.draw_speed, gun.delay_ms) = (gun.draw_speed * draw, gun.delay_ms * delay);
        let flash = class.get("flash").and_then(|f| f.get(kind)?.as_str()).unwrap_or_default();
        let flashes =
            ["up", "down", "jump"].map(|way| format!("character/gunner/effect/animation/shooteffect/{way}{flash}.ani"));
        Ok(Some(Arc::new(Self {
            gun,
            shoulder: pair("shoulder", 0),
            muzzles: ["muzzle level", "muzzle low", "muzzle air"].map(|tag| pair(tag, kind)),
            first_hand: [0, 1, 2].map(|n| pair("first hand", n)),
            flashes,
        })))
    }
}

impl GunKit {
    /// Where bullets leave, ahead and up: 0 level, 1 low, 2 in the air.
    pub(crate) fn muzzle(&self, way: usize) -> [f32; 2] {
        self.muzzles[way.min(2)]
    }
}

/// What a shooter keeps track of.
#[derive(Debug, Clone, Default)]
pub(crate) struct Shooting {
    shots: u32,
    /// When the bullet leaves, counted from the start of the step.
    fire_ms: Option<f32>,
    /// When the next shot may start, and when this one gives up waiting for it.
    end_ms: f32,
    wait_ms: f32,
    /// Whether to aim low, and by how much to turn and tilt the bullet, in degrees.
    sight: (bool, [f32; 2]),
    air: AirStep,
    /// Pushed back by the last shot in the air.
    recoil: Option<f32>,
    fired: Option<Shot>,
}

#[derive(Debug, Clone, Copy)]
struct Shot {
    aim: Aim,
    first_hand: bool,
    last: bool,
    bend: [f32; 2],
}

impl Shooting {
    /// Shots are counted anew with every jump.
    pub fn jump(&mut self) {
        (self.shots, self.recoil) = (0, None);
    }

    pub fn recoil(&self) -> Option<f32> {
        self.recoil
    }

    /// How fast the animation plays, for the weapon's speeds and what skills add to them.
    pub fn rate(&self, state: State, gun: &Gun, stats: &Stats) -> f32 {
        let attack_speed = stats.attack_speed * 0.001;
        match (state, self.air) {
            (State::Shoot(GunStep::Draw | GunStep::LastDraw), _) | (State::JumpAttack, AirStep::Draw) => {
                gun.draw_speed * attack_speed * (1.0 + stats.gun_draw * 0.01)
            }
            (State::Shoot(GunStep::Reload), _) | (State::JumpAttack, AirStep::End) => {
                gun.reload_speed * attack_speed * (1.0 + stats.gun_reload * 0.01)
            }
            _ => 1.0,
        }
    }
}

impl Actor {
    pub(crate) fn begin_shooting(&mut self) {
        self.shooting.shots = 0;
        self.gun_step(GunStep::Draw);
    }

    fn gun_step(&mut self, step: GunStep) {
        let low = u8::from(self.shooting.sight.0);
        let motion = match step {
            GunStep::Draw => Motion::Attack(0),
            GunStep::LastDraw => Motion::Attack(1),
            GunStep::Shoot => Motion::Etc(low),
            GunStep::LastShot => Motion::Etc(2 + low),
            GunStep::Reload => Motion::Etc(4),
        };
        self.set(State::Shoot(step), motion);
        self.vel = [0.0; 3];
        if matches!(step, GunStep::Shoot | GunStep::LastShot) {
            self.load_shot();
        }
    }

    /// Work out when the shot falls and when the next may follow.
    fn load_shot(&mut self) {
        let Some(kit) = self.body.gun.clone() else { return };
        let speed = (self.stats.attack_speed * 0.001).max(0.01);
        let reload = (kit.gun.reload_speed * speed * (1.0 + self.stats.gun_reload * 0.01)).max(0.001);
        let fire = kit.gun.reaction_ms / speed;
        // Pan Revolver shortens the wait (code 006bb4a0).
        let end = fire + kit.gun.delay_ms * (1.0 - self.stats.gun_delay * 0.01).max(0.0) / speed;
        let last = self.state == State::Shoot(GunStep::LastShot);
        let wait = if last { 100.0 / reload } else { (250.0 / reload).max(125.0) };
        let s = &mut self.shooting;
        s.shots += 1;
        (s.fire_ms, s.end_ms, s.wait_ms) = (Some(fire), end, end + wait);
    }

    pub(crate) fn think_gun(&mut self, step: GunStep) {
        let Some(kit) = self.body.gun.clone() else { return self.stand() };
        let ms = -self.timer_ms;
        match step {
            GunStep::Draw if self.on_last_frame() => self.gun_step(GunStep::Shoot),
            GunStep::LastDraw if self.on_last_frame() => self.gun_step(GunStep::LastShot),
            GunStep::Reload if self.finished => self.stand(),
            GunStep::Shoot | GunStep::LastShot => {
                let last = step == GunStep::LastShot;
                if self.shooting.fire_ms.is_some_and(|fire| ms >= fire) {
                    self.shooting.fire_ms = None;
                    let (low, bend) = self.shooting.sight;
                    let aim = if low { Aim::Low } else { Aim::Level };
                    self.shooting.fired = Some(Shot { aim, first_hand: !last, last, bend });
                    // The animation holds its first frame until now.
                    self.set_frame(1);
                }
                if last {
                    if ms >= self.shooting.wait_ms {
                        self.gun_step(GunStep::Reload);
                    }
                } else if ms >= self.shooting.end_ms && self.take_press(|p| p == Press::Attack).is_some() {
                    self.turn();
                    let more = self.shooting.shots + 1 < kit.gun.shots;
                    self.gun_step(if more { GunStep::Shoot } else { GunStep::LastDraw });
                } else if ms >= self.shooting.wait_ms {
                    self.stand();
                }
            }
            _ => {}
        }
    }

    /// Start shooting in the air, unless this jump's shots are used up.
    pub(crate) fn begin_air_shooting(&mut self) {
        let used_up = |kit: &Arc<GunKit>| self.shooting.shots >= self.jump_shots(kit);
        if !self.body.gun.as_ref().is_some_and(used_up) {
            self.air_step(AirStep::Draw);
        }
    }

    fn air_step(&mut self, step: AirStep) {
        self.shooting.air = step;
        self.set(
            State::JumpAttack,
            match step {
                AirStep::Draw => Motion::JumpAttack,
                AirStep::Right | AirStep::Left => Motion::Etc(5),
                AirStep::End => Motion::Etc(8),
            },
        );
        if matches!(step, AirStep::Right | AirStep::Left) {
            self.load_shot();
        }
    }

    /// True once it is over.
    pub(crate) fn think_air_gun(&mut self) -> bool {
        let Some(kit) = self.body.gun.clone() else { return true };
        let ms = -self.timer_ms;
        match self.shooting.air {
            AirStep::Draw if self.on_last_frame() => self.air_step(AirStep::Right),
            AirStep::End => return self.finished,
            AirStep::Right | AirStep::Left => {
                let right = self.shooting.air == AirStep::Right;
                if self.shooting.fire_ms.is_some_and(|fire| ms >= fire) {
                    self.shooting.fire_ms = None;
                    self.shooting.fired = Some(Shot { aim: Aim::Air, first_hand: right, last: false, bend: [0.0; 2] });
                    self.play(Motion::Etc(if right { 6 } else { 7 }));
                    self.kick_back(kit.gun.recoil);
                }
                if ms >= self.shooting.end_ms {
                    if self.shooting.shots >= self.jump_shots(&kit) {
                        self.air_step(AirStep::End);
                    } else if self.take_press(|p| p == Press::Attack).is_some() {
                        self.air_step(if right { AirStep::Left } else { AirStep::Right });
                    }
                }
            }
            AirStep::Draw => {}
        }
        false
    }

    fn kick_back(&mut self, recoil: f32) {
        let held = f32::from(self.control.x) * self.forward();
        let back = match held {
            h if h > 0.0 => 0.0,
            h if h < 0.0 => recoil + 286.0 * self.stats.move_speed * 0.001,
            _ => recoil,
        };
        self.shooting.recoil = Some(-back * self.forward());
        self.vel[2] = self.vel[2] * 0.5 + recoil;
    }

    /// Shots in one jump: the gun's, and more while Aerial Fire lasts (code 006b9160).
    fn jump_shots(&self, kit: &GunKit) -> u32 {
        (kit.gun.jump_shots as f32 + self.stats.jump_shots).max(0.0) as u32
    }

    fn on_last_frame(&self) -> bool {
        self.finished || self.frame + 1 >= self.clip().frames.len()
    }
}

/// Where a shooter looks for someone to hit.
struct Cone {
    from: [f32; 3],
    left: bool,
    /// Degrees down from level that the bullet flies by itself.
    down: f32,
}

/// Bullets bend towards someone this near and this close to their way.
const ASSIST_RANGE: f32 = 480.0;
const ASSIST_DEGREES: f32 = 4.0;
const ASSIST_SIZE: f32 = 34.0;

impl Room {
    /// Decide between a level and a low shot for everyone about to shoot.
    pub(crate) fn take_aim(&mut self) {
        let ids: Vec<Id> = self.actors.values().filter(|a| matches!(a.state, State::Shoot(_))).map(|a| a.id).collect();
        for id in ids {
            let a = &self.actors[&id];
            let Some(kit) = a.body.gun.clone().filter(|_| a.shooting.fire_ms.is_none()) else { continue };
            let sight = self.sight(id, &kit);
            if let Some(a) = self.actors.get_mut(&id) {
                a.shooting.sight = sight;
            }
        }
    }

    /// Whether to shoot low, and how to bend the bullet.
    fn sight(&self, id: Id, kit: &GunKit) -> (bool, [f32; 2]) {
        let a = &self.actors[&id];
        let control = &a.control;
        let left = if control.x == 0 { a.left } else { control.x < 0 };
        let from = muzzle(a, kit.shoulder, left);
        // Holding forward shoots level and holding down shoots low. Otherwise the nearer
        // target counts, or the one that needs the smaller correction.
        let forced = match control.x != 0 && (control.x < 0) == a.left {
            true => Some(false),
            false => (control.y > 0).then_some(true),
        };
        let level = (forced != Some(true)).then(|| self.assist(id, kit, Aim::Level, from, left)).flatten();
        let low = (forced != Some(false)).then(|| self.assist(id, kit, Aim::Low, from, left)).flatten();
        let better = match (&level, &low) {
            (Some(level), Some(low)) if level.0 == low.0 => low.2[1].abs() < level.2[1].abs(),
            (Some(level), Some(low)) => low.1 <= level.1,
            (None, Some(_)) => true,
            _ => false,
        };
        let aim_low = forced.unwrap_or(better);
        (aim_low, if aim_low { low } else { level }.map_or([0.0; 2], |t| t.2))
    }

    /// The target nearest to the line of fire, how far it is, and how to turn and tilt towards it.
    fn assist(&self, id: Id, kit: &GunKit, aim: Aim, from: [f32; 3], left: bool) -> Option<(Id, f32, [f32; 2])> {
        let path = self.library.as_ref()?.particle(&kit.gun.bullets[aim as usize]).ok()?;
        let cone = Cone { from, left, down: -path.angle[1] };
        let me = self.actors.get(&id)?;
        let wanted =
            |a: &&Actor| a.sort() != Sort::Object && a.alive() && !a.gone && a.team != me.team && !a.untouchable();
        let found = self.actors.values().filter(wanted).filter(|a| cone.holds(a));
        let target = found.min_by(|a, b| (a.pos[0] - from[0]).abs().total_cmp(&(b.pos[0] - from[0]).abs()))?;
        Some((target.id, (target.pos[0] - from[0]).abs(), cone.bend(target)))
    }

    /// Send off the bullets fired this tick.
    pub(crate) fn fire(&mut self) {
        let fired = self.actors.values_mut().filter_map(|a| Some((a.id, a.shooting.fired.take()?)));
        for (id, shot) in fired.collect::<Vec<_>>() {
            let Some(kit) = self.actors[&id].body.gun.clone() else { continue };
            self.send_bullet(id, &kit, shot, Loaded::default());
        }
    }

    fn send_bullet(&mut self, id: Id, kit: &Arc<GunKit>, shot: Shot, loaded: Loaded) {
        let a = &self.actors[&id];
        let way = shot.aim as usize;
        let mut at = loaded.at.unwrap_or(kit.muzzles[way]);
        if shot.first_hand {
            at = [0, 1].map(|i| at[i] + kit.first_hand[way][i]);
        }
        let left = a.left;
        let pos = muzzle(a, at, left);
        let bend = match (loaded.bend, shot.aim) {
            (Some(bend), _) => bend,
            (None, Aim::Air) => self.assist(id, kit, Aim::Air, pos, left).map_or([0.0; 2], |t| t.2),
            _ => shot.bend,
        };
        let bullet = Arrival {
            given: loaded.given,
            ms: loaded.after_ms,
            sort: Sort::Object,
            index: 0,
            level: a.stats.level,
            team: a.team,
            pos,
            left,
            vel: [0.0; 3],
            path: None,
            life_ms: None,
            by: Some(id),
            shot: Some((bend, kit.clone())),
        };
        self.throw_out(&kit.gun.bullets[way], bullet);
        if loaded.quiet {
            return;
        }
        let sound = if shot.last { &kit.gun.last_shot_sound } else { &kit.gun.shot_sound };
        self.events.push(Event::Show { by: id, show: Show::Sound(sound.clone()) });
        let flash = Show::Animation { file: kit.flashes[way].clone(), pos, left };
        self.events.push(Event::Show { by: id, show: flash });
    }

    /// A bullet of the gun in hand that a skill's program fires, as the Gunner's code does for Headshot, Rising Shot
    /// and the like (code 006c33e0). `aim` is "level", "low", "air", or anything else to choose as an ordinary shot
    /// does. `given` goes to the bullet as `make` gives it. Besides, `hand: true` fires from the first hand,
    /// `at: [ahead, up]` puts the muzzle elsewhere, `bend: [turn, tilt]` aims it by so many degrees instead of at the
    /// nearest, `after` waits so many ms, `last: true` sounds like the last shot of a string and `quiet: true` leaves
    /// out sound and flash.
    pub(crate) fn shoot(&mut self, id: Id, aim: &str, learned: Option<Arc<Learned>>, given: rhai::Map) {
        let Some(kit) = self.actors.get(&id).and_then(|a| a.body.gun.clone()) else { return };
        let number = |d: &rhai::Dynamic| d.as_float().map(|f| f as f32).or_else(|_| d.as_int().map(|i| i as f32)).ok();
        let pair = |key: &str| {
            let list = given.get(key)?.clone().into_typed_array::<rhai::Dynamic>().ok()?;
            Some([number(list.first()?)?, number(list.get(1)?)?])
        };
        let yes = |key: &str| given.get(key).and_then(|d| d.as_bool().ok()).unwrap_or(false);
        let (aim, bend) = match aim {
            "level" => (Aim::Level, [0.0; 2]),
            "low" => (Aim::Low, [0.0; 2]),
            "air" => (Aim::Air, [0.0; 2]),
            _ => match self.sight(id, &kit) {
                (true, bend) => (Aim::Low, bend),
                (false, bend) => (Aim::Level, bend),
            },
        };
        let bend = match pair("bend") {
            Some(bend) => Some(bend),
            None if bend == [0.0; 2] && aim != Aim::Air => {
                let a = &self.actors[&id];
                self.assist(id, &kit, aim, muzzle(a, kit.shoulder, a.left), a.left).map(|t| t.2)
            }
            None => None,
        };
        let shot = Shot { aim, first_hand: yes("hand"), last: yes("last"), bend: bend.unwrap_or([0.0; 2]) };
        let after_ms = given.get("after").and_then(number).unwrap_or(0.0);
        let (at, quiet) = (pair("at"), yes("quiet"));
        // Shots in the air bend towards whoever is near where they leave the muzzle.
        let bend = bend.filter(|_| aim != Aim::Air).or(pair("bend"));
        let given = Some((learned, rhai::Dynamic::from(given)));
        self.send_bullet(id, &kit, shot, Loaded { given, after_ms, at, bend, quiet });
    }
}

/// What a program adds to a bullet it fires.
#[derive(Default)]
struct Loaded {
    given: Option<(Option<Arc<Learned>>, rhai::Dynamic)>,
    after_ms: f32,
    at: Option<[f32; 2]>,
    bend: Option<[f32; 2]>,
    quiet: bool,
}

fn muzzle(a: &Actor, [ahead, up]: [f32; 2], left: bool) -> [f32; 3] {
    [a.pos[0] + if left { -ahead } else { ahead }, a.pos[1], a.pos[2] + up]
}

impl Cone {
    fn ahead(&self, a: &Actor) -> f32 {
        if self.left { self.from[0] - a.pos[0] } else { a.pos[0] - self.from[0] }
    }

    fn holds(&self, a: &Actor) -> bool {
        let height = tall(a);
        let half = ASSIST_SIZE / 2.0;
        let ahead = self.ahead(a) + half + a.reach[0];
        if !(0.0..=ASSIST_RANGE + 2.0 * a.reach[0] + ASSIST_SIZE).contains(&ahead) {
            return false;
        }
        let rise = |degrees: f32| degrees.to_radians().tan() * ahead;
        let aside = rise(ASSIST_DEGREES) * DEPTH + half + a.reach[1];
        let up = a.pos[2] - self.from[2];
        let lowest = -rise(self.down + ASSIST_DEGREES) - half - height * 0.75;
        let highest = -rise(self.down - ASSIST_DEGREES) + half;
        (a.pos[1] - self.from[1]).abs() <= aside && (lowest..=highest).contains(&up)
    }

    /// How far to turn and tilt, up to the limit.
    fn bend(&self, a: &Actor) -> [f32; 2] {
        let far = (a.pos[0] - self.from[0]).abs().max(1.0);
        let turn = ((a.pos[1] - self.from[1]) / DEPTH / far).atan().to_degrees();
        let up = a.pos[2] + tall(a) * 2.0 / 3.0 - self.from[2];
        let tilt = (up / far).atan().to_degrees() + self.down;
        [turn, tilt].map(|v| v.clamp(-ASSIST_DEGREES, ASSIST_DEGREES))
    }
}

/// How high someone stands, from the boxes that can be hit. The original asks the picture.
fn tall(a: &Actor) -> f32 {
    let boxes = a.clip_frame().into_iter().flat_map(|f| &f.body);
    boxes.map(|b| b.pos[2] + b.size[2]).fold(0.0, f32::max)
}
