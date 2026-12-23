//! Draws every visible sprite of the headless game onto pixels, back to front, the way the
//! renderer does: position, turn, size, flips, tiling, tint and transparency.

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use bevy::sprite::Anchor;

use lynxwolf::camera::MainCamera;
use lynxwolf::config::{VIEW_HEIGHT, VIEW_WIDTH};

use super::VIEW;

/// RGB pixels, row by row from the top.
pub struct Canvas {
    pub size: UVec2,
    pub rgb: Vec<u8>,
}

impl Canvas {
    pub fn new(size: UVec2) -> Self {
        Self {
            size,
            rgb: vec![0; (size.x * size.y * 3) as usize],
        }
    }

    pub fn set(&mut self, at: UVec2, rgb: [u8; 3]) {
        if at.x < self.size.x && at.y < self.size.y {
            let i = ((at.y * self.size.x + at.x) * 3) as usize;
            self.rgb[i..i + 3].copy_from_slice(&rgb);
        }
    }

    pub fn fill(&mut self, at: UVec2, size: UVec2) {
        for y in at.y..at.y + size.y {
            for x in at.x..at.x + size.x {
                self.set(UVec2::new(x, y), [18, 18, 23]);
            }
        }
    }

    pub fn paste(&mut self, other: &Canvas, at: IVec2) {
        for y in 0..other.size.y {
            for x in 0..other.size.x {
                let to = at + IVec2::new(x as i32, y as i32);
                if to.min_element() >= 0 {
                    let i = ((y * other.size.x + x) * 3) as usize;
                    let [r, g, b] = [other.rgb[i], other.rgb[i + 1], other.rgb[i + 2]];
                    self.set(to.as_uvec2(), [r, g, b]);
                }
            }
        }
    }
}

/// One screen and where the camera was.
pub struct Shot {
    pub canvas: Canvas,
    pub center: Vec2,
}

/// The screen as it is now. Without `hud`, whatever is fixed to the camera is left out.
pub fn draw(app: &mut App, hud: bool) -> Shot {
    let world = app.world_mut();
    let (camera, at) = world
        .query_filtered::<(Entity, &GlobalTransform), With<MainCamera>>()
        .single(world)
        .map(|(e, t)| (e, t.translation().truncate()))
        .expect("one game camera");
    let mut sprites = world.query::<(
        Entity,
        &Sprite,
        &Anchor,
        &GlobalTransform,
        Option<&RenderLayers>,
    )>();
    let mut tree = world.query::<(Option<&ChildOf>, &Visibility)>();
    let mut shown: Vec<(Entity, f32)> = sprites
        .iter(world)
        .filter(|(.., layers)| layers.is_none_or(|l| l.intersects(&RenderLayers::default())))
        .filter(|(e, ..)| visible(&mut tree, world, *e, (!hud).then_some(camera)))
        .map(|(e, _, _, t, _)| (e, t.translation().z))
        .collect();
    shown.sort_by(|a, b| a.1.total_cmp(&b.1));

    let images = world.resource::<Assets<Image>>();
    let mut linear = vec![Vec3::ZERO; (VIEW.x * VIEW.y) as usize];
    for (entity, _) in shown {
        if let Ok((_, sprite, anchor, place, _)) = sprites.get(world, entity) {
            stamp(&mut linear, at, sprite, anchor.0, place, images);
        }
    }
    let rgb = linear
        .iter()
        .flat_map(|c| {
            let [r, g, b, _] = LinearRgba::rgb(c.x, c.y, c.z).to_u8_array_srgb();
            [r, g, b]
        })
        .collect();
    Shot {
        canvas: Canvas { size: VIEW, rgb },
        center: at,
    }
}

trait Srgb {
    fn to_u8_array_srgb(self) -> [u8; 4];
}

impl Srgb for LinearRgba {
    fn to_u8_array_srgb(self) -> [u8; 4] {
        Srgba::from(self).to_u8_array()
    }
}

