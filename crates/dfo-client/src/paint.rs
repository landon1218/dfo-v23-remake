//! Collects everything to draw this frame, then draws it back to front.

use crate::assets::{Assets, Ink, Picture, frame_picture};
use dfo_data::{Ani, AniFrame};
use godot::{
    classes::{CanvasItemMaterial, ImageTexture, Node2D, canvas_item_material::BlendMode},
    prelude::*,
};

/// What is in front of what. Within a band, things further down are in front.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Band {
    Distant,
    Middle,
    Ground,
    Floor,
    Shadow,
    Back,
    /// Fighters and whatever they can walk around.
    Stand,
    Near,
    Over,
    /// The whole screen: flashes.
    Veil,
}

struct Op {
    band: Band,
    depth: f32,
    /// Without one it is a plain rectangle.
    texture: Option<Gd<ImageTexture>>,
    place: Transform2D,
    size: Vector2,
    color: Color,
}

#[derive(Default)]
pub struct Painter(Vec<Op>);

/// Where and how to draw an animation frame.
#[derive(Clone, Copy)]
pub struct Spot {
    pub band: Band,
    pub depth: f32,
    /// Screen position of the animation's origin.
    pub at: Vector2,
    pub left: bool,
    pub tint: Color,
    pub scale: Vector2,
    /// In radians, clockwise as it is seen before mirroring.
    pub turn: f32,
    /// Instead of what each picture asks for.
    pub ink: Option<Ink>,
}

impl Spot {
    pub fn new(band: Band, depth: f32, at: Vector2) -> Self {
        Self { band, depth, at, left: false, tint: Color::WHITE, scale: Vector2::ONE, turn: 0.0, ink: None }
    }

    fn place(&self) -> Transform2D {
        let mirror = Vector2::new(if self.left { -1.0 } else { 1.0 }, 1.0);
        Transform2D::from_angle_scale_skew_origin(0.0, mirror, 0.0, self.at)
            * Transform2D::from_angle_scale_skew_origin(self.turn, self.scale, 0.0, Vector2::ZERO)
    }
}

/// The material every node that uses a painter needs; see [`Picture`].
pub fn material() -> Gd<CanvasItemMaterial> {
    let mut material = CanvasItemMaterial::new_gd();
    material.set_blend_mode(BlendMode::PREMULT_ALPHA);
    material
}

fn premultiplied(c: Color) -> Color {
    Color::from_rgba(c.r * c.a, c.g * c.a, c.b * c.a, c.a)
}

impl Painter {
    /// A picture as it is, its corner at its own offset from `at`.
    pub fn picture(&mut self, picture: &Picture, spot: Spot) {
        self.picture_at(picture, picture.offset, spot);
    }

    /// A picture with its corner somewhere else.
    pub fn picture_at(&mut self, picture: &Picture, corner: Vector2, spot: Spot) {
        self.push(picture, spot, Transform2D::from_angle_origin(0.0, corner + picture.size / 2.0));
    }

    fn push(&mut self, picture: &Picture, spot: Spot, own: Transform2D) {
        let place = spot.place() * own;
        self.0.push(Op {
            band: spot.band,
            depth: spot.depth,
            texture: Some(picture.texture.clone()),
            place,
            size: picture.size,
            color: premultiplied(spot.tint),
        });
    }

    /// A plain rectangle, its corner at `spot.at`.
    pub fn fill(&mut self, size: Vector2, spot: Spot) {
        let place = spot.place() * Transform2D::from_angle_origin(0.0, size / 2.0);
        let color = premultiplied(spot.tint);
        self.0.push(Op { band: spot.band, depth: spot.depth, texture: None, place, size, color });
    }

    fn frame(&mut self, picture: &Picture, f: &AniFrame, spot: Spot) {
        // It grows from the animation's origin, its place included, and is mirrored about it below zero: only so do
        // the feet of the monsters drawn at 1.1 to 2 times their size touch the ground (`re/image_rate.py`). It is
        // turned about the origin as well, by radians and against the clock: only so do pictures lie where their
        // damage boxes are (`re/image_rotate.py`). That it is turned first and then scaled shows in beams, whose
        // pieces fit together no other way.
        let scale = Transform2D::from_angle_scale_skew_origin(0.0, Vector2::new(f.scale[0], f.scale[1]), 0.0, Vector2::ZERO);
        let turned = scale * Transform2D::from_angle_origin(-f.rotate, Vector2::ZERO);
        let centre = Vector2::new(f.pos[0], f.pos[1]) + picture.offset + picture.size / 2.0;
        let flip = Vector2::new(if f.flip_x { -1.0 } else { 1.0 }, if f.flip_y { -1.0 } else { 1.0 });
        let [r, g, b, a] = f.rgba.map(|c| f32::from(c) / 255.0);
        let tint = spot.tint * Color::from_rgba(r, g, b, a);
        let own = turned * Transform2D::from_angle_scale_skew_origin(0.0, flip, 0.0, centre);
        self.push(picture, Spot { tint, ..spot }, own);
    }

