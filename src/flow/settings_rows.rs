//! The rows of the settings screen, and which of them each input device is shown: keys
//! only do something for a keyboard, while a laptop may still have a touch screen.

use crate::player::input::InputDevice;
use crate::settings::Action;

/// One line of the settings screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsRow {
    /// Left and right step the sound effect volume; 0 is mute.
    Volume,
    /// Left and right step the music volume; 0 is off.
    Music,
    /// Left, right, or Enter toggles.
    Shake,
    /// Left, right, or Enter toggles the hints after repeated deaths.
    Hints,
    /// Left and right step through the wolf's coats.
    Skin,
    /// Enter, then the new key.
    Key(Action),
    /// Left and right step the touch controls' size: small, medium, large.
    TouchSize,
    /// Left and right step how solid the touch controls are over the play area.
    TouchOpacity,
    /// Left, right, or Enter puts the stick on the other side.
    TouchSwap,
    /// Left, right, or Enter toggles the buzz on a death and a catch.
    Vibrate,
    Back,
}

impl SettingsRow {
    /// Rows changed by left and right, where a tap on the left half means less.
    pub(super) fn steps(self) -> bool {
        matches!(
            self,
            SettingsRow::Volume
                | SettingsRow::Music
                | SettingsRow::Shake
                | SettingsRow::Hints
                | SettingsRow::Skin
                | SettingsRow::TouchSize
                | SettingsRow::TouchOpacity
                | SettingsRow::TouchSwap
                | SettingsRow::Vibrate
        )
    }
}

pub const SETTINGS_ROWS: [SettingsRow; 13] = [
    SettingsRow::Volume,
    SettingsRow::Music,
    SettingsRow::Shake,
    SettingsRow::Hints,
    SettingsRow::Skin,
    SettingsRow::Key(Action::Left),
    SettingsRow::Key(Action::Right),
    SettingsRow::Key(Action::Jump),
    SettingsRow::TouchSize,
    SettingsRow::TouchOpacity,
    SettingsRow::TouchSwap,
    SettingsRow::Vibrate,
    SettingsRow::Back,
];

/// Touch players have no keys to remap.
const SETTINGS_ROWS_TOUCH: [SettingsRow; 10] = [
    SettingsRow::Volume,
    SettingsRow::Music,
    SettingsRow::Shake,
    SettingsRow::Hints,
    SettingsRow::Skin,
    SettingsRow::TouchSize,
    SettingsRow::TouchOpacity,
    SettingsRow::TouchSwap,
    SettingsRow::Vibrate,
    SettingsRow::Back,
];

/// The settings rows for `device`, top to bottom.
pub fn settings_rows(device: InputDevice) -> &'static [SettingsRow] {
    match device {
        InputDevice::Keyboard => &SETTINGS_ROWS,
        InputDevice::Touch => &SETTINGS_ROWS_TOUCH,
    }
}

/// Where the cursor on row `at` of `from` belongs in `to`: on the same row, or on the next
/// one down that `to` also has.
pub(super) fn carry_cursor(at: usize, from: InputDevice, to: InputDevice) -> usize {
    let new = settings_rows(to);
    settings_rows(from)
        .iter()
        .skip(at)
        .find_map(|row| new.iter().position(|r| r == row))
        .unwrap_or(new.len() - 1)
}
