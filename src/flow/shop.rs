//! The SHOP screen's logic (M18), opened from the title: three shelves (things to wear,
//! trails, songs), a cursor, and buying. Drawn by `ui::shop_view`; the rules of buying are
//! in `crate::shop::purse`.

use bevy::prelude::*;

use super::hits::{Button, HitBox, STAGES_BACK};
use super::menus::step_list;
use super::{Overlay, clear_presses};
use crate::audio::{Cue, Sfx};
use crate::level::data::Music;
use crate::player::input::{InputDevice, InputState};
use crate::shop::purse::Deal;
use crate::shop::{Good, Purse};

/// One shelf.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Shelf {
    #[default]
    Wear,
    Trails,
    Songs,
}

impl Shelf {
    pub const ALL: [Shelf; 3] = [Shelf::Wear, Shelf::Trails, Shelf::Songs];

    pub fn label(self) -> &'static str {
        match self {
            Shelf::Wear => "WEAR",
            Shelf::Trails => "TRAILS",
            Shelf::Songs => "TITLE SONGS",
        }
    }

    /// The goods on it, top to bottom.
    pub fn goods(self) -> Vec<Good> {
        Good::all()
            .filter(|good| {
                matches!(
                    (self, good),
                    (Shelf::Wear, Good::Gear(_))
                        | (Shelf::Trails, Good::Trail(_))
                        | (Shelf::Songs, Good::Song(_))
                )
            })
            .collect()
    }

    fn step(self, dx: i32) -> Self {
        let i = (self as i32 + dx.signum()).clamp(0, Self::ALL.len() as i32 - 1);
        Self::ALL[i as usize]
    }
}

/// What the shop shows.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShopMenu {
    pub shelf: Shelf,
    pub row: usize,
    /// The row under the cursor was tapped, so another tap picks it. A shelf opens on its
    /// first row, which must not be bought by one tap.
    pub tapped: bool,
    /// What the last pick did, for the line at the bottom. Cleared when the cursor moves.
    pub said: Option<Deal>,
}

impl ShopMenu {
    /// The good under the cursor.
    pub fn good(&self) -> Option<Good> {
        self.shelf.goods().get(self.row).copied()
    }

    /// The song to play while the shop is open: the one under the cursor, so a player hears
    /// it before paying, or the shop's own.
    pub fn song(&self) -> Music {
        match self.good() {
            Some(Good::Song(music)) => music,
            _ => Music::Den,
        }
    }
}

// Where things are, shared with the drawing.

/// Center of the first row, and the distance between two.
pub const ROW_TOP: f32 = 70.0;
pub const ROW_STEP: f32 = 15.0;
/// Rows run from here to the right edge; the wolf trying things on is left of them.
pub const ROW_LEFT: f32 = -96.0;
pub const ROW_RIGHT: f32 = 230.0;

pub fn row_y(row: usize) -> f32 {
    ROW_TOP - row as f32 * ROW_STEP
}

pub fn row_box(row: usize) -> HitBox {
    HitBox::new(
        Vec2::new((ROW_LEFT + ROW_RIGHT) / 2.0, row_y(row)),
        Vec2::new((ROW_RIGHT - ROW_LEFT) / 2.0, ROW_STEP / 2.0),
    )
}

pub fn shelf_box(shelf: Shelf) -> HitBox {
    HitBox::new(
        Vec2::new(-36.0 + shelf as usize as f32 * 86.0, 92.0),
        Vec2::new(41.0, 9.0),
    )
}

pub const SHOP_BACK: Button = STAGES_BACK;
/// Buys, puts on or takes off. Its label changes, so the drawing writes it.
pub const SHOP_PICK: HitBox = HitBox::new(Vec2::new(178.0, -116.0), Vec2::new(52.0, 10.0));

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<ShopMenu>()
        .init_resource::<Purse>()
        .add_systems(OnEnter(Overlay::Shop), (clear_presses, open))
        .add_systems(OnExit(Overlay::Shop), clear_presses)
        .add_systems(Update, browse.run_if(in_state(Overlay::Shop)));
}