    /// Frame `index` of an animation. `numbers` fill the holes in its picture names.
    pub fn ani(&mut self, assets: &Assets, ani: &Ani, index: usize, numbers: &[u32], spot: Spot) {
        if let (Some(f), Some(picture)) = (ani.frames.get(index), frame_picture(assets, ani, index, numbers, spot.ink)) {
            self.frame(&picture, f, spot);
        }
    }

    /// The same frame as a flat shadow on the ground at `spot.at`.
    pub fn shadow(&mut self, assets: &Assets, ani: &Ani, index: usize, numbers: &[u32], spot: Spot) {
        let before = self.0.len();
        self.ani(assets, ani, index, numbers, Spot { tint: Color::from_rgba(0.0, 0.0, 0.0, 0.45), ..spot });
        let flat = Transform2D::from_angle_scale_skew_origin(0.0, Vector2::new(1.0, 0.25), 0.0, spot.at)
            * Transform2D::from_angle_origin(0.0, -spot.at);
        for op in &mut self.0[before..] {
            op.place = flat * op.place;
        }
    }

    /// A moving animation `ms` after its start, or nothing once it has ended.
    pub fn play(&mut self, assets: &Assets, ani: &Ani, ms: f32, looped: bool, numbers: &[u32], spot: Spot) -> bool {
        let Some((index, part)) = frame_at(ani, ms, looped) else { return false };
        self.blend(assets, ani, index, part, numbers, spot);
        true
    }

    /// The same, but once it has ended its last frame stays.
    pub fn play_on(&mut self, assets: &Assets, ani: &Ani, ms: f32, numbers: &[u32], spot: Spot) {
        if !self.play(assets, ani, ms, ani.looped, numbers, spot) {
            self.ani(assets, ani, ani.frames.len().saturating_sub(1), numbers, spot);
        }
    }

    /// Frame `index`, `part` of the way to the next one if the animation blends them.
    pub fn blend(&mut self, assets: &Assets, ani: &Ani, index: usize, part: f32, numbers: &[u32], spot: Spot) {
        let found = (ani.frames.get(index), frame_picture(assets, ani, index, numbers, spot.ink));
        let (Some(f), Some(picture)) = found else { return };
        match ani.frames.get(index + 1).filter(|_| f.interpolate) {
            None => self.frame(&picture, f, spot),
            Some(next) => {
                let mix = |a: f32, b: f32| a + (b - a) * part;
                let blend = AniFrame {
                    pos: [0, 1].map(|i| mix(f.pos[i], next.pos[i])),
                    scale: [0, 1].map(|i| mix(f.scale[i], next.scale[i])),
                    rotate: mix(f.rotate, next.rotate),
                    rgba: [0, 1, 2, 3].map(|i| mix(f.rgba[i].into(), next.rgba[i].into()) as u8),
                    ..f.clone()
                };
                self.frame(&picture, &blend, spot);
            }
        }
    }

    /// Draw everything onto `node`, which must be inside its `draw`.
    pub fn finish(&mut self, node: &mut Gd<Node2D>) {
        self.0.sort_by(|a, b| a.band.cmp(&b.band).then(a.depth.total_cmp(&b.depth)));
        for op in self.0.drain(..) {
            node.draw_set_transform_matrix(op.place);
            let rect = Rect2::new(-op.size / 2.0, op.size);
            match &op.texture {
                Some(texture) => node.draw_texture_rect_ex(texture, rect, false).modulate(op.color).done(),
                None => node.draw_rect(rect, op.color),
            }
        }
        node.draw_set_transform_matrix(Transform2D::IDENTITY);
    }
}

/// Which frame shows `ms` after the start, and how far through it that is.
pub fn frame_at(ani: &Ani, ms: f32, looped: bool) -> Option<(usize, f32)> {
    let total = ani.duration() as f32;
    if total <= 0.0 {
        return (!ani.frames.is_empty()).then_some((0, 0.0));
    }
    let mut left = if looped { ms.rem_euclid(total) } else { ms };
    for (i, f) in ani.frames.iter().enumerate() {
        if left < f.delay as f32 {
            return Some((i, left / f.delay as f32));
        }
        left -= f.delay as f32;
    }
    None
}
