//! Shared setup for the headless gameplay tests: the real plugins at a fixed 60 Hz with no
//! window or renderer, and helpers to move the wolf around.

use bevy::prelude::*;

use lynxwolf::config::TILE_SIZE;
use lynxwolf::level::{CurrentLevel, LevelLibrary, tile_center};
use lynxwolf::physics::{Position, PreviousPosition, Velocity};
use lynxwolf::player::{Player, SpawnPoint};

pub mod setup;
pub use setup::tick;
use setup::{base_app, load};

pub const WOLF_HALF_HEIGHT: f32 = 9.0;

/// The game on level `file`, with no save yet.
pub fn app_with(file: &str) -> App {
    app_with_save(file, None)
}

/// The game on level `file`, starting from the save JSON `save` (kept in memory).
pub fn app_with_save(file: &str, save: Option<String>) -> App {
    let mut app = base_app(save);
    load(&mut app, file);
    app
}

/// World position of a wolf standing in tile (column, row from top) of the current level.
pub fn standing_in(app: &App, at: (usize, usize)) -> Vec2 {
    let library = app.world().resource::<LevelLibrary>();
    let current = app.world().resource::<CurrentLevel>();
    let level = &library.0[current.0].level;
    let (col, row) = level.from_top(at);
    tile_center(col, row) - Vec2::new(0.0, TILE_SIZE / 2.0 - WOLF_HALF_HEIGHT)
}

pub fn wolf(app: &mut App) -> (Vec2, Vec2) {
    let mut q = app
        .world_mut()
        .query_filtered::<(&Position, &SpawnPoint), With<Player>>();
    let (pos, spawn) = q.single(app.world()).expect("exactly one wolf");
    (pos.0, spawn.0)
}

pub fn teleport_wolf(app: &mut App, to: Vec2) {
    let mut q = app
        .world_mut()
        .query_filtered::<(&mut Position, &mut PreviousPosition, &mut Velocity), With<Player>>();
    let (mut pos, mut prev, mut vel) = q.single_mut(app.world_mut()).expect("one wolf");
    pos.0 = to;
    prev.0 = to;
    vel.0 = Vec2::ZERO;
}
