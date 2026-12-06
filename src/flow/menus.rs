//! The title menu and the pause menu: short vertical lists.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::{GameState, Overlay, PlayPhase, clear_presses, is_unlocked};
use crate::audio::{Cue, Sfx};
use crate::level::{CurrentLevel, LevelLibrary, StageInfo};
use crate::player::input::InputState;
use crate::save::Progress;

/// One line of a list menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuItem {
    /// Straight into the next stage to beat.
    Play,
    /// The stage select.
    Stages,
    Settings,
    Resume,
    Restart,
    QuitToTitle,
}

impl MenuItem {
    /// Text on screen (the bitmap font has capitals only).
    pub fn label(self) -> &'static str {
        match self {
            MenuItem::Play => "PLAY",
            MenuItem::Stages => "STAGES",
            MenuItem::Settings => "SETTINGS",
            MenuItem::Resume => "RESUME",
            MenuItem::Restart => "RESTART STAGE",
            MenuItem::QuitToTitle => "QUIT TO TITLE",
        }
    }
}

/// `docs/GAME_DESIGN.md` 11: Title (Play, Stages, Settings).
pub const TITLE_ITEMS: [MenuItem; 3] = [MenuItem::Play, MenuItem::Stages, MenuItem::Settings];
/// Pause (Resume, Restart stage, Quit to title), plus Settings, so keys and volume can be
/// fixed without leaving the stage.
pub const PAUSE_ITEMS: [MenuItem; 4] = [
    MenuItem::Resume,
    MenuItem::Restart,
    MenuItem::Settings,
    MenuItem::QuitToTitle,
];

/// Selected line of the title or pause menu.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MenuCursor(pub usize);

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GameState::Title), (clear_presses, reset_cursor))
        .add_systems(
            OnEnter(PlayPhase::Paused),
            (clear_presses, reset_cursor, stop_time),
        )
        .add_systems(OnExit(PlayPhase::Paused), (clear_presses, start_time))
        .add_systems(
            Update,
            (
                title_menu.run_if(in_state(GameState::Title)),
                pause_key.run_if(in_state(PlayPhase::Running)),
                pause_menu.run_if(in_state(PlayPhase::Paused)),
            )
                .run_if(in_state(Overlay::None)),
        );
}

/// Moves a list cursor one line per press (y: 1 is up) and stops at the ends.
pub fn step_list(cursor: usize, nav_y: i32, len: usize) -> usize {
    let last = len.saturating_sub(1) as i32;
    (cursor as i32 - nav_y.signum()).clamp(0, last) as usize
}

/// Index in `stages` that Play starts: the first open stage not yet cleared, or else the
/// last open one (everything is cleared: replay the finale).
pub fn stage_to_play(stages: &[StageInfo], progress: &Progress) -> Option<usize> {
    stages
        .iter()
        .position(|s| is_unlocked(s, progress) && !progress.cleared.contains(&s.id))
        .or_else(|| stages.iter().rposition(|s| is_unlocked(s, progress)))
}

fn reset_cursor(mut cursor: ResMut<MenuCursor>) {
    cursor.0 = 0;
}

fn stop_time(mut time: ResMut<Time<Virtual>>) {
    time.pause();
}

fn start_time(mut time: ResMut<Time<Virtual>>) {
    time.unpause();
}

/// Moves the cursor and returns the item picked this frame, if any.
fn pick(
    input: &mut InputState,
    // `ResMut`, not `&mut MenuCursor`: borrowing it mutably would mark it changed every
    // frame, and the menu redraws on change.
    cursor: &mut ResMut<MenuCursor>,
    items: &[MenuItem],
    sfx: &mut MessageWriter<Sfx>,
) -> Option<MenuItem> {
    let nav = std::mem::take(&mut input.nav);
    let moved = step_list(cursor.0, nav.y, items.len());
    if moved != cursor.0 {
        cursor.0 = moved;
        sfx.write(Sfx(Cue::MenuMove));
    }
    if !std::mem::take(&mut input.confirm_pressed) {
        return None;
    }
    let item = items.get(cursor.0).copied();
    if item.is_some() {
        sfx.write(Sfx(Cue::MenuPick));
    }
    item
}

/// Where a menu can send the player, and its sounds.
#[derive(SystemParam)]
struct MenuExits<'w> {
    next: ResMut<'w, NextState<GameState>>,
    overlay: ResMut<'w, NextState<Overlay>>,
    sfx: MessageWriter<'w, Sfx>,
}

fn title_menu(
    mut input: ResMut<InputState>,
    mut cursor: ResMut<MenuCursor>,
    library: Res<LevelLibrary>,
    progress: Res<Progress>,
    mut current: ResMut<CurrentLevel>,
    mut exits: MenuExits,
) {
    // Nothing to go back to from the title.
    input.back_pressed = false;
    match pick(&mut input, &mut cursor, &TITLE_ITEMS, &mut exits.sfx) {
        Some(MenuItem::Play) => {
            let stages = library.stages();
            if let Some(stage) = stage_to_play(&stages, &progress).and_then(|i| stages.get(i)) {
                current.0 = stage.index;
                exits.next.set(GameState::Playing);
            }
        }
        Some(MenuItem::Stages) => exits.next.set(GameState::StageSelect),
        Some(MenuItem::Settings) => exits.overlay.set(Overlay::Settings),
        _ => {}
    }
}

/// Escape pauses a running stage.
fn pause_key(mut input: ResMut<InputState>, mut phase: ResMut<NextState<PlayPhase>>) {
    if std::mem::take(&mut input.back_pressed) {
        phase.set(PlayPhase::Paused);
    }
}

fn pause_menu(
    mut input: ResMut<InputState>,
    mut cursor: ResMut<MenuCursor>,
    mut current: ResMut<CurrentLevel>,
    mut phase: ResMut<NextState<PlayPhase>>,
    mut exits: MenuExits,
) {
    // Escape again resumes, like most games.
    if std::mem::take(&mut input.back_pressed) {
        phase.set(PlayPhase::Running);
        return;
    }
    match pick(&mut input, &mut cursor, &PAUSE_ITEMS, &mut exits.sfx) {
        Some(MenuItem::Resume) => phase.set(PlayPhase::Running),
        Some(MenuItem::Restart) => {
            current.set_changed();
            phase.set(PlayPhase::Running);
        }
        Some(MenuItem::Settings) => exits.overlay.set(Overlay::Settings),
        Some(MenuItem::QuitToTitle) => exits.next.set(GameState::Title),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stage(index: usize, id: u32) -> StageInfo {
        StageInfo {
            index,
            id,
            name: String::new(),
        }
    }

    #[test]
    fn list_cursor_stops_at_both_ends() {
        assert_eq!(step_list(0, 1, 3), 0);
        assert_eq!(step_list(0, -1, 3), 1);
        assert_eq!(step_list(2, -1, 3), 2);
        assert_eq!(step_list(2, 1, 3), 1);
        assert_eq!(step_list(1, 0, 3), 1);
    }

    #[test]
    fn play_starts_the_first_stage_not_yet_beaten() {
        let stages = [stage(0, 1), stage(1, 2), stage(2, 3)];
        let mut progress = Progress::default();
        assert_eq!(stage_to_play(&stages, &progress), Some(0));
        progress.cleared.insert(1);
        progress.unlocked_stage = 2;
        assert_eq!(stage_to_play(&stages, &progress), Some(1));
        progress.cleared.extend([2, 3]);
        progress.unlocked_stage = 3;
        assert_eq!(stage_to_play(&stages, &progress), Some(2));
    }
}
