//! The foggy night forest behind the level: places the sky, the moon and the parallax rows
//! from [`super::forest`] in the stage's mood colors ([`super::mood`]) and scrolls them
//! against the camera.

use std::collections::HashMap;

use bevy::prelude::*;
use bevy::sprite::{Anchor, SpriteImageMode};

use super::forest::{LAYERS, layer_pixels, sky_pixels};
use super::mood::{mood_colors, moon_pixels};
use super::mood_extras::{STARS_SIZE, extras, star_pixels};
use super::rgba_image;
use crate::camera::{CameraFollow, MainCamera};
use crate::config::VIEW_WIDTH;
use crate::level::data::Mood;
use crate::level::{ActiveStage, LevelBounds, Sky, StageEntity};

/// Scrolls a backdrop row against the camera.
#[derive(Component, Debug)]
struct Parallax {
    follow: f32,
    drift: f32,
    tile_w: f32,
    /// Distance right of the level's center (the moon), in px.
    offset: f32,
}

/// The row images of each mood seen so far: a stage's rows are drawn the first time it
/// is played, not all ten moods at startup.
#[derive(Resource, Default)]
struct BackdropImages {
    layers: HashMap<Mood, Vec<Handle<Image>>>,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<BackdropImages>()
        .add_systems(Update, dress_sky)
        .add_systems(
            PostUpdate,
            scroll_layers
                .after(CameraFollow)
                .before(TransformSystems::Propagate),
        );
}

fn dress_sky(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut store: ResMut<BackdropImages>,
    bounds: Res<LevelBounds>,
    stage: Option<Res<ActiveStage>>,
    mut skies: Query<&mut Sprite, Added<Sky>>,
) {
    let mood = stage.map_or(Mood::Night, |s| s.mood);
    let colors = mood_colors(mood);
    let extra = extras(mood);
    for mut sprite in &mut skies {
        let size = bounds.max - bounds.min;
        let rows = size.y.round() as u32;
        let sky = sky_pixels(rows, colors.sky_top, colors.sky_horizon);
        sprite.image = images.add(rgba_image(2, rows, sky));
        sprite.color = Color::WHITE;
        sprite.custom_size = Some(Vec2::new(size.x, rows as f32));
        sprite.image_mode = SpriteImageMode::Tiled {
            tile_x: true,
            tile_y: false,
            stretch_value: 1.0,
        };
        let level_w = size.x;
        if let Some(moon) = colors.moon {
            let diameter = moon.radius * 2;
            commands.spawn((
                Name::new("Moon"),
                StageEntity,
                // Almost as far as the sky: it barely moves while the wolf runs.
                Parallax {
                    follow: 0.92,
                    drift: 0.0,
                    tile_w: 1.0,
                    offset: moon.offset,
                },
                Sprite::from_image(images.add(rgba_image(diameter, diameter, moon_pixels(&moon)))),
                // Between the sky and the far pines, so a low moon rises behind them.
                Transform::from_xyz(0.0, bounds.min.y + moon.height, -9.5),
            ));
        }
        if extra.stars {
            let follow = 0.95;
            let width = VIEW_WIDTH + (1.0 - follow) * (level_w - VIEW_WIDTH).max(0.0);
            commands.spawn((
                Name::new("Stars"),
                StageEntity,
                Parallax {
                    follow,
                    drift: 0.0,
                    tile_w: STARS_SIZE.x as f32,
                    offset: 0.0,
                },
                Sprite {
                    image: images.add(rgba_image(STARS_SIZE.x, STARS_SIZE.y, star_pixels())),
                    custom_size: Some(Vec2::new(
                        width + 2.0 * STARS_SIZE.x as f32,
                        STARS_SIZE.y as f32,
                    )),
                    image_mode: SpriteImageMode::Tiled {
                        tile_x: true,
                        tile_y: false,
                        stretch_value: 1.0,
                    },
                    ..default()
                },
                // High in the sky, behind the moon and every tree row.
                Anchor::TOP_CENTER,
                Transform::from_xyz(0.0, bounds.max.y, -9.8),
            ));
        }
        let layer_images = store.layers.entry(mood).or_insert_with(|| {
            LAYERS
                .iter()
                .zip(colors.layers)
                .map(|(l, color)| {
                    images.add(rgba_image(
                        l.width,
                        l.height,
                        layer_pixels(l, color, extra.cave),
                    ))
                })
                .collect()
        });
        for (layer, image) in LAYERS.iter().zip(layer_images.iter()) {
            // Wide enough to cover the view at both ends of the level, plus one tile of
            // slack for the snap and the fog drift.
            let width = VIEW_WIDTH + (1.0 - layer.follow) * (level_w - VIEW_WIDTH).max(0.0);
            let width = width + 2.0 * layer.width as f32;
            commands.spawn((
                Name::new(layer.name),
                StageEntity,
                Parallax {
                    follow: layer.follow,
                    drift: layer.drift,
                    tile_w: layer.width as f32,
                    offset: 0.0,
                },
                Sprite {
                    image: image.clone(),
                    custom_size: Some(Vec2::new(width, layer.height as f32)),
                    image_mode: SpriteImageMode::Tiled {
                        tile_x: true,
                        tile_y: false,
                        stretch_value: 1.0,
                    },
                    ..default()
                },
                Anchor::BOTTOM_CENTER,
                Transform::from_xyz(0.0, bounds.min.y, layer.z),
            ));
        }
    }
}

fn scroll_layers(
    time: Res<Time>,
    bounds: Res<LevelBounds>,
    cameras: Query<&Transform, With<MainCamera>>,
    mut layers: Query<(&Parallax, &mut Transform), Without<MainCamera>>,
) {
    let Some(camera) = cameras.iter().next() else {
        return;
    };
    let center = (bounds.min.x + bounds.max.x) / 2.0;
    for (layer, transform) in &mut layers {
        let drift = (time.elapsed_secs() * layer.drift).rem_euclid(layer.tile_w);
        let x = center + layer.offset + (camera.translation.x - center) * layer.follow + drift;
        // Whole pixels only, like everything else on screen.
        transform
            .map_unchanged(|t| &mut t.translation.x)
            .set_if_neq(x.round());
    }
}
