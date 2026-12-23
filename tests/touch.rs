//! Headless tests for the M7 touch controls: real `TouchInput` messages, as the browser
//! sends them, aimed at the stick zone, the jump button and the pause button.

#[path = "common/keys.rs"]
mod keys;
#[path = "common/setup.rs"]
mod setup;
#[path = "common/touches.rs"]
mod touches;

use bevy::input::touch::TouchPhase;
use bevy::prelude::*;
use bevy::window::{AppLifecycle, WindowOccluded};

use lynxwolf::flow::{GameState, Overlay, PlayPhase};
use lynxwolf::level::CurrentLevel;
use lynxwolf::physics::Position;
use lynxwolf::player::input::InputState;
use lynxwolf::player::{Player, SpawnPoint};
use lynxwolf::touch::back::{LeaveApp, PHONE_BACK_KEY};
use lynxwolf::touch::{InputDevice, LandscapeRequest, ScreenSpace, TouchPad};
use setup::{base_app, load, tick};
use touches::{send, tap_at, touch_down, touch_up};

/// A spot well inside the stick zone (the left part of the screen).
const STICK_AT: Vec2 = Vec2::new(-150.0, -60.0);

fn touch_move(app: &mut App, id: u64, at: Vec2) {
    send(app, id, at, TouchPhase::Moved);
}

/// Center of the jump button.
fn jump_at(app: &App) -> Vec2 {
    app.world().resource::<TouchPad>().layout.jump.center
}

/// Center of the pause button.
fn pause_at(app: &App) -> Vec2 {
    app.world().resource::<TouchPad>().layout.pause.center
}

fn app_with(file: &str) -> App {
    let mut app = base_app(None);
    load(&mut app, file);
    app
}

/// The wolf's position and spawn point.
fn wolf(app: &mut App) -> (Vec2, Vec2) {
    let mut q = app
        .world_mut()
        .query_filtered::<(&Position, &SpawnPoint), With<Player>>();
    let (pos, spawn) = q.single(app.world()).expect("exactly one wolf");
    (pos.0, spawn.0)
}

fn phase(app: &App) -> PlayPhase {
    *app.world().resource::<State<PlayPhase>>().get()
}

#[test]
fn the_stick_runs_the_wolf_both_ways() {
    let mut app = app_with("sandbox.ron");
    let (start, _) = wolf(&mut app);
    touch_down(&mut app, 1, STICK_AT);
    // Past the rim (53 px on this screen): the center follows to 27 px.
    touch_move(&mut app, 1, STICK_AT + Vec2::new(80.0, 0.0));
    tick(&mut app, 30);
    assert_eq!(*app.world().resource::<InputDevice>(), InputDevice::Touch);
    let (right, _) = wolf(&mut app);
    assert!(right.x > start.x + 20.0, "ran right: {start} -> {right}");

    // A short move back past the moved center turns around, still right of where the
    // thumb first landed.
    touch_move(&mut app, 1, STICK_AT + Vec2::new(10.0, 0.0));
    tick(&mut app, 30);
    let (left, _) = wolf(&mut app);
    assert!(left.x < right.x - 20.0, "ran left: {right} -> {left}");

    touch_up(&mut app, 1, STICK_AT);
    tick(&mut app, 20);
    let (a, _) = wolf(&mut app);
    tick(&mut app, 10);
    let (b, _) = wolf(&mut app);
    assert!((a.x - b.x).abs() < 0.5, "stopped after release");
}

#[test]
fn a_small_wobble_does_not_move_the_wolf() {
    let mut app = app_with("sandbox.ron");
    let (start, _) = wolf(&mut app);
    touch_down(&mut app, 1, STICK_AT);
    touch_move(&mut app, 1, STICK_AT + Vec2::new(5.0, 3.0));
    tick(&mut app, 30);
    let (now, _) = wolf(&mut app);
    assert!((now.x - start.x).abs() < 0.5, "dead zone: {start} -> {now}");
}

#[test]
fn the_jump_button_jumps_and_holding_jumps_higher() {
    let peak = |hold: bool| {
        let mut app = app_with("sandbox.ron");
        let (start, _) = wolf(&mut app);
        let at = jump_at(&app);
        touch_down(&mut app, 7, at);
        if !hold {
            touch_up(&mut app, 7, at);
        }
        let mut best = start.y;
        for _ in 0..60 {
            tick(&mut app, 1);
            best = best.max(wolf(&mut app).0.y);
        }
        best - start.y
    };
    let tap = peak(false);
    let held = peak(true);
    assert!(tap > 8.0, "a tap jumps: {tap}");
    assert!(held > tap + 4.0, "holding jumps higher: {held} vs {tap}");
}

#[test]
fn running_and_jumping_at_once_uses_two_fingers() {
    let mut app = app_with("sandbox.ron");
    let (start, _) = wolf(&mut app);
    touch_down(&mut app, 1, STICK_AT);
    touch_move(&mut app, 1, STICK_AT + Vec2::new(30.0, 0.0));
    let at = jump_at(&app);
    touch_down(&mut app, 2, at);
    tick(&mut app, 12);
    let (now, _) = wolf(&mut app);
    assert!(
        now.x > start.x + 5.0 && now.y > start.y + 8.0,
        "{start} -> {now}"
    );
    let pad = app.world().resource::<TouchPad>();
    assert_eq!(pad.stick.map(|s| s.id), Some(1));
    assert_eq!(pad.jump, Some(2));
}

