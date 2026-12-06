//! Shared setup for the headless gameplay tests: the real plugins at a fixed 60 Hz with no
//! window or renderer, and helpers to move the wolf around.

use std::time::Duration;

use bevy::input::InputPlugin;
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;
use bevy::transform::TransformPlugin;

use lynxwolf::config::TILE_SIZE;
use lynxwolf::death::DeathPlugin;
use lynxwolf::flow::{FlowPlugin, GameState};
use lynxwolf::level::{CurrentLevel, LevelLibrary, LevelPlugin, tile_center};
use lynxwolf::physics::{PhysicsPlugin, Position, PreviousPosition, Velocity};
use lynxwolf::player::{Player, PlayerPlugin, SpawnPoint};
use lynxwolf::save::SavePlugin;
use lynxwolf::sheep::SheepPlugin;
use lynxwolf::traps::TrapPlugin;

pub const WOLF_HALF_HEIGHT: f32 = 9.0;

/// The game on level `file`, with no save yet.
pub fn app_with(file: &str) -> App {
    app_with_save(file, None)
}

/// The game on level `file`, starting from the save JSON `save` (kept in memory).
pub fn app_with_save(file: &str, save: Option<String>) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, InputPlugin, StatesPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
            1.0 / 60.0,
        )))
        .insert_resource(Time::<Fixed>::from_hz(60.0))
        .add_plugins((
            PhysicsPlugin,
            DeathPlugin,
            PlayerPlugin,
            TrapPlugin,
            SheepPlugin,
            LevelPlugin,
            SavePlugin::in_memory(save),
            FlowPlugin {
                initial: GameState::Playing,
            },
        ));
    let index = app
        .world()
        .resource::<LevelLibrary>()
        .0
        .iter()
        .position(|e| e.file == file)
        .unwrap_or_else(|| panic!("{file} not in the library"));
    app.insert_resource(CurrentLevel(index));
    // First frames: load the level and let the wolf settle on the ground.
    tick(&mut app, 10);
    app
}

pub fn tick(app: &mut App, frames: usize) {
    for _ in 0..frames {
        app.update();
    }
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
