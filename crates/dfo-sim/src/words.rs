//! The words scripts are written in: everything a skill or an object can look at
//! and do. `docs/SKILLS.md` explains them; keep the two alike.

use crate::{
    actor::{Actor, Control, Id, Press, State, Swing, UNHOLY},
    body::{Motion, Sort},
    code::{Cast, Learned, Me, Pace, Slot},
    room::{Event, Room, Show, TICK},
    rules::launch_speed,
    script::{Arrival, Held, MONSTERS, NEUTRAL, NO_SIDE},
    status::Status,
};
use dfo_data::{AttackInfo, DamageType, Element, HitKind, Origin, Place, Reaction};
use rhai::{Array, Dynamic, Engine, Map};
use std::sync::Arc;

type D = Dynamic;

/// How much flatter a circle on the ground looks than it is wide.
pub(crate) const FLAT: f32 = 0.4;

/// Scripts may write whole numbers where others belong.
fn num(d: &D) -> f32 {
    d.as_float().map(|f| f as f32).or_else(|_| d.as_int().map(|i| i as f32)).unwrap_or(0.0)
}

fn numbers(list: &Array) -> Vec<f32> {
    list.iter().map(num).collect()
}

fn changes(of: &Map) -> Vec<(String, bool, f32)> {
    of.iter()
        .map(|(stat, value)| {
            let stat = stat.replace('_', " ");
            match value.clone().into_string() {
                // "10%" changes by a share.
                Ok(s) => (stat, s.contains('%'), s.trim_end_matches('%').trim().parse().unwrap_or(0.0)),
                Err(_) => (stat, false, num(value)),
            }
        })
        .collect()
}

impl Me {
    pub(crate) fn other(&self, id: Id) -> Self {
        Self { id, slot: Slot::Passing, learned: None, ..self.clone() }
    }

    fn room<R: Default>(&self, f: impl FnOnce(&mut Room) -> R) -> R {
        self.room.lock().expect("scripts do not panic").as_mut().map(f).unwrap_or_default()
    }

    fn of<R: Default>(&self, f: impl FnOnce(&mut Actor) -> R) -> R {
        self.room(|r| r.actors.get_mut(&self.id).map(f).unwrap_or_default())
    }

    fn cast<R: Default>(&self, f: impl FnOnce(&mut Cast) -> R) -> R {
        self.of(|a| a.slot(self.slot).map(f).unwrap_or_default())
    }

    /// Change the attack in hand.
    fn swing<R: Default>(&self, f: impl FnOnce(&mut Swing) -> R) -> R {
        self.of(|a| a.swing.as_mut().map(f).unwrap_or_default())
    }

    fn blow(&self, f: impl FnOnce(&mut AttackInfo)) {
        self.swing(|s| f(Arc::make_mut(&mut s.info)));
    }

    fn show(&self, show: Show) {
        self.of(|a| a.note_show(&show));
        self.room(|r| r.events.push(Event::Show { by: self.id, show }));
    }

    fn own_skill(&self) -> Option<u16> {
        self.learned.as_ref().map(|l| l.skill)
    }

    /// Another skill of this fighter by the name of its file or its number.
    fn skill(&self, which: &D) -> Option<Arc<Learned>> {
        self.of(|a| match which.as_int() {
            Ok(n) => a.skills.get(&(n as u16)).cloned(),
            Err(_) => {
                let name = which.clone().into_string().unwrap_or_default();
                a.skills.values().find(|l| l.name == name).cloned()
            }
        })
    }

    /// Where a picture is: beside the class's others unless the path is a whole one.
    fn picture(&self, file: &str) -> String {
        let file = file.trim_end_matches(".ani").to_lowercase();
        let whole = ["character/", "common/", "passiveobject/", "monster/", "map/", "remake/", "creature/", "worn/"];
        let home = if whole.iter().any(|w| file.starts_with(w)) { "" } else { &*self.home };
        format!("{home}{file}.ani")
    }

    /// Where a particle file is: a class or thing has them in a folder beside its animations.
    fn particles(&self, file: &str) -> String {
        let file = self.picture(file.trim_end_matches(".ptl")).replace("/animation/", "/particle/");
        format!("{}.ptl", file.trim_end_matches(".ani"))
    }

    fn play(&self, motion: Motion) {
        self.of(|a| {
            a.play(motion);
            if let Some(cast) = &mut a.cast {
                cast.reached.clear();
                cast.paused = false;
            }
        });
    }

    fn strike(&self, info: Option<Arc<AttackInfo>>) {
        self.of(|a| a.swing = info.map(Swing::new));
    }

    /// Someone's place from here: ahead counts where it faces.
    fn spot(&self, x: &D, y: &D, z: &D) -> ([f32; 3], bool) {
        let (pos, left) = self.of(|a| (a.pos, a.left));
        let ahead = if left { -num(x) } else { num(x) };
        ([pos[0] + ahead, pos[1] + num(y), pos[2] + num(z)], left)
    }

    /// Whose a thing will be: it may be somebody else's, such as the one's who made this.
    fn owner(&self, given: Option<&Map>) -> Id {
        given.and_then(|g| g.get("by")).and_then(|d| Some(d.read_lock::<Self>()?.id)).unwrap_or(self.id)
    }

    fn make(&self, index: i64, [x, y, z]: [&D; 3], given: Map) {
        let (pos, left) = self.spot(x, y, z);
        let number = |key: &str| given.get(key).map(num);
        let (after, life) = (number("after").unwrap_or(0.0), number("life"));
        let left = given.get("left").and_then(|l| l.as_bool().ok()).unwrap_or(left);
        self.room(|r| {
            let maker = self.owner(Some(&given));
            let Some(a) = r.actors.get(&maker) else { return };
            r.arrivals.push(Arrival {
                ms: after,
                pos: [pos[0], pos[1], pos[2].max(0.0)],
                left,
                life_ms: life,
                given: Some((self.learned.clone(), D::from(given))),
                ..Arrival::of(a, Sort::Object, index as i32)
            });
        });
    }

    fn fling(&self, file: &str, index: i32, [x, y, z]: [&D; 3], given: Option<Map>) {
        let (pos, left) = self.spot(x, y, z);
        let maker = self.owner(given.as_ref());
        let given = given.map(|given| (self.learned.clone(), D::from(given)));
        self.room(|r| {
            let Some(a) = r.actors.get(&maker) else { return };
            let first = Arrival { pos, left, given, ..Arrival::of(a, Sort::Object, index) };
            r.throw_out(&file.to_lowercase(), first);
        });
    }

    /// Enemies or friends in a box, the nearest first. It reaches behind, ahead and to both sides in depth.
    fn around(&self, enemies: bool, behind: &D, ahead: &D, depth: &D) -> Array {
        let (behind, ahead, depth) = (num(behind), num(ahead), num(depth));
        let mut found = self.room(|r| {
            let Some(me) = r.actors.get(&self.id) else { return vec![] };
            let near = |a: &&Actor| {
                let x = (a.pos[0] - me.pos[0]) * me.forward();
                a.id != me.id
                    && a.alive()
                    && !a.gone
                    && a.sort() != Sort::Object
                    && a.team != NO_SIDE
                    && (a.team != me.team) == enemies
                    && (-behind..=ahead).contains(&x)
                    && (a.pos[1] - me.pos[1]).abs() <= depth
            };
            let far = |a: &Actor| (a.pos[0] - me.pos[0]).hypot(a.pos[1] - me.pos[1]);
            r.actors.values().filter(near).map(|a| (far(a), a.id)).collect::<Vec<_>>()
        });
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        found.into_iter().map(|(_, id)| D::from(self.other(id))).collect()
    }

    fn round(&self, enemies: bool, radius: f32) -> Array {
        let wide = D::from(f64::from(radius));
        let deep = D::from(f64::from(radius * FLAT));
        let (x, y) = self.of(|a| (a.pos[0], a.pos[1]));
        let mut all = self.around(enemies, &wide, &wide, &deep);
        all.retain(|a| {
            let there = a.read_lock::<Self>().map(|a| a.of(|a| (a.pos[0], a.pos[1]))).unwrap_or_default();
            (there.0 - x).hypot((there.1 - y) / FLAT) <= radius
        });
        all
    }

    fn hold(&self, foe: &Self, at: [f32; 3]) -> bool {
        self.room(|r| {
            let known = r.actors.get_mut(&self.id).and_then(|a| a.slot(self.slot));
            let Some(cast) = known else { return false };
            let before = cast.holds.iter_mut().find(|(id, _)| *id == foe.id);
            if let Some((_, place)) = before {
                *place = at;
                return true;
            }
            let Some(target) = r.actors.get_mut(&foe.id).filter(|t| t.holdable()) else { return false };
            target.set(State::Bound, Motion::Damage(0));
            target.vel = [0.0; 3];
            target.lean = 0.0;
            if let Some(cast) = r.actors.get_mut(&self.id).and_then(|a| a.slot(self.slot)) {
                cast.holds.push((foe.id, at));
            }
            r.keep_holds();
            true
        })
    }

