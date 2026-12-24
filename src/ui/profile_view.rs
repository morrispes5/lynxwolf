//! The title's local player name, with the same touch keyboard as the board.

use super::board_view::spawn_keyboard;
use super::menu::text;
use super::screens::{SETTINGS_Z, backdrop, hint, new_root};
use crate::camera::MainCamera;
use crate::config::palette;
use crate::flow::{Overlay, profile::ProfileMenu};
use bevy::prelude::*;
use bevy::sprite::Anchor;
use lynxwolf_api::rules::NICKNAME_MAX;

#[derive(Component)]
struct ProfileRoot;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, draw.run_if(in_state(Overlay::Profile)))
        .add_systems(OnExit(Overlay::Profile), close);
}

fn close(mut commands: Commands, roots: Query<Entity, With<ProfileRoot>>) {
    for root in &roots {
        commands.entity(root).despawn();
    }
}

fn draw(
    mut commands: Commands,
    menu: Res<ProfileMenu>,
    cameras: Query<Entity, With<MainCamera>>,
    roots: Query<Entity, With<ProfileRoot>>,
) {
    if !menu.is_changed() && !roots.is_empty() {
        return;
    }
    let Some(camera) = cameras.iter().next() else {
        return;
    };
    let root = new_root(&mut commands, camera, &roots, ProfileRoot, SETTINGS_Z);
    commands.entity(root).with_children(|root| {
        root.spawn(backdrop(1.0));
        let blanks = ".".repeat(NICKNAME_MAX.saturating_sub(menu.draft.len()));
        let field = format!("{}{blanks}", menu.draft);
        for (label, y, scale, color) in [
            ("PLAYER NAME", 108.0, 2, palette::SHEEP_WHITE),
            ("SAVED ON THIS DEVICE ONLY", 88.0, 1, palette::WOLF_GREY),
            (field.as_str(), 65.0, 2, palette::AMBER),
            (
                "3 TO 10 CHARACTERS   A-Z   0-9   -",
                -49.0,
                1,
                palette::WOLF_GREY,
            ),
            (
                "SAVE AN EMPTY NAME TO CLEAR IT",
                -66.0,
                1,
                palette::WOLF_GREY,
            ),
            (
                menu.error.as_deref().unwrap_or(""),
                -91.0,
                1,
                palette::AMBER,
            ),
        ] {
            root.spawn(text(label, scale, color, Anchor::CENTER, Vec2::new(0.0, y)));
        }
        spawn_keyboard(root, ());
        hint(root, "ENTER: SAVE   ESC: CANCEL", "OK: SAVE   BACK: CANCEL");
    });
}
