//! Headless tests of the helpful objects (ROADMAP 6.1) on the Object Lab dev level.

mod common;
#[path = "common/keys.rs"]
mod keys;

use bevy::prelude::*;

use common::setup::load;
use common::{app_with, standing_in, teleport_wolf, tick, wolf};
use keys::key;
use lynxwolf::config::TILE_SIZE;
use lynxwolf::objects::logic::DropState;
use lynxwolf::objects::{BellLure, Cage, Crate, Door, Dropper, Lever};
use lynxwolf::physics::{Position, PreviousPosition, Solid};
use lynxwolf::sheep::Sheep;

const LAB: &str = "object_lab.ron";

/// Puts the wolf standing in tile `at`, raised by `dy` px.
fn put(app: &mut App, at: (usize, usize), dy: f32) {
    let spot = standing_in(app, at) + Vec2::new(0.0, dy);
    teleport_wolf(app, spot);
}

fn kill_wolf(app: &mut App) {
    let (pos, _) = wolf(app);
    teleport_wolf(app, Vec2::new(pos.x, -500.0));
    tick(app, 3);
}

#[test]
fn a_spring_launches_the_wolf_onto_the_ledge() {
    let mut app = app_with(LAB);
    // Just above the spring's top (8 px over the floor), falling onto it.
    let above = standing_in(&app, (6, 9)) + Vec2::new(0.0, 10.0);
    teleport_wolf(&mut app, above);
    let mut top = above.y;
    for _ in 0..60 {
        tick(&mut app, 1);
        top = top.max(wolf(&mut app).0.y);
    }
    let floor = standing_in(&app, (6, 9)).y;
    assert!(
        top - floor > 4.0 * TILE_SIZE,
        "a spring sends the wolf over four tiles up, got {}",
        top - floor
    );
}

#[test]
fn a_jump_pressed_around_the_landing_does_not_cut_a_spring_short() {
    // The wolf touches down on tick 18: 12 and 17 are inside the jump buffer, 20 and 23
    // inside coyote time.
    for press in [12, 17, 20, 23] {
        let mut app = app_with(LAB);
        let floor = standing_in(&app, (6, 9)).y;
        let above = standing_in(&app, (6, 9)) + Vec2::new(0.0, 40.0);
        teleport_wolf(&mut app, above);
        let mut top = floor;
        for frame in 0..50 {
            if frame == press {
                key(&mut app, KeyCode::Space, true);
            }
            tick(&mut app, 1);
            if frame > 30 {
                top = top.max(wolf(&mut app).0.y);
            }
        }
        assert!(
            top - floor > 4.0 * TILE_SIZE,
            "pressed on frame {press}, the spring still throws four tiles up, got {}",
            top - floor
        );
    }
}

#[test]
fn a_lever_opens_its_door_and_a_death_shuts_it() {
    let mut app = app_with(LAB);
    let door_solid = |app: &mut App| {
        let mut q = app.world_mut().query::<(&Door, Has<Solid>)>();
        let (door, solid) = q.single(app.world()).unwrap();
        (door.open, solid)
    };
    assert_eq!(door_solid(&mut app), (false, true));
    put(&mut app, (16, 9), 0.0);
    tick(&mut app, 3);
    assert_eq!(door_solid(&mut app), (true, false), "lever on: door open");

    // Walk through where the door was.
    put(&mut app, (18, 9), 0.0);
    key(&mut app, KeyCode::ArrowRight, true);
    tick(&mut app, 40);
    key(&mut app, KeyCode::ArrowRight, false);
    let past = standing_in(&app, (21, 9)).x;
    assert!(wolf(&mut app).0.x > past, "walked through the open door");

    kill_wolf(&mut app);
    assert_eq!(door_solid(&mut app), (false, true), "a death shuts it");
    let mut levers = app.world_mut().query::<&Lever>();
    assert!(levers.iter(app.world()).all(|l| !l.on), "levers reset");
}

#[test]
fn standing_on_a_lever_flips_it_once() {
    let mut app = app_with(LAB);
    put(&mut app, (16, 9), 0.0);
    tick(&mut app, 30);
    let mut q = app.world_mut().query::<&Door>();
    assert!(
        q.single(app.world()).unwrap().open,
        "still open after standing on it"
    );
}