#[test]
fn the_pause_button_pauses() {
    let mut app = app_with("sandbox.ron");
    let at = pause_at(&app);
    touch_down(&mut app, 3, at);
    tick(&mut app, 2);
    assert_eq!(phase(&app), PlayPhase::Paused);
    let pad = app.world().resource::<TouchPad>();
    assert!(pad.stick.is_none() && pad.jump.is_none());
}

#[test]
fn a_thumb_held_through_a_restart_does_not_run_into_the_stage() {
    let mut app = app_with("sandbox.ron");
    touch_down(&mut app, 1, STICK_AT);
    touch_move(&mut app, 1, STICK_AT + Vec2::new(30.0, 0.0));
    tick(&mut app, 5);
    app.world_mut().resource_mut::<CurrentLevel>().set_changed();
    tick(&mut app, 10);
    let (start, spawn) = wolf(&mut app);
    assert!(start.distance(spawn) < 2.0, "reloaded");
    tick(&mut app, 20);
    let (now, _) = wolf(&mut app);
    assert!((now.x - start.x).abs() < 0.5, "held off: {start} -> {now}");
    // Back to the middle and out again: runs.
    touch_move(&mut app, 1, STICK_AT);
    touch_move(&mut app, 1, STICK_AT + Vec2::new(30.0, 0.0));
    tick(&mut app, 20);
    let (later, _) = wolf(&mut app);
    assert!(
        later.x > now.x + 10.0,
        "runs after re-centering: {now} -> {later}"
    );
}

#[test]
fn turning_the_phone_upright_pauses_and_ignores_touches() {
    let mut app = app_with("sandbox.ron");
    *app.world_mut().resource_mut::<InputDevice>() = InputDevice::Touch;
    *app.world_mut().resource_mut::<ScreenSpace>() = ScreenSpace {
        half: Vec2::new(135.0, 240.0),
        logical_per_px: 1.0,
    };
    tick(&mut app, 3);
    assert_eq!(phase(&app), PlayPhase::Paused);
    tap_at(&mut app, Vec2::new(0.0, 0.0));
    assert_eq!(app.world().resource::<InputState>().tap, None);
    // The tap asks the page to go sideways instead (fullscreen and a landscape lock).
    let asked = app.world().resource::<Messages<LandscapeRequest>>().len();
    assert!(asked > 0, "a tap on the notice asks for landscape");
}

#[test]
fn hiding_the_page_pauses_a_running_stage() {
    let mut app = app_with("sandbox.ron");
    app.world_mut().write_message(WindowOccluded {
        window: Entity::PLACEHOLDER,
        occluded: true,
    });
    tick(&mut app, 2);
    assert_eq!(phase(&app), PlayPhase::Paused);
}

#[test]
fn the_app_being_suspended_pauses_a_running_stage() {
    let mut app = app_with("sandbox.ron");
    app.world_mut().write_message(AppLifecycle::Suspended);
    tick(&mut app, 2);
    assert_eq!(phase(&app), PlayPhase::Paused);
}

/// One press of the phone's Back, down and up in the same frame as a gesture sends it.
fn back(app: &mut App) {
    keys::key(app, PHONE_BACK_KEY, true);
    keys::key(app, PHONE_BACK_KEY, false);
    tick(app, 2);
}

/// How often the game asked to leave the app.
fn left(app: &App) -> usize {
    app.world().resource::<Messages<LeaveApp>>().len()
}

#[test]
fn the_phone_back_pauses_and_resumes_and_stays_a_touch_device() {
    let mut app = app_with("sandbox.ron");
    *app.world_mut().resource_mut::<InputDevice>() = InputDevice::Touch;
    back(&mut app);
    assert_eq!(phase(&app), PlayPhase::Paused);
    assert_eq!(*app.world().resource::<InputDevice>(), InputDevice::Touch);
    back(&mut app);
    assert_eq!(phase(&app), PlayPhase::Running);
    assert_eq!(left(&app), 0);
}

#[test]
fn back_leaves_only_from_the_title_with_nothing_open() {
    let mut app = app_with("sandbox.ron");
    app.world_mut()
        .resource_mut::<NextState<GameState>>()
        .set(GameState::Title);
    app.world_mut()
        .resource_mut::<NextState<Overlay>>()
        .set(Overlay::Settings);
    tick(&mut app, 3);
    back(&mut app);
    let overlay = *app.world().resource::<State<Overlay>>().get();
    assert_eq!(overlay, Overlay::None, "Back closed the screen");
    assert_eq!(left(&app), 0);
    back(&mut app);
    assert!(left(&app) > 0);
}

#[test]
fn a_second_finger_on_the_jump_side_jumps_like_a_second_key() {
    let mut app = app_with("sandbox.ron");
    let ground = wolf(&mut app).0.y;
    let jump = jump_at(&app);
    let beside = jump + Vec2::new(-30.0, 30.0);
    touch_down(&mut app, 1, jump);
    tick(&mut app, 90);
    assert_eq!(
        wolf(&mut app).0.y,
        ground,
        "down again, the first still held"
    );

    // Alternating thumbs: the second lands before the first lifts.
    touch_down(&mut app, 2, beside);
    tick(&mut app, 2);
    touch_up(&mut app, 1, jump);
    tick(&mut app, 2);
    assert!(app.world().resource::<InputState>().jump_held);
    tick(&mut app, 16);
    assert!(wolf(&mut app).0.y > ground + 30.0, "a full jump");
    touch_up(&mut app, 2, beside);
    assert!(!app.world().resource::<InputState>().jump_held);
}