    fn pose(&self, foe: &Self, how: &str, lean: f32, away: bool) {
        let left = self.of(|a| a.left) == away;
        foe.of(|a| {
            if a.held.is_none() || !a.alive() {
                return;
            }
            let motion = if how == "down" { Motion::Down } else { Motion::Damage(0) };
            if a.motion != a.actual(motion) {
                a.play(motion);
            }
            a.frame = if how == "down" { a.body.down_frames[1] } else { 0 };
            (a.lean, a.left) = (lean, left);
        });
    }

    fn release(&self, foe: &Self) {
        self.cast(|c| c.holds.retain(|(id, _)| *id != foe.id));
        foe.of(|a| {
            a.held = None;
            if a.state == State::Bound && a.alive() {
                a.stand();
            }
        });
    }

    /// An object's own numbered motion as a file.
    fn own_picture(&self, n: i64) -> String {
        self.of(|a| a.body.pictures.get(n as usize).cloned().flatten()).unwrap_or_default()
    }

    fn attach(&self, file: &str, layer: i64, [x, y]: [&D; 2], stay: bool, size: &D) {
        let rate = if stay { 1.0 } else { self.of(|a| a.rate()) };
        let (at, size) = ([num(x), 0.0, -num(y)], num(size));
        self.show(Show::Attach { file: self.picture(file), layer: layer as i8, at, rate, stay, size });
    }
}

/// Words that only look something up about a fighter.
macro_rules! looks {
    ($engine:ident, $($name:literal => |$a:ident| $value:expr),* $(,)?) => {
        $($engine.register_get($name, |me: &mut Me| me.of(|$a| $value));)*
    };
}

pub(crate) fn teach(engine: &mut Engine) {
    engine.register_type_with_name::<Me>("Me");
    looks!(engine,
        // To tell one from another in notes, which keep only numbers.
        "id" => |a| a.id as i64,
        "by_hand" => |a| a.by_hand,
        "x" => |a| f64::from(a.pos[0]),
        "y" => |a| f64::from(a.pos[1]),
        "z" => |a| f64::from(a.pos[2]),
        "left" => |a| a.left,
        "ahead" => |a| f64::from(a.forward()),
        "hp" => |a| f64::from(a.hp),
        "hp_max" => |a| f64::from(a.stats.hp_max),
        "mp" => |a| f64::from(a.mp),
        "mp_max" => |a| f64::from(a.stats.mp_max),
        // Whether `unbless` would find something.
        "blessed" => |a| a.named.values().any(|(_, list)| list.iter().any(|(_, _, n)| *n > 0.0)),
        "char_level" => |a| i64::from(a.stats.level),
        "weight" => |a| f64::from(a.stats.weight),
        "jump_power" => |a| f64::from(a.stats.jump_power),
        "barrier_left" => |a| f64::from(a.barrier.map_or(0.0, |b| b[1])),
        "alive" => |a| a.alive() && !a.gone,
        "frame" => |a| a.frame as i64,
        "frames" => |a| a.clip().frames.len() as i64,
        "finished" => |a| a.finished,
        "rate" => |a| f64::from(a.rate()),
        "speed" => |a| f64::from(a.vel[0] * a.forward()),
        "rising" => |a| f64::from(a.vel[2]),
        "in_air" => |a| a.airborne(),
        "is_object" => |a| a.sort() == Sort::Object,
        "is_player" => |a| a.sort() == Sort::Player,
        "attack_speed" => |a| f64::from(a.stats.attack_speed * 0.001),
        "cast_speed" => |a| f64::from(a.stats.cast_speed * 0.001),
        "move_speed" => |a| f64::from(a.stats.move_speed * 0.001),
        "armored" => |a| a.armor() != DamageType::Normal,
        "lies" => |a| matches!(a.state, State::Thrown | State::Lying),
        // Reeling from a blow, lying or getting up: whatever a blow did to it.
        "flinching" => |a| matches!(a.state, State::Flinch | State::Thrown | State::Lying | State::GetUp),
        "holdable" => |a| a.holdable(),
        // What the last blow that reached it was made of, as in `weapon_element`, and 0 for nothing.
        "hit_by_element" => |a| a.last_hit.map_or(0, |(_, e)| e as i64),
        "struck_by_magic" => |a| a.last_hit.is_some_and(|(kind, _)| matches!(kind, HitKind::Magical)),
        // Whether the last blow came from a thing that someone made rather than from themselves.
        "hit_by_thing" => |a| a.hit_by_thing,
        // Whether it drew blood: blades do, fists do not.
        "bled" => |a| a.bled,
        // How many stages of its wear a thing of the map has behind it.
        "worn" => |a| i64::from(a.worn),
        // Hits of its own in a row, as the counter on the screen has them.
        "combo" => |a| i64::from(a.combo.0),
        // How many kinds of bad states it is in.
        "ailments" => |a| a.ailing() as i64,
        "held" => |a| a.held.is_some(),
        // Thrown and not yet on the ground again, whether it bounced off it already, and whether a wall is in its way.
        "flung" => |a| a.state == State::Thrown,
        "bounced" => |a| a.bounced,
        "blocked" => |a| a.blocked,
        "weapon" => |a| a.body.weapon.map_or(-1, i64::from),
        // 0 ordinary, 1 champion, 2 named, 3 boss.
        "rank" => |a| i64::from(a.rank),
        "height" => |a| f64::from(a.height()),
        // Whether its last blow was a critical one.
        "struck_hard" => |a| a.last_critical,
        "job" => |a| a.body.name.clone(),
        "index" => |a| i64::from(a.body.index),
        "throw_attack" => |a| f64::from(a.stats.throw_attack),
        "way_x" => |a| i64::from(a.control.x),
        "way_y" => |a| i64::from(a.control.y),
    );
    engine.register_get("stage", |me: &mut Me| me.cast(|c| i64::from(c.stage)));
    engine.register_get("age", |me: &mut Me| me.cast(|c| f64::from(c.age_ms)));
    engine.register_get("time_left", |me: &mut Me| me.cast(|c| c.left_ms.map_or(0.0, |ms| f64::from(ms - c.age_ms))));
    // A monster's or object's own `[int data]`; and between two of its entries, which are for the lowest and the
    // highest level of its kind.
    engine.register_fn("number", |me: &mut Me, i: i64| {
        me.of(|a| a.body.numbers.get(i as usize).map_or(0, |n| i64::from(*n)))
    });
    engine.register_fn("by_level", |me: &mut Me, low: i64, high: i64| {
        me.of(|a| {
            let [first, last] = [low, high].map(|i| a.body.numbers.get(i as usize).map_or(0.0, |n| f64::from(*n)));
            let [from, to] = a.body.levels.map(f64::from);
            let share = if to > from { ((f64::from(a.stats.level) - from) / (to - from)).clamp(0.0, 1.0) } else { 0.0 };
            first + (last - first) * share
        })
    });
    engine.register_fn("==", |a: Me, b: Me| a.id == b.id);
    engine.register_fn("!=", |a: Me, b: Me| a.id != b.id);
    numbers_of_the_skill(engine);
    playing(engine);
    moving(engine);
    striking(engine);
    others(engine);
    living(engine);
    showing(engine);
}

fn numbers_of_the_skill(engine: &mut Engine) {
    fn own(me: &Me, f: impl FnOnce(&Learned) -> f32) -> f64 {
        me.learned.as_ref().map_or(0.0, |l| f64::from(f(l)))
    }
    fn others(me: &Me, which: &D, f: impl FnOnce(&Learned) -> f32) -> f64 {
        me.skill(which).map_or(0.0, |l| f64::from(f(&l)))
    }
    engine.register_get("level", |me: &mut Me| me.learned.as_ref().map_or(0, |l| i64::from(l.level)));
    engine.register_get("casting_ms", |me: &mut Me| own(me, Learned::casting_ms));
    engine.register_fn("info", |me: &mut Me, i: i64| own(me, |l| l.column(i as usize)));
    engine.register_fn("fixed", |me: &mut Me, i: i64| own(me, |l| l.fixed(i as usize)));
    engine.register_fn("level_of", |me: &mut Me, s: D| me.skill(&s).map_or(0, |l| i64::from(l.level)));
    engine.register_fn("info_of", |me: &mut Me, s: D, i: i64| others(me, &s, |l| l.column(i as usize)));
    // The class's own tuning numbers, from its `data/skill/*.sd`.
    engine.register_fn("tuned", |me: &mut Me, name: &str| {
        f64::from(me.room(|r| r.library.as_ref().and_then(|l| l.tuned.get(name)).copied()).unwrap_or(0.0))
    });
    engine.register_fn("fixed_of", |me: &mut Me, s: D, i: i64| others(me, &s, |l| l.fixed(i as usize)));
    // A skill's `[skill class]`, such as 1 for the Fighter's Nen skills; -1 for one not learned.
    engine.register_fn("class_of", |me: &mut Me, s: D| me.skill(&s).map_or(-1, |l| i64::from(l.info.class)));
}

