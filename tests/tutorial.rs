//! Stage 1 is the tutorial (ROADMAP 5.1): its steps must ask for what the signs teach.

mod common;
#[path = "common/keys.rs"]
mod keys;

use bevy::prelude::*;

use common::{app_with, standing_in, teleport_wolf, tick, wolf};
use keys::key;
use lynxwolf::config::TILE_SIZE;
use lynxwolf::level::signs::Sign;

/// Runs right from `from` with jump down for `hold` frames, and returns the wolf's x after
/// `frames` frames.
fn run_and_jump(from: (usize, usize), hold: usize, frames: usize) -> f32 {
    let mut app = app_with("stage_01.ron");
    let start = standing_in(&app, from);
    teleport_wolf(&mut app, start);
    tick(&mut app, 5);
    key(&mut app, KeyCode::ArrowRight, true);
    tick(&mut app, 8);
    key(&mut app, KeyCode::Space, true);
    tick(&mut app, hold);
    key(&mut app, KeyCode::Space, false);
    tick(&mut app, frames.saturating_sub(hold));
    wolf(&mut app).0.x
}

#[test]
fn the_low_step_takes_a_tap_and_the_wall_a_held_jump() {
    let col_x = |col: usize| col as f32 * TILE_SIZE;
    // A quick tap from beside the one-tile step (columns 9 to 11) gets on top of it.
    let x = run_and_jump((6, 14), 6, 50);
    assert!(x > col_x(9), "a tap clears the step, wolf at {x}");

    // The two-tile wall (columns 16 and 17): a tap stops at its face, a held jump clears it.
    let tapped = run_and_jump((13, 14), 6, 70);
    assert!(
        tapped < col_x(16),
        "a tap must not clear the wall, wolf at {tapped}"
    );
    let held = run_and_jump((13, 14), 40, 90);
    assert!(
        held > col_x(18),
        "a held jump clears the wall, wolf at {held}"
    );
}

#[test]
fn the_soft_gap_lets_the_wolf_walk_out() {
    let mut app = app_with("stage_01.ron");
    let (start, _) = wolf(&mut app);
    // Drop into the dip (columns 21 to 24), then jump out to the right.
    let dip = standing_in(&app, (22, 14));
    teleport_wolf(&mut app, dip);
    tick(&mut app, 40);
    let (inside, _) = wolf(&mut app);
    assert!(inside.distance(start) > 100.0, "no death in the soft gap");
    key(&mut app, KeyCode::ArrowRight, true);
    key(&mut app, KeyCode::Space, true);
    tick(&mut app, 60);
    let (out, _) = wolf(&mut app);
    assert!(
        out.x > 25.0 * TILE_SIZE,
        "climbed out of the gap, wolf at {out}"
    );
    assert!(out.y > inside.y, "back up on the ground");
}

#[test]
fn stage_one_has_every_tutorial_sign() {
    let mut app = app_with("stage_01.ron");
    let world = app.world_mut();
    let words: Vec<String> = world
        .query::<&Sign>()
        .iter(world)
        .map(|sign| sign.text.clone())
        .collect();
    for needed in [
        "MOVE",
        "JUMP HIGHER",
        "SOFT",
        "AMBER FLAG",
        "RED",
        "NOT A TRAP",
        "WALL",
    ] {
        assert!(
            words.iter().any(|w| w.contains(needed)),
            "no sign says {needed:?}: {words:?}"
        );
    }
}
