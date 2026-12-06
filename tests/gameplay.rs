//! Headless gameplay tests: the real plugins run at a fixed 60 Hz with no window or renderer.
//! The wolf is teleported next to each trap to check the full trigger -> death -> reset loop.

use std::time::Duration;

use bevy::input::InputPlugin;
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use bevy::transform::TransformPlugin;

use lynxwolf::config::TILE_SIZE;
use lynxwolf::death::DeathPlugin;
use lynxwolf::level::{CurrentLevel, LevelLibrary, LevelPlugin, tile_center};
use lynxwolf::physics::{PhysicsPlugin, Position, PreviousPosition, Velocity};
use lynxwolf::player::{Player, PlayerPlugin, SpawnPoint};
use lynxwolf::sheep::{Sheep, SheepPlugin};
use lynxwolf::traps::behaviors::{FakeGround, HiddenSpike};
use lynxwolf::traps::kinds::{Telegraph, effective_telegraph};
use lynxwolf::traps::{Trap, TrapPlugin};

const WOLF_HALF_HEIGHT: f32 = 9.0;

fn app_with(file: &str) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, InputPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
            1.0 / 60.0,
        )))
        .insert_resource(Time::<Fixed>::from_hz(60.0))
        .add_plugins((
            PhysicsPlugin,
            DeathPlugin,
            PlayerPlugin,
            TrapPlugin,
            SheepPlugin,
            LevelPlugin,
        ));
    let index = app
        .world()
        .resource::<LevelLibrary>()
        .0
        .iter()
        .position(|e| e.file == file)
        .unwrap_or_else(|| panic!("{file} not in the library"));
    app.insert_resource(CurrentLevel(index));
    // First frames: load the level and let the wolf settle on the ground.
    tick(&mut app, 10);
    app
}

fn tick(app: &mut App, frames: usize) {
    for _ in 0..frames {
        app.update();
    }
}

/// World position of a wolf standing in tile (column, row from top) of the current level.
fn standing_in(app: &App, at: (usize, usize)) -> Vec2 {
    let library = app.world().resource::<LevelLibrary>();
    let current = app.world().resource::<CurrentLevel>();
    let level = &library.0[current.0].level;
    let (col, row) = level.from_top(at);
    tile_center(col, row) - Vec2::new(0.0, TILE_SIZE / 2.0 - WOLF_HALF_HEIGHT)
}

fn wolf(app: &mut App) -> (Vec2, Vec2) {
    let mut q = app
        .world_mut()
        .query_filtered::<(&Position, &SpawnPoint), With<Player>>();
    let (pos, spawn) = q.single(app.world()).expect("exactly one wolf");
    (pos.0, spawn.0)
}

fn teleport_wolf(app: &mut App, to: Vec2) {
    let mut q = app
        .world_mut()
        .query_filtered::<(&mut Position, &mut PreviousPosition, &mut Velocity), With<Player>>();
    let (mut pos, mut prev, mut vel) = q.single_mut(app.world_mut()).expect("one wolf");
    pos.0 = to;
    prev.0 = to;
    vel.0 = Vec2::ZERO;
}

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

    // After the clear delay the stage loads again (stage_01 is the only stage so far).
    tick(&mut app, 100);
    let world = app.world_mut();
    assert_eq!(
        world.query::<&Sheep>().iter(world).count(),
        1,
        "stage reloaded"
    );
}
