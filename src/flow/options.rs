//! The settings screen: sound and music volume, screen shake, hints, the wolf's coat, one
//! remappable key per action, and the touch controls (size, opacity, sides, vibration).
//! Which of those rows a player sees is in `flow::settings_rows`.
//! Changes apply at once; the save plugin stores them because [`Settings`] changed.

use bevy::prelude::*;

use super::hits::settings_row_at;
use super::settings_rows::{SettingsRow, carry_cursor, settings_rows};
use super::{Overlay, clear_presses};
use crate::audio::{Cue, Sfx};
use crate::coats::step_owned;
use crate::player::input::{InputDevice, InputState};
use crate::save::Progress;
use crate::settings::{Action, MAX_TOUCH_STEP, MAX_VOLUME, Settings, WolfSkin};

/// State of the settings screen.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SettingsMenu {
    pub cursor: usize,
    /// Waiting for the new key for this action.
    pub waiting: Option<Action>,
    /// The last key offered can not be bound (menu keys, `R`, arrows).
    pub refused: bool,
    /// The device whose rows are on screen, which `cursor` counts in. It trails
    /// [`InputDevice`] until the end of the frame, so a first touch on a laptop hits the row
    /// the player saw, not the one that moves there.
    pub shown: InputDevice,
}

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Overlay::Settings), (clear_presses, open))
        .add_systems(OnExit(Overlay::Settings), clear_presses)
        .add_systems(
            Update,
            (settings_menu, follow_device)
                .chain()
                .run_if(in_state(Overlay::Settings)),
        );
}

/// Volume after one step left (-1) or right (1).
pub fn step_volume(volume: u8, dx: i32) -> u8 {
    step_within(volume, dx, MAX_VOLUME)
}

/// `value` after one step left (-1) or right (1), kept within `0..=max`.
fn step_within(value: u8, dx: i32, max: u8) -> u8 {
    (i32::from(value) + dx.signum()).clamp(0, i32::from(max)) as u8
}

fn open(mut menu: ResMut<SettingsMenu>, device: Res<InputDevice>) {
    *menu = SettingsMenu {
        shown: *device,
        ..default()
    };
}

/// Swaps the rows when the player changes device while the screen is open.
fn follow_device(mut menu: ResMut<SettingsMenu>, device: Res<InputDevice>) {
    if menu.shown == *device {
        return;
    }
    menu.cursor = carry_cursor(menu.cursor, menu.shown, *device);
    menu.shown = *device;
    // A key can only be awaited on a row that is still there.
    if *device == InputDevice::Touch {
        menu.waiting = None;
        menu.refused = false;
    }
}

fn settings_menu(
    mut input: ResMut<InputState>,
    mut menu: ResMut<SettingsMenu>,
    mut settings: ResMut<Settings>,
    progress: Option<Res<Progress>>,
    mut overlay: ResMut<NextState<Overlay>>,
    mut sfx: MessageWriter<Sfx>,
) {
    let key = input.key_pressed.take();
    let rows = settings_rows(menu.shown);
    // A tap on a row selects it and acts at once: the left half of a value is less, the
    // right half more. While a key is awaited, any tap keeps the old key.
    let mut tapped_side = 0;
    if let Some(at) = input.tap.take() {
        if menu.waiting.is_some() {
            menu.waiting = None;
            menu.refused = false;
            return;
        }
        if let Some((i, side)) = settings_row_at(rows.len(), at) {
            if menu.cursor != i {
                menu.cursor = i;
            }
            match rows.get(i) {
                Some(row) if row.steps() => tapped_side = side,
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
    let moved = super::menus::step_list(menu.cursor, nav.y, rows.len());
    if moved != menu.cursor {
        menu.cursor = moved;
        sfx.write(Sfx(Cue::MenuMove));
    }
    let row = rows.get(menu.cursor).copied();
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
        Some(SettingsRow::Hints) if nav.x != 0 || confirm => {
            settings.hints = !settings.hints;
            sfx.write(Sfx(Cue::MenuPick));
        }
        Some(SettingsRow::Skin) if nav.x != 0 || confirm => {
            // Enter steps forward, so a keyboard-only player can cycle the coats too. Only
            // owned coats (M17); the COATS screen shows the others.
            let dx = if nav.x != 0 { nav.x } else { 1 };
            settings.skin = match progress.as_deref() {
                Some(progress) => step_owned(settings.skin, dx, progress),
                None => WolfSkin::Grey,
            };
            sfx.write(Sfx(Cue::MenuMove));
        }
        Some(SettingsRow::TouchSize) if nav.x != 0 => {
            let size = step_within(settings.touch.size, nav.x, MAX_TOUCH_STEP);
            if size != settings.touch.size {
                settings.touch.size = size;
                sfx.write(Sfx(Cue::MenuMove));
            }
        }
        Some(SettingsRow::TouchOpacity) if nav.x != 0 => {
            let opacity = step_within(settings.touch.opacity, nav.x, MAX_TOUCH_STEP);
            if opacity != settings.touch.opacity {
                settings.touch.opacity = opacity;
                sfx.write(Sfx(Cue::MenuMove));
            }
        }
        Some(SettingsRow::TouchSwap) if nav.x != 0 || confirm => {
            settings.touch.swap = !settings.touch.swap;
            sfx.write(Sfx(Cue::MenuPick));
        }
        Some(SettingsRow::Vibrate) if nav.x != 0 || confirm => {
            settings.touch.vibrate = !settings.touch.vibrate;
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

    #[test]
    fn touch_steps_stop_at_small_and_large() {
        assert_eq!(step_within(0, -1, MAX_TOUCH_STEP), 0);
        assert_eq!(step_within(1, 1, MAX_TOUCH_STEP), 2);
        assert_eq!(
            step_within(MAX_TOUCH_STEP, 1, MAX_TOUCH_STEP),
            MAX_TOUCH_STEP
        );
    }
}
