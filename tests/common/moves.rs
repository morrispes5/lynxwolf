//! Moves for the M11 route tests: put the wolf somewhere, hop onto ledges, read what
//! happened. Shared by `second_routes.rs` and `second_routes_late.rs`.

use bevy::prelude::*;

use crate::common::{app_with, standing_in, teleport_wolf, tick, wolf};
use crate::keys::key;
use lynxwolf::config::TILE_SIZE;
use lynxwolf::death::DeathCounter;
use lynxwolf::flow::PlayPhase;
use lynxwolf::physics::Velocity;
use lynxwolf::physics::aabb::Contacts;
use lynxwolf::player::Player;
use lynxwolf::sheep::{CatchMethod, StageCleared};

/// Every clear the game sent, in order.
#[derive(Resource, Default)]
pub struct Seen(Vec<CatchMethod>);

pub fn record(mut cleared: MessageReader<StageCleared>, mut seen: ResMut<Seen>) {
    seen.0.extend(cleared.read().map(|c| c.how));
}

/// Level `file` with every clear recorded.
pub fn watched(file: &str) -> App {
    let mut app = app_with(file);
    app.init_resource::<Seen>()
        .add_systems(FixedPostUpdate, record);
    app
}

pub fn seen(app: &App) -> Vec<CatchMethod> {
    app.world().resource::<Seen>().0.clone()
}

pub fn put(app: &mut App, at: (usize, usize)) {
    let spot = standing_in(app, at);
    teleport_wolf(app, spot);
    tick(app, 3);
}

pub fn on_ground(app: &mut App) -> bool {
    let world = app.world_mut();
    world
        .query_filtered::<&Contacts, With<Player>>()
        .single(world)
        .expect("one wolf")
        .floor
}

pub fn deaths(app: &App, stage: u32) -> u32 {
    let counter = app.world().resource::<DeathCounter>();
    counter.per_stage.get(&stage).copied().unwrap_or(0)
}

pub fn speed_x(app: &mut App) -> f32 {
    let world = app.world_mut();
    world
        .query_filtered::<&Velocity, With<Player>>()
        .single(world)
        .expect("one wolf")
        .0
        .x
}

pub fn speed_y(app: &mut App) -> f32 {
    let world = app.world_mut();
    world
        .query_filtered::<&Velocity, With<Player>>()
        .single(world)
        .expect("one wolf")
        .0
        .y
}

/// A full jump to the right that brakes (holds left, as a player would) once the wolf is
/// over column `col`, so it lands on a short ledge instead of sliding off. Waits for the
/// landing.
pub fn hop_onto(app: &mut App, col: usize) {
    hop(app, col, Dir::Right);
}

#[derive(Clone, Copy, PartialEq)]
pub enum Dir {
    Left,
    Right,
}

/// [`hop_onto`] either way: toward column `col` until over it, then brake.
pub fn hop(app: &mut App, col: usize, dir: Dir) {
    let (go, brake) = match dir {
        Dir::Right => (KeyCode::ArrowRight, KeyCode::ArrowLeft),
        Dir::Left => (KeyCode::ArrowLeft, KeyCode::ArrowRight),
    };
    let over = |x: f32| match dir {
        Dir::Right => x >= col as f32 * TILE_SIZE,
        Dir::Left => x <= (col + 1) as f32 * TILE_SIZE,
    };
    let moving = |vx: f32| match dir {
        Dir::Right => vx > 0.0,
        Dir::Left => vx < 0.0,
    };
    key(app, go, true);
    key(app, KeyCode::Space, true);
    let mut going = true;
    let mut braking = false;
    for frame in 0..150 {
        tick(app, 1);
        if frame == 20 {
            key(app, KeyCode::Space, false);
        }
        if going && over(wolf(app).0.x) {
            key(app, go, false);
            key(app, brake, true);
            going = false;
            braking = true;
        }
        if braking && !moving(speed_x(app)) {
            key(app, brake, false);
            braking = false;
        }
        if frame > 5 && on_ground(app) {
            break;
        }
    }
    key(app, KeyCode::ArrowRight, false);
    key(app, KeyCode::ArrowLeft, false);
    key(app, KeyCode::Space, false);
    tick(app, 3);
}

/// Walks right until the wolf is over the last column of a ledge that ends at `last`,
/// for the run-up of the next hop.
pub fn walk_to_edge(app: &mut App, last: usize) {
    let near = last as f32 * TILE_SIZE + 2.0;
    key(app, KeyCode::ArrowRight, true);
    for _ in 0..900 {
        if wolf(app).0.x >= near {
            break;
        }
        tick(app, 1);
    }
    key(app, KeyCode::ArrowRight, false);
    tick(app, 4);
}

/// Panics unless the wolf stands in tile `at`.
pub fn assert_standing(app: &mut App, at: (usize, usize), what: &str) {
    let want = standing_in(app, at);
    let (pos, _) = wolf(app);
    assert!(
        (pos.y - want.y).abs() < 1.0 && (pos.x - want.x).abs() <= TILE_SIZE,
        "{what}: wanted to stand in {at:?}, at {pos}"
    );
}

pub fn walk_right(app: &mut App, frames: usize) {
    key(app, KeyCode::ArrowRight, true);
    tick(app, frames);
    key(app, KeyCode::ArrowRight, false);
    tick(app, 3);
}

pub fn phase(app: &App) -> PlayPhase {
    *app.world().resource::<State<PlayPhase>>().get()
}
