//! Player settings: sound and music volume, screen shake, hints, the wolf's coat, the
//! remappable keys and the touch controls. Saved with the progress (`save.rs`); edited on the settings screen
//! (`flow::options`).

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

mod skin;
mod touch;
pub use skin::WolfSkin;
pub use touch::{MAX_TOUCH_STEP, TouchSettings};

/// Highest volume step. Volume runs 0..=`MAX_VOLUME` so the settings screen can show it
/// as a short bar and arrow keys move it one step at a time.
pub const MAX_VOLUME: u8 = 10;

/// Everything the settings screen changes.
#[derive(Resource, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(default)]
pub struct Settings {
    /// Sound effects. 0 is silent, [`MAX_VOLUME`] is full.
    pub volume: u8,
    /// The background theme, on the same scale. Added in save version 4.
    pub music: u8,
    /// Shake the camera when the wolf dies. Off for players who get motion sick.
    pub shake: bool,
    pub keys: KeyBindings,
    /// The on-screen controls on phones. Added in save version 5.
    pub touch: TouchSettings,
    /// A one-line hint after the same trap kills the wolf three times. Added in save
    /// version 6.
    pub hints: bool,
    /// The wolf's coat. Added in save version 7.
    pub skin: WolfSkin,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            volume: 7,
            music: 7,
            shake: true,
            keys: KeyBindings::default(),
            touch: TouchSettings::default(),
            hints: true,
            skin: WolfSkin::Grey,
        }
    }
}

impl Settings {
    /// Sound effect volume as a gain factor, 0.0 to 1.0.
    pub fn gain(&self) -> f32 {
        step_gain(self.volume)
    }

    /// Music volume as a gain factor, 0.0 to 1.0.
    pub fn music_gain(&self) -> f32 {
        step_gain(self.music)
    }
}

fn step_gain(step: u8) -> f32 {
    f32::from(step.min(MAX_VOLUME)) / f32::from(MAX_VOLUME)
}

/// An action the player can rebind. The arrow keys always work as well, so a bad binding
/// can never lock anyone out of the game or the menus.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    Left,
    Right,
    Jump,
}

impl Action {
    pub const ALL: [Action; 3] = [Action::Left, Action::Right, Action::Jump];

    pub fn label(self) -> &'static str {
        match self {
            Action::Left => "LEFT",
            Action::Right => "RIGHT",
            Action::Jump => "JUMP",
        }
    }
}

/// The remappable key of each action, stored by name (see [`KEYS`]) so the save stays
/// readable and does not depend on Bevy's serialization of `KeyCode`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(default)]
pub struct KeyBindings {
    pub left: String,
    pub right: String,
    pub jump: String,
}

impl Default for KeyBindings {
    fn default() -> Self {
        Self {
            left: "KeyA".into(),
            right: "KeyD".into(),
            jump: "Space".into(),
        }
    }
}

impl KeyBindings {
    fn slot(&mut self, action: Action) -> &mut String {
        match action {
            Action::Left => &mut self.left,
            Action::Right => &mut self.right,
            Action::Jump => &mut self.jump,
        }
    }

    /// The key bound to `action`. An unknown name (a hand-edited save) falls back to the
    /// default, so the action still has a key.
    pub fn key(&self, action: Action) -> KeyCode {
        key_from_name(self.slot_name(action))
            .or_else(|| key_from_name(KeyBindings::default().slot_name(action)))
            .unwrap_or(KeyCode::Space)
    }

    fn slot_name(&self, action: Action) -> &str {
        match action {
            Action::Left => &self.left,
            Action::Right => &self.right,
            Action::Jump => &self.jump,
        }
    }

    /// Binds `key` to `action`. If another action had that key, the two swap keys, so no
    /// key ever does two things. Returns false (and changes nothing) for keys that cannot
    /// be bound.
    pub fn bind(&mut self, action: Action, key: KeyCode) -> bool {
        let Some(name) = key_name(key) else {
            return false;
        };
        let old = self.slot_name(action).to_owned();
        for other in Action::ALL {
            if other != action && self.slot_name(other) == name {
                *self.slot(other) = old.clone();
            }
        }
        *self.slot(action) = name.to_owned();
        true
    }
}

