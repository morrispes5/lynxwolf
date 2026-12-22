//! The objects' rules as pure functions, so they are tested without an app.

use bevy::math::Vec2;

use crate::config::TILE_SIZE;

/// A ringing bell pulls a Runner sheep that is within this many tiles of it.
pub const BELL_REACH_TILES: f32 = 10.0;
/// ...and less than this many tiles above or below it, which is one floor.
pub const BELL_FLOOR_TILES: f32 = 5.0;
/// How long a bell's pull lasts, in seconds.
pub const BELL_LURE_S: f32 = 4.0;
/// A lured sheep stops this close to the bell, in px.
pub const LURE_STOP_PX: f32 = 2.0;

/// Where a hanging thing is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DropState {
    Up,
    /// Falling; its center's y.
    Falling(f32),
    Down,
}

/// One fixed tick of a fall at `speed` px/s toward `landed_y`. Returns the new state and
/// the center's y.
pub fn fall(state: DropState, home_y: f32, landed_y: f32, speed: f32, dt: f32) -> (DropState, f32) {
    match state {
        DropState::Up => (DropState::Up, home_y),
        DropState::Down => (DropState::Down, landed_y),
        DropState::Falling(y) => {
            let next = y - speed * dt;
            if next <= landed_y {
                (DropState::Down, landed_y)
            } else {
                (DropState::Falling(next), next)
            }
        }
    }
}

/// A lever touched this tick: on a new touch it flips (or, for a one-use lever, only
/// turns on). Returns the new `on`.
pub fn flip(on: bool, once: bool, touching_now: bool, touched_before: bool) -> bool {
    if !touching_now || touched_before {
        return on;
    }
    if once { true } else { !on }
}

/// Whether a sheep hears a bell. It only listens on its own floor: it could not walk to
/// one on another.
pub fn within_reach(sheep: Vec2, bell: Vec2) -> bool {
    let gap = (sheep - bell).abs() / TILE_SIZE;
    gap.x <= BELL_REACH_TILES && gap.y < BELL_FLOOR_TILES
}

/// A lured sheep's horizontal speed: toward the bell at `speed`, zero once it is there.
pub fn lured_vx(sheep_x: f32, bell_x: f32, speed: f32) -> f32 {
    let dx = bell_x - sheep_x;
    if dx.abs() <= LURE_STOP_PX {
        0.0
    } else {
        dx.signum() * speed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lever_flips_once_per_touch() {
        assert!(flip(false, false, true, false), "a new touch flips it on");
        assert!(
            flip(true, false, true, true),
            "staying on it changes nothing"
        );
        assert!(
            !flip(true, false, true, false),
            "the next touch flips it off"
        );
        assert!(!flip(false, false, false, false), "no touch, no flip");
    }

    #[test]
    fn a_one_use_lever_stays_on() {
        assert!(flip(false, true, true, false));
        assert!(flip(true, true, true, false), "a second touch keeps it on");
    }

    #[test]
    fn a_drop_falls_then_lands_exactly() {
        let (state, y) = fall(DropState::Falling(100.0), 100.0, 20.0, 360.0, 1.0 / 60.0);
        assert_eq!(state, DropState::Falling(94.0));
        assert_eq!(y, 94.0);
        let (state, y) = fall(DropState::Falling(22.0), 100.0, 20.0, 360.0, 1.0 / 60.0);
        assert_eq!((state, y), (DropState::Down, 20.0));
        assert_eq!(fall(DropState::Up, 100.0, 20.0, 360.0, 1.0).1, 100.0);
    }

    #[test]
    fn the_bell_pulls_near_sheep_to_it_and_stops_there() {
        let far = BELL_REACH_TILES * TILE_SIZE;
        assert!(within_reach(Vec2::ZERO, Vec2::new(far, 0.0)));
        assert!(!within_reach(Vec2::ZERO, Vec2::new(far + 1.0, 0.0)));
        // One floor up, right overhead.
        let floor = BELL_FLOOR_TILES * TILE_SIZE;
        assert!(within_reach(Vec2::ZERO, Vec2::new(0.0, floor - 1.0)));
        assert!(!within_reach(Vec2::ZERO, Vec2::new(0.0, floor)));
        assert_eq!(lured_vx(0.0, 50.0, 40.0), 40.0);
        assert_eq!(lured_vx(80.0, 50.0, 40.0), -40.0);
        assert_eq!(lured_vx(49.0, 50.0, 40.0), 0.0);
    }
}
