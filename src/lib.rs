//! Lynxwolf: an original 2D troll platformer built on Bevy.
//!
//! The game is split into one plugin per feature (see `docs/ARCHITECTURE.md`).
//! Pure logic (collision math, jump rules, level parsing) lives in plain functions
//! so it can be unit tested without spinning up a Bevy app.

pub mod app;
pub mod art;
pub mod audio;
pub mod camera;
pub mod coats;
pub mod config;
pub mod crash;
pub mod cutscene;
pub mod death;
pub mod dev;
pub mod flow;
pub mod leaderboard;
pub mod level;
pub mod objects;
pub mod phone;
pub mod physics;
pub mod player;
pub mod quests;
pub mod run;
pub mod save;
pub mod settings;
pub mod sheep;
pub mod shop;
pub mod touch;
pub mod traps;
pub mod trophies;
pub mod ui;

use bevy::prelude::*;

/// Builds and runs the full game app.
pub fn run() {
    let mut app = App::new();
    app.add_plugins(app::AppPlugin);
    crash::show_panics_on_page();
    app.run();
}
