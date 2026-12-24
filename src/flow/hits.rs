//! Hit boxes of the menus, for taps and clicks (M7). Positions are relative to the gameplay
//! camera in game px, the same space as `InputState::tap`. The drawing in `crate::ui` uses
//! these same numbers, so what a player sees is what they hit.

use bevy::prelude::*;

/// An axis-aligned box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HitBox {
    pub center: Vec2,
    pub half: Vec2,
}

impl HitBox {
    pub const fn new(center: Vec2, half: Vec2) -> Self {
        Self { center, half }
    }

    pub fn contains(&self, at: Vec2) -> bool {
        let d = (at - self.center).abs();
        d.x <= self.half.x && d.y <= self.half.y
    }
}

/// An on-screen button shown to touch players: a label on a box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Button {
    pub label: &'static str,
    pub hit: HitBox,
}

const fn button(label: &'static str, x: f32, y: f32, half_width: f32) -> Button {
    Button {
        label,
        hit: HitBox::new(Vec2::new(x, y), Vec2::new(half_width, 9.0)),
    }
}

// Title and pause menus: a vertical list.

/// Distance between two list lines. The title's eight lines for touch players (M18) end
/// just over the hint line.
pub const LIST_STEP: f32 = 15.0;
/// The highlight bar behind the selected line; also the width that can be tapped.
pub const LIST_BAR: Vec2 = Vec2::new(176.0, 14.0);
/// Center of the title menu's first line.
pub const TITLE_LIST_TOP: f32 = -11.0;
/// Center of the pause menu's first line.
pub const PAUSE_LIST_TOP: f32 = 14.0;

/// Center height of line `i` of a list starting at `top`.
pub fn list_row_y(top: f32, i: usize) -> f32 {
    top - i as f32 * LIST_STEP
}

/// The line of a `len`-line list under `at`. Lines are as tall as the step between them, so
/// there is no dead gap between two lines.
pub fn list_row_at(top: f32, len: usize, at: Vec2) -> Option<usize> {
    (0..len).find(|&i| {
        HitBox::new(
            Vec2::new(0.0, list_row_y(top, i)),
            Vec2::new(LIST_BAR.x / 2.0, LIST_STEP / 2.0),
        )
        .contains(at)
    })
}

// Settings screen.

/// Labels start this far left of the center, values end this far right.
pub const SETTINGS_PANEL_HALF: f32 = 110.0;
/// Center of the first settings row.
pub const SETTINGS_TOP: f32 = 72.0;
/// Distance between two settings rows.
pub const SETTINGS_STEP: f32 = 15.0;

pub fn settings_row_y(i: usize) -> f32 {
    SETTINGS_TOP - i as f32 * SETTINGS_STEP
}

/// The settings row under `at`, and which half was hit: -1 left (less), 1 right (more).
pub fn settings_row_at(len: usize, at: Vec2) -> Option<(usize, i32)> {
    let half = Vec2::new(SETTINGS_PANEL_HALF + 8.0, SETTINGS_STEP / 2.0);
    (0..len)
        .find(|&i| HitBox::new(Vec2::new(0.0, settings_row_y(i)), half).contains(at))
        .map(|i| (i, if at.x < 0.0 { -1 } else { 1 }))
}

// Stage select.

/// One stage cell, in px. Even sizes keep centered sprites on whole pixels.
pub const CELL: Vec2 = Vec2::new(64.0, 48.0);
pub const CELL_GAP: f32 = 12.0;
/// Stage select columns. One page (ten stages) fits in two rows of five.
pub const SELECT_COLUMNS: usize = 5;
/// Stages on one page of the stage select (one act). More stages go on the next page.
pub const STAGES_PER_PAGE: usize = 10;

/// The page (act) that stage cell `i` is on.
pub fn page_of(i: usize) -> usize {
    i / STAGES_PER_PAGE
}

