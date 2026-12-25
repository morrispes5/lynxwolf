//! `FlowPlugin`: which screen is up (title, stage select, playing, paused, win screen,
//! settings) and the logic of the menus. Drawing lives in `ui::menu` and `ui::screens`;
//! this module has no rendering, so headless tests can drive it.

pub mod backup;
pub mod board;
pub mod coats;
pub mod hits;
pub mod menus;
pub mod options;
pub mod profile;
pub mod quests;
pub mod settings_rows;
pub mod shop;
pub mod trophies;
mod typing;

use bevy::prelude::*;

use crate::audio::{Cue, Sfx};
use crate::level::{CurrentLevel, LevelLibrary, StageInfo};
use crate::player::input::{InputDevice, InputState};
use crate::save::Progress;
pub use board::BoardMenu;
pub use coats::CoatsMenu;
pub use hits::SELECT_COLUMNS;
use hits::{
    STAGES_BACK, STAGES_BOARD, STAGES_NEXT, STAGES_PER_PAGE, STAGES_PREV, cell_at, page_of,
};
pub use menus::{FullscreenRequest, MenuCursor, MenuItem, PAUSE_ITEMS, TITLE_ITEMS, title_items};
pub use options::SettingsMenu;
pub use settings_rows::{SETTINGS_ROWS, SettingsRow, settings_rows};
pub use shop::{Shelf, ShopMenu};
pub use trophies::TrophyMenu;

/// The screen the game is on.
#[derive(States, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GameState {
    /// Logo and the main menu.
    #[default]
    Title,
    /// Pick a stage. Locked stages are grey (`docs/GAME_DESIGN.md` section 10).
    StageSelect,
    /// A stage is loaded (running or paused).
    Playing,
    /// Shown after the last stage is cleared.
    Won,
}

/// Running or paused, while a stage is loaded. A sub-state, so pausing keeps the stage:
/// leaving [`GameState::Playing`] unloads it.
#[derive(SubStates, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[source(GameState = GameState::Playing)]
pub enum PlayPhase {
    #[default]
    Running,
    /// Game time is stopped and the pause menu is up.
    Paused,
    /// Game time is stopped and a scene plays (`crate::cutscene`).
    Cutscene,
}

/// A screen on top of whatever is up. Settings open from the title and the pause menu,
/// the leaderboard from the stage select; each goes back to it when closed.
#[derive(States, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Overlay {
    #[default]
    None,
    Settings,
    /// Local player name editor.
    Profile,
    Backup,
    /// Stage boards (M5).
    Board,
    /// Today's quests and the streak (M13), from the title.
    Quests,
    /// Every coat and its skill (M17), from the title.
    Coats,
    /// Coins for looks and songs (M18), from the title.
    Shop,
    /// Goals won and still open, from the quests screen.
    Trophies,
}

/// Position of the stage select cursor in [`LevelLibrary::stages`].
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StageCursor(pub usize);

/// Set once a stage has been entered. Until then `CurrentLevel` only holds the first stage,
/// which says nothing about where the player is.
#[derive(Resource, Default)]
struct StagePlayed(bool);

/// Registers the game states and the menu logic.
pub struct FlowPlugin {
    /// Screen at startup. The game starts on the title; tests start in `Playing`.
    pub initial: GameState,
}

impl Default for FlowPlugin {
    fn default() -> Self {
        Self {
            initial: GameState::Title,
        }
    }
}

impl Plugin for FlowPlugin {
    fn build(&self, app: &mut App) {
        app.insert_state(self.initial)
            .add_sub_state::<PlayPhase>()
            .init_state::<Overlay>()
            .add_message::<Sfx>()
            .init_resource::<StageCursor>()
            .init_resource::<StagePlayed>()
            .init_resource::<MenuCursor>()
            .init_resource::<InputDevice>()
            .init_resource::<SettingsMenu>()
            .add_systems(OnEnter(GameState::StageSelect), (clear_presses, aim_cursor))
            .add_systems(OnEnter(GameState::Playing), (clear_presses, note_played))
            .add_systems(OnEnter(GameState::Won), clear_presses)
            .add_plugins((
                menus::plugin,
                options::plugin,
                profile::plugin,
                backup::plugin,
                board::plugin,
                quests::plugin,
                coats::plugin,
                shop::plugin,
                trophies::plugin,
                crate::trophies::plugin,
            ))
            .add_systems(
                Update,
                (
                    stage_select.run_if(in_state(GameState::StageSelect)),
                    win_screen.run_if(in_state(GameState::Won)),
                )
                    .run_if(in_state(Overlay::None)),
            );
    }
}

/// True when the stage may be started.
pub fn is_unlocked(stage: &StageInfo, progress: &Progress) -> bool {
    stage.id <= progress.unlocked_stage
}

/// Moves the cursor over a grid of `count` cells, `SELECT_COLUMNS` wide. Stops at the edges
/// instead of wrapping, which is easier to read with ten cells on a page.
pub fn move_cursor(cursor: usize, nav: IVec2, count: usize) -> usize {
    if count == 0 {
        return 0;
    }
    let cols = SELECT_COLUMNS as i32;
    let last = count as i32 - 1;
    let i = cursor.min(count - 1) as i32;
    let mut target = (i + nav.x).clamp(0, last);
    // Up is the row above: a smaller index. Off the top stays put; down into a short last
    // row lands on its last cell.
    let vertical = target - nav.y * cols;
    if (0..=last).contains(&vertical) {
        target = vertical;
    } else if nav.y < 0 && target / cols < last / cols {
        target = last;
    }
    target as usize
}

