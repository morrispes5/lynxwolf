//! The COATS screen's logic (M17), opened from the title: a cursor over the coats, wearing an
//! owned one, and the way out. Drawn by `ui::coats_view`; what a coat does, and what it
//! means for the board, stays in `crate::coats`. This only changes the worn coat.

use bevy::prelude::*;

use super::hits::{Button, HitBox, STAGES_BACK};
use super::menus::step_list;
use super::{Overlay, clear_presses};
use crate::audio::{Cue, Sfx};
use crate::player::input::{InputDevice, InputState};
use crate::save::Progress;
use crate::settings::{Settings, WolfSkin};

/// What the coats screen shows.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CoatsMenu {
    /// The coat under the cursor, as an index into [`WolfSkin::ALL`].
    pub row: usize,
    /// A locked coat was just picked. Cleared when the cursor moves.
    pub locked: bool,
}

// Where things are, shared with the drawing.

/// Center of the first row, and the distance between two.
pub const COAT_TOP: f32 = 70.0;
pub const COAT_STEP: f32 = 24.0;

pub fn coat_row_y(row: usize) -> f32 {
    COAT_TOP - row as f32 * COAT_STEP
}

/// A whole row, from the coat's picture to the end of its line.
pub fn coat_row_box(row: usize) -> HitBox {
    HitBox::new(
        Vec2::new(0.0, coat_row_y(row)),
        Vec2::new(232.0, COAT_STEP / 2.0),
    )
}

/// Drawn for touch players only; keyboard players have Esc.
pub const COATS_BACK: Button = STAGES_BACK;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<CoatsMenu>()
        .add_systems(OnEnter(Overlay::Coats), (clear_presses, open))
        .add_systems(OnExit(Overlay::Coats), clear_presses)
        .add_systems(Update, browse.run_if(in_state(Overlay::Coats)));
}

/// The cursor starts on the coat being worn.
fn open(mut menu: ResMut<CoatsMenu>, settings: Res<Settings>) {
    let row = WolfSkin::ALL.iter().position(|c| *c == settings.skin);
    *menu = CoatsMenu {
        row: row.unwrap_or(0),
        locked: false,
    };
}

fn browse(
    (mut input, device): (ResMut<InputState>, Res<InputDevice>),
    mut menu: ResMut<CoatsMenu>,
    mut settings: ResMut<Settings>,
    progress: Res<Progress>,
    mut overlay: ResMut<NextState<Overlay>>,
    mut sfx: MessageWriter<Sfx>,
) {
    let mut next = *menu;
    let mut pick = std::mem::take(&mut input.confirm_pressed);
    if let Some(at) = input.tap.take() {
        if *device == InputDevice::Touch && COATS_BACK.hit.contains(at) {
            input.back_pressed = true;
        } else if let Some(row) = (0..WolfSkin::ALL.len()).find(|r| coat_row_box(*r).contains(at)) {
            // Wearing costs nothing and is undone by another tap, so one tap is enough.
            next = CoatsMenu { row, locked: false };
            pick = true;
        }
    }
    if std::mem::take(&mut input.back_pressed) {
        overlay.set(Overlay::None);
        sfx.write(Sfx(Cue::MenuMove));
        return;
    }
    let nav = std::mem::take(&mut input.nav);
    let moved = step_list(next.row, nav.y, WolfSkin::ALL.len());
    if moved != next.row {
        next = CoatsMenu {
            row: moved,
            locked: false,
        };
        sfx.write(Sfx(Cue::MenuMove));
    }
    if pick && let Some(&coat) = WolfSkin::ALL.get(next.row) {
        next.locked = !progress.owns(coat);
        if next.locked {
            sfx.write(Sfx(Cue::Creak));
        } else {
            // Compared first: a write would redraw the screen and save the game.
            if settings.skin != coat {
                settings.skin = coat;
            }
            sfx.write(Sfx(Cue::MenuPick));
        }
    }
    menu.set_if_neq(next);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coat_rows_are_on_screen_and_clear_of_the_back_button() {
        let mut boxes: Vec<HitBox> = (0..WolfSkin::ALL.len()).map(coat_row_box).collect();
        boxes.push(COATS_BACK.hit);
        for (i, a) in boxes.iter().enumerate() {
            assert!(a.center.x.abs() + a.half.x <= 240.0, "{a:?}");
            assert!(a.center.y.abs() + a.half.y <= 135.0, "{a:?}");
            for b in &boxes[i + 1..] {
                let gap = (a.center - b.center).abs() - a.half - b.half;
                assert!(gap.x >= 0.0 || gap.y >= 0.0, "{a:?} over {b:?}");
            }
        }
    }
}
