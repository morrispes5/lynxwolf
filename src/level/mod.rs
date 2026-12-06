//! `LevelPlugin` (M1 version): builds the movement test level from an ASCII layout file.

pub mod ascii;

use bevy::prelude::*;

use crate::config::{TILE_SIZE, palette};
use crate::physics::{Position, Solid};
use crate::player::{spawn_player, tuning::MovementTuning};
use ascii::AsciiLevel;

/// Layout data lives in `assets/` (levels are data, not code). It is embedded at compile
/// time for M1 so the test level needs no asset loader; M2 moves to RON via the asset server.
pub const TEST_LEVEL: &str = include_str!("../../assets/levels/test_m1.txt");

/// World-space rectangle covered by the current level, in px. The camera and the
/// fall-out check use it.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct LevelBounds {
    pub min: Vec2,
    pub max: Vec2,
}

impl Default for LevelBounds {
    fn default() -> Self {
        Self {
            min: Vec2::ZERO,
            max: Vec2::new(crate::config::VIEW_WIDTH, crate::config::VIEW_HEIGHT),
        }
    }
}

/// Marks every entity that belongs to the loaded stage, so a reset can despawn them together.
#[derive(Component, Debug, Default)]
pub struct StageEntity;

/// Spawns the test level on startup.
pub struct LevelPlugin;

impl Plugin for LevelPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LevelBounds>()
            .add_systems(Startup, spawn_test_level);
    }
}

/// Center of tile (`col`, `row`) in world px, with row 0 at the bottom.
pub fn tile_center(col: usize, row: usize) -> Vec2 {
    Vec2::new(
        (col as f32 + 0.5) * TILE_SIZE,
        (row as f32 + 0.5) * TILE_SIZE,
    )
}

fn spawn_test_level(
    mut commands: Commands,
    mut bounds: ResMut<LevelBounds>,
    tuning: Res<MovementTuning>,
) {
    match ascii::parse(TEST_LEVEL) {
        Ok(level) => build_level(&mut commands, &mut bounds, &level, &tuning),
        Err(err) => error!("could not parse the test level: {err}"),
    }
}

fn build_level(
    commands: &mut Commands,
    bounds: &mut LevelBounds,
    level: &AsciiLevel,
    tuning: &MovementTuning,
) {
    let size = Vec2::new(level.width as f32, level.height as f32) * TILE_SIZE;
    *bounds = LevelBounds {
        min: Vec2::ZERO,
        max: size,
    };

    commands.spawn((
        Name::new("Sky"),
        StageEntity,
        Sprite::from_color(palette::NIGHT_FOG, size),
        Transform::from_translation((size / 2.0).extend(-10.0)),
    ));

    for run in &level.solids {
        let run_size = Vec2::new(run.len as f32 * TILE_SIZE, TILE_SIZE);
        let left = tile_center(run.col, run.row) - Vec2::new(TILE_SIZE / 2.0, 0.0);
        let center = left + Vec2::new(run_size.x / 2.0, 0.0);
        commands.spawn((
            Name::new("Ground"),
            StageEntity,
            Solid {
                half: run_size / 2.0,
            },
            Position(center),
            Sprite::from_color(palette::STONE, run_size),
            Transform::from_translation(center.extend(0.0)),
        ));
    }

    // Spawn the wolf with its feet on the bottom of the spawn tile.
    let (col, row) = level.spawn;
    let feet = tile_center(col, row) - Vec2::new(0.0, TILE_SIZE / 2.0);
    let spawn = feet + Vec2::new(0.0, tuning.hitbox.y / 2.0);
    let player = spawn_player(commands, spawn, tuning);
    commands.entity(player).insert(StageEntity);
}
