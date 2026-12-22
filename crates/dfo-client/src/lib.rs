//! The client's engine room, as a Godot extension.

mod assets;
mod effects;
mod game;
mod paint;
mod pet;
mod puppet;
mod stage;

use godot::prelude::*;

struct DfoExtension;

#[gdextension]
unsafe impl ExtensionLibrary for DfoExtension {}
