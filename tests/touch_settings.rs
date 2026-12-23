//! Headless tests for the touch settings (M7): the settings rows change the controls, and
//! deaths and catches buzz the phone only when the player wants it.

#[path = "common/setup.rs"]
mod setup;
#[path = "common/touches.rs"]
mod touches;

use bevy::prelude::*;

use lynxwolf::death::{DeathCause, PlayerDied};
use lynxwolf::flow::hits::settings_row_y;
use lynxwolf::flow::{GameState, Overlay, SETTINGS_ROWS, SettingsMenu, SettingsRow, settings_rows};
use lynxwolf::settings::{Action, Settings, TouchSettings};
use lynxwolf::sheep::{CatchMethod, StageCleared};
use lynxwolf::touch::haptics::{Buzz, CLEAR_BUZZ_MS, DEATH_BUZZ_MS};
use lynxwolf::touch::{InputDevice, TouchOptions, TouchPad};
use setup::{base_app, load, tick};
use touches::tap_at;

/// Every buzz the game asked for, oldest first.
#[derive(Resource, Default)]
struct Buzzes(Vec<u32>);

fn record_buzzes(mut buzz: MessageReader<Buzz>, mut seen: ResMut<Buzzes>) {
    seen.0.extend(buzz.read().map(|b| b.0));
}

/// The game on the settings screen, as a touch player.
fn settings_app() -> App {
    let mut app = base_app(None);
    load(&mut app, "stage_01.ron");
    app.init_resource::<Buzzes>()
        .add_systems(Last, record_buzzes);
    *app.world_mut().resource_mut::<InputDevice>() = InputDevice::Touch;
    app.world_mut()
        .resource_mut::<NextState<GameState>>()
        .set(GameState::Title);
    tick(&mut app, 3);
    app.world_mut()
        .resource_mut::<NextState<Overlay>>()
        .set(Overlay::Settings);
    tick(&mut app, 3);
    app
}

/// Which line `which` is on for a player on `device`.
fn line(device: InputDevice, which: SettingsRow) -> usize {
    let rows = settings_rows(device);
    rows.iter().position(|&r| r == which).expect("row")
}

/// Where a touch player sees `which`.
fn row(which: SettingsRow) -> f32 {
    settings_row_y(line(InputDevice::Touch, which))
}

fn menu(app: &App) -> SettingsMenu {
    *app.world().resource::<SettingsMenu>()
}

fn switch_to(app: &mut App, device: InputDevice) {
    *app.world_mut().resource_mut::<InputDevice>() = device;
    tick(app, 2);
}

fn touch(app: &App) -> TouchSettings {
    app.world().resource::<Settings>().touch
}

#[test]
fn settings_rows_change_the_touch_controls() {
    let mut app = settings_app();
    let medium = app.world().resource::<TouchPad>().layout.stick_radius;

    tap_at(&mut app, Vec2::new(60.0, row(SettingsRow::TouchSize)));
    tap_at(&mut app, Vec2::new(60.0, row(SettingsRow::TouchSize)));
    assert_eq!(touch(&app).size, 2, "large is the last step");
    tick(&mut app, 1);
    assert_eq!(app.world().resource::<TouchOptions>().size, 1.25);
    let large = app.world().resource::<TouchPad>().layout.stick_radius;
    assert!(large > medium, "the stick grows: {medium} -> {large}");

    tap_at(&mut app, Vec2::new(-60.0, row(SettingsRow::TouchOpacity)));
    assert_eq!(touch(&app).opacity, 0);
    tick(&mut app, 1);
    assert_eq!(app.world().resource::<TouchOptions>().opacity, 0.2);

    tap_at(&mut app, Vec2::new(60.0, row(SettingsRow::TouchSwap)));
    assert!(touch(&app).swap);
    tick(&mut app, 1);
    let layout = app.world().resource::<TouchPad>().layout;
    assert!(layout.jump.center.x < 0.0, "jump moved to the left");
    assert!(layout.in_stick_zone(Vec2::new(200.0, 0.0)));

    tap_at(&mut app, Vec2::new(-60.0, row(SettingsRow::Vibrate)));
    assert!(!touch(&app).vibrate);
}

