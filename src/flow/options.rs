//! The settings screen: sound and music volume, screen shake, and one remappable key per
//! action.
//! Changes apply at once; the save plugin stores them because [`Settings`] changed.

use bevy::prelude::*;

use super::hits::settings_row_at;
use super::{Overlay, clear_presses};
use crate::audio::{Cue, Sfx};
use crate::player::input::InputState;
use crate::settings::{Action, MAX_VOLUME, Settings};

/// One line of the settings screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsRow {
    /// Left and right step the sound effect volume; 0 is mute.
    Volume,
    /// Left and right step the music volume; 0 is off.
    Music,
    /// Left, right, or Enter toggles.
    Shake,
    /// Enter, then the new key.
    Key(Action),
    Back,
}

pub const SETTINGS_ROWS: [SettingsRow; 7] = [
    SettingsRow::Volume,
    SettingsRow::Music,
    SettingsRow::Shake,
    SettingsRow::Key(Action::Left),
    SettingsRow::Key(Action::Right),
    SettingsRow::Key(Action::Jump),
    SettingsRow::Back,
];

/// State of the settings screen.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SettingsMenu {
    pub cursor: usize,
    /// Waiting for the new key for this action.
    pub waiting: Option<Action>,
    /// The last key offered can not be bound (menu keys, `R`, arrows).
    pub refused: bool,
}

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Overlay::Settings), (clear_presses, open))
        .add_systems(OnExit(Overlay::Settings), clear_presses)
        .add_systems(Update, settings_menu.run_if(in_state(Overlay::Settings)));
}

/// Volume after one step left (-1) or right (1).
pub fn step_volume(volume: u8, dx: i32) -> u8 {
    (i32::from(volume) + dx.signum()).clamp(0, i32::from(MAX_VOLUME)) as u8
}

fn open(mut menu: ResMut<SettingsMenu>) {
    *menu = SettingsMenu::default();
}

fn settings_menu(
    mut input: ResMut<InputState>,
    mut menu: ResMut<SettingsMenu>,
    mut settings: ResMut<Settings>,
    mut overlay: ResMut<NextState<Overlay>>,
    mut sfx: MessageWriter<Sfx>,
) {
    let key = input.key_pressed.take();
    // A tap on a row selects it and acts at once: the left half of a value is less, the
    // right half more. While a key is awaited, any tap keeps the old key.
    let mut tapped_side = 0;
    if let Some(at) = input.tap.take() {
        if menu.waiting.is_some() {
            menu.waiting = None;
            menu.refused = false;
            return;
        }
        if let Some((i, side)) = settings_row_at(SETTINGS_ROWS.len(), at) {
            if menu.cursor != i {
                menu.cursor = i;
            }
            match SETTINGS_ROWS.get(i) {
                Some(SettingsRow::Volume | SettingsRow::Music | SettingsRow::Shake) => {
                    tapped_side = side;
                }
                _ => input.confirm_pressed = true,
            }
        }
    }
    if let Some(action) = menu.waiting {
        // The key also shows up as a confirm, a move, or a jump. It is only the new key.
        input.clear_presses();
        match key {
            Some(KeyCode::Escape) => {
                menu.waiting = None;
                menu.refused = false;
            }
            Some(key) if settings.keys.bind(action, key) => {
                menu.waiting = None;
                menu.refused = false;
                sfx.write(Sfx(Cue::MenuPick));
            }
            Some(_) => menu.refused = true,
            None => {}
        }
        return;
    }

    if std::mem::take(&mut input.back_pressed) {
        overlay.set(Overlay::None);
        return;
    }
    let mut nav = std::mem::take(&mut input.nav);
    if tapped_side != 0 {
        nav = IVec2::new(tapped_side, 0);
    }
    let moved = super::menus::step_list(menu.cursor, nav.y, SETTINGS_ROWS.len());
    if moved != menu.cursor {
        menu.cursor = moved;
        sfx.write(Sfx(Cue::MenuMove));
    }
    let row = SETTINGS_ROWS.get(menu.cursor).copied();
    let confirm = std::mem::take(&mut input.confirm_pressed);
    match row {
        Some(SettingsRow::Volume) if nav.x != 0 => {
            let volume = step_volume(settings.volume, nav.x);
            if volume != settings.volume {
                settings.volume = volume;
                // Plays at the new volume, so the player hears what they picked.
                sfx.write(Sfx(Cue::MenuMove));
            }
        }
        Some(SettingsRow::Music) if nav.x != 0 => {
            // The theme itself is the feedback: it gets louder or softer at once.
            settings.music = step_volume(settings.music, nav.x);
        }
        Some(SettingsRow::Shake) if nav.x != 0 || confirm => {
            settings.shake = !settings.shake;
            sfx.write(Sfx(Cue::MenuPick));
        }
        Some(SettingsRow::Key(action)) if confirm => {
            menu.waiting = Some(action);
            menu.refused = false;
        }
        Some(SettingsRow::Back) if confirm => {
            overlay.set(Overlay::None);
            sfx.write(Sfx(Cue::MenuPick));
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn volume_steps_and_stops_at_mute_and_full() {
        assert_eq!(step_volume(5, 1), 6);
        assert_eq!(step_volume(5, -1), 4);
        assert_eq!(step_volume(0, -1), 0);
        assert_eq!(step_volume(MAX_VOLUME, 1), MAX_VOLUME);
    }
}