#[test]
fn biting_the_rope_drops_its_crate_onto_the_floor_as_a_box() {
    let mut app = app_with(LAB);
    put(&mut app, (32, 9), 40.0);
    tick(&mut app, 2);
    put(&mut app, (28, 9), 0.0);
    tick(&mut app, 40);
    let mut q = app
        .world_mut()
        .query_filtered::<(&Dropper, &Position, Has<Solid>), With<Crate>>();
    let (dropper, pos, solid) = q.single(app.world()).unwrap();
    assert_eq!(dropper.state, DropState::Down);
    assert!(solid, "a landed crate is a box");
    let floor = standing_in(&app, (32, 9)).y - 9.0;
    assert!(
        (pos.0.y - (floor + 8.0)).abs() < 0.5,
        "on the floor, at {}",
        pos.0.y
    );

    kill_wolf(&mut app);
    let (dropper, _, solid) = q.single(app.world()).unwrap();
    assert_eq!(dropper.state, DropState::Up, "back on its rope");
    assert!(!solid);
}

#[test]
fn the_second_lever_drops_the_cage() {
    let mut app = app_with(LAB);
    put(&mut app, (36, 9), 0.0);
    tick(&mut app, 40);
    let mut q = app.world_mut().query_filtered::<&Dropper, With<Cage>>();
    assert_eq!(q.single(app.world()).unwrap().state, DropState::Down);
}

#[test]
fn a_bell_pulls_a_nearby_sheep_to_it() {
    let mut app = app_with(LAB);
    // Put the sheep five tiles right of the bell, out of the wolf's flee range.
    let start = standing_in(&app, (31, 9)) - Vec2::new(0.0, 4.0);
    {
        let mut q = app
            .world_mut()
            .query_filtered::<(&mut Position, &mut PreviousPosition), With<Sheep>>();
        let (mut pos, mut prev) = q.single_mut(app.world_mut()).unwrap();
        pos.0 = start;
        prev.0 = start;
    }
    put(&mut app, (26, 9), 0.0);
    tick(&mut app, 2);
    assert!(app.world().resource::<BellLure>().at.is_some(), "rung");
    // Step off so the wolf does not scare it.
    put(&mut app, (8, 9), 0.0);
    // Five tiles at the sheep's walking speed (50 px/s) is about 1.6 s.
    tick(&mut app, 150);
    let mut q = app.world_mut().query_filtered::<&Position, With<Sheep>>();
    let x = q.single(app.world()).unwrap().0.x;
    let bell = standing_in(&app, (26, 9)).x;
    assert!(
        (x - bell).abs() < 4.0,
        "the sheep walked to the bell, at {x}, bell {bell}"
    );

    tick(&mut app, 240);
    assert!(
        app.world().resource::<BellLure>().at.is_none(),
        "the pull fades"
    );
}

#[test]
fn a_level_reload_silences_the_bell() {
    let mut app = app_with(LAB);
    put(&mut app, (26, 9), 0.0);
    tick(&mut app, 2);
    assert!(app.world().resource::<BellLure>().at.is_some(), "rung");
    load(&mut app, LAB);
    assert_eq!(
        *app.world().resource::<BellLure>(),
        BellLure::default(),
        "the new level's sheep is not pulled"
    );
}

#[test]
fn a_burrow_leads_to_its_other_mouth_and_back() {
    let mut app = app_with(LAB);
    put(&mut app, (54, 9), 0.0);
    key(&mut app, KeyCode::ArrowRight, true);
    let out = standing_in(&app, (11, 5));
    let near = |app: &mut App| wolf(app).0.distance(out) < 12.0;
    let mut ticks = 0;
    while !near(&mut app) && ticks < 90 {
        tick(&mut app, 1);
        ticks += 1;
    }
    key(&mut app, KeyCode::ArrowRight, false);
    assert!(near(&mut app), "out on the ledge");
    // Standing in the way out does not send it back.
    tick(&mut app, 60);
    assert!((wolf(&mut app).0.y - out.y).abs() < 1.0);
    // Off it and in again does.
    put(&mut app, (9, 5), 0.0);
    key(&mut app, KeyCode::ArrowRight, true);
    tick(&mut app, 60);
    key(&mut app, KeyCode::ArrowRight, false);
    let floor = standing_in(&app, (56, 9));
    assert!(wolf(&mut app).0.distance(floor) < 60.0, "back at the start");
}
