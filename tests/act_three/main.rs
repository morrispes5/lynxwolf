//! Act III (stages 21 to 30, M20): stages with several floors, played from the spawn to the
//! catch. The keys come from `examples/pilot`, which found each way through the real game;
//! here they are pressed again, tick by tick. No death, no teleport, and every step had a
//! window of at least 0.2 s when it was found. If a stage or the physics changes, fly it
//! again: `cargo run --example pilot -- 21`.

// Shared with the other tests and the pilot; this act needs only a part of each.
#[allow(dead_code)]
#[path = "../common/mod.rs"]
mod common;
#[allow(dead_code)]
#[path = "../common/keylog.rs"]
mod keylog;
#[path = "../common/keys.rs"]
mod keys;

mod catches;
mod runs;
mod secrets;

use bevy::prelude::*;

use common::{setup, standing_in, teleport_wolf, tick};
use keylog::Run;

/// The stage, with the wolf standing in this tile (column, row from the top).
fn at(stage: u32, tile: (usize, usize)) -> Run {
    let mut run = Run::new(&format!("stage_{stage}.ron"), stage);
    let spot = standing_in(&run.app, tile);
    teleport_wolf(&mut run.app, spot);
    tick(&mut run.app, 3);
    run
}

/// Holds this key until `done`, for at most `ticks`. True if it happened.
fn hold(run: &mut Run, code: KeyCode, ticks: usize, done: impl Fn(&Run) -> bool) -> bool {
    keys::key(&mut run.app, code, true);
    let mut happened = false;
    for _ in 0..ticks {
        tick(&mut run.app, 1);
        happened = done(run);
        if happened {
            break;
        }
    }
    keys::key(&mut run.app, code, false);
    happened
}