/// Drops presses from the screen just left (see [`InputState::clear_presses`]).
pub fn clear_presses(mut input: ResMut<InputState>) {
    input.clear_presses();
}

fn note_played(mut played: ResMut<StagePlayed>) {
    played.0 = true;
}

/// Points the cursor at the stage just played, or else the highest unlocked one.
fn aim_cursor(
    library: Res<LevelLibrary>,
    (current, played): (Res<CurrentLevel>, Res<StagePlayed>),
    progress: Res<Progress>,
    mut cursor: ResMut<StageCursor>,
) {
    let stages = library.stages();
    cursor.0 = stages
        .iter()
        .position(|s| played.0 && s.index == current.0)
        .or_else(|| stages.iter().rposition(|s| is_unlocked(s, &progress)))
        .unwrap_or(0);
}

fn stage_select(
    (mut input, device): (ResMut<InputState>, Res<InputDevice>),
    library: Res<LevelLibrary>,
    progress: Res<Progress>,
    mut cursor: ResMut<StageCursor>,
    mut current: ResMut<CurrentLevel>,
    mut next: ResMut<NextState<GameState>>,
    mut sfx: MessageWriter<Sfx>,
) {
    let stages = library.stages();
    // A tap on a cell picks that stage and plays it if it is open. The buttons are drawn
    // for touch players only, so only their taps count.
    if let Some(at) = input.tap.take() {
        let touch = *device == InputDevice::Touch;
        let page = page_of(cursor.0);
        let pages = stages.len().div_ceil(STAGES_PER_PAGE);
        if touch && STAGES_BACK.hit.contains(at) {
            input.back_pressed = true;
        } else if touch && STAGES_BOARD.hit.contains(at) {
            input.board_pressed = true;
        } else if touch && pages > 1 && STAGES_PREV.hit.contains(at) {
            turn_page(&mut cursor, page.saturating_sub(1), &mut sfx);
        } else if touch && pages > 1 && STAGES_NEXT.hit.contains(at) {
            turn_page(&mut cursor, (page + 1).min(pages - 1), &mut sfx);
        } else if let Some(i) = cell_at(stages.len(), page, at) {
            if cursor.0 != i {
                cursor.0 = i;
            }
            input.confirm_pressed = true;
        }
    }
    if std::mem::take(&mut input.back_pressed) {
        next.set(GameState::Title);
        return;
    }
    let nav = std::mem::take(&mut input.nav);
    if nav != IVec2::ZERO
        && cursor.set_if_neq(StageCursor(move_cursor(cursor.0, nav, stages.len())))
    {
        sfx.write(Sfx(Cue::MenuMove));
    }
    if !std::mem::take(&mut input.confirm_pressed) {
        return;
    }
    match stages.get(cursor.0) {
        Some(stage) if is_unlocked(stage, &progress) => {
            current.0 = stage.index;
            next.set(GameState::Playing);
            sfx.write(Sfx(Cue::MenuPick));
        }
        Some(stage) => info!("stage {} is locked", stage.id),
        None => {}
    }
}

/// Puts the cursor on the first stage of `page`.
fn turn_page(cursor: &mut ResMut<StageCursor>, page: usize, sfx: &mut MessageWriter<Sfx>) {
    if cursor.set_if_neq(StageCursor(page * STAGES_PER_PAGE)) {
        sfx.write(Sfx(Cue::MenuMove));
    }
}

fn win_screen(mut input: ResMut<InputState>, mut next: ResMut<NextState<GameState>>) {
    let tapped = input.tap.take().is_some();
    if tapped
        || std::mem::take(&mut input.confirm_pressed)
        || std::mem::take(&mut input.back_pressed)
    {
        next.set(GameState::StageSelect);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cursor_moves_on_a_five_wide_grid_and_stops_at_edges() {
        assert_eq!(move_cursor(0, IVec2::new(1, 0), 10), 1);
        assert_eq!(move_cursor(0, IVec2::new(-1, 0), 10), 0);
        // Down one row.
        assert_eq!(move_cursor(2, IVec2::new(0, -1), 10), 7);
        // Up from the top row stays put.
        assert_eq!(move_cursor(2, IVec2::new(0, 1), 10), 2);
        assert_eq!(move_cursor(7, IVec2::new(0, 1), 10), 2);
        assert_eq!(move_cursor(9, IVec2::new(1, 0), 10), 9);
        // Down into a short last row, and down from the last row.
        assert_eq!(move_cursor(3, IVec2::new(0, -1), 7), 6);
        assert_eq!(move_cursor(1, IVec2::new(0, -1), 3), 1);
        assert_eq!(move_cursor(5, IVec2::ZERO, 0), 0);
    }

    #[test]
    fn stages_unlock_in_order() {
        let progress = Progress::default();
        let stage = |id| StageInfo {
            index: 0,
            id,
            name: String::new(),
        };
        assert!(is_unlocked(&stage(1), &progress));
        assert!(!is_unlocked(&stage(2), &progress));
    }
}