fn open(mut menu: ResMut<ShopMenu>) {
    *menu = ShopMenu::default();
}

fn browse(
    (mut input, device): (ResMut<InputState>, Res<InputDevice>),
    mut menu: ResMut<ShopMenu>,
    mut purse: ResMut<Purse>,
    mut overlay: ResMut<NextState<Overlay>>,
    mut sfx: MessageWriter<Sfx>,
) {
    let mut next = *menu;
    let mut pick = std::mem::take(&mut input.confirm_pressed);
    let rows = menu.shelf.goods().len();
    if let Some(at) = input.tap.take() {
        let touch = *device == InputDevice::Touch;
        if touch && SHOP_BACK.hit.contains(at) {
            input.back_pressed = true;
        } else if SHOP_PICK.contains(at) {
            pick = true;
        } else if let Some(shelf) = Shelf::ALL.into_iter().find(|s| shelf_box(*s).contains(at)) {
            next = ShopMenu { shelf, ..default() };
        } else if let Some(row) = (0..rows).find(|r| row_box(*r).contains(at)) {
            // A tap selects; a tap on the selected row picks it. Nothing is bought by
            // touching the list once.
            pick |= next.tapped && row == next.row;
            next.row = row;
            next.tapped = true;
        }
    }
    if std::mem::take(&mut input.back_pressed) {
        overlay.set(Overlay::None);
        sfx.write(Sfx(Cue::MenuMove));
        return;
    }
    let nav = std::mem::take(&mut input.nav);
    if nav.x != 0 && next.shelf.step(nav.x) != next.shelf {
        next = ShopMenu {
            shelf: next.shelf.step(nav.x),
            ..default()
        };
    }
    let row = step_list(next.row, nav.y, next.shelf.goods().len());
    if row != next.row {
        next.row = row;
        next.tapped = false;
    }
    if (next.shelf, next.row) != (menu.shelf, menu.row) {
        next.said = None;
        sfx.write(Sfx(Cue::MenuMove));
    } else if pick && let Some(good) = next.good() {
        let deal = purse.deal(good);
        next.said = Some(deal);
        sfx.write(Sfx(match deal {
            Deal::Bought => Cue::Buy,
            Deal::PutOn | Deal::TakenOff => Cue::MenuPick,
            Deal::Short(_) => Cue::Creak,
        }));
    }
    menu.set_if_neq(next);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_good_is_on_one_shelf() {
        let shelved: usize = Shelf::ALL.iter().map(|s| s.goods().len()).sum();
        assert_eq!(shelved, Good::all().count());
    }

    #[test]
    fn rows_shelves_and_buttons_do_not_overlap() {
        let most = Shelf::ALL.iter().map(|s| s.goods().len()).max().unwrap();
        let mut boxes: Vec<HitBox> = (0..most).map(row_box).collect();
        boxes.extend(Shelf::ALL.map(shelf_box));
        boxes.extend([SHOP_PICK, SHOP_BACK.hit]);
        for (i, a) in boxes.iter().enumerate() {
            assert!(a.center.x.abs() + a.half.x <= 240.0, "{a:?}");
            assert!(a.center.y.abs() + a.half.y <= 135.0, "{a:?}");
            for b in &boxes[i + 1..] {
                let gap = (a.center - b.center).abs() - a.half - b.half;
                assert!(gap.x >= 0.0 || gap.y >= 0.0, "{a:?} over {b:?}");
            }
        }
    }

    #[test]
    fn a_song_is_heard_before_it_is_bought() {
        let mut menu = ShopMenu::default();
        assert_eq!(menu.song(), Music::Den);
        menu.shelf = Shelf::Songs;
        assert_eq!(menu.good(), Some(Good::Song(menu.song())));
    }
}
