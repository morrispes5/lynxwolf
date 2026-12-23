//! The TROPHIES screen's logic, opened from the daily quests screen (tap, click or Right)
//! and closed back to it: two pages, turned by the arrows or PREV and NEXT. Drawn by
//! `ui::trophy_view`; the trophies themselves are in `crate::trophies`.

use bevy::prelude::*;

use super::hits::{Button, HitBox, STAGES_BACK};
use super::{Overlay, clear_presses};
use crate::audio::{Cue, Sfx};
use crate::player::input::{InputDevice, InputState};
use crate::trophies::TROPHIES;

/// Two columns of six.
pub const PER_PAGE: usize = 12;
/// Rows in one column.
pub const ROWS: usize = PER_PAGE / 2;
pub const PAGES: usize = TROPHIES.len().div_ceil(PER_PAGE);

/// One trophy's cell.
pub const CELL_SIZE: Vec2 = Vec2::new(230.0, 27.0);

/// Center of cell `i` of a page: down the left column, then down the right one.
pub fn cell_center(i: usize) -> Vec2 {
    let i = i % PER_PAGE;
    let x = if i < ROWS { -117.0 } else { 117.0 };
    Vec2::new(x, 80.0 - (i % ROWS) as f32 * 30.0)
}

/// The button in the top right corner of the daily quests screen. Drawn for everyone: a
/// mouse clicks it too.
pub const OPEN_TROPHIES: HitBox = HitBox::new(Vec2::new(190.0, 116.0), Vec2::new(46.0, 10.0));

/// Page buttons, drawn for everyone.
pub const PREV: Button = page_button("PREV", -48.0);
pub const NEXT: Button = page_button("NEXT", 48.0);
/// Drawn for touch players only; keyboard players have Esc.
pub const TROPHIES_BACK: Button = STAGES_BACK;

const fn page_button(label: &'static str, x: f32) -> Button {
    Button {
        label,
        hit: HitBox::new(Vec2::new(x, -105.0), Vec2::new(22.0, 9.0)),
    }
}

/// The page shown, from 0.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TrophyMenu {
    pub page: usize,
}

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<TrophyMenu>()
        .add_systems(OnEnter(Overlay::Trophies), (clear_presses, open))
        .add_systems(OnExit(Overlay::Trophies), clear_presses)
        .add_systems(Update, browse.run_if(in_state(Overlay::Trophies)));
}

fn open(mut menu: ResMut<TrophyMenu>) {
    *menu = TrophyMenu::default();
}

fn browse(
    (mut input, device): (ResMut<InputState>, Res<InputDevice>),
    mut menu: ResMut<TrophyMenu>,
    mut overlay: ResMut<NextState<Overlay>>,
    mut sfx: MessageWriter<Sfx>,
) {
    let mut turn = std::mem::take(&mut input.nav).x.signum();
    // Nothing here to pick, so Enter leaves, as on the quests screen.
    let mut back = std::mem::take(&mut input.confirm_pressed);
    if let Some(at) = input.tap.take() {
        if *device == InputDevice::Touch && TROPHIES_BACK.hit.contains(at) {
            back = true;
        } else if PREV.hit.contains(at) {
            turn = -1;
        } else if NEXT.hit.contains(at) {
            turn = 1;
        }
    }
    if std::mem::take(&mut input.back_pressed) || back {
        overlay.set(Overlay::Quests);
        sfx.write(Sfx(Cue::MenuMove));
        return;
    }
    let page = (menu.page as i32 + turn).clamp(0, PAGES as i32 - 1) as usize;
    if menu.set_if_neq(TrophyMenu { page }) {
        sfx.write(Sfx(Cue::MenuMove));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cells_and_buttons_are_on_screen_and_apart() {
        let mut boxes: Vec<HitBox> = (0..PER_PAGE)
            .map(|i| HitBox::new(cell_center(i), CELL_SIZE / 2.0))
            .collect();
        boxes.extend([PREV.hit, NEXT.hit, TROPHIES_BACK.hit]);
        let on_screen = |a: &HitBox| {
            assert!(a.center.x.abs() + a.half.x <= 240.0, "{a:?}");
            assert!(a.center.y.abs() + a.half.y <= 135.0, "{a:?}");
        };
        // On the quests screen, so apart from nothing here.
        on_screen(&OPEN_TROPHIES);
        for (i, a) in boxes.iter().enumerate() {
            on_screen(a);
            for b in &boxes[i + 1..] {
                let gap = (a.center - b.center).abs() - a.half - b.half;
                assert!(gap.x >= 0.0 || gap.y >= 0.0, "{a:?} over {b:?}");
            }
        }
    }
}
