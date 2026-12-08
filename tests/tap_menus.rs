//! Headless tests for the menus by touch (M7): every screen played only with taps, aimed
//! at the same hit boxes the screens are drawn from (`lynxwolf::flow::hits`).

#[path = "common/setup.rs"]
mod setup;
#[path = "common/touches.rs"]
mod touches;

use bevy::prelude::*;

use lynxwolf::flow::hits::{
    self, BOARD_NEXT, BOARD_POST, PAUSE_LIST_TOP, STAGES_BACK, STAGES_BOARD, TITLE_LIST_TOP,
    cell_center, keyboard, list_row_y, settings_row_y,
};
use lynxwolf::flow::{
    BoardMenu, GameState, MenuItem, Overlay, PAUSE_ITEMS, PlayPhase, SETTINGS_ROWS, SettingsRow,
    title_items,
};
use lynxwolf::leaderboard::{BoardConfig, Submit, SubmitState};
use lynxwolf::level::ActiveStage;
use lynxwolf::run::{BestRun, Records};
use lynxwolf::settings::Settings;
use lynxwolf::touch::InputDevice;
use setup::{base_app, load, tick};
use touches::tap_at;

fn state(app: &App) -> GameState {
    *app.world().resource::<State<GameState>>().get()
}

fn overlay(app: &App) -> Overlay {
    *app.world().resource::<State<Overlay>>().get()
}

fn go(app: &mut App, to: GameState) {
    app.world_mut()
        .resource_mut::<NextState<GameState>>()
        .set(to);
    tick(app, 3);
}

/// The game on the title, as a touch player.
fn title_app() -> App {
    let mut app = base_app(None);
    load(&mut app, "stage_01.ron");
    *app.world_mut().resource_mut::<InputDevice>() = InputDevice::Touch;
    go(&mut app, GameState::Title);
    app
}

fn title_row(item: MenuItem) -> Vec2 {
    let i = title_items(InputDevice::Touch)
        .iter()
        .position(|&m| m == item)
        .expect("item on the title");
    Vec2::new(0.0, list_row_y(TITLE_LIST_TOP, i))
}

fn tap(app: &mut App, at: Vec2) {
    tap_at(app, at);
    tick(app, 2);
}

#[test]
fn tapping_play_starts_stage_one() {
    let mut app = title_app();
    tap(&mut app, title_row(MenuItem::Play));
    tick(&mut app, 3);
    assert_eq!(state(&app), GameState::Playing);
    assert_eq!(app.world().resource::<ActiveStage>().id, 1);
}

#[test]
fn stages_then_a_cell_plays_it_and_locked_cells_do_not() {
    let mut app = title_app();
    tap(&mut app, title_row(MenuItem::Stages));
    assert_eq!(state(&app), GameState::StageSelect);
    // Stage 2 is locked: the tap selects it but does not start it.
    tap(&mut app, cell_center(1));
    assert_eq!(state(&app), GameState::StageSelect);
    tap(&mut app, cell_center(0));
    tick(&mut app, 3);
    assert_eq!(state(&app), GameState::Playing);
}

#[test]
fn the_back_button_leaves_the_stage_select() {
    let mut app = title_app();
    go(&mut app, GameState::StageSelect);
    tap(&mut app, STAGES_BACK.hit.center);
    assert_eq!(state(&app), GameState::Title);
}

#[test]
fn the_pause_menu_works_by_tap() {
    let mut app = title_app();
    go(&mut app, GameState::Playing);
    app.world_mut()
        .resource_mut::<NextState<PlayPhase>>()
        .set(PlayPhase::Paused);
    tick(&mut app, 2);
    let row = |item| {
        let i = PAUSE_ITEMS
            .iter()
            .position(|&m| m == item)
            .expect("pause item");
        Vec2::new(0.0, list_row_y(PAUSE_LIST_TOP, i))
    };
    tap(&mut app, row(MenuItem::Resume));
    let phase = *app.world().resource::<State<PlayPhase>>().get();
    assert_eq!(phase, PlayPhase::Running);
}

#[test]
fn settings_halves_step_values_down_and_up() {
    let mut app = title_app();
    tap(&mut app, title_row(MenuItem::Settings));
    assert_eq!(overlay(&app), Overlay::Settings);
    let row = |which| {
        let i = SETTINGS_ROWS.iter().position(|&r| r == which).expect("row");
        settings_row_y(i)
    };
    let volume = app.world().resource::<Settings>().volume;
    tap(&mut app, Vec2::new(60.0, row(SettingsRow::Volume)));
    assert_eq!(app.world().resource::<Settings>().volume, volume + 1);
    tap(&mut app, Vec2::new(-60.0, row(SettingsRow::Volume)));
    tap(&mut app, Vec2::new(-60.0, row(SettingsRow::Volume)));
    assert_eq!(app.world().resource::<Settings>().volume, volume - 1);
    let shake = app.world().resource::<Settings>().shake;
    tap(&mut app, Vec2::new(60.0, row(SettingsRow::Shake)));
    assert_eq!(app.world().resource::<Settings>().shake, !shake);
    tap(&mut app, Vec2::new(0.0, row(SettingsRow::Back)));
    assert_eq!(overlay(&app), Overlay::None);
}

#[test]
fn a_tap_anywhere_leaves_the_win_screen() {
    let mut app = title_app();
    go(&mut app, GameState::Won);
    tap(&mut app, Vec2::new(30.0, -40.0));
    assert_eq!(state(&app), GameState::StageSelect);
}

#[test]
fn a_nickname_is_typed_and_posted_on_the_screen_keyboard() {
    let mut app = title_app();
    app.insert_resource(BoardConfig {
        api: Some("http://test".into()),
        can_submit: true,
    });
    app.world_mut().resource_mut::<Records>().best_runs.insert(
        1,
        BestRun {
            deaths: 2,
            time_ms: 30_000,
        },
    );
    go(&mut app, GameState::StageSelect);
    tap(&mut app, STAGES_BOARD.hit.center);
    assert_eq!(overlay(&app), Overlay::Board);
    tap(&mut app, BOARD_NEXT.hit.center);
    assert_eq!(app.world().resource::<BoardMenu>().stage, 2);
    tap(&mut app, hits::BOARD_PREV.hit.center);
    tap(&mut app, BOARD_POST.hit.center);
    assert_eq!(
        app.world().resource::<BoardMenu>().naming.as_deref(),
        Some("")
    );
    let key = |cap| {
        keyboard()
            .into_iter()
            .find(|(k, _)| *k == cap)
            .map(|(_, at)| at)
            .expect("key on the keyboard")
    };
    use lynxwolf::flow::hits::KeyCap::{Char, Delete, Done};
    for cap in [
        Char('W'),
        Char('O'),
        Char('O'),
        Delete,
        Char('L'),
        Char('F'),
        Done,
    ] {
        tap(&mut app, key(cap));
    }
    let records = app.world().resource::<Records>().clone();
    assert_eq!(records.nickname, "WOLF");
    assert_eq!(app.world().resource::<Submit>().state, SubmitState::Sending);
    assert_eq!(app.world().resource::<BoardMenu>().naming, None);
}
