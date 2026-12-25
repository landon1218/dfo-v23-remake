//! The game itself, without graphics or networking. The server runs it to decide
//! what happens; the client can run the same code to predict its own fighter.

pub mod actor;
pub mod ai;
pub mod body;
pub mod code;
pub mod commands;
pub mod doors;
pub mod fighters;
mod gear;
pub mod guns;
pub mod items;
pub mod room;
pub mod rules;
pub mod score;
mod script;
pub mod status;
mod words;

pub use actor::{Act, ActStep, Actor, Control, Id, Press, State, Swing, TYPED};
pub use body::{
    Body, Choice, Clip, Habits, Library, Motion, Scripts, Shape, Sort, extra_scripts, monster_scripts, motion_files,
    motion_named, object_scripts,
};
pub use code::{Cast, Learned, Pace, Program, Programs, Skills};
pub use commands::{Strokes, Trigger};
pub use doors::{DOOR_REACH, doorsteps};
pub use fighters::Role;
pub use guns::{GunKit, GunStep};
pub use items::THROWING;
pub use room::{Event, Glow, Ground, Performance, Room, Show, Slant, Spark, TICK, TICKS_PER_SECOND};
pub use rules::{Boost, GRAVITY, Rng, Stats};
pub use score::{Feats, Rank, Tally, Who};
pub use script::{CHARACTERS, Flight, MONSTERS, NEUTRAL, scatter, vary};
pub use status::Status;
