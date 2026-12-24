//! Headless tests for the M4 screens, played with real key presses: the title menu, the
//! pause menu (game time stops), the settings screen (key remap, saved at once), and the
//! sounds the game asks for.

#[path = "common/keys.rs"]
mod keys;
#[path = "common/setup.rs"]
mod setup;

use bevy::prelude::*;

use keys::key;
use lynxwolf::audio::{AudioPlugin, Cue, Sfx};
use lynxwolf::flow::{
    GameState, MenuCursor, MenuItem, Overlay, PlayPhase, SETTINGS_ROWS, SettingsMenu, SettingsRow,
    StageCursor, TITLE_ITEMS,
};
use lynxwolf::level::ActiveStage;
use lynxwolf::save::{SaveStore, decode};
use lynxwolf::settings::{Action, Settings};
use setup::{base_app, base_app_at, load, tick};

/// Every cue asked for so far.
#[derive(Resource, Default)]
struct Heard(Vec<Cue>);

fn listen(mut sfx: MessageReader<Sfx>, mut heard: ResMut<Heard>) {
    heard.0.extend(sfx.read().map(|s| s.0));
}

/// The game with the audio plugin and an ear on its cues, on the title screen.
fn title_app() -> App {
    let mut app = base_app(None);
    app.add_plugins(AudioPlugin)
        .init_resource::<Heard>()
        .add_systems(Last, listen);
    app.world_mut()
        .resource_mut::<NextState<GameState>>()
        .set(GameState::Title);
    tick(&mut app, 3);
    app
}

/// One tap: down for a frame, then up.
fn tap(app: &mut App, code: KeyCode) {
    key(app, code, true);
    tick(app, 1);
    key(app, code, false);
    tick(app, 2);
}

fn state(app: &App) -> GameState {
    *app.world().resource::<State<GameState>>().get()
}

fn phase(app: &App) -> Option<PlayPhase> {
    app.world()
        .get_resource::<State<PlayPhase>>()
        .map(|s| *s.get())
}

fn overlay(app: &App) -> Overlay {
    *app.world().resource::<State<Overlay>>().get()
}

fn heard(app: &App, cue: Cue) -> bool {
    app.world().resource::<Heard>().0.contains(&cue)
}

#[test]
fn play_on_the_title_starts_stage_one() {
    let mut app = title_app();
    assert_eq!(state(&app), GameState::Title);
    tap(&mut app, KeyCode::Enter);
    tick(&mut app, 5);
    assert_eq!(state(&app), GameState::Playing);
    assert_eq!(app.world().resource::<ActiveStage>().id, 1);
    assert!(heard(&app, Cue::MenuPick));
}

#[test]
fn an_idle_menu_is_not_redrawn() {
    // Menus redraw when their cursor changes. A cursor touched every frame rebuilt the
    // title each frame, and its text never got drawn.
    let mut app = title_app();
    let before = app.world().resource_ref::<MenuCursor>().last_changed();
    tick(&mut app, 5);
    assert_eq!(
        app.world().resource_ref::<MenuCursor>().last_changed(),
        before
    );
}

#[test]
fn stages_opens_the_stage_select_and_escape_comes_back() {
    let mut app = title_app();
    tap(&mut app, KeyCode::ArrowDown);
    assert!(heard(&app, Cue::MenuMove));
    tap(&mut app, KeyCode::Enter);
    assert_eq!(state(&app), GameState::StageSelect);
    tap(&mut app, KeyCode::Escape);
    assert_eq!(state(&app), GameState::Title);
}

#[test]
fn escape_pauses_the_stage_and_stops_game_time() {
    let mut app = base_app(None);
    load(&mut app, "stage_01.ron");
    tap(&mut app, KeyCode::Escape);
    assert_eq!(phase(&app), Some(PlayPhase::Paused));

    let frozen = app.world().resource::<Time<Virtual>>().elapsed();
    key(&mut app, KeyCode::ArrowRight, true);
    tick(&mut app, 30);
    key(&mut app, KeyCode::ArrowRight, false);
    assert_eq!(app.world().resource::<Time<Virtual>>().elapsed(), frozen);

    // Escape again resumes; the stage was kept.
    tap(&mut app, KeyCode::Escape);
    assert_eq!(phase(&app), Some(PlayPhase::Running));
    assert_eq!(app.world().resource::<ActiveStage>().id, 1);
    tick(&mut app, 5);
    assert!(app.world().resource::<Time<Virtual>>().elapsed() > frozen);
}