/// Shown, with every parent shown, and not under `without`.
fn visible(
    tree: &mut QueryState<(Option<&ChildOf>, &Visibility)>,
    world: &World,
    entity: Entity,
    without: Option<Entity>,
) -> bool {
    let mut at = entity;
    loop {
        if Some(at) == without {
            return false;
        }
        match tree.get(world, at) {
            Ok((_, Visibility::Hidden)) => return false,
            // Shown whatever its parents say.
            Ok((_, Visibility::Visible)) if without.is_none() => return true,
            Ok((Some(parent), _)) => at = parent.parent(),
            _ => return true,
        }
    }
}

/// Blends one sprite over the pixels.
fn stamp(
    out: &mut [Vec3],
    camera: Vec2,
    sprite: &Sprite,
    anchor: Vec2,
    place: &GlobalTransform,
    images: &Assets<Image>,
) {
    // A plain colored box has the default image, which is not in the assets here.
    let image = images.get(&sprite.image);
    let whole = image.map_or(Vec2::ONE, |i| i.size_f32());
    let rect = sprite.rect.unwrap_or(Rect::from_corners(Vec2::ZERO, whole));
    let size = sprite.custom_size.unwrap_or(rect.size());
    let tint = sprite.color.to_linear();
    let model = place.affine();
    if size.min_element() <= 0.0 || tint.alpha <= 0.0 || model.matrix3.determinant() == 0.0 {
        return;
    }
    let back = model.inverse();
    let middle = -anchor * size;
    let corners = [(-0.5, -0.5), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5)].map(|(x, y)| {
        let at = model.transform_point3((middle + Vec2::new(x, y) * size).extend(0.0));
        Vec2::new(
            at.x - camera.x + VIEW_WIDTH / 2.0,
            VIEW_HEIGHT / 2.0 - (at.y - camera.y),
        )
    });
    let limit = VIEW.as_vec2();
    let lo = corners.into_iter().reduce(Vec2::min).unwrap_or_default();
    let hi = corners.into_iter().reduce(Vec2::max).unwrap_or_default();
    let lo = lo.floor().clamp(Vec2::ZERO, limit).as_uvec2();
    let hi = hi.ceil().clamp(Vec2::ZERO, limit).as_uvec2();
    for y in lo.y..hi.y {
        for x in lo.x..hi.x {
            let world = Vec2::new(
                x as f32 + 0.5 - VIEW_WIDTH / 2.0 + camera.x,
                VIEW_HEIGHT / 2.0 - (y as f32 + 0.5) + camera.y,
            );
            let local = back.transform_point3(world.extend(0.0)).truncate() - middle;
            // From the sprite's top left corner, in its own px.
            let mut at = Vec2::new(local.x, -local.y) + size / 2.0;
            if at.min_element() < 0.0 || at.x >= size.x || at.y >= size.y {
                continue;
            }
            if sprite.flip_x {
                at.x = size.x - at.x;
            }
            if sprite.flip_y {
                at.y = size.y - at.y;
            }
            let texel = match sprite.image_mode {
                SpriteImageMode::Tiled {
                    tile_x,
                    tile_y,
                    stretch_value,
                } => {
                    let tile = rect.size() * stretch_value;
                    let along = |on: bool, at: f32, tile: f32, size: f32| {
                        if on {
                            at.rem_euclid(tile) / tile
                        } else {
                            at / size
                        }
                    };
                    Vec2::new(
                        along(tile_x, at.x, tile.x, size.x),
                        along(tile_y, at.y, tile.y, size.y),
                    )
                }
                _ => at / size,
            } * rect.size()
                + rect.min;
            let color = image
                .and_then(|i| i.get_color_at(texel.x as u32, texel.y as u32).ok())
                .map_or(LinearRgba::WHITE, |c| c.to_linear());
            let alpha = color.alpha * tint.alpha;
            if alpha > 0.0 {
                let new = color.to_vec3() * tint.to_vec3();
                let pixel = &mut out[(y * VIEW.x + x) as usize];
                *pixel = pixel.lerp(new, alpha.min(1.0));
            }
        }
    }
}
