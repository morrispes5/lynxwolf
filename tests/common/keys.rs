//! Real key presses for headless tests, as the window would send them.

use bevy::prelude::*;

/// Presses (`down`) or releases a key, as the window would. Takes effect on the next update.
pub fn key(app: &mut App, code: KeyCode, down: bool) {
    use bevy::input::ButtonState;
    use bevy::input::keyboard::{Key, KeyboardInput, NativeKey};
    app.world_mut().write_message(KeyboardInput {
        key_code: code,
        logical_key: Key::Unidentified(NativeKey::Unidentified),
        state: if down {
            ButtonState::Pressed
        } else {
            ButtonState::Released
        },
        text: None,
        repeat: false,
        window: Entity::PLACEHOLDER,
    });
}