fn playing(engine: &mut Engine) {
    engine.register_fn("play", |me: &mut Me, kind: &str, n: i64| {
        let n = n.clamp(0, 255) as u8;
        me.play(match kind {
            "attack" => Motion::Attack(n),
            "throw" => Motion::Throw(n),
            "damage" => Motion::Damage(n),
            _ => Motion::Etc(n),
        });
    });
    engine.register_fn("play", |me: &mut Me, kind: &str| {
        me.play(match kind {
            "jump" => Motion::Jump,
            "jump attack" => Motion::JumpAttack,
            "dash" => Motion::Dash,
            "dash attack" => Motion::DashAttack,
            "down" => Motion::Down,
            "sit" => Motion::Sit,
            "move" => Motion::Move,
            "rest" => Motion::Rest,
            "get item" => Motion::GetItem,
            "buff" => Motion::Buff,
            _ => Motion::Waiting,
        });
    });
    engine.register_fn("pace", |me: &mut Me, by: &str| {
        let pace = match by {
            "cast" => Pace::Cast,
            "move" => Pace::Move,
            "fixed" => Pace::Fixed,
            _ => Pace::Attack,
        };
        me.cast(|c| (c.pace, c.haste) = (pace, 1.0));
    });
    // Times the pace.
    engine.register_fn("haste", |me: &mut Me, n: D| me.cast(|c| c.haste = num(&n).max(0.01)));
    // Play the motion in this time, whatever the fighter's speed.
    engine.register_fn("within", |me: &mut Me, ms: D| {
        me.of(|a| {
            let whole = a.clip().duration_ms();
            if let Some(cast) = &mut a.cast {
                (cast.pace, cast.haste) = (Pace::Fixed, (whole / num(&ms).max(1.0)).max(0.01));
            }
        });
    });
    // True once each time so many ms of the stage have passed.
    engine.register_fn("every", |me: &mut Me, ms: D| {
        let ms = num(&ms).max(TICK * 1000.0);
        me.cast(|c| (c.age_ms / ms).floor() > ((c.age_ms - TICK * 1000.0) / ms).floor())
    });
    // True once when so many ms of the stage have passed.
    engine.register_fn("after", |me: &mut Me, ms: D| {
        let ms = num(&ms).max(0.0);
        me.cast(|c| c.age_ms >= ms && c.age_ms - TICK * 1000.0 < ms)
    });
    engine.register_fn("set_frame", |me: &mut Me, n: i64| me.of(|a| a.set_frame(n.max(0) as usize)));
    engine.register_fn("pause", |me: &mut Me| me.cast(|c| c.paused = true));
    engine.register_fn("resume", |me: &mut Me| me.cast(|c| c.paused = false));
    engine.register_fn("ms_until", |me: &mut Me, n: i64| {
        me.of(|a| {
            let ms: f32 = a.clip().frames.iter().take(n.max(0) as usize).map(|f| f.ms).sum();
            f64::from(ms / a.rate().max(0.01))
        })
    });
    // Another part of the skill: `start` is called again with `me.stage` changed.
    engine.register_fn("enter", |me: &mut Me, stage: i64| {
        let skill = me.own_skill();
        me.of(|a| {
            let player = a.sort() != Sort::Object;
            let Some(cast) = &mut a.cast else { return };
            (cast.stage, cast.begun, cast.left_ms) = (stage as u8, false, None);
            (cast.steer, cast.armor, cast.paused) = (None, DamageType::Normal, false);
            (cast.ward, cast.haste) = (None, 1.0);
            if let Some(skill) = skill.filter(|_| player) {
                a.state = State::Skill(skill, stage as u8);
            }
        });
    });
    engine.register_fn("done", |me: &mut Me| {
        let id = me.id;
        me.room(|r| match r.actors.get_mut(&id) {
            Some(a) if a.sort() == Sort::Object => a.gone = true,
            _ => r.finish_cast(id),
        });
    });
    // The stage is over after this long, whatever the animation does.
    engine.register_fn("last", |me: &mut Me, ms: D| me.cast(|c| c.left_ms = Some(num(&ms))));

    // What the fighter is at besides skills.
    fn is(state: State, what: &str) -> bool {
        match what {
            "attack" => matches!(state, State::Attack(_) | State::Shoot(_)),
            "dash attack" => state == State::DashAttack,
            "jump attack" => state == State::JumpAttack,
            "jump" => matches!(state, State::Jump | State::JumpAttack),
            "run" => state == State::Run,
            "last shot" => state == State::Shoot(crate::guns::GunStep::LastShot),
            "skill" => matches!(state, State::Skill(..)),
            "lying" => matches!(state, State::Lying | State::GetUp),
            _ => matches!(state, State::Stand | State::Walk | State::Run),
        }
    }
    engine.register_fn("doing", |me: &mut Me, what: &str| me.of(|a| is(a.state, what)));
    // How long it still lies on the ground, in ms; -1 when it does not.
    engine.register_get("rises_in", |me: &mut Me| {
        me.of(|a| match a.state {
            State::Lying => f64::from(a.clip_left()),
            State::GetUp => 0.0,
            _ => -1.0,
        })
    });
    // Which of the ordinary attacks it is at, from 0; -1 if none.
    engine.register_get("attack_number", |me: &mut Me| {
        me.of(|a| if let State::Attack(n) = a.state { i64::from(n) } else { -1 })
    });
    // What it was at when this skill began, and how fast it went forward.
    engine.register_fn("came_from", |me: &mut Me, what: &str| me.cast(|c| c.came.is_some_and(|(s, _)| is(s, what))));
    engine.register_get("came_at", |me: &mut Me| me.cast(|c| c.came.map_or(0.0, |(_, speed)| f64::from(speed))));
    // Performing this other skill of its own.
    engine.register_fn("using", |me: &mut Me, which: &str| {
        let skill = me.skill(&D::from(which.to_owned())).map(|l| l.skill);
        me.of(|a| matches!(a.state, State::Skill(s, _) if Some(s) == skill))
    });
    // Begin this skill now, without mana or a key.
    engine.register_fn("perform", |me: &mut Me| {
        let Some(learned) = me.learned.clone() else { return };
        me.of(|a| a.begin_cast(learned));
    });

    engine.register_fn("perform", |me: &mut Me, which: &str| {
        let learned = me.skill(&D::from(which.to_owned()));
        me.of(|a| learned.into_iter().for_each(|l| a.begin_cast(l)));
    });

    engine.register_fn("holds", |me: &mut Me, key: &str| {
        let own = me.own_skill();
        me.of(|a| {
            let c = &a.control;
            match key {
                "left" => c.x < 0,
                "right" => c.x > 0,
                "up" => c.y < 0,
                "down" => c.y > 0,
                "forward" => c.x != 0 && (c.x < 0) == a.left,
                "back" => c.x != 0 && (c.x < 0) != a.left,
                "attack" => c.held.contains(&Press::Attack),
                "jump" => c.held.contains(&Press::Jump),
                _ => own.is_some_and(|s| c.held.iter().any(|p| p.means(s))),
            }
        })
    });
    engine.register_fn("pressed", |me: &mut Me, key: &str| {
        let own = me.own_skill();
        me.of(|a| {
            let want = |p: Press| match key {
                "attack" => p == Press::Attack,
                "jump" => p == Press::Jump,
                "any" => true,
                // The skill key alone, or if no skill took it.
                "skill key" => p == Press::Skill(0),
                _ => own.is_some_and(|s| p == Press::Skill(s)),
            };
            a.take_press(want).is_some()
        })
    });
}

