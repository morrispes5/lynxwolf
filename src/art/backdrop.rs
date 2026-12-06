//! The foggy night forest behind the level: places the sky and the parallax rows from
//! [`super::forest`] and scrolls them against the camera.

use bevy::prelude::*;
use bevy::sprite::{Anchor, SpriteImageMode};

use super::forest::{LAYERS, layer_pixels, sky_pixels};
use super::rgba_image;
use crate::camera::{CameraFollow, MainCamera};
use crate::config::VIEW_WIDTH;
use crate::level::{LevelBounds, Sky, StageEntity};

/// Scrolls a backdrop row against the camera.
#[derive(Component, Debug)]
struct Parallax {
    follow: f32,
    drift: f32,
    tile_w: f32,
}

#[derive(Resource, Default)]
struct BackdropImages {
    layers: Vec<Handle<Image>>,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<BackdropImages>()
        .add_systems(Startup, build_images)
        .add_systems(Update, dress_sky)
        .add_systems(
            PostUpdate,
            scroll_layers
                .after(CameraFollow)
                .before(TransformSystems::Propagate),
        );
}

fn build_images(mut store: ResMut<BackdropImages>, mut images: ResMut<Assets<Image>>) {
    store.layers = LAYERS
        .iter()
        .map(|l| images.add(rgba_image(l.width, l.height, layer_pixels(l))))
        .collect();
}

fn dress_sky(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    store: Res<BackdropImages>,
    bounds: Res<LevelBounds>,
    mut skies: Query<&mut Sprite, Added<Sky>>,
) {
    for mut sprite in &mut skies {
        let size = bounds.max - bounds.min;
        let rows = size.y.round() as u32;
        sprite.image = images.add(rgba_image(2, rows, sky_pixels(rows)));
        sprite.color = Color::WHITE;
        sprite.custom_size = Some(Vec2::new(size.x, rows as f32));
        sprite.image_mode = SpriteImageMode::Tiled {
            tile_x: true,
            tile_y: false,
            stretch_value: 1.0,
        };
        let level_w = size.x;
        for (layer, image) in LAYERS.iter().zip(&store.layers) {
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
    for (layer, mut transform) in &mut layers {
        let drift = (time.elapsed_secs() * layer.drift).rem_euclid(layer.tile_w);
        let x = center + (camera.translation.x - center) * layer.follow + drift;
        // Whole pixels only, like everything else on screen.
        transform.translation.x = x.round();
    }
}
