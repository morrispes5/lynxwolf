//! Building the headless game app: the real plugins at a fixed 60 Hz with no window or
//! renderer. Kept apart from `mod.rs` so a test binary that only builds apps (art.rs)
//! can include just this file without dead-code warnings.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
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
use lynxwolf::player::input::InputState;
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
    // The log starts where a replay starts: after these ticks.
    if let Some(path) = keylog_file() {
        let _ = std::fs::remove_file(path);
    }
}

pub fn tick(app: &mut App, frames: usize) {
    let log = keylog_file();
    for _ in 0..frames {
        app.update();
        if let Some(path) = &log {
            log_keys(app, path);
        }
    }
}

/// Where this test's key presses are logged, when `LYNXWOLF_KEYLOG` names a folder (by
/// absolute path): one file per test, for `examples/tight` to play again.
fn keylog_file() -> Option<PathBuf> {
    let folder = std::env::var_os("LYNXWOLF_KEYLOG")?;
    let thread = std::thread::current();
    let test = thread.name()?.rsplit("::").next()?;
    Some(PathBuf::from(folder).join(format!("{test}.txt")))
}

/// Appends the keys of the tick just played, as `keylog::read_keys` reads them.
fn log_keys(app: &App, path: &Path) {
    let Some(input) = app.world().get_resource::<InputState>() else {
        return;
    };
    let mut held = String::new();
    for (on, ch) in [
        (input.axis < 0.0, 'l'),
        (input.axis > 0.0, 'r'),
        (input.jump_held, 'j'),
    ] {
        if on {
            held.push(ch);
        }
    }
    if held.is_empty() {
        held.push('.');
    }
    let written = path
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| OpenOptions::new().create(true).append(true).open(path))
        .and_then(|mut file| writeln!(file, "1{held}"));
    if let Err(err) = written {
        eprintln!("{}: {err}", path.display());
    }
}
