//! Headless gameplay tests: the wolf is teleported next to each trap to check the full
//! trigger -> death -> reset loop.

mod common;
#[path = "common/keys.rs"]
mod keys;

use bevy::prelude::*;

use common::{app_with, standing_in, teleport_wolf, tick, wolf};
use keys::key;
use lynxwolf::config::TILE_SIZE;
use lynxwolf::flow::GameState;
use lynxwolf::level::ActiveStage;
use lynxwolf::physics::Position;
use lynxwolf::player::Player;
use lynxwolf::sheep::Sheep;
use lynxwolf::traps::Trap;
use lynxwolf::traps::behaviors::{FakeGround, HiddenSpike};
use lynxwolf::traps::kinds::{Telegraph, effective_telegraph};

#[test]
fn stage_01_spawns_wolf_sheep_and_traps() {
    let mut app = app_with("stage_01.ron");
    let world = app.world_mut();
    assert_eq!(world.query::<&Player>().iter(world).count(), 1);
    assert_eq!(world.query::<&Sheep>().iter(world).count(), 1);
    assert_eq!(world.query::<&Trap>().iter(world).count(), 1);
    let (pos, spawn) = wolf(&mut app);
    assert!(pos.distance(spawn) < 1.0, "wolf rests on the spawn floor");
}

#[test]
fn hidden_spike_kills_and_wolf_respawns_at_stage_start() {
    let mut app = app_with("stage_01.ron");
    let (_, start) = wolf(&mut app);
    let spot = standing_in(&app, (29, 14));
    teleport_wolf(&mut app, spot);
    tick(&mut app, 15);

    let (pos, _) = wolf(&mut app);
    assert!(
        pos.distance(start) < 2.0,
        "wolf should be back at the start, is at {pos}"
    );
    let world = app.world_mut();
    let (trap, spike) = world
        .query::<(&Trap, &HiddenSpike)>()
        .single(world)
        .unwrap();
    assert_eq!(trap.deaths_caused, 1);
    assert_eq!(spike.0.extension(), 0.0, "spike resets on death");
}

#[test]
fn checkpoint_moves_the_respawn_point() {
    let mut app = app_with("stage_01.ron");
    let checkpoint = standing_in(&app, (36, 14));
    teleport_wolf(&mut app, checkpoint);
    tick(&mut app, 2);
    // Fall out of the world.
    teleport_wolf(&mut app, Vec2::new(checkpoint.x, -500.0));
    tick(&mut app, 3);
    let (pos, spawn) = wolf(&mut app);
    assert!(
        spawn.distance(checkpoint) < 1.0,
        "spawn point is the checkpoint"
    );
    assert!(
        pos.distance(checkpoint) < 2.0,
        "respawned at the checkpoint, is at {pos}"
    );
}

#[test]
fn fake_ground_holds_drops_and_resets_after_death() {
    let mut app = app_with("sandbox.ron");
    let (_, start) = wolf(&mut app);
    // Stand on the middle of the bridge (row 15 from top, wolf one row above it).
    let on_bridge = standing_in(&app, (12, 14));
    teleport_wolf(&mut app, on_bridge);

    let mut fell = false;
    for _ in 0..120 {
        tick(&mut app, 1);
        let world = app.world_mut();
        fell |= world
            .query::<&FakeGround>()
            .iter(world)
            .any(|g| !g.0.is_solid());
    }
    assert!(fell, "bridge should drop under the wolf");
    let (pos, _) = wolf(&mut app);
    assert!(
        pos.distance(start) < 2.0,
        "wolf fell and respawned, is at {pos}"
    );
    let world = app.world_mut();
    let bridge_solid = world
        .query::<(&Trap, &FakeGround)>()
        .iter(world)
        .filter(|(t, _)| t.home.x < 15.0 * TILE_SIZE)
        .all(|(_, g)| g.0.is_solid());
    assert!(
        bridge_solid,
        "bridge (reset: OnDeath) is back after the death"
    );
}

#[test]
fn fatal_fall_through_fake_ground_counts_for_its_telegraph() {
    let mut app = app_with("sandbox.ron");
    let on_bridge = standing_in(&app, (12, 14));
    for _ in 0..2 {
        teleport_wolf(&mut app, on_bridge);
        tick(&mut app, 120);
    }
    let world = app.world_mut();
    let bridge = world
        .query::<(&Trap, &FakeGround)>()
        .iter(world)
        .find(|(t, _)| t.home.x < 15.0 * TILE_SIZE)
        .map(|(t, _)| *t)
        .expect("sandbox has a bridge");
    assert_eq!(bridge.deaths_caused, 2, "both falls count as bridge kills");
    assert_eq!(
        effective_telegraph(bridge.telegraph, bridge.deaths_caused),
        Telegraph::Clear,
        "Subtle bridge upgrades to Clear after two deaths"
    );
}

#[test]
fn runner_flees_then_can_be_caught() {
    let mut app = app_with("stage_01.ron");
    let sheep_x = |app: &mut App| {
        let world = app.world_mut();
        world
            .query_filtered::<&Position, With<Sheep>>()
            .single(world)
            .unwrap()
            .0
            .x
    };
    let start_x = sheep_x(&mut app);
    let near_sheep = standing_in(&app, (51, 14));
    teleport_wolf(&mut app, near_sheep);
    tick(&mut app, 10);
    assert!(
        sheep_x(&mut app) > start_x + 10.0,
        "sheep runs away from the wolf"
    );

    // Catch it: put the wolf on top of the sheep.
    let x = sheep_x(&mut app);
    let y = standing_in(&app, (54, 14)).y;
    teleport_wolf(&mut app, Vec2::new(x, y));
    tick(&mut app, 2);
    let world = app.world_mut();
    assert_eq!(
        world.query::<&Sheep>().iter(world).count(),
        0,
        "sheep eaten"
    );

    // After the clear delay the next stage loads (or, on the last stage, the game is won).
    tick(&mut app, 100);
    let won = *app.world().resource::<State<GameState>>().get() == GameState::Won;
    let stage = app.world().resource::<ActiveStage>().id;
    assert!(
        won || stage == 2,
        "moved on after the clear (stage {stage})"
    );
}

/// Playtest bug: a run key held while the next stage loaded walked the wolf straight into
/// the first trap, again after every respawn. A stage now starts still until the run keys
/// are released; after that, holding them runs as usual.
#[test]
fn a_run_key_held_into_a_new_stage_is_ignored_until_released() {
    let mut app = app_with("stage_01.ron");
    let (start, _) = wolf(&mut app);
    key(&mut app, KeyCode::ArrowRight, true);
    tick(&mut app, 2);
    // Restart the stage with the key still down (a load, like the next stage after a clear).
    key(&mut app, KeyCode::KeyR, true);
    tick(&mut app, 2);
    key(&mut app, KeyCode::KeyR, false);
    tick(&mut app, 40);
    let (held, _) = wolf(&mut app);
    assert!(
        (held.x - start.x).abs() < 1.0,
        "still at the start: {start} -> {held}"
    );

    key(&mut app, KeyCode::ArrowRight, false);
    tick(&mut app, 2);
    key(&mut app, KeyCode::ArrowRight, true);
    tick(&mut app, 30);
    let (moved, _) = wolf(&mut app);
    assert!(moved.x > start.x + 20.0, "runs once pressed again: {moved}");
}
