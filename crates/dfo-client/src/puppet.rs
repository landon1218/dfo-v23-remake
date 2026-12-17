//! A dressed character outside the world, for menus.

use crate::{
    assets::{Assets, Costume},
    game::DfoGame,
    paint::{Band, Painter, Spot, frame_at, material},
};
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
    clock: f64,
    #[var]
    left: bool,
}

#[godot_api]
impl INode2D for DfoPuppet {
    fn init(base: Base<Node2D>) -> Self {
        Self { base, assets: None, costume: None, clock: 0.0, left: false }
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
        let (Some(assets), Some(costume)) = (self.assets.clone(), self.costume.clone()) else { return };
        let mut painter = Painter::default();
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
    fn dress(&mut self, game: Gd<DfoGame>, job: i32, worn: PackedInt32Array) {
        self.assets = game.bind().assets();
        let look = Look::Player { job, worn: worn.to_vec() };
        self.costume = self.assets.as_ref().and_then(|a| a.costume(&look));
    }
}
