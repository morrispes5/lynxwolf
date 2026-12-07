//! A short burst above a checkpoint when the player first touches its flag.

use bevy::prelude::*;

use super::Art;
use crate::level::checkpoint::Checkpoint;

pub(super) const FRAMES: [&str; 4] = [
    "effects/checkpoint_0",
    "effects/checkpoint_1",
    "effects/checkpoint_2",
    "effects/checkpoint_3",
];
const FRAME_SECONDS: f32 = 0.075;

#[derive(Component)]
struct Spark {
    elapsed: f32,
}

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, (advance, on_checkpoint).chain());
}

fn on_checkpoint(
    mut commands: Commands,
    art: Res<Art>,
    flags: Query<(Entity, &Checkpoint), Changed<Checkpoint>>,
) {
    for (entity, flag) in &flags {
        if flag.reached
            && let Some(image) = art.get(FRAMES[0])
        {
            commands.entity(entity).with_child((
                Spark { elapsed: 0.0 },
                Sprite::from_image(image),
                Transform::from_xyz(2.0, 14.0, 2.0),
            ));
        }
    }
}

fn advance(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    mut sparks: Query<(Entity, &mut Spark, &mut Sprite)>,
) {
    for (entity, mut spark, mut sprite) in &mut sparks {
        let prior = (spark.elapsed / FRAME_SECONDS) as usize;
        spark.elapsed += time.delta_secs();
        let current = (spark.elapsed / FRAME_SECONDS) as usize;
        if let Some(key) = FRAMES.get(current) {
            if current != prior
                && let Some(image) = art.get(key)
            {
                sprite.image = image;
            }
        } else {
            commands.entity(entity).despawn();
        }
    }
}
