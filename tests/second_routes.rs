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

fn speed_y(app: &mut App) -> f32 {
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
fn hop_onto(app: &mut App, col: usize) {
    hop(app, col, Dir::Right);
}

#[derive(Clone, Copy, PartialEq)]
enum Dir {
    Left,
    Right,
}

/// [`hop_onto`] either way: toward column `col` until over it, then brake.
fn hop(app: &mut App, col: usize, dir: Dir) {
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
fn walk_to_edge(app: &mut App, last: usize) {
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

/// Stage 3: the first bridge patch drops into the cave row, alive.
#[test]
fn stage_03_first_patch_drops_into_the_cave() {
    let mut app = app_with("stage_03.ron");
    put(&mut app, (8, 10));
    tick(&mut app, 90);
    assert_eq!(deaths(&app, 3), 0, "a soft landing");
    assert_standing(&mut app, (8, 15), "stage 3 cave floor");
}

/// Stage 3: a fall through any other patch lands on the cave's red spikes.
#[test]
fn stage_03_other_patches_still_kill() {
    for col in [12, 16, 20] {
        let mut app = app_with("stage_03.ron");
        put(&mut app, (col, 10));
        tick(&mut app, 120);
        assert_eq!(deaths(&app, 3), 1, "the patch at col {col} is still a trap");
    }
}

/// Stage 3: in the cave, the spikes are hops; the stairs climb up through the plank to
/// the checkpoint.
#[test]
fn stage_03_cave_row_leads_to_the_checkpoint() {
    let mut app = app_with("stage_03.ron");
    put(&mut app, (9, 15));
    for (edge, (col, row)) in [
        (11, (14, 15)),
        (15, (18, 15)),
        (19, (23, 15)),
        (27, (28, 14)),
        (28, (29, 13)),
        (29, (30, 12)),
    ] {
        walk_to_edge(&mut app, edge);
        hop_onto(&mut app, col);
        assert_standing(&mut app, (col, row), "stage 3 cave");
    }
    // Straight up through the planks over the top step.
    key(&mut app, KeyCode::Space, true);
    tick(&mut app, 20);
    key(&mut app, KeyCode::Space, false);
    tick(&mut app, 40);
    assert_standing(&mut app, (30, 10), "stage 3 exit planks");
    walk_right(&mut app, 30);
    let (pos, _) = wolf(&mut app);
    assert_eq!(deaths(&app, 3), 0, "through the cave, at {pos}");
    assert!(pos.x > 32.0 * TILE_SIZE, "up at the checkpoint, at {pos}");
}

/// Stage 3: the cave's left end is a secret wall with the den behind it.
#[test]
fn stage_03_den_behind_the_cave_wall() {
    let mut app = app_with("stage_03.ron");
    put(&mut app, (7, 15));
    key(&mut app, KeyCode::ArrowLeft, true);
    tick(&mut app, 60);
    key(&mut app, KeyCode::ArrowLeft, false);
    tick(&mut app, 3);
    assert_eq!(phase(&app), PlayPhase::Cutscene, "the page plays the scene");
}

/// Stage 3: scare the sheep to the far wall, then pull the lever: the cage drops on it.
#[test]
fn stage_03_lever_cages_the_sheep_at_the_wall() {
    let mut app = watched("stage_03.ron");
    put(&mut app, (66, 10));
    tick(&mut app, 60);
    put(&mut app, (64, 10));
    tick(&mut app, 90);
    assert_eq!(seen(&app), [CatchMethod::Caged], "caged at the wall");
}

/// Stage 4: from the first plateau, two planks cross the bog and a full jump lands past
/// the second plateau's lip spike, without the second bale.
#[test]
fn stage_04_planks_cross_the_bog() {
    let mut app = app_with("stage_04.ron");
    put(&mut app, (19, 10));
    for (edge, (col, row)) in [(20, (23, 8)), (25, (28, 8)), (32, (36, 10))] {
        walk_to_edge(&mut app, edge);
        hop_onto(&mut app, col);
        assert_standing(&mut app, (col, row), "stage 4 planks");
    }
    assert_eq!(deaths(&app, 4), 0, "past the lip spike");
}

/// Stage 4: hop onto the first bale and steer left: the bounce lands on the ledge over
/// the spawn, and the spa is through the wall.
#[test]
fn stage_04_perfect_bounce_finds_the_spa() {
    let mut app = app_with("stage_04.ron");
    put(&mut app, (5, 14));
    key(&mut app, KeyCode::ArrowRight, true);
    key(&mut app, KeyCode::Space, true);
    tick(&mut app, 4);
    key(&mut app, KeyCode::Space, false);
    for _ in 0..30 {
        tick(&mut app, 1);
        if wolf(&mut app).0.x >= 6.6 * TILE_SIZE {
            break;
        }
    }
    key(&mut app, KeyCode::ArrowRight, false);
    // Once the bale throws the wolf up, steer left over the ledge.
    for _ in 0..60 {
        tick(&mut app, 1);
        if speed_y(&mut app) > 200.0 {
            break;
        }
    }
    key(&mut app, KeyCode::ArrowLeft, true);
    tick(&mut app, 20);
    key(&mut app, KeyCode::ArrowLeft, false);
    for frame in 0..120 {
        tick(&mut app, 1);
        if frame > 3 && on_ground(&mut app) {
            break;
        }
    }
    assert_standing(&mut app, (5, 9), "stage 4 spa ledge");
    key(&mut app, KeyCode::ArrowLeft, true);
    tick(&mut app, 60);
    key(&mut app, KeyCode::ArrowLeft, false);
    tick(&mut app, 3);
    assert_eq!(phase(&app), PlayPhase::Cutscene, "the page plays the scene");
}

/// Stage 4: ring the bell and wait there; the sheep walks back into the wolf.
#[test]
fn stage_04_bell_lures_the_sheep_back() {
    let mut app = watched("stage_04.ron");
    put(&mut app, (55, 14));
    tick(&mut app, 120);
    put(&mut app, (52, 14));
    tick(&mut app, 400);
    assert_eq!(seen(&app), [CatchMethod::Lured], "caught at the bell");
}

/// Stage 5: the long way, plank to plank over both pits, without the logs.
#[test]
fn stage_05_planks_are_the_long_way_over_both_pits() {
    for (start, hops) in [
        ((8, 14), [(9, 12), (14, 16), (18, 20)]),
        ((33, 14), [(34, 37), (39, 42), (44, 47)]),
    ] {
        let mut app = app_with("stage_05.ron");
        put(&mut app, start);
        for (edge, col) in hops {
            walk_to_edge(&mut app, edge);
            hop_onto(&mut app, col);
            let row = if col == 20 || col == 47 { 14 } else { 12 };
            assert_standing(&mut app, (col, row), "stage 5 planks");
        }
        assert_eq!(deaths(&app, 5), 0, "across without the logs");
    }
}

/// Stage 5: from the plank by the disguise, a hop up-left and a walk through the wall.
#[test]
fn stage_05_costume_room_over_the_fog() {
    let mut app = app_with("stage_05.ron");
    put(&mut app, (77, 11));
    hop(&mut app, 74, Dir::Left);
    assert_standing(&mut app, (74, 9), "stage 5 room ledge");
    key(&mut app, KeyCode::ArrowLeft, true);
    tick(&mut app, 60);
    key(&mut app, KeyCode::ArrowLeft, false);
    tick(&mut app, 3);
    assert_eq!(phase(&app), PlayPhase::Cutscene, "the page plays the scene");
}

/// Stage 5: a jump from the plank into the rope drops the crate on the disguise.
#[test]
fn stage_05_rope_crate_crushes_the_disguise() {
    let mut app = watched("stage_05.ron");
    put(&mut app, (77, 11));
    key(&mut app, KeyCode::ArrowRight, true);
    key(&mut app, KeyCode::Space, true);
    tick(&mut app, 20);
    key(&mut app, KeyCode::Space, false);
    key(&mut app, KeyCode::ArrowRight, false);
    tick(&mut app, 90);
    assert_eq!(seen(&app), [CatchMethod::Crushed], "the crate got it");
}

/// Stage 6: the spring by the lane throws the wolf onto the roof, out of the flames and
/// the headwind; the hole near the end drops back into the lane by the dead end.
#[test]
fn stage_06_spring_to_the_roof_skips_the_lane() {
    let mut app = app_with("stage_06.ron");
    put(&mut app, (49, 10));
    key(&mut app, KeyCode::ArrowRight, true);
    key(&mut app, KeyCode::Space, true);
    tick(&mut app, 3);
    key(&mut app, KeyCode::Space, false);
    let mut launched = None;
    for frame in 0..200 {
        tick(&mut app, 1);
        if launched.is_none() && speed_y(&mut app) > 250.0 {
            launched = Some(frame);
        }
        if launched.is_some_and(|f| frame > f + 5) && on_ground(&mut app) {
            break;
        }
    }
    key(&mut app, KeyCode::ArrowRight, false);
    tick(&mut app, 3);
    let (pos, _) = wolf(&mut app);
    let roof = standing_in(&app, (60, 5)).y;
    assert!((pos.y - roof).abs() < 1.0, "landed on the roof, at {pos}");
    walk_right(&mut app, 400);
    let (pos, _) = wolf(&mut app);
    assert_eq!(deaths(&app, 6), 0, "no flames up there, at {pos}");
    assert!(
        pos.y < roof - TILE_SIZE && pos.x > 75.0 * TILE_SIZE,
        "dropped back into the lane at the end, at {pos}"
    );
}

/// Stage 6: fall into the first pit and steer left, through its secret side into the
/// cellar behind the tent.
#[test]
fn stage_06_cellar_behind_the_tent() {
    let mut app = app_with("stage_06.ron");
    put(&mut app, (14, 10));
    key(&mut app, KeyCode::ArrowRight, true);
    tick(&mut app, 12);
    key(&mut app, KeyCode::ArrowRight, false);
    key(&mut app, KeyCode::ArrowLeft, true);
    tick(&mut app, 60);
    key(&mut app, KeyCode::ArrowLeft, false);
    tick(&mut app, 3);
    assert_eq!(deaths(&app, 6), 0, "caught by the cellar");
    assert_eq!(phase(&app), PlayPhase::Cutscene, "the page plays the scene");
}

/// Stage 6: the cellar's steps lead up through the planks.
#[test]
fn stage_06_cellar_steps_lead_back_up() {
    let mut app = app_with("stage_06.ron");
    put(&mut app, (9, 14));
    hop_onto(&mut app, 10);
    assert_standing(&mut app, (10, 12), "stage 6 cellar step");
    key(&mut app, KeyCode::Space, true);
    tick(&mut app, 20);
    key(&mut app, KeyCode::Space, false);
    tick(&mut app, 40);
    assert_standing(&mut app, (10, 10), "stage 6 tent planks");
}

/// Stage 6: the lever on the roof drops the cage on the sheep while it idles.
#[test]
fn stage_06_roof_lever_cages_the_idle_sheep() {
    let mut app = watched("stage_06.ron");
    put(&mut app, (80, 5));
    tick(&mut app, 90);
    assert_eq!(seen(&app), [CatchMethod::Caged], "caged from the roof");
}

/// Stage 7: the planks over the second pit skip the ghost timing.
#[test]
fn stage_07_planks_skip_the_second_ghost_pit() {
    let mut app = app_with("stage_07.ron");
    put(&mut app, (34, 14));
    for (edge, (col, row)) in [(34, (37, 12)), (39, (42, 12)), (44, (47, 11))] {
        walk_to_edge(&mut app, edge);
        hop_onto(&mut app, col);
        assert_standing(&mut app, (col, row), "stage 7 planks");
    }
    // Off the end of the last plank, down past the pit.
    walk_right(&mut app, 30);
    let (pos, _) = wolf(&mut app);
    assert_eq!(deaths(&app, 7), 0, "over the second pit, at {pos}");
    assert!(pos.x > 48.0 * TILE_SIZE, "down past the pit, at {pos}");
}

/// Stage 7: from the second plank, up to the plank by the room and through its wall.
#[test]
fn stage_07_rehearsal_room_over_the_hall() {
    let mut app = app_with("stage_07.ron");
    put(&mut app, (43, 12));
    walk_to_edge(&mut app, 44);
    hop_onto(&mut app, 47);
    assert_standing(&mut app, (47, 11), "stage 7 room plank");
    walk_to_edge(&mut app, 48);
    hop_onto(&mut app, 52);
    walk_right(&mut app, 60);
    assert_eq!(phase(&app), PlayPhase::Cutscene, "the page plays the scene");
}

/// Stage 7: scare the sheep to the far wall, then pull the lever: the cage drops on it.
#[test]
fn stage_07_lever_cages_the_sheep_at_the_wall() {
    let mut app = watched("stage_07.ron");
    put(&mut app, (76, 14));
    tick(&mut app, 60);
    put(&mut app, (74, 14));
    tick(&mut app, 90);
    assert_eq!(seen(&app), [CatchMethod::Caged], "caged at the wall");
}

/// Stage 8: the second pit drops into the tunnel, alive; it runs under the crate and the
/// last fangs, and the step leads up through the planks.
#[test]
fn stage_08_tunnel_runs_under_the_fangs() {
    let mut app = app_with("stage_08.ron");
    put(&mut app, (30, 11));
    walk_right(&mut app, 30);
    tick(&mut app, 30);
    assert_eq!(deaths(&app, 8), 0, "a soft landing");
    let (pos, _) = wolf(&mut app);
    let floor = standing_in(&app, (32, 15)).y;
    assert!((pos.y - floor).abs() < 1.0, "in the tunnel, at {pos}");
    walk_to_edge(&mut app, 57);
    hop_onto(&mut app, 58);
    assert_standing(&mut app, (58, 13), "stage 8 step");
    key(&mut app, KeyCode::Space, true);
    tick(&mut app, 20);
    key(&mut app, KeyCode::Space, false);
    tick(&mut app, 40);
    assert_standing(&mut app, (58, 11), "stage 8 exit planks");
    assert_eq!(deaths(&app, 8), 0, "under the crate and the fangs");
}

/// Stage 8: the tunnel's right end is a secret wall with the knitting circle behind it.
#[test]
fn stage_08_knitting_circle_off_the_tunnel() {
    let mut app = app_with("stage_08.ron");
    put(&mut app, (61, 15));
    walk_right(&mut app, 60);
    assert_eq!(phase(&app), PlayPhase::Cutscene, "the page plays the scene");
}

/// Stage 8: a jump at the rope over the disguise drops the crate on it.
#[test]
fn stage_08_rope_crate_crushes_the_disguise() {
    let mut app = watched("stage_08.ron");
    put(&mut app, (69, 11));
    key(&mut app, KeyCode::ArrowRight, true);
    key(&mut app, KeyCode::Space, true);
    tick(&mut app, 20);
    key(&mut app, KeyCode::Space, false);
    key(&mut app, KeyCode::ArrowRight, false);
    tick(&mut app, 90);
    assert_eq!(seen(&app), [CatchMethod::Crushed], "the crate got it");
}
