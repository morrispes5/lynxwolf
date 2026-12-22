//! The other way to catch each sheep. The stages whose run already ends at the bell (21, 25,
//! 26, 28 and 30) are checked in `runs.rs`.

use bevy::prelude::*;

use lynxwolf::sheep::CatchMethod;

use crate::common::tick;
use crate::{at, hold, keys};

/// Jumps from this tile toward the crate on its rope and waits for it to land.
fn bite(stage: u32, from: (usize, usize), code: KeyCode) {
    let mut run = at(stage, from);
    keys::key(&mut run.app, KeyCode::Space, true);
    hold(&mut run, code, 20, |_| false);
    keys::key(&mut run.app, KeyCode::Space, false);
    tick(&mut run.app, 90);
    assert_eq!(run.caught(), Some(CatchMethod::Crushed));
}

#[test]
fn stage_22_crate_lands_on_the_disguise() {
    bite(22, (10, 23), KeyCode::ArrowLeft);
}

#[test]
fn stage_27_crate_lands_on_the_disguise() {
    bite(27, (26, 29), KeyCode::ArrowLeft);
}

#[test]
fn stage_29_crate_lands_on_the_disguise() {
    bite(29, (46, 23), KeyCode::ArrowRight);
}

#[test]
fn stage_23_lever_on_the_shelf_drops_the_cage() {
    // From the step, up to the shelf.
    let mut run = at(23, (22, 10));
    keys::key(&mut run.app, KeyCode::Space, true);
    let caged = hold(&mut run, KeyCode::ArrowLeft, 120, |run| {
        run.caught().is_some()
    });
    assert!(caged, "wolf at {:?}", run.at() / 16.0);
    assert_eq!(run.caught(), Some(CatchMethod::Caged));
}

#[test]
fn stage_24_bell_calls_the_sheep_over() {
    let mut run = at(24, (8, 11));
    tick(&mut run.app, 400);
    assert_eq!(run.caught(), Some(CatchMethod::Lured));
}