fn moving(engine: &mut Engine) {
    engine.register_fn("turn", |me: &mut Me| me.of(Actor::turn));
    engine.register_fn("turn_round", |me: &mut Me| me.of(|a| a.left = !a.left));
    engine.register_fn("face", |me: &mut Me, left: bool| me.of(|a| a.left = left));
    engine.register_fn("face", |me: &mut Me, foe: Me| {
        let x = foe.of(|f| f.pos[0]);
        me.of(|a| a.left = x < a.pos[0]);
    });
    // A wall round it, so wide and so strong, that takes the blows its side would get from outside.
    engine.register_fn("barrier", |me: &mut Me, wide: D, strength: D| {
        me.of(|a| a.barrier = Some([num(&wide), num(&strength)]));
    });
    // Mana takes this share of each blow, at so much mana for each point. As much as there is mana for.
    engine.register_fn("mana_shield", |me: &mut Me, share: D, price: D| {
        me.of(|a| a.mana_shield = Some([num(&share), num(&price)]));
    });
    engine.register_fn("no_mana_shield", |me: &mut Me| me.of(|a| a.mana_shield = None));
    engine.register_fn("no_barrier", |me: &mut Me| me.of(|a| a.barrier = None));
    // Makes the foe want this one above everyone else for a while.
    engine.register_fn("provoke", |me: &mut Me, foe: Me, much: D| {
        let id = me.id;
        foe.of(|f| *f.grudges.entry(id).or_default() += num(&much));
    });
    // Turns the foe so that its back is to this one.
    engine.register_fn("turn_away", |me: &mut Me, foe: Me| {
        let x = me.of(|a| a.pos[0]);
        foe.of(|f| f.left = x < f.pos[0]);
    });
    // Forwards at a speed that shrinks by so much each second; the speed follows the pace.
    engine.register_fn("slide", |me: &mut Me, speed: D, brake: D| {
        me.of(|a| {
            let rate = a.rate();
            (a.vel[0], a.vel[1]) = (num(&speed) * a.forward() * rate, 0.0);
            a.brake = num(&brake).abs();
        });
    });
    engine.register_fn("move_at", |me: &mut Me, x: D, y: D, z: D| {
        me.of(|a| {
            a.vel = [num(&x) * a.forward(), num(&y), num(&z)];
            a.brake = 0.0;
            // No longer on the way that a particle file gave it.
            a.flight = None;
            if a.vel[2] > 0.0 {
                a.pos[2] = a.pos[2].max(0.1);
            }
        });
    });
    engine.register_fn("stop", |me: &mut Me| {
        me.of(|a| {
            a.vel = [0.0; 3];
            a.brake = 0.0;
        });
        me.cast(|c| c.steer = None);
    });
    engine.register_fn("steer", |me: &mut Me, x: D, y: D| me.cast(|c| c.steer = Some([num(&x), num(&y)])));
    // Off the ground with the power that jumps and blows have too.
    engine.register_fn("leap", |me: &mut Me, power: D| {
        me.of(|a| {
            a.vel[2] = launch_speed(num(&power), a.stats.weight);
            a.pos[2] = a.pos[2].max(0.1);
        });
    });
    // Jump backwards, as Backstep does. The rest is an ordinary jump, without steering.
    engine.register_fn("leap_back", |me: &mut Me, power: D, speed: D| {
        me.of(|a| {
            a.state = State::Jump;
            a.back_to_jump();
            a.vel[2] = launch_speed(num(&power), a.stats.weight);
            a.pos[2] = a.pos[2].max(0.1);
            a.leaps_back = Some(num(&speed) * -a.forward());
        });
    });
    engine.register_fn("leaping_back", |me: &mut Me| me.of(|a| a.leaping_back()));
    // How much of one's armor is of this kind, from 0 to 1, and the same times its grades.
    engine.register_fn("armor_share", |me: &mut Me, kind: &str| me.of(|a| f64::from(a.body.armor_share(kind)[0])));
    engine.register_fn("armor_grade", |me: &mut Me, kind: &str| me.of(|a| f64::from(a.body.armor_share(kind)[1])));
    engine.register_fn("gravity", |me: &mut Me, g: D| me.of(|a| a.fall_speed = Some(num(&g))));
    engine.register_fn("set_height", |me: &mut Me, z: D| me.of(|a| a.pos[2] = num(&z).max(0.0)));
    // Go there at once, as far as one can stand. True if it was all the way.
    engine.register_fn("shift", |me: &mut Me, x: D, y: D| {
        let (to, _) = me.spot(&x, &y, &D::ZERO);
        let id = me.id;
        me.room(|r| r.shift(id, [to[0], to[1]]))
    });
    engine.register_fn("shift_to", |me: &mut Me, x: D, y: D| {
        let id = me.id;
        me.room(|r| r.shift(id, [num(&x), num(&y)]))
    });
    engine.register_fn("armor", |me: &mut Me, kind: &str| {
        let armor = match kind {
            "super" => DamageType::SuperArmor,
            "unbreakable" => DamageType::Unbreakable,
            _ => DamageType::Normal,
        };
        me.cast(|c| c.armor = armor);
    });
    // Super armor (or "unbreakable") for so long, whatever the fighter does meanwhile.
    engine.register_fn("armor_for", |me: &mut Me, kind: &str, ms: D| {
        let armor = if kind == "unbreakable" { DamageType::Unbreakable } else { DamageType::SuperArmor };
        me.of(|a| a.shield_for(armor, num(&ms)));
    });
    // Keep off these shares of physical and magical blows from the front.
    engine.register_fn("ward", |me: &mut Me, physical: D, magical: D| {
        me.cast(|c| c.ward = Some([num(&physical), num(&magical)]));
    });
    engine.register_fn("unward", |me: &mut Me| me.cast(|c| c.ward = None));
    engine.register_fn("invincible", |me: &mut Me, ms: D| me.of(|a| a.invincible_ms = num(&ms)));
}

fn striking(engine: &mut Engine) {
    // One of the `[etc attack info]` files of the class or object. An object that has none has only the one it is
    // born with.
    engine.register_fn("strike", |me: &mut Me, n: i64| {
        let info = me.of(|a| {
            let only = a.sort() == Sort::Object && n == 0 && a.body.etc_attacks.is_empty();
            if only {
                a.body.attacks.get(&Motion::Waiting).cloned()
            } else {
                a.body.etc_attacks.get(n as usize).cloned().flatten()
            }
        });
        me.strike(info);
    });
    engine.register_fn("strike", |me: &mut Me, file: &str| {
        let info = me.room(|r| r.library.as_ref().and_then(|l| l.attack_info(file)));
        me.strike(info);
    });
    // One of the ordinary attacks.
    engine.register_fn("strike_as", |me: &mut Me, kind: &str, n: i64| {
        let motion = match kind {
            "attack" => Motion::Attack(n as u8),
            "dash attack" => Motion::DashAttack,
            "jump attack" => Motion::JumpAttack,
            _ => Motion::Waiting,
        };
        let info = me.of(|a| a.body.attacks.get(&motion).cloned());
        me.strike(info);
    });
    // Percent, plus, power, push and raise together, as `make` gives them.
    engine.register_fn("equip", |me: &mut Me, of: Map| me.of(|a| a.be_given(&D::from(of))));
    engine.register_fn("disarm", |me: &mut Me| me.of(|a| a.swing = None));
    // Those already struck can be struck again.
    engine.register_fn("again", |me: &mut Me| me.swing(|s| s.done.clear()));
    // This one will not be struck.
    engine.register_fn("spare", |me: &mut Me, foe: Me| me.swing(|s| s.done.push(foe.id)));
    engine.register_get("struck", |me: &mut Me| me.swing(|s| s.done.len() as i64));
    engine.register_fn("percent", |me: &mut Me, p: D| me.swing(|s| s.boost.rate = num(&p) * 0.01));
    // So many percent more than now.
    engine.register_fn("more", |me: &mut Me, p: D| me.swing(|s| s.boost.rate *= 1.0 + num(&p) * 0.01));
    // Damage on top that no bonus changes.
    engine.register_fn("plus", |me: &mut Me, n: D| me.swing(|s| s.boost.add = num(&n)));
    // For blows with a strength of their own rather than the weapon's.
    engine.register_fn("power", |me: &mut Me, n: D| me.blow(|i| i.damage = num(&n)));
    engine.register_fn("push", |me: &mut Me, n: D| me.swing(|s| s.push = num(&n)));
    engine.register_fn("raise", |me: &mut Me, n: D| me.swing(|s| s.lift = num(&n)));
    engine.register_fn("critical", |me: &mut Me, n: D| me.blow(|i| i.critical += num(&n)));
    // It strikes nobody further ahead than this, however long its boxes are.
    engine.register_fn("reach", |me: &mut Me, n: D| me.swing(|s| s.reach = Some(num(&n))));
    // The undead, devils and spirits take this share of the harm, in percent.
    engine.register_fn("unholy", |me: &mut Me, n: D| me.swing(|s| s.harder(&UNHOLY, num(&n) * 0.01)));
    engine.register_get("unholy", |me: &mut Me| {
        me.of(|a| a.body.categories.iter().any(|c| UNHOLY.contains(&c.as_str())))
    });
    // Other kinds, as `[category]` of a monster names them.
    engine.register_fn("against", |me: &mut Me, kinds: Array, n: D| {
        let kinds: Vec<String> = kinds.into_iter().filter_map(|k| k.into_string().ok()).collect();
        me.swing(|s| s.harder(&kinds, num(&n) * 0.01));
    });
    // The boxes of another animation strike, frame by frame.
    engine.register_fn("boxes", |me: &mut Me, file: &str| {
        let clip = me.room(|r| r.library.as_ref().and_then(|l| l.clip(file)));
        me.swing(|s| s.boxes = clip);
    });
    // Chance to miss on top of the attack's own, in percent.
    engine.register_fn("stuck", |me: &mut Me, n: D| me.blow(|i| i.stuck += num(&n)));
    engine.register_fn("hit_sound", |me: &mut Me, tag: &str| me.blow(|i| i.hit_sound = Some(tag.to_owned())));
    // One of the weapon's own sounds: 2 and 3 are its blows.
    engine.register_fn("hit_sound", |me: &mut Me, n: i64| me.blow(|i| i.hit_sound = Some(format!("#{n}"))));
    engine.register_fn("stun", |me: &mut Me, rate: D| me.blow(|i| i.hit_delay = Some(num(&rate))));
    engine.register_fn("hit_stop", |me: &mut Me, ms: D| me.blow(|i| i.hit_stop = Some(num(&ms))));
    engine.register_fn("reaction", |me: &mut Me, kind: &str| {
        let reaction = match kind {
            "none" => Reaction::None,
            "down" => Reaction::Down,
            _ => Reaction::Damage,
        };
        me.blow(|i| i.reaction = reaction);
    });
    engine.register_fn("element", |me: &mut Me, name: &str| {
        let element = match name {
            "fire" => Element::Fire,
            "water" => Element::Water,
            "dark" => Element::Dark,
            "light" => Element::Light,
            _ => Element::None,
        };
        me.blow(|i| i.element = element);
    });
    engine.register_fn("magical", |me: &mut Me| me.blow(|i| i.kind = HitKind::Magical));
    engine.register_fn("physical", |me: &mut Me| me.blow(|i| i.kind = HitKind::Physical));
    // Chance in percent, level (0 for the fighter's own), time, and up to four strengths.
    engine.register_fn("status", |me: &mut Me, name: &str, list: Array| {
        me.blow(|i| i.status = Some((name.to_owned(), numbers(&list))));
    });
    engine.register_fn("no_status", |me: &mut Me| me.blow(|i| i.status = None));
    // Strike this one now, wherever it is.
    engine.register_fn("hit", |me: &mut Me, foe: Me| {
        let (by, to) = (me.id, foe.id);
        me.room(|r| r.hurt(to, by));
    });
    // The same for those this blow has not struck yet.
    engine.register_fn("hit_once", |me: &mut Me, foe: Me| {
        let fresh = me.swing(|s| !s.done.contains(&foe.id));
        if fresh {
            let (by, to) = (me.id, foe.id);
            me.room(|r| r.hurt(to, by));
        }
        fresh
    });
    // A status effect by level alone: no roll, and as long as the original's table says for that level.
    engine.register_fn("suffer", |me: &mut Me, foe: Me, name: &str, level: D| {
        let (to, level) = (foe.id, num(&level));
        me.room(|r| r.suffer(to, name, level));
    });
    engine.register_fn("afflict", |me: &mut Me, foe: Me, name: &str, list: Array| {
        let (by, to) = (me.id, foe.id);
        me.room(|r| r.afflict(Some(by), to, name, &numbers(&list)));
    });
}

