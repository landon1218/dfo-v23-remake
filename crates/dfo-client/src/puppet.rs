//! A dressed character outside the world, for menus.

use crate::{
    assets::{Assets, Costume},
    game::DfoGame,
    paint::{Band, Painter, Spot, frame_at, material},
};
use dfo_data::Creature;
use dfo_protocol::Look;
use dfo_sim::Motion;
use godot::{
    classes::{INode2D, Node2D, canvas_item::TextureFilter},
    prelude::*,
};
use std::rc::Rc;

#[derive(GodotClass)]
#[class(base = Node2D)]
pub struct DfoPuppet {
    base: Base<Node2D>,
    assets: Option<Rc<Assets>>,
    costume: Option<Rc<Costume>>,
    /// Shown instead of a character.
    creature: Option<Rc<Creature>>,
    clock: f64,
    #[var]
    left: bool,
}

#[godot_api]
impl INode2D for DfoPuppet {
    fn init(base: Base<Node2D>) -> Self {
        Self { base, assets: None, costume: None, creature: None, clock: 0.0, left: false }
    }

    fn ready(&mut self) {
        self.base_mut().set_material(&material());
        self.base_mut().set_texture_filter(TextureFilter::NEAREST);
    }

    fn process(&mut self, delta: f64) {
        self.clock += delta * 1000.0;
        self.base_mut().queue_redraw();
    }

    fn draw(&mut self) {
        let Some(assets) = self.assets.clone() else { return };
        let mut painter = Painter::default();
        if let Some(creature) = self.creature.clone() {
            if let Some(ani) = assets.ani(&creature.stay) {
                let at = Vector2::new(creature.shift[0], creature.shift[1]);
                let spot = Spot { left: self.left, ..Spot::new(Band::Stand, 0.0, at) };
                painter.play(&assets, &ani, self.clock as f32, true, &[], spot);
            }
            return painter.finish(&mut self.base_mut());
        }
        let Some(costume) = self.costume.clone() else { return };
        let frame = costume.body(&assets, Motion::Waiting).and_then(|a| frame_at(&a, self.clock as f32, true));
        for (i, p) in costume.parts(&assets, Motion::Waiting).iter().enumerate() {
            let spot = Spot { left: self.left, ..Spot::new(Band::Stand, i as f32, Vector2::ZERO) };
            painter.ani(&assets, &p.ani, frame.map_or(0, |(f, _)| f), p.numbers, spot);
        }
        painter.finish(&mut self.base_mut());
    }
}

#[godot_api]
impl DfoPuppet {
    #[func]
    fn dress(&mut self, game: Gd<DfoGame>, job: i32, grow_type: u8, worn: PackedInt32Array) {
        self.assets = game.bind().assets();
        let look = Look::Player { job, grow_type, worn: worn.to_vec(), shine: 0 };
        self.costume = self.assets.as_ref().and_then(|a| a.costume(&look));
        self.creature = None;
    }

    /// Show the creature an item brings, or nothing if it brings none.
    #[func]
    fn show_creature(&mut self, game: Gd<DfoGame>, item: i32) {
        self.assets = game.bind().assets();
        self.creature = self.assets.as_ref().filter(|_| item > 0).and_then(|a| a.creature(item));
        self.costume = None;
    }
}