#[test]
fn deaths_and_catches_buzz_a_touch_player() {
    let mut app = settings_app();
    app.world_mut().write_message(PlayerDied {
        cause: DeathCause::Bitten,
    });
    tick(&mut app, 1);
    app.world_mut().write_message(StageCleared {
        stage: 1,
        counted: true,
        how: CatchMethod::Cornered,
    });
    tick(&mut app, 1);
    assert_eq!(
        app.world().resource::<Buzzes>().0,
        vec![DEATH_BUZZ_MS, CLEAR_BUZZ_MS]
    );
}

#[test]
fn no_buzz_when_vibration_is_off_or_on_a_keyboard() {
    let mut app = settings_app();
    app.world_mut().resource_mut::<Settings>().touch.vibrate = false;
    app.world_mut().write_message(PlayerDied {
        cause: DeathCause::Bitten,
    });
    tick(&mut app, 1);
    app.world_mut().resource_mut::<Settings>().touch.vibrate = true;
    *app.world_mut().resource_mut::<InputDevice>() = InputDevice::Keyboard;
    app.world_mut().write_message(PlayerDied {
        cause: DeathCause::Bitten,
    });
    tick(&mut app, 1);
    assert!(app.world().resource::<Buzzes>().0.is_empty());
}

#[test]
fn a_touch_player_has_no_key_rows() {
    let rows = settings_rows(InputDevice::Touch);
    assert!(!rows.iter().any(|r| matches!(r, SettingsRow::Key(_))));
    assert_eq!(rows.len(), SETTINGS_ROWS.len() - 3);
    assert_eq!(settings_rows(InputDevice::Keyboard), &SETTINGS_ROWS);

    // The line that was LEFT is now the control size, on screen and under the finger.
    let mut app = settings_app();
    let left = line(InputDevice::Keyboard, SettingsRow::Key(Action::Left));
    tap_at(&mut app, Vec2::new(60.0, settings_row_y(left)));
    assert_eq!(touch(&app).size, 2);
    assert_eq!(menu(&app).waiting, None);
}

#[test]
fn a_first_touch_on_a_laptop_hits_the_row_that_was_shown() {
    let mut app = settings_app();
    app.world_mut()
        .resource_mut::<NextState<Overlay>>()
        .set(Overlay::None);
    tick(&mut app, 2);
    *app.world_mut().resource_mut::<InputDevice>() = InputDevice::Keyboard;
    app.world_mut()
        .resource_mut::<NextState<Overlay>>()
        .set(Overlay::Settings);
    tick(&mut app, 3);

    let opacity = line(InputDevice::Keyboard, SettingsRow::TouchOpacity);
    tap_at(&mut app, Vec2::new(-60.0, settings_row_y(opacity)));
    assert_eq!(touch(&app).opacity, 0);
    assert_eq!(
        menu(&app).cursor,
        line(InputDevice::Touch, SettingsRow::TouchOpacity),
        "and the cursor stays on that row in the shorter list"
    );
}

#[test]
fn the_cursor_stays_valid_when_the_device_changes() {
    let mut app = settings_app();
    switch_to(&mut app, InputDevice::Keyboard);
    let cursor =
        |app: &mut App, to: usize| app.world_mut().resource_mut::<SettingsMenu>().cursor = to;

    // The last row of the long list is the last of the short one.
    cursor(&mut app, SETTINGS_ROWS.len() - 1);
    switch_to(&mut app, InputDevice::Touch);
    assert_eq!(
        menu(&app).cursor,
        line(InputDevice::Touch, SettingsRow::Back)
    );
    switch_to(&mut app, InputDevice::Keyboard);
    assert_eq!(menu(&app).cursor, SETTINGS_ROWS.len() - 1);

    // A key row that disappears hands over to the next row down, and stops waiting.
    let jump = line(InputDevice::Keyboard, SettingsRow::Key(Action::Jump));
    cursor(&mut app, jump);
    app.world_mut().resource_mut::<SettingsMenu>().waiting = Some(Action::Jump);
    switch_to(&mut app, InputDevice::Touch);
    assert_eq!(
        menu(&app).cursor,
        line(InputDevice::Touch, SettingsRow::TouchSize)
    );
    assert_eq!(menu(&app).waiting, None);
}
