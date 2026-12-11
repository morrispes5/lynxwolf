//! Clock helpers for the M15 traps in the Act II tests: where a swinging log or a bog is in
//! its cycle, and waits for a trap's beat. Split from `route.rs` to keep both files short.

use bevy::prelude::*;

use crate::route::{trap_at, wait_for};
use lynxwolf::config::TILE_SIZE;
use lynxwolf::traps::Trap;
use lynxwolf::traps::kinds::TrapKind;
use lynxwolf::traps::mech::Mech;

/// The log or bog over column `col` (a column can have both).
fn swinger_at(app: &mut App, col: usize, log: bool) -> Entity {
    let x = (col as f32 + 0.5) * TILE_SIZE;
    let world = app.world_mut();
    let mut q = world.query::<(Entity, &Trap)>();
    q.iter(world)
        .find(|(_, t)| {
            (t.home.x - x).abs() < t.size.x / 2.0
                && matches!(t.kind, TrapKind::Pendulum { .. }) == log
                && matches!(t.kind, TrapKind::Pendulum { .. } | TrapKind::MudTide { .. })
        })
        .map(|(e, _)| e)
        .unwrap_or_else(|| panic!("no log or bog at column {col}"))
}

/// The bog over column `col`: its level (0 sunk to 1 full) and whether it is bubbling.
pub fn bog_at(app: &mut App, col: usize) -> (f32, bool) {
    use lynxwolf::traps::swings::tide;
    let entity = swinger_at(app, col, false);
    let world = app.world();
    let trap = world.get::<Trap>(entity).expect("trap");
    let clock = world.get::<Mech>(entity).expect("mech").clock;
    match trap.kind {
        TrapKind::MudTide {
            period_s,
            rise_s,
            high_s,
            telegraph_s,
            offset_s,
            ..
        } => tide(clock, period_s, rise_s, high_s, telegraph_s, offset_s),
        other => panic!("column {col} has a {}, not a bog", other.id()),
    }
}

/// Waits for the bog over `col` to finish sinking (level 0 and not bubbling), right after
/// it was up: the start of its longest dry spell.
pub fn wait_bog_sunk(app: &mut App, col: usize) {
    wait_for(app, 600, "the bog up", |a| bog_at(a, col).0 > 0.5);
    wait_for(app, 300, "the bog sunk", |a| bog_at(a, col).0 == 0.0);
}

/// Where the log over `col` is in its swing, from 0 to 1: 0 at the bottom going right,
/// 0.25 at the right end, 0.5 at the bottom going left, 0.75 at the left end.
pub fn log_phase(app: &mut App, col: usize) -> f32 {
    let entity = swinger_at(app, col, true);
    let world = app.world();
    let trap = world.get::<Trap>(entity).expect("trap");
    let clock = world.get::<Mech>(entity).expect("mech").clock;
    match trap.kind {
        TrapKind::Pendulum {
            period_s, offset_s, ..
        } => ((clock + offset_s) / period_s).rem_euclid(1.0),
        other => panic!("column {col} has a {}, not a swinging log", other.id()),
    }
}

/// Waits until the log over `col` is at `phase` (see [`log_phase`]), give or take a frame.
pub fn wait_log_phase(app: &mut App, col: usize, phase: f32) {
    let mut last = log_phase(app, col);
    wait_for(app, 400, "the log's beat", |a| {
        let now = log_phase(a, col);
        let crossed =
            (last < phase && now >= phase) || (now < last && (now >= phase || last < phase));
        last = now;
        crossed
    });
}

/// The clock of the trap over column `col`, in seconds since the stage (re)started.
pub fn trap_clock(app: &mut App, col: usize) -> f32 {
    let entity = trap_at(app, col, None);
    app.world().get::<Mech>(entity).expect("mech").clock
}

/// Waits until the clock of the trap over `col`, taken modulo `period`, passes `at`.
pub fn wait_beat(app: &mut App, col: usize, period: f32, at: f32) {
    let mut last = trap_clock(app, col) % period;
    wait_for(app, 900, "the beat", |a| {
        let now = trap_clock(a, col) % period;
        let crossed = (last < at && now >= at) || (now < last && at <= now);
        last = now;
        crossed
    });
}
