//! Headless tests of the ways to catch the sheep (ROADMAP 6.2) on the Object Lab dev level.

mod common;

use bevy::prelude::*;

use common::{app_with, standing_in, teleport_wolf, tick, wolf};
use lynxwolf::physics::{Position, PreviousPosition};
use lynxwolf::sheep::{CatchMethod, Sheep, StageCleared};

const LAB: &str = "object_lab.ron";

/// Every clear the game sent, in order.
#[derive(Resource, Default)]
struct Seen(Vec<CatchMethod>);

fn record(mut cleared: MessageReader<StageCleared>, mut seen: ResMut<Seen>) {
    seen.0.extend(cleared.read().map(|c| c.how));
}

fn lab() -> App {
    let mut app = app_with(LAB);
    app.init_resource::<Seen>()
        .add_systems(FixedPostUpdate, record);
    app
}

fn seen(app: &App) -> Vec<CatchMethod> {
    app.world().resource::<Seen>().0.clone()
}

/// Puts the sheep standing in tile `at`.
fn move_sheep(app: &mut App, at: (usize, usize)) -> Vec2 {
    let spot = standing_in(app, at) - Vec2::new(0.0, 4.0);
    let mut q = app
        .world_mut()
        .query_filtered::<(&mut Position, &mut PreviousPosition), With<Sheep>>();
    if let Ok((mut pos, mut prev)) = q.single_mut(app.world_mut()) {
        pos.0 = spot;
        prev.0 = spot;
    }
    spot
}

fn put_wolf(app: &mut App, at: (usize, usize), dy: f32) {
    let spot = standing_in(app, at) + Vec2::new(0.0, dy);
    teleport_wolf(app, spot);
}

#[test]
fn running_into_the_sheep_corners_it() {
    let mut app = lab();
    let at = move_sheep(&mut app, (12, 9));
    teleport_wolf(&mut app, at);
    tick(&mut app, 3);
    assert_eq!(seen(&app), [CatchMethod::Cornered]);
}

#[test]
fn a_dropped_cage_cages_the_sheep_under_it() {
    let mut app = lab();
    put_wolf(&mut app, (36, 9), 0.0);
    tick(&mut app, 2);
    // Step away so the sheep does not run, and put it under the falling cage.
    put_wolf(&mut app, (8, 9), 0.0);
    move_sheep(&mut app, (42, 9));
    tick(&mut app, 40);
    assert_eq!(seen(&app), [CatchMethod::Caged]);
}

#[test]
fn a_dropped_crate_crushes_the_sheep_under_it() {
    let mut app = lab();
    put_wolf(&mut app, (32, 9), 40.0);
    tick(&mut app, 2);
    put_wolf(&mut app, (8, 9), 0.0);
    move_sheep(&mut app, (32, 9));
    tick(&mut app, 40);
    assert_eq!(seen(&app), [CatchMethod::Crushed]);
}

#[test]
fn catching_a_sheep_that_hears_a_bell_is_a_lure() {
    let mut app = lab();
    move_sheep(&mut app, (31, 9));
    put_wolf(&mut app, (26, 9), 0.0);
    tick(&mut app, 2);
    put_wolf(&mut app, (8, 9), 0.0);
    tick(&mut app, 60);
    let mut q = app.world_mut().query_filtered::<&Position, With<Sheep>>();
    let at = q.single(app.world()).unwrap().0;
    teleport_wolf(&mut app, at);
    tick(&mut app, 3);
    assert_eq!(seen(&app), [CatchMethod::Lured]);
}

#[test]
fn touching_the_bell_and_the_sheep_at_once_is_a_lure() {
    let mut app = lab();
    let at = move_sheep(&mut app, (26, 9));
    teleport_wolf(&mut app, at);
    tick(&mut app, 3);
    assert_eq!(seen(&app), [CatchMethod::Lured]);
}

#[test]
fn a_cage_on_the_wolf_catches_nothing_and_hurts_nobody() {
    let mut app = lab();
    put_wolf(&mut app, (36, 9), 0.0);
    tick(&mut app, 2);
    put_wolf(&mut app, (42, 9), 0.0);
    tick(&mut app, 40);
    assert!(seen(&app).is_empty());
    let (pos, _) = wolf(&mut app);
    let cage_x = standing_in(&app, (42, 9)).x;
    assert!(
        (pos.x - cage_x).abs() < 8.0,
        "the wolf was not sent back to the spawn, at {}",
        pos.x
    );
}
