//! Moves for the Act II full-clear tests (`tests/act_two.rs`): run with timed jumps, wait
//! for a trap's cycle, and read where the wolf is. Positions are in tiles (x / 16), so a
//! test reads like the level file.

use bevy::prelude::*;

use crate::common::{tick, wolf};
use crate::keys::key;
use lynxwolf::config::TILE_SIZE;
use lynxwolf::death::DeathCounter;
use lynxwolf::physics::aabb::Contacts;
use lynxwolf::physics::{Solid, Velocity};
use lynxwolf::player::Player;
use lynxwolf::traps::Trap;
use lynxwolf::traps::kinds::TrapKind;
use lynxwolf::traps::mech::Mech;
use lynxwolf::traps::timeline::{Cycle, cycle};

/// The wolf's x in tiles.
pub fn tx(app: &mut App) -> f32 {
    wolf(app).0.x / TILE_SIZE
}

pub fn grounded(app: &mut App) -> bool {
    let world = app.world_mut();
    world
        .query_filtered::<&Contacts, With<Player>>()
        .single(world)
        .expect("one wolf")
        .floor
}

fn vx(app: &mut App) -> f32 {
    let world = app.world_mut();
    world
        .query_filtered::<&Velocity, With<Player>>()
        .single(world)
        .expect("one wolf")
        .0
        .x
}

pub fn deaths_on(app: &App, stage: u32) -> u32 {
    let counter = app.world().resource::<DeathCounter>();
    counter.per_stage.get(&stage).copied().unwrap_or(0)
}

/// Lets go of every key.
pub fn release(app: &mut App) {
    for code in [KeyCode::ArrowRight, KeyCode::ArrowLeft, KeyCode::Space] {
        key(app, code, false);
    }
}

/// Holds right; at each x in `jumps` (tiles) presses a full jump; lets go and brakes to a
/// stop once past `stop` (tiles), then waits until the wolf stands still on the ground.
pub fn run(app: &mut App, jumps: &[f32], stop: f32) {
    key(app, KeyCode::ArrowRight, true);
    let mut next = 0;
    let mut held = 0;
    for _ in 0..1200 {
        tick(app, 1);
        let x = tx(app);
        if held > 0 {
            held -= 1;
            if held == 0 {
                key(app, KeyCode::Space, false);
            }
        }
        if next < jumps.len() && x >= jumps[next] {
            key(app, KeyCode::Space, true);
            held = 20;
            next += 1;
        }
        if next == jumps.len() && x >= stop {
            break;
        }
    }
    key(app, KeyCode::Space, false);
    brake(app);
}

/// Same as [`run`], to the left.
pub fn run_left(app: &mut App, jumps: &[f32], stop: f32) {
    key(app, KeyCode::ArrowLeft, true);
    let mut next = 0;
    let mut held = 0;
    for _ in 0..1200 {
        tick(app, 1);
        let x = tx(app);
        if held > 0 {
            held -= 1;
            if held == 0 {
                key(app, KeyCode::Space, false);
            }
        }
        if next < jumps.len() && x <= jumps[next] {
            key(app, KeyCode::Space, true);
            held = 20;
            next += 1;
        }
        if next == jumps.len() && x <= stop {
            break;
        }
    }
    key(app, KeyCode::Space, false);
    brake(app);
}

/// Lets go of the run keys and holds the other way until the wolf stops, then waits for
/// the ground.
pub fn brake(app: &mut App) {
    let dir = vx(app).signum();
    release(app);
    let back = if dir > 0.0 {
        KeyCode::ArrowLeft
    } else {
        KeyCode::ArrowRight
    };
    if dir != 0.0 {
        key(app, back, true);
        for _ in 0..60 {
            tick(app, 1);
            if vx(app) * dir <= 0.0 {
                break;
            }
        }
        key(app, back, false);
    }
    for _ in 0..120 {
        tick(app, 1);
        if grounded(app) {
            break;
        }
    }
    tick(app, 2);
}