fn others(engine: &mut Engine) {
    // A bullet of the gun in hand, as the Gunner's skills fire them: see `Room::shoot` for what `given` may hold.
    engine.register_fn("shoot", |me: &mut Me, aim: &str| {
        let (id, learned) = (me.id, me.learned.clone());
        me.room(|r| r.shoot(id, aim, learned, Map::new()));
    });
    engine.register_fn("shoot", |me: &mut Me, aim: &str, given: Map| {
        let (id, learned) = (me.id, me.learned.clone());
        me.room(|r| r.shoot(id, aim, learned, given));
    });
    // The sound that the gun in hand makes, for shots that send no bullet off.
    engine.register_fn("shot_sound", |me: &mut Me| {
        if let Some(kit) = me.of(|a| a.body.gun.clone()) {
            me.show(Show::Sound(kit.gun.shot_sound.clone()));
        }
    });
    // A number of the gun in hand, with what skills change: "shots", "jump shots", "recoil", "reaction" and "delay"
    // (ms), "reload", "draw" and "rapid" (1 is normal), "walk delay" (ms), "piercing", and where bullets leave:
    // "level ahead", "level up", "low ...", "air ...". 0 without a gun.
    engine.register_fn("gun", |me: &mut Me, what: &str| {
        me.of(|a| {
            let Some(kit) = a.body.gun.clone() else { return 0.0 };
            let (g, s) = (&kit.gun, &a.stats);
            f64::from(match what {
                "shots" => g.shots as f32,
                "jump shots" => g.jump_shots as f32 + s.jump_shots,
                "recoil" => g.recoil,
                "reaction" => g.reaction_ms,
                "delay" => g.delay_ms * (1.0 - s.gun_delay * 0.01).max(0.0),
                "reload" => g.reload_speed * (1.0 + s.gun_reload * 0.01),
                "draw" => g.draw_speed * (1.0 + s.gun_draw * 0.01),
                "rapid" => g.rapid_speed,
                "walk delay" => g.walk_delay_ms,
                "piercing" => g.piercing + s.gun_piercing,
                "level ahead" => kit.muzzle(0)[0],
                "level up" => kit.muzzle(0)[1],
                "low ahead" => kit.muzzle(1)[0],
                "low up" => kit.muzzle(1)[1],
                "air ahead" => kit.muzzle(2)[0],
                "air up" => kit.muzzle(2)[1],
                _ => 0.0,
            })
        })
    });
    // More chance, as a gun's own number, that an object goes on through whom it strikes.
    engine.register_fn("pierce", |me: &mut Me, n: D| me.of(|a| a.piercing += num(&n)));
    engine.register_fn("foes", |me: &mut Me, behind: D, ahead: D, depth: D| me.around(true, &behind, &ahead, &depth));
    engine
        .register_fn("friends", |me: &mut Me, behind: D, ahead: D, depth: D| me.around(false, &behind, &ahead, &depth));
    // The same in a circle as it looks from above and aside.
    engine.register_fn("foes_round", |me: &mut Me, radius: D| me.round(true, num(&radius)));
    engine.register_fn("friends_round", |me: &mut Me, radius: D| me.round(false, num(&radius)));
    // How many ms are left until its time here is up; 0 if it stays for good.
    engine.register_get("life_left", |me: &mut Me| f64::from(me.of(|a| a.life_ms.unwrap_or(0.0))));
    // One that hovers comes down to the ground, or goes up again.
    engine.register_fn("hover", |me: &mut Me, on: bool| me.of(|a| a.grounded = !on));
    // It ends its own life.
    engine.register_fn("perish", |me: &mut Me| {
        let id = me.id;
        me.room(|r| r.kill(id, None));
    });
    // Take life without a blow.
    engine.register_fn("wound", |me: &mut Me, foe: Me, amount: D| {
        let (by, to, amount) = (me.id, foe.id, num(&amount).floor());
        me.room(|r| {
            let Some(target) = r.actors.get_mut(&to).filter(|a| a.alive()) else { return };
            target.hp -= amount;
            let dies = target.hp <= 0.0;
            r.events.push(Event::Hurt { to, amount });
            if dies {
                let by = r.origin_of(by);
                r.kill(to, Some(by));
            }
        });
    });
    // What an ordinary monster of this level has here.
    engine.register_fn("monster_hp", |me: &mut Me, level: D| {
        me.room(|r| {
            r.library.as_ref().map_or(1.0, |l| {
                l.tables.monster(num(&level).max(1.0) as u32).hp * l.tables.difficulty[r.difficulty.min(3)].rate_hp
            })
        })
    });
    // It opens, and whatever the map has put into it comes out.
    engine.register_fn("clear_the_way", |me: &mut Me| me.of(|a| a.let_by = true));
    // How fast traps work here: 1 at the first difficulty.
    engine.register_get("trap_rate", |me: &mut Me| {
        me.room(|r| r.library.as_ref().map_or(1.0, |l| l.tables.trap_rate[r.difficulty.min(3)]))
    });
    // How many monsters of this kind are here or about to come.
    engine.register_fn("present", |me: &mut Me, index: D| {
        let index = num(&index) as i32;
        me.room(|r| {
            let here = r.actors.values().filter(|a| a.sort() == Sort::Monster && a.body.index == index && a.alive());
            let coming = r.arrivals.iter().filter(|a| a.sort == Sort::Monster && a.index == index);
            (here.count() + coming.count()) as i64
        })
    });
    // The things of this kind in the room.
    engine.register_fn("things", |me: &mut Me, index: D| -> Array {
        let index = num(&index) as i32;
        let such = |a: &&Actor| a.sort() == Sort::Object && a.body.index == index && !a.gone;
        let ids = me.room(|r| r.actors.values().filter(such).map(|a| a.id).collect::<Vec<_>>());
        ids.into_iter().map(|id| D::from(me.other(id))).collect()
    });
    engine.register_fn("open", |me: &mut Me| {
        let id = me.id;
        me.room(|r| r.events.push(Event::Opened { id, by: None }));
    });
    // Whom a monster is after, or `()`.
    engine.register_get("target", |me: &mut Me| {
        let target = me.of(|a| a.target);
        target.map_or(D::UNIT, |id| D::from(me.other(id)))
    });
    // A monster begins one of its attacks if it is free to. True if it did.
    engine.register_fn("attack", |me: &mut Me, n: i64| {
        me.of(|a| {
            let ready = a.can_act() && a.body.clips.contains_key(&Motion::Attack(n as u8));
            if ready {
                a.control = Control::default();
                a.begin_attack(n as u8);
            }
            ready
        })
    });
    // The same for one of its `[etc motion]`s, and which of those it is at, from 0; -1 if none.
    engine.register_fn("act", |me: &mut Me, n: i64| {
        me.of(|a| {
            let ready = a.can_act() && a.body.clips.contains_key(&Motion::Etc(n as u8));
            if ready {
                a.control = Control::default();
                a.begin_custom(n as u8);
            }
            ready
        })
    });
    engine.register_get("act_number", |me: &mut Me| {
        me.of(|a| if let State::Custom(n) = a.state { i64::from(n) } else { -1 })
    });
    // It does without this attack for so long.
    engine.register_fn("rest", |me: &mut Me, n: i64, ms: D| {
        me.of(|a| {
            a.cooldowns.retain(|(s, _)| *s != n as u16);
            a.cooldowns.push((n as u16, num(&ms)));
        });
    });
    // One of the lines in its file.
    engine.register_fn("speak", |me: &mut Me, n: i64| {
        let line = me.of(|a| a.body.lines.get(n as usize).cloned());
        line.into_iter().for_each(|line| me.show(Show::Say(line)));
    });
    engine.register_get("master", |me: &mut Me| {
        let master = me.of(|a| a.master);
        master.map_or(D::UNIT, |id| D::from(me.other(id)))
    });
    // What this one made or summoned, by number, or all for 0.
    engine.register_fn("made", |me: &mut Me, index: D| -> Array {
        let index = num(&index) as i32;
        let id = me.id;
        let mine = me.room(|r| {
            let own =
                |a: &&Actor| a.master == Some(id) && !a.gone && a.alive() && (index == 0 || a.body.index == index);
            r.actors.values().filter(own).map(|a| a.id).collect::<Vec<_>>()
        });
        mine.into_iter().map(|id| D::from(me.other(id))).collect()
    });
    // Keep someone at a place from here until let go or the skill ends. False if that cannot be.
    engine.register_fn("hold", |me: &mut Me, foe: Me, x: D, y: D, z: D| me.hold(&foe, [num(&x), num(&y), num(&z)]));
    engine.register_fn("release", |me: &mut Me, foe: Me| me.release(&foe));
    // How someone held looks: reeling or lying, by how many degrees leaning forward, and whether facing away.
    engine.register_fn("pose", |me: &mut Me, foe: Me, how: &str, lean: D| me.pose(&foe, how, num(&lean), false));
    engine.register_fn("pose", |me: &mut Me, foe: Me, how: &str, lean: D, away: bool| {
        me.pose(&foe, how, num(&lean), away);
    });
    // Knock over, away from here. Whoever was held cannot help it.
    engine.register_fn("throw_off", |me: &mut Me, foe: Me, push: D, lift: D| {
        let held = foe.of(|a| a.held.is_some());
        me.release(&foe);
        let forward = me.of(|a| a.forward());
        foe.of(|a| {
            if a.alive() && (held || a.state == State::Thrown || a.armor() == DamageType::Normal) {
                a.left = forward > 0.0;
                a.throw(num(&push) * forward, num(&lift));
            }
        });
    });
    // Let go of someone who then lies on the ground.
    engine.register_fn("lay", |me: &mut Me, foe: Me| {
        me.release(&foe);
        foe.of(Actor::lie_down);
    });
    // Whether two bodies touch, as their pictures' boxes say.
    engine.register_fn("touches", |a: &mut Me, b: Me| {
        a.room(|r| {
            let (Some(a), Some(b)) = (r.actors.get(&a.id), r.actors.get(&b.id)) else { return false };
            let boxes =
                |x: &Actor| x.clip_frame().into_iter().flat_map(|f| &f.body).map(|b| x.place(b)).collect::<Vec<_>>();
            let theirs = boxes(b);
            boxes(a).iter().any(|one| theirs.iter().any(|other| crate::actor::overlap(one, other)))
        })
    });
    engine.register_fn("pull", |me: &mut Me, foe: Me, x: D, y: D, ms: D| {
        let forward = me.of(|a| a.forward());
        foe.of(|a| {
            if a.sort() != Sort::Object && a.armor() == DamageType::Normal {
                a.drift = ([num(&x) * forward, num(&y)], num(&ms));
            }
        });
    });
    engine.register_fn("make", |me: &mut Me, index: D, x: D, y: D, z: D| {
        me.make(num(&index) as i64, [&x, &y, &z], Map::new())
    });
    engine.register_fn("make", |me: &mut Me, index: D, x: D, y: D, z: D, given: Map| {
        me.make(num(&index) as i64, [&x, &y, &z], given);
    });
    // Something sent off the way a particle file says, as monsters throw things.
    engine.register_fn("fling", |me: &mut Me, file: &str, index: D, x: D, y: D, z: D| {
        me.fling(file, num(&index) as i32, [&x, &y, &z], None);
    });
    engine.register_fn("fling", |me: &mut Me, file: &str, index: D, x: D, y: D, z: D, given: Map| {
        me.fling(file, num(&index) as i32, [&x, &y, &z], Some(given));
    });
    // A monster on one's own side, for so long, or for good if the time is 0.
    engine.register_fn("summon", |me: &mut Me, index: D, level: D, x: D, y: D, life: D| {
        let index = num(&index) as i32;
        let (pos, left) = me.spot(&x, &y, &D::ZERO);
        let (id, skill_level) = (me.id, me.learned.as_ref().map_or(0.0, |l| l.level as f32));
        me.room(|r| {
            let Some(a) = r.actors.get(&id) else { return };
            r.arrivals.push(Arrival {
                skill_level,
                level: num(&level).max(1.0) as u32,
                pos: [pos[0], pos[1], 0.0],
                left,
                // What the map's own things call is against the players.
                team: if a.team == NEUTRAL { MONSTERS } else { a.team },
                life_ms: Some(num(&life)).filter(|ms| *ms > 0.0),
                ..Arrival::of(a, Sort::Monster, index)
            });
        });
    });
    // The same on no one's side, so that everyone's blows reach it, such as the Nen Master's flowers; `z` is how high.
    engine.register_fn("summon_apart", |me: &mut Me, index: D, level: D, x: D, y: D, z: D, life: D| {
        let index = num(&index) as i32;
        let (pos, left) = me.spot(&x, &y, &z);
        let id = me.id;
        me.room(|r| {
            let Some(a) = r.actors.get(&id) else { return };
            r.arrivals.push(Arrival {
                level: num(&level).max(1.0) as u32,
                pos,
                left,
                team: NO_SIDE,
                life_ms: Some(num(&life)).filter(|ms| *ms > 0.0),
                ..Arrival::of(a, Sort::Monster, index)
            });
        });
    });
}