/// Center of stage cell `i`, on its own page.
pub fn cell_center(i: usize) -> Vec2 {
    let i = i % STAGES_PER_PAGE;
    let (col, row) = ((i % SELECT_COLUMNS) as f32, (i / SELECT_COLUMNS) as f32);
    let step = CELL + Vec2::splat(CELL_GAP);
    let first = -(SELECT_COLUMNS as f32 - 1.0) * step.x / 2.0;
    Vec2::new(first + col * step.x, 34.0 - row * step.y)
}

/// The stage cell under `at`, out of `count`, on page `page`.
pub fn cell_at(count: usize, page: usize, at: Vec2) -> Option<usize> {
    let first = page * STAGES_PER_PAGE;
    (first..count.min(first + STAGES_PER_PAGE))
        .find(|&i| HitBox::new(cell_center(i), CELL / 2.0).contains(at))
}

pub const STAGES_BACK: Button = button("BACK", -206.0, 118.0, 22.0);
pub const STAGES_BOARD: Button = button("LEADERBOARD", 186.0, -118.0, 44.0);
/// Page buttons beside the grid, shown when there is more than one act.
pub const STAGES_PREV: Button = button("PREV", -213.0, 4.0, 19.0);
pub const STAGES_NEXT: Button = button("NEXT", 213.0, 4.0, 19.0);

// Win screen: any tap goes on.

// Board screen.

pub const BOARD_PREV: Button = button("PREV", -200.0, 112.0, 22.0);
pub const BOARD_NEXT: Button = button("NEXT", 200.0, 112.0, 22.0);
pub const BOARD_BACK: Button = button("BACK", -206.0, -118.0, 22.0);
pub const BOARD_POST: Button = button("POST MY BEST", 186.0, -118.0, 44.0);

/// A key of the in-game nickname keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyCap {
    Char(char),
    Delete,
    Done,
    Cancel,
}

impl KeyCap {
    /// The key's face, in glyphs the bitmap font has.
    pub fn label(self) -> String {
        match self {
            KeyCap::Char(c) => c.to_string(),
            KeyCap::Delete => "DEL".into(),
            KeyCap::Done => "OK".into(),
            KeyCap::Cancel => "BACK".into(),
        }
    }
}

/// One key: 20 x 14 px, two px apart.
pub const KEY_SIZE: Vec2 = Vec2::new(20.0, 14.0);
const KEY_STEP: Vec2 = Vec2::new(22.0, 16.0);
const KEY_COLUMNS: usize = 10;
/// Center height of the keyboard's top row.
pub const KEYBOARD_TOP: f32 = 34.0;
/// What a nickname may hold, in keyboard order; the last row ends with DEL, OK and BACK.
const KEY_CHARS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-";

/// Every key and its center, row by row.
pub fn keyboard() -> Vec<(KeyCap, Vec2)> {
    let caps =
        KEY_CHARS
            .chars()
            .map(KeyCap::Char)
            .chain([KeyCap::Delete, KeyCap::Done, KeyCap::Cancel]);
    let left = -(KEY_COLUMNS as f32 - 1.0) * KEY_STEP.x / 2.0;
    caps.enumerate()
        .map(|(i, cap)| {
            let (col, row) = ((i % KEY_COLUMNS) as f32, (i / KEY_COLUMNS) as f32);
            (
                cap,
                Vec2::new(left + col * KEY_STEP.x, KEYBOARD_TOP - row * KEY_STEP.y),
            )
        })
        .collect()
}

/// The key under `at`. Keys are hit over the whole step, so the gaps do not swallow taps.
pub fn keycap_at(at: Vec2) -> Option<KeyCap> {
    keyboard()
        .into_iter()
        .find(|(_, center)| HitBox::new(*center, KEY_STEP / 2.0).contains(at))
        .map(|(cap, _)| cap)
}

