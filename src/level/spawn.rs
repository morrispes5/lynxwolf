//! Spawning a parsed level: sky, ground runs, platforms, checkpoints, traps, objects, props, signs,
//! the sheep, and the wolf.

use bevy::prelude::*;

use super::checkpoint::spawn_checkpoint;
use super::data::Level;
use super::decor::{Decor, DecorKind};
use super::signs::Sign;
use super::{Ground, LevelBounds, Plank, SecretWall, Sky, StageEntity, ascii, tile_center};
use crate::coats::spawn_totem;
use crate::config::{TILE_SIZE, palette};
use crate::cutscene::spawn_secret;
use crate::objects::{BellLure, ObjectKind, ObjectPlacement, spawn_object};
use crate::physics::{OneWay, Position, Solid};
use crate::player::{spawn_player, tuning::MovementTuning};
use crate::sheep::jokes::Taunts;
use crate::sheep::spawn_sheep;
use crate::shop::spawn_coin;
use crate::traps::{TrapPlacement, spawn_trap};

/// Drawn thickness of a one-way platform, in px.
const PLANK_PX: f32 = 4.0;

/// Props sit in front of the ground (z 0) and behind traps, checkpoints and actors.
const DECOR_Z: f32 = 0.25;
/// Secret walls draw over the wolf (z 10), so walking in hides it until the wall fades.
const SECRET_WALL_Z: f32 = 11.0;

