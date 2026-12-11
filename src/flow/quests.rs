//! The quests screen (M13): opened from the title, it only shows today's quests and the
//! streak (drawn by `ui::quest_view`). Back, Enter or any tap closes it.

use bevy::prelude::*;

use super::{Overlay, clear_presses};
use crate::audio::{Cue, Sfx};
use crate::player::input::InputState;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Overlay::Quests), clear_presses)
        .add_systems(OnExit(Overlay::Quests), clear_presses)
        .add_systems(Update, close.run_if(in_state(Overlay::Quests)));
}

fn close(
    mut input: ResMut<InputState>,
    mut overlay: ResMut<NextState<Overlay>>,
    mut sfx: MessageWriter<Sfx>,
) {
    let tapped = input.tap.take().is_some();
    let back = std::mem::take(&mut input.back_pressed);
    let confirm = std::mem::take(&mut input.confirm_pressed);
    if tapped || back || confirm {
        overlay.set(Overlay::None);
        sfx.write(Sfx(Cue::MenuMove));
    }
}