fn living(engine: &mut Engine) {
    // Gone in so long, without falling: for what a fighter left behind.
    engine.register_fn("fade", |me: &mut Me, ms: D| me.of(|a| a.life_ms = Some(num(&ms).max(0.0))));
    // How much an object withstands; its `hurt` hears of each blow.
    engine.register_fn("toughen", |me: &mut Me, hp: D| {
        me.of(|a| (a.hp, a.stats.hp_max, a.tough) = (num(&hp), num(&hp), true));
    });
    // Unseen by enemies for so long, as camouflage makes one.
    engine.register_fn("hide", |me: &mut Me, ms: D| me.of(|a| a.hidden_ms = a.hidden_ms.max(num(&ms))));
    engine.register_fn("drain_mp", |me: &mut Me, amount: D| me.of(|a| a.mp = (a.mp - num(&amount)).max(0.0)));
    engine.register_fn("heal", |me: &mut Me, amount: D| {
        let (id, amount) = (me.id, num(&amount));
        me.of(|a| a.hp = (a.hp + amount).min(a.stats.hp_max));
        me.room(|r| r.events.push(Event::Recovered { id, mana: false, amount }));
    });
    engine.register_fn("restore", |me: &mut Me, amount: D| {
        let (id, amount) = (me.id, num(&amount));
        me.of(|a| a.mp = (a.mp + amount).min(a.stats.mp_max));
        me.room(|r| r.events.push(Event::Recovered { id, mana: true, amount }));
    });
    // Give up life, but never the last of it.
    engine.register_fn("bleed", |me: &mut Me, amount: D| {
        let (id, amount) = (me.id, num(&amount));
        me.of(|a| a.hp = (a.hp - amount).max(1.0));
        me.room(|r| r.events.push(Event::Hurt { to: id, amount }));
    });
    // Mana, if there is enough.
    engine.register_fn("spend", |me: &mut Me, amount: D| {
        me.of(|a| {
            let enough = a.mp >= num(&amount);
            a.mp -= if enough { num(&amount) } else { 0.0 };
            enough
        })
    });
    // What the skill's file says, for skills that do not begin to cool down at once.
    engine.register_fn("cool", |me: &mut Me| {
        let Some(learned) = me.learned.clone() else { return };
        me.of(|a| a.cool(learned.skill, learned.cooldown_ms()));
    });
    engine.register_fn("cool", |me: &mut Me, ms: D| {
        let Some(skill) = me.own_skill() else { return };
        me.of(|a| a.cool(skill, num(&ms)));
    });
    engine.register_fn("cool", |me: &mut Me, which: D, ms: D| {
        let Some(skill) = me.skill(&which).map(|l| l.skill) else { return };
        me.of(|a| a.cool(skill, num(&ms)));
    });
    // How long another skill still cools down.
    engine.register_fn("cooling", |me: &mut Me, which: D| {
        let Some(skill) = me.skill(&which).map(|l| l.skill) else { return 0.0 };
        me.of(|a| a.cooldowns.iter().find(|(s, _)| *s == skill).map_or(0.0, |(_, ms)| f64::from(*ms)))
    });
    // Whether another skill is of the magical kind.
    engine.register_fn("is_magical", |me: &mut Me, which: D| me.skill(&which).is_some_and(|l| l.info.magical));
    engine.register_fn("suffers", |me: &mut Me, name: &str| me.of(|a| a.suffers(name)));
    engine.register_fn("cure", |me: &mut Me, name: &str| {
        let status = Status::named(name);
        me.of(|a| a.cure(|s| status.is_none_or(|w| w == s), 999));
    });
    // Changes to stats for a while, or until taken back if the time is 0.
    engine.register_fn("boost", |me: &mut Me, key: &str, ms: D, of: Map| {
        let until = if num(&ms) > 0.0 { num(&ms) } else { f32::INFINITY };
        me.of(|a| {
            a.named.insert(key.to_owned(), (until, changes(&of)));
            a.refresh_stats();
        });
    });
    // A monster is so many levels weaker from now on, with the same share of its health.
    engine.register_fn("sink", |me: &mut Me, levels: D| {
        let (index, level) = me.of(|a| (a.body.index, a.stats.level));
        let level = level.saturating_sub(num(&levels).max(0.0) as u32).max(1);
        let lower = |r: &mut Room| r.library.clone().and_then(|l| l.monster(index, level, r.difficulty).ok());
        let Some(body) = me.room(lower) else { return };
        me.of(|a| {
            if a.sort() == Sort::Monster {
                let share = a.hp / a.stats.hp_max.max(1.0);
                a.body = body;
                a.refresh_stats();
                a.hp = a.stats.hp_max * share;
            }
        });
    });
    engine.register_fn("unboost", |me: &mut Me, key: &str| {
        me.of(|a| {
            a.named.remove(key);
            a.refresh_stats();
        });
    });
    // Takes away so many of the things that strengthen someone for a while.
    engine.register_fn("unbless", |me: &mut Me, count: D| {
        me.of(|a| {
            let good = |list: &[(String, bool, f32)]| list.iter().any(|(_, _, n)| *n > 0.0);
            let mut keys: Vec<_> = a.named.iter().filter(|(_, (_, l))| good(l)).map(|(k, _)| k.clone()).collect();
            keys.sort();
            keys.truncate(num(&count).max(0.0) as usize);
            keys.iter().for_each(|k| drop(a.named.remove(k)));
            a.refresh_stats();
            keys.len() as i64
        })
    });
    // What someone withstands of an element: 1 fire, 2 water, 3 dark, 4 light.
    engine.register_fn("resistance", |me: &mut Me, element: D| {
        me.of(|a| a.stats.resistance.get(num(&element) as usize - 1).map_or(0.0, |r| f64::from(*r)))
    });
    engine.register_fn("boosted", |me: &mut Me, key: &str| me.of(|a| a.named.contains_key(key)));
    // For `passive`: what the skill always gives.
    engine.register_fn("gift", |me: &mut Me, of: Map| me.of(|a| a.gifts.extend(changes(&of))));
    // Leave the `buff_...` functions at work for so long, or for good if the time is 0.
    engine.register_fn("linger", |me: &mut Me, ms: D| {
        let Some(learned) = me.learned.clone() else { return };
        let Some(program) = learned.program.clone() else { return };
        let skill = learned.skill;
        let mut cast = Cast::new(program, Some(learned));
        cast.left_ms = Some(if num(&ms) > 0.0 { num(&ms) } else { f32::INFINITY });
        me.of(|a| {
            if let Some(old) = a.buffs.insert(skill, cast) {
                a.left_buffs.push(old);
            }
        });
    });
    engine.register_fn("lingers", |me: &mut Me, which: D| {
        let skill = me.skill(&which).map(|l| l.skill);
        me.of(|a| skill.is_some_and(|s| a.buffs.contains_key(&s)))
    });
    engine.register_get("lingering", |me: &mut Me| {
        let skill = me.own_skill();
        me.of(|a| skill.is_some_and(|s| a.buffs.contains_key(&s)))
    });
    engine.register_fn("stop_lingering", |me: &mut Me| {
        let Some(skill) = me.own_skill() else { return };
        me.of(|a| a.buffs.get_mut(&skill).into_iter().for_each(|c| c.left_ms = Some(0.0)));
    });
    // Numbers that stay with the fighter, for other skills to look up.
    engine.register_fn("remember", |me: &mut Me, key: &str, n: D| {
        me.of(|a| a.notes.insert(key.to_owned(), num(&n)));
    });
    engine
        .register_fn("recall", |me: &mut Me, key: &str| f64::from(me.of(|a| a.notes.get(key).copied().unwrap_or(0.0))));
    engine.register_fn("chance", |me: &mut Me, percent: D| me.room(|r| r.rng.percent(num(&percent))));
    engine.register_fn("random", |me: &mut Me, low: D, high: D| {
        f64::from(me.room(|r| r.rng.between(num(&low), num(&high))))
    });
    engine.register_fn("pick", |me: &mut Me, n: i64| i64::from(me.room(|r| r.rng.below(n.max(1) as u32))));
    engine.register_fn("lerp", |from: D, to: D, at: D, of: D| {
        let part = (num(&at) / num(&of).max(0.001)).clamp(0.0, 1.0);
        f64::from(num(&from) + (num(&to) - num(&from)) * part)
    });
}