pub(super) fn spawn_level(
    commands: &mut Commands,
    bounds: &mut LevelBounds,
    level: &Level,
    tuning: &MovementTuning,
) {
    let layout = &level.layout;
    let size = Vec2::new(layout.width as f32, layout.height as f32) * TILE_SIZE;
    *bounds = LevelBounds {
        min: Vec2::ZERO,
        max: size,
    };

    commands.spawn((
        Name::new("Sky"),
        StageEntity,
        Sky,
        Sprite::from_color(palette::NIGHT_FOG, size),
        Transform::from_translation((size / 2.0).extend(-10.0)),
    ));

    for run in &layout.solids {
        let run_size = Vec2::new(run.len as f32 * TILE_SIZE, TILE_SIZE);
        let left = tile_center(run.col, run.row) - Vec2::new(TILE_SIZE / 2.0, 0.0);
        let center = left + Vec2::new(run_size.x / 2.0, 0.0);
        commands.spawn((
            Name::new("Ground"),
            StageEntity,
            Ground,
            Solid {
                half: run_size / 2.0,
            },
            Position(center),
            Sprite::from_color(palette::STONE, run_size),
            Transform::from_translation(center.extend(0.0)),
        ));
    }

    for run in &layout.secrets {
        let run_size = Vec2::new(run.len as f32 * TILE_SIZE, TILE_SIZE);
        let left = tile_center(run.col, run.row) - Vec2::new(TILE_SIZE / 2.0, 0.0);
        let center = left + Vec2::new(run_size.x / 2.0, 0.0);
        commands.spawn((
            Name::new("Secret wall"),
            StageEntity,
            Ground,
            SecretWall {
                half: run_size / 2.0,
            },
            Position(center),
            Sprite::from_color(palette::STONE, run_size),
            Transform::from_translation(center.extend(SECRET_WALL_Z)),
        ));
    }

    for run in &layout.platforms {
        // Collides as a full tile (only its top matters), drawn as a thin plank.
        let run_size = Vec2::new(run.len as f32 * TILE_SIZE, TILE_SIZE);
        let left = tile_center(run.col, run.row) - Vec2::new(TILE_SIZE / 2.0, 0.0);
        let center = left + Vec2::new(run_size.x / 2.0, 0.0);
        commands.spawn((
            Name::new("Platform"),
            StageEntity,
            Solid {
                half: run_size / 2.0,
            },
            OneWay,
            Position(center),
            Transform::from_translation(center.extend(0.0)),
            Visibility::default(),
            children![(
                Plank,
                Sprite::from_color(palette::STONE, Vec2::new(run_size.x, PLANK_PX)),
                Transform::from_xyz(0.0, (TILE_SIZE - PLANK_PX) / 2.0, 0.0),
            )],
        ));
    }

    for &(col, row) in &layout.checkpoints {
        spawn_checkpoint(commands, tile_center(col, row), tuning.hitbox.y / 2.0);
    }

    for trap in &level.data.traps {
        let (col, row) = level.from_top(trap.at);
        spawn_trap(
            commands,
            TrapPlacement {
                kind: trap.kind,
                telegraph: trap.telegraph,
                reset: trap.reset,
                first_tile: tile_center(col, row),
                width: trap.width,
                floor_y: floor_below(layout, col, row, trap.width),
            },
        );
    }

    // A bell rung before a restart or a level switch must not pull the new level's sheep.
    commands.insert_resource(BellLure::default());
    for object in &level.data.objects {
        let (col, row) = level.from_top(object.at);
        // A hanging object falls from the tile it hangs into, or for a rope, its crate's.
        let low = match object.kind {
            ObjectKind::Rope { length } => row.saturating_sub(usize::from(length)),
            _ => row,
        };
        spawn_object(
            commands,
            ObjectPlacement {
                kind: object.kind,
                tile: tile_center(col, row),
                floor_y: floor_below(layout, col, low, 1),
            },
        );
    }

    for &(col, row) in &layout.coins {
        spawn_coin(commands, tile_center(col, row), level.coin_tile((col, row)));
    }
    if let Some(secret) = &level.data.secret {
        let (col, row) = level.from_top(secret.at);
        spawn_secret(commands, tile_center(col, row), &secret.scene);
    }
    if let Some(totem) = &level.data.coat {
        let (col, row) = level.from_top(totem.at);
        spawn_totem(commands, tile_center(col, row), totem.coat);
    }

    for prop in &level.data.decor {
        let (col, row) = level.from_top(prop.at);
        let edge = if prop.kind.hangs() { 1.0 } else { -1.0 };
        let feet = tile_center(col, row) + Vec2::new(0.0, edge * TILE_SIZE / 2.0);
        commands.spawn((
            Name::new("Decor"),
            StageEntity,
            Decor(prop.kind),
            Transform::from_translation(feet.extend(DECOR_Z)),
            Visibility::default(),
        ));
    }

    // A sign is a signpost prop that also carries its words.
    for sign in &level.data.signs {
        let (col, row) = level.from_top(sign.at);
        let feet = tile_center(col, row) - Vec2::new(0.0, TILE_SIZE / 2.0);
        let mut post = commands.spawn((
            Name::new("Sign"),
            StageEntity,
            Decor(DecorKind::Signpost),
            Sign::from(sign),
            Transform::from_translation(feet.extend(DECOR_Z)),
            Visibility::default(),
        ));
        if let Some(cue) = &sign.swing {
            post.insert(cue.clone());
        }
    }

    let (col, row) = level.from_top(level.data.sheep.at);
    let sheep = spawn_sheep(commands, level.data.sheep.kind, tile_center(col, row));
    commands
        .entity(sheep)
        .insert(Taunts(level.data.sheep.taunts.clone()));

    // The wolf stands with its feet on the bottom of the spawn tile.
    let (col, row) = layout.spawn;
    let feet = tile_center(col, row) - Vec2::new(0.0, TILE_SIZE / 2.0);
    let spawn = feet + Vec2::new(0.0, tuning.hitbox.y / 2.0);
    let player = spawn_player(commands, spawn, tuning);
    commands.entity(player).insert(StageEntity);
}

/// Top edge (world y) of the highest floor tile below row `row` under any of the
/// `width` columns from `col`, or [`NO_FLOOR_Y`] when it is a pit all the way down.
fn floor_below(layout: &ascii::AsciiLevel, col: usize, row: usize, width: u32) -> f32 {
    (0..row)
        .rev()
        .find(|&r| (col..col + width.max(1) as usize).any(|c| layout.is_floor(c, r)))
        .map_or(NO_FLOOR_Y, |r| tile_center(col, r).y + TILE_SIZE / 2.0)
}

/// Where a falling trap stops when nothing is under it: well below the kill plane.
const NO_FLOOR_Y: f32 = -64.0;