/// The panel behind the keyboard, covering the board rows under it.
pub fn keyboard_panel() -> HitBox {
    let rows = keyboard().len().div_ceil(KEY_COLUMNS) as f32;
    let height = rows * KEY_STEP.y + 8.0;
    let top = KEYBOARD_TOP + KEY_STEP.y / 2.0 + 4.0;
    HitBox::new(
        Vec2::new(0.0, top - height / 2.0),
        Vec2::new(KEY_COLUMNS as f32 * KEY_STEP.x / 2.0 + 4.0, height / 2.0),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_lines_are_hit_across_the_bar() {
        assert_eq!(
            list_row_at(TITLE_LIST_TOP, 3, Vec2::new(0.0, -17.0)),
            Some(0)
        );
        assert_eq!(
            list_row_at(TITLE_LIST_TOP, 3, Vec2::new(80.0, -32.0)),
            Some(1)
        );
        assert_eq!(
            list_row_at(TITLE_LIST_TOP, 3, Vec2::new(0.0, -47.0)),
            Some(2)
        );
        assert_eq!(list_row_at(TITLE_LIST_TOP, 3, Vec2::new(0.0, -70.0)), None);
        assert_eq!(
            list_row_at(TITLE_LIST_TOP, 3, Vec2::new(120.0, -17.0)),
            None
        );
    }

    #[test]
    fn settings_rows_know_their_halves() {
        assert_eq!(settings_row_at(11, Vec2::new(-50.0, 68.0)), Some((0, -1)));
        assert_eq!(settings_row_at(11, Vec2::new(50.0, 52.0)), Some((1, 1)));
        assert_eq!(settings_row_at(11, Vec2::new(150.0, 52.0)), None);
    }

    #[test]
    fn stage_cells_are_hit_where_they_are_drawn() {
        for i in 0..10 {
            assert_eq!(cell_at(10, 0, cell_center(i)), Some(i));
        }
        assert_eq!(cell_at(10, 0, Vec2::new(0.0, 100.0)), None);
        // The second act reuses the same places, only for its own stages.
        assert_eq!(cell_at(15, 1, cell_center(12)), Some(12));
        assert_eq!(cell_at(15, 1, cell_center(7)), None, "no cell 17");
        assert_eq!(page_of(9), 0);
        assert_eq!(page_of(10), 1);
    }

    #[test]
    fn page_buttons_clear_the_grid() {
        let grid = cell_center(4).x + CELL.x / 2.0;
        for b in [STAGES_PREV, STAGES_NEXT] {
            assert!(b.hit.center.x.abs() - b.hit.half.x > grid, "{}", b.label);
        }
    }

    #[test]
    fn the_keyboard_has_every_nickname_character_and_fits_the_screen() {
        let keys = keyboard();
        assert_eq!(keys.len(), 40, "four full rows of ten");
        for c in KEY_CHARS.chars() {
            let (_, at) = keys
                .iter()
                .find(|(k, _)| *k == KeyCap::Char(c))
                .expect("every character has a key");
            assert_eq!(keycap_at(*at), Some(KeyCap::Char(c)));
        }
        assert_eq!(keycap_at(Vec2::new(0.0, 100.0)), None);
        let panel = keyboard_panel();
        for (_, at) in &keys {
            assert!(panel.contains(*at + KEY_SIZE / 2.0) && panel.contains(*at - KEY_SIZE / 2.0));
        }
        // Clear of the best-run line under the board (y -70).
        assert!(panel.center.y - panel.half.y > -66.0, "{panel:?}");
    }

    #[test]
    fn buttons_stay_inside_the_play_area() {
        for b in [
            STAGES_BACK,
            STAGES_BOARD,
            STAGES_PREV,
            STAGES_NEXT,
            BOARD_PREV,
            BOARD_NEXT,
            BOARD_BACK,
            BOARD_POST,
        ] {
            assert!(b.hit.center.x.abs() + b.hit.half.x <= 240.0, "{}", b.label);
            assert!(b.hit.center.y.abs() + b.hit.half.y <= 135.0, "{}", b.label);
        }
    }
}
