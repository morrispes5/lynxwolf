//! The settings screen: one row per setting, the value on the right, a volume bar.

use bevy::prelude::*;
use bevy::sprite::Anchor;

use super::menu::text;
use super::screens::{SETTINGS_Z, SettingsRoot, backdrop, hint, icon, new_root};
use crate::art::skins::preview_key;
use crate::art::{Art, ICON_SOUND};
use crate::camera::MainCamera;
use crate::config::palette;
use crate::flow::hits::{SETTINGS_PANEL_HALF as PANEL_HALF, settings_row_y};
use crate::flow::{SettingsMenu, SettingsRow, settings_rows};
use crate::settings::{MAX_VOLUME, Settings, WolfSkin, key_label};

/// The value column of a settings row.
fn value_text(row: SettingsRow, settings: &Settings, menu: &SettingsMenu) -> String {
    match row {
        SettingsRow::Volume if settings.volume == 0 => "MUTE".into(),
        SettingsRow::Volume => String::new(),
        SettingsRow::Music if settings.music == 0 => "OFF".into(),
        SettingsRow::Music => String::new(),
        SettingsRow::Shake if settings.shake => "ON".into(),
        SettingsRow::Shake => "OFF".into(),
        SettingsRow::Hints if settings.hints => "ON".into(),
        SettingsRow::Hints => "OFF".into(),
        SettingsRow::Skin => format!("< {} >", settings.skin.label()),
        SettingsRow::Key(action) if menu.waiting == Some(action) => "PRESS A KEY".into(),
        SettingsRow::Key(action) => key_label(settings.keys.key(action)).into(),
        SettingsRow::TouchSize => step_name(settings.touch.size, ["SMALL", "MEDIUM", "LARGE"]),
        SettingsRow::TouchOpacity => step_name(settings.touch.opacity, ["LOW", "MEDIUM", "HIGH"]),
        SettingsRow::TouchSwap if settings.touch.swap => "STICK RIGHT".into(),
        SettingsRow::TouchSwap => "STICK LEFT".into(),
        SettingsRow::Vibrate if settings.touch.vibrate => "ON".into(),
        SettingsRow::Vibrate => "OFF".into(),
        SettingsRow::Back => String::new(),
    }
}

/// What the coat row's hint says: the worn coat's skill, or where to find more.
pub fn coat_hint(coat: WolfSkin) -> String {
    match coat.skill() {
        Some(skill) => format!("{}: {}", skill.name(), skill.effect()),
        None => "NO SKILL. MORE COATS ARE HIDDEN IN THE STAGES: TITLE > COATS".to_owned(),
    }
}

/// The name of a touch setting step (0, 1, 2); out of range reads as the last.
fn step_name(step: u8, names: [&str; 3]) -> String {
    names[usize::from(step.min(2))].into()
}

fn row_label(row: SettingsRow) -> String {
    match row {
        SettingsRow::Volume => "SOUND".into(),
        SettingsRow::Music => "MUSIC".into(),
        SettingsRow::Shake => "SCREEN SHAKE".into(),
        SettingsRow::Hints => "HINTS".into(),
        SettingsRow::Skin => "WOLF COAT".into(),
        SettingsRow::Key(action) => action.label().into(),
        SettingsRow::TouchSize => "TOUCH CONTROL SIZE".into(),
        SettingsRow::TouchOpacity => "TOUCH CONTROL OPACITY".into(),
        SettingsRow::TouchSwap => "TOUCH SIDES".into(),
        SettingsRow::Vibrate => "VIBRATION".into(),
        SettingsRow::Back => "BACK".into(),
    }
}

