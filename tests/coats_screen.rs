//! Headless tests for the COATS screen: an owned coat is worn from it by keys or by tap, a
//! locked one is refused, and the coat rules hold when a stage is loaded under it.

#[path = "common/keys.rs"]
mod keys;
#[path = "common/setup.rs"]
mod setup;
#[path = "common/touches.rs"]
mod touches;

use bevy::prelude::*;

use keys::key;
use lynxwolf::audio::{Cue, Sfx};
use lynxwolf::flow::coats::{COATS_BACK, coat_row_box};
use lynxwolf::flow::{CoatsMenu, GameState, Overlay, PlayPhase};
use lynxwolf::run::StageRun;
use lynxwolf::save::{SaveStore, decode};
use lynxwolf::settings::{Settings, WolfSkin};
use lynxwolf::touch::InputDevice;
use setup::{base_app, load, tick};
use touches::tap_at;

/// Every cue asked for so far.
#[derive(Resource, Default)]
struct Heard(Vec<Cue>);

fn listen(mut sfx: MessageReader<Sfx>, mut heard: ResMut<Heard>) {
    heard.0.extend(sfx.read().map(|s| s.0));
}

/// Glacier (row 3) and Tempest (row 6) are owned.
const SAVE: &str = r#"{"version":11,"coats":["glacier","tempest"]}"#;

fn app() -> App {
    let mut app = base_app(Some(SAVE.to_owned()));
    load(&mut app, "stage_01.ron");
    app.init_resource::<Heard>().add_systems(Last, listen);
    app
}

fn open(app: &mut App) {
    app.world_mut()
        .resource_mut::<NextState<Overlay>>()
        .set(Overlay::Coats);
    tick(app, 3);
}

/// The coats screen over the title, for a keyboard or a touch player.
fn coats_app(device: InputDevice) -> App {
    let mut app = app();
    *app.world_mut().resource_mut::<InputDevice>() = device;
    app.world_mut()
        .resource_mut::<NextState<GameState>>()
        .set(GameState::Title);
    tick(&mut app, 3);
    open(&mut app);
    app
}

fn press(app: &mut App, code: KeyCode) {
    key(app, code, true);
    tick(app, 1);
    key(app, code, false);
    tick(app, 2);
}

fn tap(app: &mut App, at: Vec2) {
    tap_at(app, at);
    tick(app, 2);
}

fn skin(app: &App) -> WolfSkin {
    app.world().resource::<Settings>().skin
}

fn menu(app: &App) -> CoatsMenu {
    *app.world().resource::<CoatsMenu>()
}

fn overlay(app: &App) -> Overlay {
    *app.world().resource::<State<Overlay>>().get()
}

fn creaks(app: &App) -> usize {
    let heard = &app.world().resource::<Heard>().0;
    heard.iter().filter(|c| **c == Cue::Creak).count()
}

#[test]
fn the_arrows_and_enter_wear_an_owned_coat_and_it_is_saved() {
    let mut app = coats_app(InputDevice::Keyboard);
    assert_eq!(menu(&app).row, 0, "on the worn coat");
    for _ in 0..3 {
        press(&mut app, KeyCode::ArrowDown);
    }
    press(&mut app, KeyCode::Enter);
    assert_eq!(skin(&app), WolfSkin::Glacier);
    assert_eq!(overlay(&app), Overlay::Coats, "picking does not close");
    let text = app.world().resource::<SaveStore>().read();
    let text = text.unwrap().expect("saved");
    assert_eq!(decode(&text).unwrap().settings.skin, WolfSkin::Glacier);
    press(&mut app, KeyCode::Escape);
    assert_eq!(overlay(&app), Overlay::None);
    // Reopened, the cursor is on the coat now worn.
    open(&mut app);
    assert_eq!(menu(&app).row, 3);
}

#[test]
fn a_locked_coat_changes_nothing_and_says_so_until_the_cursor_moves() {
    let mut app = coats_app(InputDevice::Keyboard);
    press(&mut app, KeyCode::ArrowDown);
    press(&mut app, KeyCode::Enter);
    assert_eq!(skin(&app), WolfSkin::Grey);
    assert!(menu(&app).locked);
    assert_eq!(creaks(&app), 1);
    press(&mut app, KeyCode::ArrowDown);
    assert!(!menu(&app).locked);
}

#[test]
fn a_tap_wears_a_coat_and_only_back_leaves() {
    let mut app = coats_app(InputDevice::Touch);
    tap(&mut app, coat_row_box(6).center);
    assert_eq!(skin(&app), WolfSkin::Tempest);
    tap(&mut app, coat_row_box(1).center);
    assert_eq!(skin(&app), WolfSkin::Tempest);
    assert!(menu(&app).locked);
    // Below the last row and above the first: nothing.
    tap(&mut app, Vec2::new(0.0, -110.0));
    tap(&mut app, Vec2::new(0.0, 100.0));
    assert_eq!(overlay(&app), Overlay::Coats);
    tap(&mut app, coat_row_box(0).center);
    assert_eq!(skin(&app), WolfSkin::Grey);
    tap(&mut app, COATS_BACK.hit.center);
    assert_eq!(overlay(&app), Overlay::None);
}

#[test]
fn an_idle_coats_screen_writes_nothing() {
    let mut app = coats_app(InputDevice::Keyboard);
    let changed = |app: &App| {
        (
            app.world().resource_ref::<CoatsMenu>().last_changed(),
            app.world().resource_ref::<Settings>().last_changed(),
        )
    };
    // Picking the coat already worn writes nothing either.
    let before = changed(&app);
    tick(&mut app, 5);
    press(&mut app, KeyCode::Enter);
    assert_eq!(changed(&app), before);
}

#[test]
fn over_a_loaded_stage_a_coat_counts_only_once_it_is_played_in() {
    let mut app = app();
    let phase = |app: &mut App, to| {
        app.world_mut()
            .resource_mut::<NextState<PlayPhase>>()
            .set(to);
        tick(app, 3);
    };
    let worn = |app: &App| app.world().resource::<StageRun>().coat_worn;
    phase(&mut app, PlayPhase::Paused);
    open(&mut app);
    // On and off again while the stage is frozen: nothing was played in it.
    tap(&mut app, coat_row_box(3).center);
    tap(&mut app, coat_row_box(0).center);
    press(&mut app, KeyCode::Escape);
    phase(&mut app, PlayPhase::Running);
    assert!(!worn(&app));

    phase(&mut app, PlayPhase::Paused);
    open(&mut app);
    tap(&mut app, coat_row_box(3).center);
    press(&mut app, KeyCode::Escape);
    phase(&mut app, PlayPhase::Running);
    assert_eq!(skin(&app), WolfSkin::Glacier);
    assert!(worn(&app));
    // Back to grey does not clear the mark.
    phase(&mut app, PlayPhase::Paused);
    open(&mut app);
    tap(&mut app, coat_row_box(0).center);
    press(&mut app, KeyCode::Escape);
    phase(&mut app, PlayPhase::Running);
    assert!(worn(&app));
}
