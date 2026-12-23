//! The quests screen (M13): opened from the title, it only shows today's quests and the
//! streak (`ui::quest_view`). The button in its top right corner, or Right, goes on to the
//! trophies (`flow::trophies`); Back, Enter or any other tap closes it.

use bevy::prelude::*;

use super::trophies::OPEN_TROPHIES;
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
    let tap = input.tap.take();
    let tapped = tap.is_some();
    let trophies =
        tap.is_some_and(|at| OPEN_TROPHIES.contains(at)) || std::mem::take(&mut input.nav).x > 0;
    let back = std::mem::take(&mut input.back_pressed);
    let confirm = std::mem::take(&mut input.confirm_pressed);
    if trophies && !back {
        overlay.set(Overlay::Trophies);
        sfx.write(Sfx(Cue::MenuPick));
    } else if tapped || back || confirm {
        overlay.set(Overlay::None);
        sfx.write(Sfx(Cue::MenuMove));
    }
}
