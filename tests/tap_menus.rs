//! Headless tests for the menus by touch (M7): every screen played only with taps, aimed
//! at the same hit boxes the screens are drawn from (`lynxwolf::flow::hits`).

#[path = "common/setup.rs"]
mod setup;
#[path = "common/touches.rs"]
mod touches;

use bevy::prelude::*;

use lynxwolf::flow::hits::{
    self, BOARD_NEXT, BOARD_POST, PAUSE_LIST_TOP, STAGES_BACK, STAGES_BOARD, STAGES_NEXT,
    TITLE_LIST_TOP, cell_center, keyboard, list_row_y, settings_row_y,
};
use lynxwolf::flow::shop::{SHOP_BACK, SHOP_PICK, row_box, shelf_box};
use lynxwolf::flow::{
    BoardMenu, GameState, MenuItem, Overlay, PAUSE_ITEMS, PlayPhase, SettingsRow, Shelf,
    settings_rows, title_items,
};
use lynxwolf::leaderboard::{BoardConfig, Submit, SubmitState};
use lynxwolf::level::ActiveStage;
use lynxwolf::run::{BestRun, Records};
use lynxwolf::settings::Settings;
use lynxwolf::shop::{Good, Purse};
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
    title_with(None)
}

fn title_with(save: Option<&str>) -> App {
    let mut app = base_app(save.map(str::to_owned));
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
        let rows = settings_rows(InputDevice::Touch);
        let i = rows.iter().position(|&r| r == which).expect("row");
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

#[test]
fn next_turns_to_act_three_and_a_cell_plays_a_stage_there() {
    let mut app = title_with(Some(r#"{"version":11,"unlocked_stage":21}"#));
    tap(&mut app, title_row(MenuItem::Stages));
    // Back to page 1, wherever the cursor opened, then on to page 3.
    for _ in 0..2 {
        tap(&mut app, hits::STAGES_PREV.hit.center);
    }
    for _ in 0..2 {
        tap(&mut app, STAGES_NEXT.hit.center);
    }
    tap(&mut app, cell_center(20));
    tick(&mut app, 3);
    assert_eq!(state(&app), GameState::Playing);
    assert_eq!(app.world().resource::<ActiveStage>().id, 21);
}

#[test]
fn the_shop_works_by_tap() {
    let mut app = title_with(Some(r#"{"version":11,"purse":{"coins":100}}"#));
    tap(&mut app, title_row(MenuItem::Shop));
    assert_eq!(overlay(&app), Overlay::Shop);
    let purse = |app: &App| app.world().resource::<Purse>().clone();
    // Trails, second row: the first tap only selects, the second buys.
    tap(&mut app, shelf_box(Shelf::Trails).center);
    let bubbles = Shelf::Trails.goods()[1];
    tap(&mut app, row_box(1).center);
    assert_eq!(purse(&app).coins, 100, "looking is free");
    tap(&mut app, row_box(1).center);
    assert_eq!(purse(&app).coins, 100 - bubbles.price());
    assert!(purse(&app).owns(bubbles) && purse(&app).uses(bubbles));
    // The button does the same for what is selected.
    tap(&mut app, SHOP_PICK.center);
    assert!(!purse(&app).uses(bubbles), "taken off");
    tap(&mut app, shelf_box(Shelf::Songs).center);
    let song = Shelf::Songs.goods()[0];
    tap(&mut app, SHOP_PICK.center);
    assert!(matches!(song, Good::Song(_)) && purse(&app).owns(song));
    tap(&mut app, SHOP_BACK.hit.center);
    assert_eq!(overlay(&app), Overlay::None);
    assert_eq!(state(&app), GameState::Title);
}

/// A shelf opens with its first row highlighted. That must not make the first tap on it a
/// purchase: there are no refunds.
#[test]
fn one_tap_on_the_row_a_shelf_opens_on_buys_nothing() {
    let mut app = title_with(Some(r#"{"version":11,"purse":{"coins":100}}"#));
    tap(&mut app, title_row(MenuItem::Shop));
    let coins = |app: &App| app.world().resource::<Purse>().coins;
    tap(&mut app, row_box(0).center);
    assert_eq!(coins(&app), 100, "first shelf");
    tap(&mut app, shelf_box(Shelf::Trails).center);
    tap(&mut app, row_box(0).center);
    assert_eq!(coins(&app), 100, "another shelf");
    tap(&mut app, row_box(0).center);
    assert_eq!(coins(&app), 100 - Shelf::Trails.goods()[0].price());
}

#[test]
fn quests_open_and_close_by_tap() {
    let mut app = title_app();
    tap(&mut app, title_row(MenuItem::Quests));
    assert_eq!(overlay(&app), Overlay::Quests);
    tap(&mut app, Vec2::ZERO);
    assert_eq!(overlay(&app), Overlay::None);
}

#[test]
fn local_name_works_with_only_taps() {
    use hits::KeyCap::{Char, Done};
    let mut app = title_app();
    tap(&mut app, title_row(MenuItem::Profile));
    assert_eq!(overlay(&app), Overlay::Profile);
    for cap in [Char('P'), Char('A'), Char('W'), Done] {
        let (_, at) = keyboard().into_iter().find(|(k, _)| *k == cap).unwrap();
        tap(&mut app, at);
    }
    assert_eq!(overlay(&app), Overlay::None);
    assert_eq!(app.world().resource::<Records>().player_name, "PAW");
}

#[test]
fn backup_opens_from_title_and_returns_without_changing_progress() {
    let mut app = title_with(Some(
        r#"{"version":14,"unlocked_stage":17,"purse":{"coins":411}}"#,
    ));
    tap(&mut app, title_row(MenuItem::Backup));
    assert_eq!(overlay(&app), Overlay::Backup);
    tap(&mut app, Vec2::new(0.0, -20.0)); // No previous restore yet.
    assert_eq!(overlay(&app), Overlay::Backup);
    tap(&mut app, Vec2::new(0.0, -48.0));
    assert_eq!(overlay(&app), Overlay::None);
    assert_eq!(state(&app), GameState::Title);
    assert_eq!(app.world().resource::<Purse>().coins, 411);
}