/// Ticks until `done` holds, at most `max` frames. Panics with `what` if it never does.
pub fn wait_for(app: &mut App, max: usize, what: &str, mut done: impl FnMut(&mut App) -> bool) {
    for _ in 0..max {
        if done(app) {
            return;
        }
        tick(app, 1);
    }
    panic!("waited {max} frames for {what}");
}

/// The trap whose area covers column `col` on row `row`.
pub fn trap_at(app: &mut App, col: usize, row_y: Option<f32>) -> Entity {
    let x = (col as f32 + 0.5) * TILE_SIZE;
    let world = app.world_mut();
    let mut q = world.query::<(Entity, &Trap)>();
    q.iter(world)
        .find(|(_, t)| {
            (t.home.x - x).abs() < t.size.x / 2.0
                && row_y.is_none_or(|y| (t.home.y - y).abs() < t.size.y / 2.0 + TILE_SIZE)
        })
        .map(|(e, _)| e)
        .unwrap_or_else(|| panic!("no trap at column {col}"))
}

/// Where the flame jet or wind gust over column `col` is in its cycle.
pub fn cycle_at(app: &mut App, col: usize) -> Cycle {
    let entity = trap_at(app, col, None);
    let world = app.world();
    let trap = world.get::<Trap>(entity).expect("trap");
    let clock = world.get::<Mech>(entity).expect("mech").clock;
    match trap.kind {
        TrapKind::FlameJet {
            period_s,
            on_s,
            telegraph_s,
            offset_s,
            ..
        }
        | TrapKind::WindGust {
            period_s,
            on_s,
            telegraph_s,
            offset_s,
            ..
        } => cycle(clock, period_s, on_s, telegraph_s, offset_s),
        other => panic!("column {col} has a {}, not a timed trap", other.id()),
    }
}

/// True while the ghost blocks over column `col` are solid. Looks only at ghost blocks: a
/// wide bog or wind zone can cover the same column, and query order is not fixed.
pub fn ghost_solid(app: &mut App, col: usize) -> bool {
    let x = (col as f32 + 0.5) * TILE_SIZE;
    let world = app.world_mut();
    let mut q = world.query::<(&Trap, Has<Solid>)>();
    q.iter(world)
        .find(|(t, _)| {
            matches!(t.kind, TrapKind::GhostBlocks { .. }) && (t.home.x - x).abs() < t.size.x / 2.0
        })
        .map(|(_, solid)| solid)
        .unwrap_or_else(|| panic!("no ghost blocks at column {col}"))
}

/// The x (tiles) of the left edge of the moving platform over column `col` at its start.
pub fn platform_x(app: &mut App, home_col: usize) -> f32 {
    let x = (home_col as f32 + 1.0) * TILE_SIZE;
    let world = app.world_mut();
    let mut q = world.query::<(&Trap, &lynxwolf::physics::Position)>();
    q.iter(world)
        .filter(|(t, _)| matches!(t.kind, TrapKind::TrollPlatform { .. }))
        .min_by(|a, b| {
            (a.0.home.x - x)
                .abs()
                .partial_cmp(&(b.0.home.x - x).abs())
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(t, p)| (p.0.x - t.size.x / 2.0) / TILE_SIZE)
        .expect("a platform")
}

/// The y (tiles from the bottom) of the top of the moving platform nearest column `col`.
pub fn platform_top(app: &mut App, home_col: usize) -> f32 {
    let x = (home_col as f32 + 1.0) * TILE_SIZE;
    let world = app.world_mut();
    let mut q = world.query::<(&Trap, &lynxwolf::physics::Position)>();
    q.iter(world)
        .filter(|(t, _)| matches!(t.kind, TrapKind::TrollPlatform { .. }))
        .min_by(|a, b| {
            (a.0.home.x - x)
                .abs()
                .partial_cmp(&(b.0.home.x - x).abs())
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(t, p)| (p.0.y + t.size.y / 2.0) / TILE_SIZE)
        .expect("a platform")
}
