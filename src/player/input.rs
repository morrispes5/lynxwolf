//! Reads the keyboard once per frame into [`InputState`]. Gameplay systems read only that resource,
//! which keeps key bindings in one place. The arrow keys always work; left, right and jump
//! also have one remappable key each ([`Settings::keys`]).

use bevy::prelude::*;

use crate::settings::{Action, KeyBindings, Settings};

/// The device the player used last: prompts and the on-screen controls follow it. Set by
/// `crate::touch` (a touch switches to `Touch`, any key back to `Keyboard`).
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputDevice {
    #[default]
    Keyboard,
    Touch,
}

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
    /// Next-level key (Tab) was pressed. Acted on only with `crate::dev::DevShortcuts`.
    pub next_level_pressed: bool,
    /// Last arrow press in menus (x: -1/1, y: 1 up / -1 down), latched like the other presses.
    pub nav: IVec2,
    /// Menu confirm (Enter or Space) was pressed.
    pub confirm_pressed: bool,
    /// Back (Escape) was pressed.
    pub back_pressed: bool,
    /// Leaderboard key (`L`) was pressed. Only the stage select acts on it.
    pub board_pressed: bool,
    /// Where the screen was tapped (touch or mouse), in screen space (`crate::touch`):
    /// game px from the window's center, y up. Menus read it; a running stage does not.
    pub tap: Option<Vec2>,
    /// First key pressed since the settings screen last read it, for key remapping.
    pub key_pressed: Option<KeyCode>,
    /// Running stays off until both run keys are up and the touch stick is centered. Set
    /// when a stage starts, so a key or a thumb still held from the last stage (or a menu)
    /// does not walk the wolf into the first trap.
    pub run_held_off: bool,
    /// Direction of the on-screen stick (`crate::touch`) last frame: -1, 0 or 1.
    pub stick_axis: f32,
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
        self.board_pressed = false;
        self.tap = None;
        self.key_pressed = None;
    }
}

const RESTART: [KeyCode; 1] = [KeyCode::KeyR];
const NEXT_LEVEL: [KeyCode; 1] = [KeyCode::Tab];
const CONFIRM: [KeyCode; 3] = [KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space];
const BACK: [KeyCode; 1] = [KeyCode::Escape];
const BOARD: [KeyCode; 1] = [KeyCode::KeyL];

/// Updates [`InputState`] from the keyboard.
pub fn read_keyboard(
    keys: Res<ButtonInput<KeyCode>>,
    settings: Option<Res<Settings>>,
    defaults: Local<KeyBindings>,
    mut input: ResMut<InputState>,
) {
    let bound = settings.as_deref().map_or(&*defaults, |s| &s.keys);
    let left_keys = [KeyCode::ArrowLeft, bound.key(Action::Left)];
    let right_keys = [KeyCode::ArrowRight, bound.key(Action::Right)];
    let jump_keys = [KeyCode::ArrowUp, bound.key(Action::Jump)];
    let left = keys.any_pressed(left_keys);
    let right = keys.any_pressed(right_keys);
    if input.run_held_off && !left && !right && input.stick_axis == 0.0 {
        input.run_held_off = false;
    }
    input.axis = match (left, right) {
        _ if input.run_held_off => 0.0,
        (true, false) => -1.0,
        (false, true) => 1.0,
        _ => 0.0,
    };
    input.jump_held = keys.any_pressed(jump_keys);
    input.jump_pressed |= keys.any_just_pressed(jump_keys);
    input.restart_pressed |= keys.any_just_pressed(RESTART);
    input.next_level_pressed |= keys.any_just_pressed(NEXT_LEVEL);
    input.confirm_pressed |= keys.any_just_pressed(CONFIRM);
    input.back_pressed |= keys.any_just_pressed(BACK);
    input.board_pressed |= keys.any_just_pressed(BOARD);
    if input.key_pressed.is_none() {
        input.key_pressed = keys.get_just_pressed().next().copied();
    }
    // W/S move between rows and Space confirms. A run binding must not also change
    // the newly selected value or move the cursor before confirming.
    let horizontal = |bindings: [KeyCode; 2]| {
        bindings.into_iter().any(|key| {
            !matches!(key, KeyCode::KeyW | KeyCode::KeyS | KeyCode::Space) && keys.just_pressed(key)
        })
    };
    let nav = IVec2::new(
        i32::from(horizontal(right_keys)) - i32::from(horizontal(left_keys)),
        i32::from(keys.any_just_pressed([KeyCode::ArrowUp, KeyCode::KeyW]))
            - i32::from(keys.any_just_pressed([KeyCode::ArrowDown, KeyCode::KeyS])),
    );
    if nav != IVec2::ZERO {
        input.nav = nav;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_shortcuts_still_run_in_game_and_other_bindings_still_navigate() {
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Settings>()
            .init_resource::<InputState>()
            .add_systems(Update, read_keyboard);
        for (key, nav) in [
            (KeyCode::Space, IVec2::ZERO),
            (KeyCode::KeyW, IVec2::Y),
            (KeyCode::KeyS, IVec2::NEG_Y),
            (KeyCode::KeyJ, IVec2::NEG_X),
        ] {
            assert!(
                app.world_mut()
                    .resource_mut::<Settings>()
                    .keys
                    .bind(Action::Left, key)
            );
            let mut keys = ButtonInput::default();
            keys.press(key);
            app.insert_resource(keys)
                .insert_resource(InputState::default());
            app.update();
            let input = app.world().resource::<InputState>();
            assert_eq!(input.axis, -1.0);
            assert_eq!(input.confirm_pressed, key == KeyCode::Space);
            assert_eq!(input.nav, nav, "{key:?}");
        }
    }
}
