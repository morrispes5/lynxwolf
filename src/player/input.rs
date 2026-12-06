//! Reads the keyboard once per frame into [`InputState`]. Gameplay systems read only that resource,
//! which keeps key bindings in one place (and makes remapping in M4 a local change).

use bevy::prelude::*;

/// Player intent for the current frame.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct InputState {
    /// -1 left, 0 none, 1 right.
    pub axis: f32,
    /// Jump is held.
    pub jump_held: bool,
    /// Jump was pressed since the last fixed tick consumed it.
    ///
    /// Presses are latched here because a render frame can happen without a fixed tick
    /// (or several ticks per frame); without the latch a quick tap could be lost.
    pub jump_pressed: bool,
    /// Restart was pressed since the level plugin last consumed it.
    pub restart_pressed: bool,
    /// Next-level key was pressed (dev shortcut until the M3 stage select).
    pub next_level_pressed: bool,
}

const LEFT: [KeyCode; 2] = [KeyCode::ArrowLeft, KeyCode::KeyA];
const RIGHT: [KeyCode; 2] = [KeyCode::ArrowRight, KeyCode::KeyD];
const JUMP: [KeyCode; 4] = [
    KeyCode::Space,
    KeyCode::KeyZ,
    KeyCode::ArrowUp,
    KeyCode::KeyW,
];
const RESTART: [KeyCode; 1] = [KeyCode::KeyR];
const NEXT_LEVEL: [KeyCode; 1] = [KeyCode::Tab];

/// Updates [`InputState`] from the keyboard.
pub fn read_keyboard(keys: Res<ButtonInput<KeyCode>>, mut input: ResMut<InputState>) {
    let left = keys.any_pressed(LEFT);
    let right = keys.any_pressed(RIGHT);
    input.axis = match (left, right) {
        (true, false) => -1.0,
        (false, true) => 1.0,
        _ => 0.0,
    };
    input.jump_held = keys.any_pressed(JUMP);
    input.jump_pressed |= keys.any_just_pressed(JUMP);
    input.restart_pressed |= keys.any_just_pressed(RESTART);
    input.next_level_pressed |= keys.any_just_pressed(NEXT_LEVEL);
}