#[test]
fn quit_to_title_from_the_pause_menu() {
    let mut app = base_app(None);
    load(&mut app, "stage_01.ron");
    tap(&mut app, KeyCode::Escape);
    for _ in 0..3 {
        tap(&mut app, KeyCode::ArrowDown);
    }
    tap(&mut app, KeyCode::Enter);
    assert_eq!(state(&app), GameState::Title);
    assert_eq!(phase(&app), None);
    assert!(!app.world().resource::<Time<Virtual>>().is_paused());
}

/// The Settings line of the keyboard title list.
fn settings_item() -> usize {
    TITLE_ITEMS
        .iter()
        .position(|i| *i == MenuItem::Settings)
        .expect("settings on the title")
}

#[test]
fn jump_can_be_remapped_and_the_change_is_saved() {
    let mut app = title_app();
    // Down to Settings, wherever the title list puts it.
    for _ in 0..settings_item() {
        tap(&mut app, KeyCode::ArrowDown);
    }
    tap(&mut app, KeyCode::Enter);
    assert_eq!(overlay(&app), Overlay::Settings);

    // Down to the Jump row, wherever the settings list puts it.
    let jump_row = SETTINGS_ROWS
        .iter()
        .position(|r| *r == SettingsRow::Key(Action::Jump))
        .expect("a jump row");
    for _ in 0..jump_row {
        tap(&mut app, KeyCode::ArrowDown);
    }
    tap(&mut app, KeyCode::Enter);
    assert_eq!(
        app.world().resource::<SettingsMenu>().waiting,
        Some(Action::Jump)
    );

    // R restarts stages, so it can not be a jump key.
    tap(&mut app, KeyCode::KeyR);
    assert!(app.world().resource::<SettingsMenu>().refused);
    tap(&mut app, KeyCode::KeyK);
    let settings = app.world().resource::<Settings>().clone();
    assert_eq!(settings.keys.key(Action::Jump), KeyCode::KeyK);
    assert_eq!(app.world().resource::<SettingsMenu>().waiting, None);
    // Still on the settings screen: the K press did not leak into the menu.
    assert_eq!(overlay(&app), Overlay::Settings);

    let text = app
        .world()
        .resource::<SaveStore>()
        .read()
        .unwrap()
        .expect("settings were saved");
    assert_eq!(decode(&text).unwrap().settings, settings);

    tap(&mut app, KeyCode::Escape);
    assert_eq!(overlay(&app), Overlay::None);
    assert_eq!(state(&app), GameState::Title);
}

#[test]
fn volume_music_and_shake_change_from_the_settings_screen() {
    let mut app = title_app();
    for _ in 0..settings_item() {
        tap(&mut app, KeyCode::ArrowDown);
    }
    tap(&mut app, KeyCode::Enter);
    let before = app.world().resource::<Settings>().clone();
    tap(&mut app, KeyCode::ArrowLeft);
    assert_eq!(app.world().resource::<Settings>().volume, before.volume - 1);
    tap(&mut app, KeyCode::ArrowDown);
    tap(&mut app, KeyCode::ArrowRight);
    let after = app.world().resource::<Settings>().clone();
    assert_eq!(after.music, before.music + 1, "music has its own row");
    assert_eq!(
        after.volume,
        before.volume - 1,
        "and leaves the sound alone"
    );
    tap(&mut app, KeyCode::ArrowDown);
    tap(&mut app, KeyCode::Enter);
    assert!(!app.world().resource::<Settings>().shake);
}

#[test]
fn a_jump_makes_a_sound() {
    let mut app = title_app();
    tap(&mut app, KeyCode::Enter);
    tick(&mut app, 20);
    tap(&mut app, KeyCode::Space);
    tick(&mut app, 3);
    assert!(heard(&app, Cue::Jump));
}

#[test]
fn daily_quests_open_from_the_title_and_close_with_escape() {
    let mut app = title_app();
    tap(&mut app, KeyCode::ArrowDown);
    tap(&mut app, KeyCode::ArrowDown);
    tap(&mut app, KeyCode::Enter);
    assert_eq!(overlay(&app), Overlay::Quests);
    let book = app.world().resource::<lynxwolf::quests::QuestBook>();
    assert_eq!(book.quests.len(), 3, "today's quests are rolled at once");
    tap(&mut app, KeyCode::Escape);
    assert_eq!(overlay(&app), Overlay::None);
    assert_eq!(state(&app), GameState::Title);
}

