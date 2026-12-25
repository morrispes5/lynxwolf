//! A title-only backup menu. Reading a code opens a preview with Cancel selected.

use super::{Overlay, StagePlayed, clear_presses, hits::HitBox, menus::step_list};
use crate::level::LevelLibrary;
use crate::player::input::InputState;
use crate::save::{SaveData, backup, transfer};
use bevy::prelude::*;

#[derive(Resource, Default)]
pub(crate) struct BackupMenu {
    pub cursor: usize,
    pub pending: Option<SaveData>,
    pub message: &'static str,
}

impl BackupMenu {
    pub fn rows(&self) -> &'static [&'static str] {
        if self.pending.is_some() {
            &["CANCEL", "REPLACE SAVE"]
        } else {
            &["EXPORT", "IMPORT", "UNDO LAST RESTORE", "BACK"]
        }
    }

    pub fn hit(&self, row: usize) -> HitBox {
        let y = if self.pending.is_some() { -17.0 } else { 36.0 };
        HitBox::new(
            Vec2::new(0.0, y - 28.0 * row as f32),
            Vec2::new(100.0, 11.0),
        )
    }
}

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<BackupMenu>()
        .add_systems(OnEnter(Overlay::Backup), clear_presses)
        .add_systems(OnExit(Overlay::Backup), (clear_presses, reset))
        .add_systems(Update, edit.run_if(in_state(Overlay::Backup)));
}

fn reset(mut menu: ResMut<BackupMenu>) {
    *menu = BackupMenu::default();
}

fn edit(
    mut commands: Commands,
    mut input: ResMut<InputState>,
    mut menu: ResMut<BackupMenu>,
    mut next: ResMut<NextState<Overlay>>,
) {
    let len = menu.rows().len();
    let tap = input
        .tap
        .and_then(|p| (0..len).find(|i| menu.hit(*i).contains(p)));
    let row = tap.unwrap_or_else(|| step_list(menu.cursor, input.nav.y, len));
    let choose = tap.is_some() || input.confirm_pressed;
    let back = input.back_pressed;
    input.clear_presses();
    if menu.cursor != row {
        menu.cursor = row;
    }
    if back || choose && row == len - 1 && menu.pending.is_none() {
        if menu.pending.is_some() {
            *menu = BackupMenu::default();
        } else {
            next.set(Overlay::None);
        }
    } else if choose {
        if let Some(data) = menu.pending.take() {
            *menu = BackupMenu::default();
            if row == 1 {
                commands.queue(move |world: &mut World| {
                    let msg = match backup::restore(world, data) {
                        Ok(()) => {
                            world.resource_mut::<StagePlayed>().0 = false;
                            "RESTORED. PREVIOUS SAVE KEPT"
                        }
                        Err(reason) => reason,
                    };
                    world.resource_mut::<BackupMenu>().message = msg;
                });
            }
        } else {
            commands.queue(move |world: &mut World| select(world, row));
        }
    }
}

fn select(world: &mut World, row: usize) {
    let last = world.resource::<LevelLibrary>().last_stage_id();
    let result = match row {
        0 => {
            let msg = backup::pack(&backup::snapshot(world))
                .and_then(|code| transfer::export(&code))
                .unwrap_or_else(|e| e);
            world.resource_mut::<BackupMenu>().message = msg;
            return;
        }
        1 => transfer::import().and_then(|code| backup::unpack(&code, last)),
        _ => backup::previous(world, last),
    };
    let mut menu = world.resource_mut::<BackupMenu>();
    match result {
        Ok(data) => {
            menu.pending = Some(data);
            menu.message = "";
            menu.cursor = 0;
        }
        Err(reason) => menu.message = reason,
    }
}
