//! Portable backup instructions and the restore confirmation, with shared tap targets.

use super::menu::text;
use super::screens::{SETTINGS_Z, backdrop, hint, new_root};
use crate::camera::MainCamera;
use crate::config::palette;
use crate::flow::{Overlay, backup::BackupMenu};
use crate::save::Progress;
use crate::shop::Purse;
use bevy::prelude::*;
use bevy::sprite::Anchor;

#[derive(Component)]
struct BackupRoot;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, draw.run_if(in_state(Overlay::Backup)))
        .add_systems(OnExit(Overlay::Backup), close);
}

fn close(mut commands: Commands, roots: Query<Entity, With<BackupRoot>>) {
    for root in &roots {
        commands.entity(root).despawn();
    }
}

#[cfg(target_os = "android")]
const HELP: [&str; 2] = [
    "EXPORT COPIES A CODE. SAVE IT IN A PRIVATE NOTE.",
    "TO IMPORT COPY THE CODE FIRST. CLIPBOARD CAN EXPIRE.",
];
#[cfg(target_arch = "wasm32")]
const HELP: [&str; 2] = [
    "EXPORT AND COPY THE CODE TO A PRIVATE NOTE.",
    "PASTE THE WHOLE CODE TO IMPORT.",
];
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
const HELP: [&str; 2] = [
    "EXPORT REPLACES LYNXWOLF-BACKUP.TXT IN THE GAME FOLDER.",
    "COPY IT SOMEWHERE SAFE. IMPORT READS THE SAME FILE.",
];

fn draw(
    mut commands: Commands,
    menu: Res<BackupMenu>,
    progress: Res<Progress>,
    purse: Res<Purse>,
    cameras: Query<Entity, With<MainCamera>>,
    roots: Query<Entity, With<BackupRoot>>,
) {
    if !menu.is_changed() && !roots.is_empty() {
        return;
    }
    let Some(camera) = cameras.iter().next() else {
        return;
    };
    let root = new_root(&mut commands, camera, &roots, BackupRoot, SETTINGS_Z);
    commands.entity(root).with_children(|root| {
        root.spawn(backdrop(1.0));
        let mut line = |s: &str, y: f32, scale, color| {
            root.spawn(text(s, scale, color, Anchor::CENTER, Vec2::new(0.0, y)));
        };
        let white = palette::SHEEP_WHITE;
        let amber = palette::AMBER;
        if let Some(data) = &menu.pending {
            line("REPLACE SAVE?", 105.0, 2, amber);
            line(
                &format!(
                    "NOW     STAGE {}     COINS {}     PAGES {}",
                    progress.unlocked_stage,
                    purse.coins,
                    progress.secrets.len()
                ),
                72.0,
                1,
                white,
            );
            line(
                &format!(
                    "BACKUP  STAGE {}     COINS {}     PAGES {}",
                    data.unlocked_stage,
                    data.purse.coins,
                    data.secrets.len()
                ),
                51.0,
                1,
                amber,
            );
            line(
                &format!(
                    "PLAYER  {}",
                    if data.records.player_name.is_empty() {
                        "-"
                    } else {
                        &data.records.player_name
                    }
                ),
                30.0,
                1,
                white,
            );
            line("ALL PROGRESS AND SETTINGS WILL BE REPLACED.", 8.0, 1, white);
            line("ONE PREVIOUS SAVE IS KEPT ON THIS DEVICE.", -88.0, 1, white);
        } else {
            line("SAVE BACKUP", 108.0, 2, amber);
            line(HELP[0], 80.0, 1, white);
            line(HELP[1], 65.0, 1, white);
            line(menu.message, -83.0, 1, amber);
        }
        for (i, label) in menu.rows().iter().enumerate() {
            let hit = menu.hit(i);
            let selected = menu.cursor == i;
            root.spawn((
                Sprite::from_color(
                    if selected { amber } else { palette::STONE },
                    hit.half * 2.0,
                ),
                Transform::from_translation(hit.center.extend(0.5)),
            ));
            root.spawn(text(
                *label,
                1,
                if selected { palette::CHARCOAL } else { white },
                Anchor::CENTER,
                hit.center,
            ));
        }
        hint(
            root,
            "ARROWS: MOVE   ENTER: PICK   ESC: BACK",
            "TAP TO PICK",
        );
    });
}
