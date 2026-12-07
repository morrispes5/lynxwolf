//! Small helpers shared by the M5 tests: key taps and stage 1 ready to play.

use bevy::prelude::*;

use super::keys::key;
use super::setup::{base_app, load, tick};
use lynxwolf::run::Records;

/// One tap: down for a frame, then up.
pub fn tap(app: &mut App, code: KeyCode) {
    key(app, code, true);
    tick(app, 1);
    key(app, code, false);
    tick(app, 2);
}

/// The best runs and nickname kept so far.
pub fn records(app: &App) -> Records {
    app.world().resource::<Records>().clone()
}

/// The game on stage 1 with no save.
pub fn stage_one() -> App {
    let mut app = base_app(None);
    load(&mut app, "stage_01.ron");
    app
}
