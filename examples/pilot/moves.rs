//! Carrying out one planned move in the real game, one tick of keys at a time.

use bevy::prelude::*;

use crate::explore::{Explorer, Plan};
use crate::keylog::{Held, Run};
use crate::plan::{Map, ways};
use lynxwolf::config::TILE_SIZE;
use lynxwolf::physics::Velocity;
use lynxwolf::physics::aabb::Contacts;
use lynxwolf::player::ControlEffects;

/// One tick running toward `axis` (in fog the keys are swapped, and so are these).
pub fn go(run: &mut Run, axis: f32, jump: bool) {
    let fog = run.wolf::<ControlEffects>().inverted_s > 0.0;
    let axis = if fog { -axis } else { axis };
    run.press(Held {
        left: axis < 0.0,
        right: axis > 0.0,
        jump,
    });
}

pub fn speed(run: &mut Run) -> Vec2 {
    run.wolf::<Velocity>().0
}

fn grounded(run: &mut Run) -> bool {
    run.wolf::<Contacts>().floor
}

/// Stops a landed wolf the way a player does: hold the other way until it stands.
fn brake(run: &mut Run) {
    for _ in 0..90 {
        if run.over() {
            return;
        }
        let v = speed(run);
        let grounded = grounded(run);
        if grounded && v.x.abs() < 12.0 {
            break;
        }
        go(run, if grounded { -v.x.signum() } else { 0.0 }, false);
    }
    go(run, 0.0, false);
}

/// How fast a wolf that holds the other way slows down, in px/s^2 (rounded down).
const STOPPING: f32 = 600.0;

/// Farther than a wolf moves in a tick: it went through a burrow.
const BURROWED: f32 = 24.0;

/// Thrown up by a spring or a bale just now.
const THROWN: f32 = 240.0;

/// Presses the keys of `plan` in the game. Returns the launch speed if it ended on
/// something that throws the wolf up.
pub fn act(run: &mut Run, plan: Plan, launched: bool, walk_to: f32) -> f32 {
    if !plan.jump && !launched {
        // Walk (and maybe drop off an edge).
        let mut fell = false;
        let mut last = run.at();
        for t in 0..600 {
            go(run, plan.axis, false);
            let at = run.at();
            if at.distance(last) > BURROWED {
                break;
            }
            last = at;
            if run.over() {
                return 0.0;
            }
            if speed(run).y > THROWN {
                return speed(run).y;
            }
            let grounded = grounded(run);
            fell |= !grounded;
            let at = run.at();
            let vx = speed(run).x;
            let there = (walk_to - at.x) * plan.axis <= vx * vx / (2.0 * STOPPING) + 0.5;
            // The game hears a key a tick after it goes down.
            let stuck = t > 3 && grounded && speed(run).x == 0.0;
            if grounded && (there || fell || stuck) {
                break;
            }
        }
        brake(run);
        return 0.0;
    }
    if plan.running {
        // Back up for the run-up, then jump on reaching this spot again.
        let from = run.at().x;
        for _ in 0..40 {
            if (from - run.at().x) * plan.axis >= 9.0 || run.over() {
                break;
            }
            go(run, -plan.axis, false);
        }
        brake(run);
        for _ in 0..60 {
            if (run.at().x - from) * plan.axis >= -0.8 || run.over() {
                break;
            }
            go(run, plan.axis, false);
        }
    }
    let mut axis = plan.axis;
    let mut last = run.at();
    let mut rising = launched;
    for t in 0..300 {
        if let Some((when, to)) = plan.turn
            && t == when
        {
            axis = to;
        }
        let jump =
            !launched && t < plan.hold.min(26) || plan.again.is_some_and(|a| t >= a && t < a + 26);
        go(run, axis, jump);
        if run.over() {
            return 0.0;
        }
        let at = run.at();
        if at.distance(last) > BURROWED {
            break;
        }
        last = at;
        let v = speed(run);
        // Still on the way up from the launch this move began with.
        rising &= v.y > THROWN;
        if v.y > THROWN && !rising && t > 2 {
            return v.y;
        }
        if t > 2 && grounded(run) {
            break;
        }
    }
    brake(run);
    0.0
}

/// The end of a walk: as far as the best way keeps walking the same way, but not past
/// `most` px, so long walks are cut where a trap may ask for a wait.
pub fn walk_end(explorer: &Explorer, map: &Map, from: Vec2, plan: Plan, most: f32) -> f32 {
    let mut at = from;
    loop {
        let Some(end) = explorer.play(at, 0.0, plan, &mut |_, _| {}) else {
            return at.x;
        };
        if end.at.distance(at) > BURROWED {
            // Into a burrow: keep walking until it takes the wolf.
            return at.x + plan.axis * 4.0 * TILE_SIZE;
        }
        let moved = (end.at.x - from.x).abs();
        let dropped = (end.at.y - from.y).abs() > 1.0;
        if dropped || moved >= most || end.at.x == at.x {
            return end.at.x;
        }
        at = end.at;
        let best = ways(explorer, map, at, 0.0, 0.0);
        let Some((next, _)) = best.first() else {
            return at.x;
        };
        if next.jump || next.axis != plan.axis {
            return at.x;
        }
    }
}
