//! The quests screen (M13) and the coats screen (M17): opened from the title, they only
//! show today's quests and the streak (`ui::quest_view`) or the coats (`ui::coats_view`).
//! Back, Enter or any tap closes them.

use bevy::prelude::*;

use super::{Overlay, clear_presses};
use crate::audio::{Cue, Sfx};
use crate::player::input::InputState;

pub(super) fn plugin(app: &mut App) {
    for screen in [Overlay::Quests, Overlay::Coats] {
        app.add_systems(OnEnter(screen), clear_presses)
            .add_systems(OnExit(screen), clear_presses)
            .add_systems(Update, close.run_if(in_state(screen)));
    }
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