pub(super) fn draw_settings(
    mut commands: Commands,
    menu: Res<SettingsMenu>,
    settings: Res<Settings>,
    art: Option<Res<Art>>,
    cameras: Query<Entity, With<MainCamera>>,
    roots: Query<Entity, With<SettingsRoot>>,
) {
    if !menu.is_changed() && !settings.is_changed() && !roots.is_empty() {
        return;
    }
    let Some(camera) = cameras.iter().next() else {
        return;
    };
    let root = new_root(
        &mut commands,
        camera,
        &roots,
        (Name::new("Settings"), SettingsRoot),
        SETTINGS_Z,
    );
    commands.entity(root).with_children(|root| {
        // Opaque: text from the screen underneath would show through the hint line.
        root.spawn(backdrop(1.0));
        root.spawn(text(
            "SETTINGS",
            3,
            palette::SHEEP_WHITE,
            Anchor::CENTER,
            Vec2::new(0.0, 98.0),
        ));
        let rows = settings_rows(menu.shown);
        for (i, row) in rows.iter().enumerate() {
            let y = settings_row_y(i);
            let selected = i == menu.cursor;
            if selected {
                root.spawn((
                    Sprite::from_color(palette::STONE, Vec2::new(PANEL_HALF * 2.0 + 16.0, 14.0)),
                    Transform::from_xyz(0.0, y, 0.5),
                ));
            }
            let color = if selected {
                palette::AMBER
            } else {
                palette::WOLF_GREY
            };
            root.spawn(text(
                row_label(*row),
                1,
                color,
                Anchor::CENTER_LEFT,
                Vec2::new(-PANEL_HALF, y),
            ));
            root.spawn(text(
                value_text(*row, &settings, &menu),
                1,
                palette::SHEEP_WHITE,
                Anchor::CENTER_RIGHT,
                Vec2::new(PANEL_HALF, y),
            ));
            let level = match row {
                SettingsRow::Volume => settings.volume,
                SettingsRow::Music => settings.music,
                _ => 0,
            };
            if *row == SettingsRow::Skin {
                // The coat itself, standing just right of the panel. Looked up by a key no
                // coat change re-points: the base keys may still show the last coat here.
                let key = preview_key(settings.skin);
                if let Some(image) = art.as_deref().and_then(|a| a.get(&key)) {
                    root.spawn((
                        Sprite::from_image(image),
                        Transform::from_xyz(PANEL_HALF + 22.0, y + 1.0, 1.0),
                    ));
                }
            }
            if level > 0 {
                spawn_volume_bar(root, level, y);
                // A speaker left of the row while it makes sound.
                let at = Vec2::new(-PANEL_HALF - 14.0, y);
                if let Some(speaker) = icon(art.as_deref(), ICON_SOUND, at) {
                    root.spawn(speaker);
                }
            }
        }
        let (keys, touch) = if menu.waiting.is_some() && menu.refused {
            (
                "THAT KEY IS TAKEN BY THE MENUS. TRY ANOTHER, OR ESC.",
                "THAT KEY IS TAKEN. TRY ANOTHER, OR TAP TO KEEP THE OLD ONE.",
            )
        } else if menu.waiting.is_some() {
            (
                "PRESS THE NEW KEY, OR ESC TO KEEP THE OLD ONE.",
                "PRESS THE NEW KEY, OR TAP TO KEEP THE OLD ONE.",
            )
        } else {
            (
                "ARROWS: MOVE AND CHANGE   ENTER: PICK   ESC: BACK",
                "TAP A ROW. LEFT HALF: LESS, RIGHT HALF: MORE.",
            )
        };
        // On the coat row, the coat's skill (M17) instead of the keys.
        if rows.get(menu.cursor) == Some(&SettingsRow::Skin) && menu.waiting.is_none() {
            let line = coat_hint(settings.skin);
            hint(root, &line, &line);
            return;
        }
        hint(root, keys, touch);
    });
}

/// One block per volume step, filled up to the current volume.
fn spawn_volume_bar(root: &mut ChildSpawnerCommands, volume: u8, y: f32) {
    let step = 8.0;
    for i in 0..MAX_VOLUME {
        let x = PANEL_HALF - 3.0 - f32::from(MAX_VOLUME - 1 - i) * step;
        let color = if i < volume {
            palette::AMBER
        } else {
            palette::NIGHT_FOG
        };
        root.spawn((
            Sprite::from_color(color, Vec2::new(6.0, 8.0)),
            Transform::from_xyz(x, y, 1.0),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::font::has_glyph;

    #[test]
    fn every_coat_hint_fits_the_font_and_the_screen() {
        for coat in WolfSkin::ALL {
            let line = coat_hint(coat);
            assert!(line.chars().all(has_glyph), "{line}");
            assert!(line.len() * 6 <= 470, "{line}");
        }
    }
}