/// Keys that can be bound: (save name, label drawn by the bitmap font). Escape cancels a
/// rebind, Enter confirms in menus, R restarts, L opens the leaderboard and Tab is a dev
/// shortcut, so none of them is offered; the arrow keys are always bound already.
const KEYS: &[(KeyCode, &str, &str)] = &[
    (KeyCode::KeyA, "KeyA", "A"),
    (KeyCode::KeyB, "KeyB", "B"),
    (KeyCode::KeyC, "KeyC", "C"),
    (KeyCode::KeyD, "KeyD", "D"),
    (KeyCode::KeyE, "KeyE", "E"),
    (KeyCode::KeyF, "KeyF", "F"),
    (KeyCode::KeyG, "KeyG", "G"),
    (KeyCode::KeyH, "KeyH", "H"),
    (KeyCode::KeyI, "KeyI", "I"),
    (KeyCode::KeyJ, "KeyJ", "J"),
    (KeyCode::KeyK, "KeyK", "K"),
    (KeyCode::KeyM, "KeyM", "M"),
    (KeyCode::KeyN, "KeyN", "N"),
    (KeyCode::KeyO, "KeyO", "O"),
    (KeyCode::KeyP, "KeyP", "P"),
    (KeyCode::KeyQ, "KeyQ", "Q"),
    (KeyCode::KeyS, "KeyS", "S"),
    (KeyCode::KeyT, "KeyT", "T"),
    (KeyCode::KeyU, "KeyU", "U"),
    (KeyCode::KeyV, "KeyV", "V"),
    (KeyCode::KeyW, "KeyW", "W"),
    (KeyCode::KeyX, "KeyX", "X"),
    (KeyCode::KeyY, "KeyY", "Y"),
    (KeyCode::KeyZ, "KeyZ", "Z"),
    (KeyCode::Digit0, "Digit0", "0"),
    (KeyCode::Digit1, "Digit1", "1"),
    (KeyCode::Digit2, "Digit2", "2"),
    (KeyCode::Digit3, "Digit3", "3"),
    (KeyCode::Digit4, "Digit4", "4"),
    (KeyCode::Digit5, "Digit5", "5"),
    (KeyCode::Digit6, "Digit6", "6"),
    (KeyCode::Digit7, "Digit7", "7"),
    (KeyCode::Digit8, "Digit8", "8"),
    (KeyCode::Digit9, "Digit9", "9"),
    (KeyCode::Space, "Space", "SPACE"),
    (KeyCode::ShiftLeft, "ShiftLeft", "L SHIFT"),
    (KeyCode::ShiftRight, "ShiftRight", "R SHIFT"),
    (KeyCode::ControlLeft, "ControlLeft", "L CTRL"),
    (KeyCode::ControlRight, "ControlRight", "R CTRL"),
    (KeyCode::AltLeft, "AltLeft", "L ALT"),
    (KeyCode::AltRight, "AltRight", "R ALT"),
    (KeyCode::Comma, "Comma", ","),
    (KeyCode::Period, "Period", "."),
    (KeyCode::Slash, "Slash", "/"),
    (KeyCode::Minus, "Minus", "-"),
];

/// Save name of a bindable key.
pub fn key_name(key: KeyCode) -> Option<&'static str> {
    KEYS.iter().find(|(k, _, _)| *k == key).map(|(_, n, _)| *n)
}

/// The key with this save name, if it is bindable.
pub fn key_from_name(name: &str) -> Option<KeyCode> {
    KEYS.iter().find(|(_, n, _)| *n == name).map(|(k, _, _)| *k)
}

/// What the settings screen shows for a key.
pub fn key_label(key: KeyCode) -> &'static str {
    KEYS.iter()
        .find(|(k, _, _)| *k == key)
        .map_or("?", |(_, _, label)| *label)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_wasd_style_with_space() {
        let keys = KeyBindings::default();
        assert_eq!(keys.key(Action::Left), KeyCode::KeyA);
        assert_eq!(keys.key(Action::Right), KeyCode::KeyD);
        assert_eq!(keys.key(Action::Jump), KeyCode::Space);
    }

    #[test]
    fn binding_a_taken_key_swaps() {
        let mut keys = KeyBindings::default();
        assert!(keys.bind(Action::Jump, KeyCode::KeyA));
        assert_eq!(keys.key(Action::Jump), KeyCode::KeyA);
        assert_eq!(
            keys.key(Action::Left),
            KeyCode::Space,
            "left took jump's old key"
        );
    }

    #[test]
    fn reserved_keys_cannot_be_bound() {
        let mut keys = KeyBindings::default();
        for key in [KeyCode::Escape, KeyCode::Enter, KeyCode::KeyR, KeyCode::Tab] {
            assert!(!keys.bind(Action::Jump, key));
        }
        assert_eq!(keys, KeyBindings::default());
    }

    #[test]
    fn unknown_names_fall_back_to_defaults() {
        let keys = KeyBindings {
            left: "Banana".into(),
            ..default()
        };
        assert_eq!(keys.key(Action::Left), KeyCode::KeyA);
    }

    #[test]
    fn names_round_trip_and_labels_use_the_font() {
        for (key, name, label) in KEYS {
            assert_eq!(key_from_name(name), Some(*key));
            assert!(
                label
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || " ,./-".contains(c))
            );
        }
    }

    #[test]
    fn gain_follows_volume() {
        let mut s = Settings {
            volume: 0,
            ..Settings::default()
        };
        assert_eq!(s.gain(), 0.0);
        s.volume = MAX_VOLUME;
        assert_eq!(s.gain(), 1.0);
        assert_eq!(s.music_gain(), 0.7, "music has its own volume");
        s.music = 0;
        assert_eq!(s.music_gain(), 0.0);
        assert_eq!(s.gain(), 1.0);
    }
}
