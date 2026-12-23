//! What is on the screen: the shown sprites that touch the view, how much of it each
//! covers, and which looks are new this frame.

use std::collections::HashSet;

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use bevy::sprite::Anchor;

use lynxwolf::camera::MainCamera;
use lynxwolf::config::{VIEW_HEIGHT, VIEW_WIDTH};

/// One sprite on the screen.
pub struct Shown {
    /// The share of the view its box covers.
    pub screens: f64,
    /// Width and height of the box before clipping.
    pub size: Vec2,
    pub z: f32,
    /// The tint's alpha: 0 is drawn and not seen.
    pub alpha: f32,
    pub image: AssetId<Image>,
}

fn visible(world: &World, mut at: Entity) -> bool {
    loop {
        match world.get::<Visibility>(at) {
            Some(Visibility::Hidden) => return false,
            Some(Visibility::Visible) => return true,
            _ => match world.get::<ChildOf>(at) {
                Some(parent) => at = parent.parent(),
                None => return true,
            },
        }
    }
}

type Parts<'a> = (
    Entity,
    &'a Sprite,
    &'a Anchor,
    &'a GlobalTransform,
    Option<&'a RenderLayers>,
);

/// The sprites of the game camera's layer that are shown and touch the view.
pub fn screen(app: &mut App) -> Vec<Shown> {
    let world = app.world_mut();
    let Ok(camera) = world
        .query_filtered::<&GlobalTransform, With<MainCamera>>()
        .single(world)
        .map(|t| t.translation().truncate())
    else {
        return Vec::new();
    };
    let half = Vec2::new(VIEW_WIDTH, VIEW_HEIGHT) / 2.0;
    let view = Rect::from_corners(camera - half, camera + half);
    let mut query = world.query::<Parts>();
    let images = world.resource::<Assets<Image>>();
    query
        .iter(world)
        .filter(|(.., layers)| layers.is_none_or(|l| l.intersects(&RenderLayers::default())))
        .filter(|(e, ..)| visible(world, *e))
        .filter_map(|(_, sprite, anchor, place, _)| {
            let image = images.get(&sprite.image);
            let whole = image.map_or(Vec2::ONE, |i| i.size_f32());
            let size = sprite
                .custom_size
                .unwrap_or(sprite.rect.map_or(whole, |r| r.size()));
            if size.min_element() <= 0.0 {
                return None;
            }
            let middle = place.translation().truncate() - anchor.0 * size;
            // A turned sprite covers as much as a straight one; near enough for a box.
            let own = Rect::from_center_size(middle, size);
            let on = own.intersect(view);
            if on.is_empty() {
                return None;
            }
            Some(Shown {
                screens: f64::from(on.width() * on.height() / (VIEW_WIDTH * VIEW_HEIGHT)),
                size,
                z: place.translation().z,
                alpha: sprite.color.alpha(),
                image: sprite.image.id(),
            })
        })
        .collect()
}

/// Everything of a sprite that its material is made from.
type Look = (AssetId<Image>, [u32; 4], [bool; 2], [u32; 2], [u32; 2]);

/// The looks of the frame before.
#[derive(Default)]
pub struct Seen(HashSet<Look>);

impl Seen {
    /// How many looks no sprite had last time.
    pub fn new_looks(&mut self, app: &mut App) -> usize {
        let world = app.world_mut();
        let now: HashSet<Look> = world
            .query::<(&Sprite, &Anchor)>()
            .iter(world)
            .map(|(s, a)| {
                (
                    s.image.id(),
                    s.color.to_linear().to_f32_array().map(f32::to_bits),
                    [s.flip_x, s.flip_y],
                    s.custom_size
                        .map_or([u32::MAX; 2], |v| v.to_array().map(f32::to_bits)),
                    a.0.to_array().map(f32::to_bits),
                )
            })
            .collect();
        let new = now.difference(&self.0).count();
        self.0 = now;
        new
    }
}

/// The share of an image's pixels that are fully transparent.
fn clear(images: &Assets<Image>, id: AssetId<Image>) -> f64 {
    let data = images.get(id).and_then(|i| i.data.as_ref());
    data.map_or(0.0, |d| {
        d.chunks(4).filter(|p| p[3] == 0).count() as f64 / (d.len() / 4).max(1) as f64
    })
}

/// The sprites that cover the most of the start of a stage.
pub fn list(app: &mut App) {
    crate::common::tick(app, 60);
    let mut shown = screen(app);
    shown.sort_by(|a, b| b.screens.total_cmp(&a.screens));
    let images = app.world().resource::<Assets<Image>>();
    println!("screens  alpha  empty      z  size");
    for s in shown.iter().take(20) {
        println!(
            "{:7.2} {:6.2} {:5.0}% {:6.1}  {}x{}",
            s.screens,
            s.alpha,
            clear(images, s.image) * 100.0,
            s.z,
            s.size.x,
            s.size.y
        );
    }
}
