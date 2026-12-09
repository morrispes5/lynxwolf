//! M11 second routes and secrets, played with real key presses: each stage's optional
//! path gets the wolf past the danger it skips, and its secret page can be reached.

mod common;
#[path = "common/keys.rs"]
mod keys;

use bevy::prelude::*;

use common::{app_with, standing_in, teleport_wolf, tick, wolf};
use keys::key;
use lynxwolf::config::TILE_SIZE;
use lynxwolf::death::DeathCounter;
use lynxwolf::flow::PlayPhase;
use lynxwolf::physics::Velocity;
use lynxwolf::physics::aabb::Contacts;
use lynxwolf::player::Player;
use lynxwolf::sheep::{CatchMethod, StageCleared};

/// Every clear the game sent, in order.
#[derive(Resource, Default)]
struct Seen(Vec<CatchMethod>);

fn record(mut cleared: MessageReader<StageCleared>, mut seen: ResMut<Seen>) {
    seen.0.extend(cleared.read().map(|c| c.how));
}

/// Level `file` with every clear recorded.
fn watched(file: &str) -> App {
    let mut app = app_with(file);
    app.init_resource::<Seen>()
        .add_systems(FixedPostUpdate, record);
    app
}

fn seen(app: &App) -> Vec<CatchMethod> {
    app.world().resource::<Seen>().0.clone()
}

fn put(app: &mut App, at: (usize, usize)) {
    let spot = standing_in(app, at);
    teleport_wolf(app, spot);
    tick(app, 3);
}

fn on_ground(app: &mut App) -> bool {
    let world = app.world_mut();
    world
        .query_filtered::<&Contacts, With<Player>>()
        .single(world)
        .expect("one wolf")
        .floor
}

fn deaths(app: &App, stage: u32) -> u32 {
    let counter = app.world().resource::<DeathCounter>();
    counter.per_stage.get(&stage).copied().unwrap_or(0)
}

fn speed_x(app: &mut App) -> f32 {
    let world = app.world_mut();
    world
        .query_filtered::<&Velocity, With<Player>>()
        .single(world)
        .expect("one wolf")
        .0
        .x
}