/// The game as it starts, on the title, with every stage up to 30 open.
fn fresh_start() -> App {
    let save = r#"{"version":11,"unlocked_stage":30}"#;
    let mut app = base_app_at(Some(save.to_owned()), GameState::Title);
    tick(&mut app, 3);
    app
}

fn open_stages(app: &mut App) {
    tap(app, KeyCode::ArrowDown);
    tap(app, KeyCode::Enter);
    assert_eq!(state(app), GameState::StageSelect);
}

#[test]
fn stages_opens_on_the_highest_open_stage_before_anything_is_played() {
    let mut app = fresh_start();
    open_stages(&mut app);
    assert_eq!(app.world().resource::<StageCursor>().0, 29);
    tap(&mut app, KeyCode::Enter);
    tick(&mut app, 5);
    assert_eq!(app.world().resource::<ActiveStage>().id, 30);
}

#[test]
fn stages_opens_on_the_stage_just_played() {
    let mut app = fresh_start();
    // PLAY still starts the first stage not yet cleared.
    tap(&mut app, KeyCode::Enter);
    tick(&mut app, 5);
    assert_eq!(app.world().resource::<ActiveStage>().id, 1);
    tap(&mut app, KeyCode::Escape);
    for _ in 0..3 {
        tap(&mut app, KeyCode::ArrowDown);
    }
    tap(&mut app, KeyCode::Enter);
    assert_eq!(state(&app), GameState::Title);
    open_stages(&mut app);
    assert_eq!(app.world().resource::<StageCursor>().0, 0);
}

#[test]
fn remapped_run_keys_do_not_change_settings_while_navigating() {
    let mut app = title_app();
    for _ in 0..settings_item() {
        tap(&mut app, KeyCode::ArrowDown);
    }
    tap(&mut app, KeyCode::Enter);
    let settings = &mut *app.world_mut().resource_mut::<Settings>();
    assert!(settings.keys.bind(Action::Left, KeyCode::KeyS));
    assert!(settings.keys.bind(Action::Right, KeyCode::KeyW));
    let before = settings.clone();

    tap(&mut app, KeyCode::KeyS);
    assert_eq!(app.world().resource::<SettingsMenu>().cursor, 1);
    assert_eq!(app.world().resource::<Settings>(), &before);
    tap(&mut app, KeyCode::KeyW);
    assert_eq!(app.world().resource::<SettingsMenu>().cursor, 0);
    assert_eq!(app.world().resource::<Settings>(), &before);
}

#[test]
fn local_name_validates_persists_and_never_changes_the_board_name() {
    use lynxwolf::run::Records;
    let mut app = title_app();
    app.world_mut().resource_mut::<Records>().nickname = "BOARD".into();
    for item in TITLE_ITEMS {
        if item == MenuItem::Profile {
            break;
        }
        tap(&mut app, KeyCode::ArrowDown);
    }
    tap(&mut app, KeyCode::Enter);
    tap(&mut app, KeyCode::KeyR);
    tap(&mut app, KeyCode::Enter);
    assert_eq!(overlay(&app), Overlay::Profile);
    for code in [KeyCode::KeyA, KeyCode::KeyL, KeyCode::Enter] {
        tap(&mut app, code);
    }
    assert_eq!(overlay(&app), Overlay::None);
    let saved = app.world().resource::<SaveStore>().read().unwrap().unwrap();
    let mut reload = base_app_at(Some(saved), GameState::Title);
    tick(&mut reload, 3);
    let records = reload.world().resource::<Records>();
    assert_eq!(records.player_name, "RAL");
    assert_eq!(records.nickname, "BOARD");
    for code in [KeyCode::Enter, KeyCode::Backspace, KeyCode::Escape] {
        tap(&mut app, code);
    }
    assert_eq!(app.world().resource::<Records>().player_name, "RAL");
    tap(&mut app, KeyCode::Enter);
    for _ in 0..3 {
        tap(&mut app, KeyCode::Backspace);
    }
    tap(&mut app, KeyCode::Enter);
    assert!(app.world().resource::<Records>().player_name.is_empty());
}