fn showing(engine: &mut Engine) {
    // Another form, from `remake/form/`: its own attacks, or another body altogether, until it is left again.
    engine.register_fn("take_form", |me: &mut Me, name: &str| {
        let library = me.room(|r| r.library.clone());
        match library.map(|l| l.shape(name)) {
            Some(Ok(form)) => me.of(|a| a.take_form(form)),
            Some(Err(e)) => return eprintln!("form {name}: {e:#}"),
            None => return,
        }
        me.show(Show::Form { name: name.to_owned(), on: true });
    });
    engine.register_fn("leave_form", |me: &mut Me, name: &str| {
        if me.of(|a| a.leave_form(name)) {
            me.show(Show::Form { name: name.to_owned(), on: false });
        }
    });
    // With the fighter until it has played or the skill ends. The layer says before (1) or behind (-1) the body.
    engine.register_fn("effect", |me: &mut Me, file: &str, layer: i64| {
        me.attach(file, layer, [&D::ZERO, &D::ZERO], false, &D::ONE);
    });
    engine.register_fn("effect", |me: &mut Me, file: &str, layer: i64, x: D, y: D| {
        me.attach(file, layer, [&x, &y], false, &D::ONE);
    });
    engine.register_fn("effect", |me: &mut Me, file: &str, layer: i64, x: D, y: D, size: D| {
        me.attach(file, layer, [&x, &y], false, &size);
    });
    // Pictures of the weapon in hand in one frame of a motion, such as `etc 12`, one for each of its layers.
    engine.register_fn("weapon_pictures", |me: &mut Me, motion: &str, frame: i64| {
        me.of(|a| {
            let file = a.body.weapon_file.as_ref();
            // All weapons have a part behind the body and one before it.
            let layers = file.into_iter().flat_map(|f| (0..2).map(move |n| (n, f)));
            layers.map(|(n, f)| D::from(format!("worn/{}/{n}/{motion}/{frame}/{f}", a.body.index))).collect::<Array>()
        })
    });
    // Goes on until `drop`, again and again.
    engine.register_fn("wear", |me: &mut Me, file: &str, layer: i64| {
        me.attach(file, layer, [&D::ZERO, &D::ZERO], true, &D::ONE);
    });
    engine.register_fn("wear", |me: &mut Me, file: &str, layer: i64, x: D, y: D| {
        me.attach(file, layer, [&x, &y], true, &D::ONE);
    });
    engine.register_fn("wear", |me: &mut Me, file: &str, layer: i64, x: D, y: D, size: D| {
        me.attach(file, layer, [&x, &y], true, &size);
    });
    // Goes on for so long after the last time this was said.
    engine.register_fn("glow", |me: &mut Me, file: &str, layer: i64, ms: D| {
        let (picture, ms) = (me.picture(file), num(&ms));
        let known = me.of(|a| {
            let old = a.glows.iter_mut().find(|(f, _)| *f == picture);
            let known = old.map(|(_, left)| *left = ms).is_some();
            if !known {
                a.glows.push((picture.clone(), ms));
            }
            known
        });
        if !known {
            me.attach(file, layer, [&D::ZERO, &D::ZERO], true, &D::ONE);
        }
    });
    // An object's own motions upon it.
    engine.register_fn("effect", |me: &mut Me, n: i64, layer: i64| {
        me.attach(&me.own_picture(n), layer, [&D::ZERO, &D::ZERO], false, &D::ONE);
    });
    engine.register_fn("effect", |me: &mut Me, n: i64, layer: i64, x: D, y: D| {
        me.attach(&me.own_picture(n), layer, [&x, &y], false, &D::ONE);
    });
    engine.register_fn("wear", |me: &mut Me, n: i64, layer: i64| {
        me.attach(&me.own_picture(n), layer, [&D::ZERO, &D::ZERO], true, &D::ONE);
    });
    engine.register_fn("wear", |me: &mut Me, n: i64, layer: i64, x: D, y: D| {
        me.attach(&me.own_picture(n), layer, [&x, &y], true, &D::ONE);
    });
    engine.register_fn("drop", |me: &mut Me, n: i64| me.show(Show::Detach(me.picture(&me.own_picture(n)))));
    engine.register_fn("drop", |me: &mut Me, file: &str| me.show(Show::Detach(me.picture(file))));
    // Plays once where it is put.
    engine.register_fn("scene", |me: &mut Me, file: &str, x: D, y: D, z: D| {
        let (pos, left) = me.spot(&x, &y, &z);
        me.show(Show::Animation { file: me.picture(file), pos, left });
    });
    engine.register_fn("burst", |me: &mut Me, file: &str, x: D, y: D, z: D| {
        let (pos, left) = me.spot(&x, &y, &z);
        me.show(Show::Particle { file: file.to_lowercase(), pos, left });
    });
    // A picture flies from [x, y, z] in the room to this one: #{ head, tail, from, up, ms, bow }.
    engine.register_fn("dart", |me: &mut Me, given: Map| {
        let word = |key: &str| given.get(key).and_then(|d| d.clone().into_string().ok());
        let number = |key: &str| given.get(key).map(num);
        let from = given.get("from").and_then(|d| d.clone().into_array().ok()).unwrap_or_default();
        let at = |i: usize| from.get(i).map_or(0.0, num);
        me.show(Show::Dart {
            file: word("head").map(|f| me.picture(&f)).unwrap_or_default(),
            tail: word("tail").map(|f| me.picture(&f)).unwrap_or_default(),
            from: [at(0), at(1), at(2)],
            up: number("up").unwrap_or(50.0),
            ms: number("ms").unwrap_or(500.0),
            bow: number("bow").unwrap_or(0.0),
        });
    });
    // A picture goes round this one until it is dropped: from this part of the circle, how far away, how high, how fast.
    engine.register_fn("orbit", |me: &mut Me, file: &str, part: D, radius: D, up: D, ms: D| {
        let [part, radius, up, ms] = [part, radius, up, ms].map(|d| num(&d));
        me.show(Show::Orbit { file: me.picture(file), part, radius, up, ms });
    });
    engine.register_fn("darken", |me: &mut Me, percent: D| me.show(Show::Dark(num(&percent))));
    engine.register_fn("trail", |me: &mut Me, file: &str, gap: D| {
        me.show(Show::Trail { file: me.picture(file), gap: num(&gap) });
    });
    // Goes along, throwing out specks until it is told to stop or is gone.
    engine.register_fn("pour", |me: &mut Me, file: &str, x: D, y: D, z: D| {
        me.show(Show::Pour { file: me.particles(file), at: [num(&x), num(&y), num(&z)], on: true });
    });
    engine.register_fn("stem", |me: &mut Me, file: &str| {
        me.show(Show::Pour { file: me.particles(file), at: [0.0; 3], on: false });
    });
    engine.register_fn("sound", |me: &mut Me, tag: &str| me.show(Show::Sound(tag.to_owned())));
    engine.register_fn("weapon_sound", |me: &mut Me, n: i64| me.show(Show::Swing(n as u8)));
    engine.register_fn("shake", |me: &mut Me, power: D, ms: D| {
        me.show(Show::Shake { power: num(&power), ms: num(&ms) });
    });
    // Fade in, hold and fade out in ms, strength in percent, red, green, blue.
    engine.register_fn("flash", |me: &mut Me, list: Array| {
        me.show(Show::Flash(std::array::from_fn(|i| list.get(i).map_or(0.0, num))));
    });
    // How large it and its blows are, in percent.
    engine.register_fn("size", |me: &mut Me, percent: D| me.of(|a| a.scale = num(&percent) * 0.01));
    engine.register_fn("tint", |me: &mut Me, colour: Array, change: D, life: D| {
        let colour = std::array::from_fn(|i| colour.get(i).map_or(255.0, num));
        me.show(Show::Tint { colour, size: None, change_ms: num(&change), life_ms: num(&life) });
    });
    engine.register_fn("outline", |me: &mut Me, colour: Array| {
        me.show(Show::Outline(Some(std::array::from_fn(|i| colour.get(i).map_or(255.0, num)))));
    });
    engine.register_fn("no_outline", |me: &mut Me| me.show(Show::Outline(None)));
    engine.register_fn("casting", |me: &mut Me, ms: D| {
        me.cast(|c| c.casting_ms = num(&ms));
        me.show(Show::Casting(num(&ms)));
    });
    engine.register_fn("say", |me: &mut Me, line: &str| me.show(Show::Say(line.to_owned())));
}

