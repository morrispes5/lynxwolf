//! Did the changed run still do what the decision was for? The goal is the next place the
//! recorded run stands safely: the next landing, the next stop, or the catch.

use bevy::prelude::*;

use crate::actions::{Action, Kind};
use crate::keylog::Held;
use crate::sim::{Sim, Tick};
use lynxwolf::death::DeathCause;

/// Ticks in the air that make the next floor contact a landing.
const AIRBORNE: usize = 5;
/// Standing still this long after moving counts as a stop.
const STOPPED: usize = 4;
/// How far from the recorded spot (px, sideways) still counts as the same ledge: three
/// tiles. Less than that is drift, which a person corrects by looking.
const DRIFT: f32 = 48.0;

/// Where the recorded run stands safely after a decision. `catch` when it is the sheep.
#[derive(Clone, Copy)]
pub struct Goal {
    pub tick: usize,
    pub at: Vec2,
    pub catch: bool,
}

/// The first landing or stop after `after`; the catch if there is none.
pub fn goal(base: &[Tick], from: usize, after: usize, landing_only: bool) -> Goal {
    let mut air = 0;
    let mut still = 0;
    for (i, t) in base.iter().enumerate().skip(after + 1) {
        if !t.floor {
            air += 1;
            still = 0;
            continue;
        }
        still = if t.vel.x.abs() < 1.0 { still + 1 } else { 0 };
        let moved = t.at.distance(base[from].at) > 1.0;
        if air >= AIRBORNE || (!landing_only && still >= STOPPED && moved) {
            return Goal {
                tick: i,
                at: t.at,
                catch: false,
            };
        }
        air = 0;
    }
    let end = base.len() - 1;
    Goal {
        tick: end,
        at: base[end].at,
        catch: true,
    }
}

/// How a changed run failed.
#[derive(Clone, Copy)]
pub struct Fail {
    /// `None`: alive, but not where it meant to be.
    pub cause: Option<DeathCause>,
    /// Ticks played when it was known.
    pub tick: usize,
    /// Where the wolf was just before.
    pub at: Vec2,
}

/// Plays `keys` (whose later part runs `late` ticks behind) until the goal is decided.
pub fn play(stage: u32, keys: &[Held], goal: Goal, late: isize) -> Result<(), Fail> {
    let mut sim = Sim::new(stage);
    let due = (goal.tick as isize + late).max(0) as usize;
    let (early, soon, give_up) = (due.saturating_sub(25), due + 45, due + 200);
    let mut arrived = false;
    let mut at = Vec2::ZERO;
    let idle = Held::default();
    for i in 0..give_up.max(keys.len()) {
        let t = sim.step(keys.get(i).copied().unwrap_or(idle));
        if let Some(cause) = sim.died() {
            return Err(Fail {
                cause: Some(cause),
                tick: i,
                at,
            });
        }
        if sim.caught() {
            return Ok(());
        }
        at = t.at;
        let there =
            t.floor && (t.at.y - goal.at.y).abs() <= 2.0 && (t.at.x - goal.at.x).abs() <= DRIFT;
        arrived |= !goal.catch && there && i >= early && i <= due + 30;
        if arrived && i >= soon {
            return Ok(());
        }
        if !arrived && i >= give_up {
            return Err(Fail {
                cause: None,
                tick: i,
                at,
            });
        }
    }
    Ok(())
}

/// The goal of one decision.
pub fn goal_of(base: &[Tick], a: Action) -> Goal {
    let last = base.len() - 1;
    let after = match a.kind {
        Kind::Move => a.to,
        _ => a.from + 1,
    };
    goal(
        base,
        a.from.min(last),
        after.min(last),
        a.kind != Kind::Move,
    )
}
