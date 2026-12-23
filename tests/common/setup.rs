//! Building the headless game app: the real plugins at a fixed 60 Hz with no window or
//! renderer. Kept apart from `mod.rs` so a test binary that only builds apps (art.rs)
//! can include just this file without dead-code warnings.

use std::time::Duration;

use bevy::input::InputPlugin;
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;
use bevy::transform::TransformPlugin;

use lynxwolf::coats::CoatsPlugin;
use lynxwolf::cutscene::CutscenePlugin;
use lynxwolf::death::DeathPlugin;
use lynxwolf::flow::{FlowPlugin, GameState};
use lynxwolf::leaderboard::LeaderboardPlugin;
use lynxwolf::level::{CurrentLevel, LevelLibrary, LevelPlugin};
use lynxwolf::objects::ObjectsPlugin;
use lynxwolf::physics::PhysicsPlugin;
use lynxwolf::player::PlayerPlugin;
use lynxwolf::quests::QuestPlugin;
use lynxwolf::run::RunPlugin;
use lynxwolf::save::SavePlugin;
use lynxwolf::sheep::SheepPlugin;
use lynxwolf::shop::ShopPlugin;
use lynxwolf::touch::TouchPlugin;
use lynxwolf::traps::TrapPlugin;

/// The game plugins with nothing loaded yet, so a test can add more plugins first.
pub fn base_app(save: Option<String>) -> App {
    base_app_at(save, GameState::Playing)
}

/// [`base_app`] starting on `initial`, for what only happens before any stage is played.
pub fn base_app_at(save: Option<String>, initial: GameState) -> App {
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
            TouchPlugin,
            (TrapPlugin, ObjectsPlugin, CutscenePlugin),
            SheepPlugin,
            LevelPlugin,
            (RunPlugin, QuestPlugin, CoatsPlugin, ShopPlugin),
            LeaderboardPlugin,
            SavePlugin::in_memory(save),
            FlowPlugin { initial },
        ));
    app
}

/// Starts level `file` and lets the wolf settle on the ground.
pub fn load(app: &mut App, file: &str) {
    let index = app
        .world()
        .resource::<LevelLibrary>()
        .0
        .iter()
        .position(|e| e.file == file)
        .unwrap_or_else(|| panic!("{file} not in the library"));
    app.insert_resource(CurrentLevel(index));
    // First frames: load the level and let the wolf settle on the ground.
    tick(app, 10);
}

pub fn tick(app: &mut App, frames: usize) {
    for _ in 0..frames {
        app.update();
    }
}
