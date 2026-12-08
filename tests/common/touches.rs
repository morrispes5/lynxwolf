//! Real touches for headless tests, as the browser would send them. Positions are in
//! screen space (`lynxwolf::touch::ScreenSpace`); each helper runs one update.

use bevy::input::touch::{TouchInput, TouchPhase};
use bevy::prelude::*;
use lynxwolf::touch::ScreenSpace;

/// Sends one touch event at `at` and runs one update.
pub fn send(app: &mut App, id: u64, at: Vec2, phase: TouchPhase) {
    let space = *app.world().resource::<ScreenSpace>();
    app.world_mut().write_message(TouchInput {
        phase,
        position: space.to_logical(at),
        window: Entity::PLACEHOLDER,
        force: None,
        id,
    });
    app.update();
}

pub fn touch_down(app: &mut App, id: u64, at: Vec2) {
    send(app, id, at, TouchPhase::Started);
}

pub fn touch_up(app: &mut App, id: u64, at: Vec2) {
    send(app, id, at, TouchPhase::Ended);
}

/// A quick tap: down and up.
pub fn tap_at(app: &mut App, at: Vec2) {
    touch_down(app, 99, at);
    touch_up(app, 99, at);
}
