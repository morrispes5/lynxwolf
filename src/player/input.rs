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
    /// Next-level key was pressed (dev shortcut for playtests; removed in M4).
    pub next_level_pressed: bool,
    /// Last arrow press in menus (x: -1/1, y: 1 up / -1 down), latched like the other presses.
    pub nav: IVec2,
    /// Menu confirm (Enter or Space) was pressed.
    pub confirm_pressed: bool,
    /// Back (Escape) was pressed.
    pub back_pressed: bool,
    /// Running stays off until both run keys are up. Set when a stage starts, so a key
    /// still held from the last stage (or a menu) does not walk the wolf into the first trap.
    pub run_held_off: bool,
}

impl InputState {
    /// Drops latched presses. Called on every screen change, so a key pressed on one screen
    /// (Space to jump) does not fire on the next (Space to confirm).
    pub fn clear_presses(&mut self) {
        self.jump_pressed = false;
        self.restart_pressed = false;
        self.next_level_pressed = false;
        self.nav = IVec2::ZERO;
        self.confirm_pressed = false;
        self.back_pressed = false;
    }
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
const CONFIRM: [KeyCode; 3] = [KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space];
const BACK: [KeyCode; 1] = [KeyCode::Escape];

/// Updates [`InputState`] from the keyboard.
pub fn read_keyboard(keys: Res<ButtonInput<KeyCode>>, mut input: ResMut<InputState>) {
    let left = keys.any_pressed(LEFT);
    let right = keys.any_pressed(RIGHT);
    if input.run_held_off && !left && !right {
        input.run_held_off = false;
    }
    input.axis = match (left, right) {
        _ if input.run_held_off => 0.0,
        (true, false) => -1.0,
        (false, true) => 1.0,
        _ => 0.0,
    };
    input.jump_held = keys.any_pressed(JUMP);
    input.jump_pressed |= keys.any_just_pressed(JUMP);
    input.restart_pressed |= keys.any_just_pressed(RESTART);
    input.next_level_pressed |= keys.any_just_pressed(NEXT_LEVEL);
    input.confirm_pressed |= keys.any_just_pressed(CONFIRM);
    input.back_pressed |= keys.any_just_pressed(BACK);
    let nav = IVec2::new(
        i32::from(keys.any_just_pressed(RIGHT)) - i32::from(keys.any_just_pressed(LEFT)),
        i32::from(keys.any_just_pressed([KeyCode::ArrowUp, KeyCode::KeyW]))
            - i32::from(keys.any_just_pressed([KeyCode::ArrowDown, KeyCode::KeyS])),
    );
    if nav != IVec2::ZERO {
        input.nav = nav;
    }
}