impl Room {
    /// A room without anything, to stand in while a script has the real one.
    pub(crate) fn nowhere() -> Self {
        Self::new(crate::Ground::open(0.0, 0.0), 0)
    }

    /// Move someone at once, as far towards there as one can stand.
    fn shift(&mut self, id: Id, to: [f32; 2]) -> bool {
        let Some(a) = self.actors.get_mut(&id) else { return false };
        let from = [a.pos[0], a.pos[1]];
        let flying = a.airborne();
        for step in (0..=20).rev() {
            let part = step as f32 / 20.0;
            let at = [0, 1].map(|i| from[i] + (to[i] - from[i]) * part);
            if self.ground.fits(at, a.reach, flying) {
                (a.pos[0], a.pos[1]) = (at[0], at[1]);
                return step == 20;
            }
        }
        false
    }

    /// Keep those whom programs hold where they are held.
    pub(crate) fn keep_holds(&mut self) {
        let mut all = Vec::new();
        for a in self.actors.values() {
            let holds = a.cast.iter().chain(a.buffs.values()).flat_map(|c| &c.holds);
            all.extend(holds.map(|(foe, at)| (a.id, a.run.serial, *foe, *at)));
        }
        for (by, serial, foe, [x, y, z]) in all {
            let Some(foe) = self.actors.get_mut(&foe).filter(|f| f.alive()) else { continue };
            let at = [Some(x), Some(y), Some(z)];
            let (base, along) = (Origin::Me, Origin::Me);
            let place = Place { from: at, to: at, base, along, easing: false, moves_me: false };
            foe.held = Some(Held { by, serial, place, ms: 0.0, term_ms: 1.0 });
            foe.vel = [0.0; 3];
        }
    }
}