/// A full jump to the right that brakes (holds left, as a player would) once the wolf is
/// over column `col`, so it lands on a short ledge instead of sliding off. Waits for the
/// landing.
fn hop_onto(app: &mut App, col: usize) {
    let over = col as f32 * TILE_SIZE;
    key(app, KeyCode::ArrowRight, true);
    key(app, KeyCode::Space, true);
    let mut right = true;
    let mut braking = false;
    for frame in 0..150 {
        tick(app, 1);
        if frame == 20 {
            key(app, KeyCode::Space, false);
        }
        if right && wolf(app).0.x >= over {
            key(app, KeyCode::ArrowRight, false);
            key(app, KeyCode::ArrowLeft, true);
            right = false;
            braking = true;
        }
        if braking && speed_x(app) <= 0.0 {
            key(app, KeyCode::ArrowLeft, false);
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
fn walk_to_edge(app: &mut App, last: usize) {
    let near = last as f32 * TILE_SIZE + 2.0;
    key(app, KeyCode::ArrowRight, true);
    for _ in 0..120 {
        if wolf(app).0.x >= near {
            break;
        }
        tick(app, 1);
    }
    key(app, KeyCode::ArrowRight, false);
    tick(app, 4);
}

/// Panics unless the wolf stands in tile `at`.
fn assert_standing(app: &mut App, at: (usize, usize), what: &str) {
    let want = standing_in(app, at);
    let (pos, _) = wolf(app);
    assert!(
        (pos.y - want.y).abs() < 1.0 && (pos.x - want.x).abs() <= TILE_SIZE,
        "{what}: wanted to stand in {at:?}, at {pos}"
    );
}

fn walk_right(app: &mut App, frames: usize) {
    key(app, KeyCode::ArrowRight, true);
    tick(app, frames);
    key(app, KeyCode::ArrowRight, false);
    tick(app, 3);
}

fn phase(app: &App) -> PlayPhase {
    *app.world().resource::<State<PlayPhase>>().get()
}

/// Stage 1: from the checkpoint, three plank hops climb over the hidden spike, and the
/// last one leads through the sky rock's secret wall to the first scrapbook page.
#[test]
fn stage_01_planks_climb_over_the_spike_to_the_secret() {
    let mut app = app_with("stage_01.ron");
    put(&mut app, (30, 14));
    // (where the ledge we stand on ends, the tile to land in on the next one)
    for (edge, (col, row)) in [(30, (32, 12)), (33, (36, 10)), (38, (41, 8))] {
        walk_to_edge(&mut app, edge);
        hop_onto(&mut app, col);
        assert_standing(&mut app, (col, row), "stage 1 planks");
    }
    assert_eq!(deaths(&app, 1), 0, "the planks never touch the spike");
    walk_right(&mut app, 60);
    assert_eq!(phase(&app), PlayPhase::Cutscene, "the page plays the scene");
}

/// Stage 1: off the end of the planks, the wolf lands past the spike on the ground path.
#[test]
fn stage_01_planks_come_down_past_the_spike() {
    let mut app = app_with("stage_01.ron");
    put(&mut app, (36, 10));
    walk_right(&mut app, 50);
    let (pos, _) = wolf(&mut app);
    assert_eq!(deaths(&app, 1), 0, "landed at {pos}");
    assert!(pos.x > 38.0 * TILE_SIZE, "past the spike, at {pos}");
}

/// Stage 2: the spring under the first high plank is the way up (the planks are three
/// tiles up, out of jump reach), and plank to plank the wolf passes over both spikes and
/// comes down on the checkpoint.
#[test]
fn stage_02_spring_and_planks_pass_over_the_spikes() {
    let mut app = app_with("stage_02.ron");
    put(&mut app, (20, 14));
    // A short hop onto the spring and let it throw the wolf up through the plank.
    let ground = wolf(&mut app).0.y;
    key(&mut app, KeyCode::ArrowRight, true);
    key(&mut app, KeyCode::Space, true);
    let mut right = true;
    for frame in 0..240 {
        tick(&mut app, 1);
        if frame == 3 {
            key(&mut app, KeyCode::Space, false);
        }
        if right && wolf(&mut app).0.x >= 21.0 * TILE_SIZE - 2.0 {
            key(&mut app, KeyCode::ArrowRight, false);
            right = false;
        }
        if on_ground(&mut app) && wolf(&mut app).0.y > ground + TILE_SIZE {
            break;
        }
    }
    key(&mut app, KeyCode::ArrowRight, false);
    key(&mut app, KeyCode::Space, false);
    tick(&mut app, 3);
    let (pos, _) = wolf(&mut app);
    let plank = standing_in(&app, (21, 11)).y;
    assert!(
        (pos.y - plank).abs() < 1.0 && pos.x < 26.0 * TILE_SIZE,
        "stage 2 spring: wanted to land on the first plank, at {pos}"
    );
    for (edge, (col, row)) in [(25, (28, 11)), (30, (34, 11)), (35, (37, 11))] {
        walk_to_edge(&mut app, edge);
        hop_onto(&mut app, col);
        assert_standing(&mut app, (col, row), "stage 2 planks");
    }
    walk_right(&mut app, 30);
    let (pos, _) = wolf(&mut app);
    assert_eq!(deaths(&app, 2), 0, "over both spikes, at {pos}");
    assert!(pos.x > 38.0 * TILE_SIZE, "down past the spikes, at {pos}");
}

/// Stage 2: from the last plank, a hop up and a walk through the sky rock's wall.
#[test]
fn stage_02_last_plank_leads_to_the_owls_desk() {
    let mut app = app_with("stage_02.ron");
    put(&mut app, (38, 11));
    hop_onto(&mut app, 40);
    assert_standing(&mut app, (41, 9), "stage 2 desk ledge");
    walk_right(&mut app, 60);
    assert_eq!(phase(&app), PlayPhase::Cutscene, "the page plays the scene");
}

/// Stage 2: ring the bell and wait there; the sheep walks back into the wolf.
#[test]
fn stage_02_bell_lures_the_sheep_back() {
    let mut app = watched("stage_02.ron");
    // Scare it to the dead end first, as a player would.
    put(&mut app, (50, 14));
    tick(&mut app, 120);
    put(&mut app, (51, 14));
    tick(&mut app, 400);
    assert_eq!(seen(&app), [CatchMethod::Lured], "caught at the bell");
}
