//! Checkpoints: touching one moves the wolf's respawn point there.

use bevy::prelude::*;

use super::StageEntity;
use crate::config::{TILE_SIZE, palette};
use crate::physics::aabb::Aabb;
use crate::physics::{Body, Position};
use crate::player::{Player, SpawnPoint};

/// A checkpoint flag. `reached` turns it bright amber.
#[derive(Component, Clone, Copy, Debug)]
pub struct Checkpoint {
    /// Where the wolf's center goes on respawn.
    pub respawn: Vec2,
    pub reached: bool,
}

/// Marks the flag cloth so it can change color.
#[derive(Component, Debug)]
pub struct CheckpointFlag;

/// Touch area: one tile wide, two tall, standing on the floor of the checkpoint tile.
const TOUCH_SIZE: Vec2 = Vec2::new(TILE_SIZE, TILE_SIZE * 2.0);

/// Spawns a checkpoint on tile center `tile`. `wolf_half_height` puts the respawn point
/// with the wolf's feet on the floor.
pub fn spawn_checkpoint(commands: &mut Commands, tile: Vec2, wolf_half_height: f32) {
    let floor = tile.y - TILE_SIZE / 2.0;
    let center = Vec2::new(tile.x, floor + TOUCH_SIZE.y / 2.0);
    commands.spawn((
        Name::new("Checkpoint"),
        StageEntity,
        Checkpoint {
            respawn: Vec2::new(tile.x, floor + wolf_half_height),
            reached: false,
        },
        Position(center),
        Transform::from_translation(center.extend(1.0)),
        Visibility::default(),
        children![
            // Pole
            (
                Sprite::from_color(palette::WOLF_GREY, Vec2::new(2.0, TOUCH_SIZE.y)),
                Transform::from_xyz(-3.0, 0.0, 0.0),
            ),
            // Flag: amber, because checkpoints help the player.
            (
                CheckpointFlag,
                Sprite::from_color(palette::AMBER_DIM, Vec2::new(8.0, 6.0)),
                Transform::from_xyz(2.0, TOUCH_SIZE.y / 2.0 - 4.0, 0.0),
            ),
        ],
    ));
}

/// Moves the wolf's respawn point to a checkpoint it touches.
pub fn touch_checkpoints(
    mut wolves: Query<(&Position, &Body, &mut SpawnPoint), With<Player>>,
    mut checkpoints: Query<(&mut Checkpoint, &Position), Without<Player>>,
) {
    for (wolf_pos, body, mut spawn) in &mut wolves {
        let wolf = Aabb::new(wolf_pos.0, body.half);
        for (mut checkpoint, pos) in &mut checkpoints {
            if !checkpoint.reached && wolf.overlaps(&Aabb::new(pos.0, TOUCH_SIZE / 2.0)) {
                checkpoint.reached = true;
                spawn.0 = checkpoint.respawn;
            }
        }
    }
}

/// Lights up reached flags.
pub fn color_flags(
    checkpoints: Query<(&Checkpoint, &Children), Changed<Checkpoint>>,
    mut flags: Query<&mut Sprite, With<CheckpointFlag>>,
) {
    for (checkpoint, children) in &checkpoints {
        for child in children.iter() {
            if let Ok(mut sprite) = flags.get_mut(child) {
                sprite.color = if checkpoint.reached {
                    palette::AMBER
                } else {
                    palette::AMBER_DIM
                };
            }
        }
    }
}
