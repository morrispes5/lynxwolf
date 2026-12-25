//! Play Swing Hall by touching the stick and jump button when its signs say GO.

#[path = "common/setup.rs"]
mod setup;
#[path = "common/touches.rs"]
#[allow(dead_code)]
mod touches;

use bevy::ecs::schedule::{Schedules, SingleThreadedExecutor};
use bevy::input::touch::TouchPhase;
use bevy::prelude::*;
use lynxwolf::config::TILE_SIZE;
use lynxwolf::death::DeathCounter;
use lynxwolf::physics::Position;
use lynxwolf::player::{Player, SpawnPoint};
use lynxwolf::save::Progress;
use lynxwolf::touch::{InputDevice, ScreenSpace, TouchPad};
use lynxwolf::ui::sign_view::SignViewPlugin;
use lynxwolf::ui::text::PixelText;
use setup::tick;
use touches::{send, touch_down, touch_up};

const STICK: Vec2 = Vec2::new(-150.0, -60.0);

fn hall() -> App {
    let mut app = setup::base_app(None);
    app.add_plugins(SignViewPlugin);
    let size = UVec2::new(1280, 576);
    app.insert_resource(ScreenSpace::new(
        size,
        lynxwolf::camera::screen_scale(size),
        2.0,
    ));
    setup::load(&mut app, "stage_17.ron");
    for (_, schedule) in app.world_mut().resource_mut::<Schedules>().iter_mut() {
        schedule.set_executor(SingleThreadedExecutor::new());
    }
    app
}

fn wolf(app: &mut App) -> (f32, f32) {
    let world = app.world_mut();
    let (x, flag) = world
        .query_filtered::<(&Position, &SpawnPoint), With<Player>>()
        .single(world)
        .unwrap();
    (x.0.x / TILE_SIZE, flag.0.x / TILE_SIZE)
}

fn go(app: &mut App) -> bool {
    let world = app.world_mut();
    world
        .query::<(&PixelText, &ChildOf)>()
        .iter(world)
        .any(|(text, parent)| {
            text.text.starts_with("GO!")
                && world.get::<Visibility>(parent.parent()) == Some(&Visibility::Inherited)
        })
}

fn deaths(app: &App) -> u64 {
    app.world().resource::<DeathCounter>().total
}

fn on_signal(app: &mut App, reaction: usize) {
    touch_down(app, 1, STICK);
    let mut waiting = false;
    for _ in 0..400 {
        if !go(app) {
            waiting = true;
        } else if waiting {
            tick(app, reaction);
            return;
        }
        tick(app, 1);
    }
    panic!("no signal at {:?}", wolf(app));
}

// One finger holds right. The other holds jump for a third of a second at each edge.
fn run(app: &mut App, end: f32, jumps: &[f32]) {
    let before = deaths(app);
    let button = app.world().resource::<TouchPad>().layout.jump.center;
    let mut next = 0;
    send(app, 1, STICK + Vec2::new(80.0, 0.0), TouchPhase::Moved);
    for _ in 0..400 {
        let x = wolf(app).0;
        assert_eq!(deaths(app), before, "died running to {end} at {x}");
        if x >= end || app.world().resource::<Progress>().cleared.contains(&17) {
            touch_up(app, 1, STICK);
            tick(app, 10);
            return;
        }
        if next < jumps.len() && x >= jumps[next] {
            touch_down(app, 2, button);
            tick(app, 19);
            touch_up(app, 2, button);
            next += 1;
        } else {
            tick(app, 1);
        }
    }
    panic!("stuck at {:?} going to {end}", wolf(app));
}

#[test]
fn touch_from_spawn_through_all_five_signals() {
    let mut app = hall();
    for (stop, jump, flag) in [
        (19.1, None, 19.5),
        (34.1, None, 34.5),
        (44.1, Some(36.3), 44.5),
        (67.7, None, 44.5),
    ] {
        on_signal(&mut app, 12);
        run(&mut app, stop, jump.as_slice());
        assert_eq!(wolf(&mut app).1, flag);
    }
    tick(&mut app, 200);
    touch_down(&mut app, 1, STICK);
    run(&mut app, 78.1, &[]);
    on_signal(&mut app, 12);
    run(&mut app, 94.1, &[80.3]);
    assert_eq!(wolf(&mut app).1, 94.5);
    touch_down(&mut app, 1, STICK);
    run(&mut app, 112.0, &[97.9, 103.5]);
    assert!(app.world().resource::<Progress>().cleared.contains(&17));
    assert_eq!(deaths(&app), 0);
    assert_eq!(*app.world().resource::<InputDevice>(), InputDevice::Touch);
}

#[test]
fn falling_in_the_first_pit_keeps_the_pair_behind_you() {
    let mut app = hall();
    on_signal(&mut app, 6);
    run(&mut app, 19.1, &[]);
    on_signal(&mut app, 6);
    run(&mut app, 34.1, &[]);
    touch_down(&mut app, 1, STICK);
    send(&mut app, 1, STICK + Vec2::new(80.0, 0.0), TouchPhase::Moved);
    for _ in 0..140 {
        if deaths(&app) > 0 {
            break;
        }
        tick(&mut app, 1);
    }
    assert_eq!(deaths(&app), 1);
    assert_eq!(wolf(&mut app), (34.5, 34.5));
    touch_up(&mut app, 1, STICK);
    on_signal(&mut app, 12);
    run(&mut app, 44.1, &[36.3]);
    assert_eq!(wolf(&mut app).1, 44.5);
}
