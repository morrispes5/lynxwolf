//! Movement feel numbers and the pure rules that use them.
//!
//! Start values come from `docs/GAME_DESIGN.md` section 4. They are tuning knobs, not facts:
//! expect them to change after playtests.

use bevy::prelude::*;

/// Horizontal and jump tuning for the wolf. Gravity lives in `PhysicsConfig`.
#[derive(Resource, Clone, Copy, Debug)]
pub struct MovementTuning {
    /// Collision box size in px (smaller than the sprite so it feels forgiving).
    pub hitbox: Vec2,
    pub max_run_speed: f32,
    pub ground_accel: f32,
    pub ground_decel: f32,
    pub air_accel: f32,
    /// Initial upward speed of a jump in px/s.
    pub jump_velocity: f32,
    /// Multiplier on upward speed when jump is released early.
    pub jump_cut: f32,
    /// Seconds after leaving a ledge during which a jump still works.
    pub coyote_time: f32,
    /// Seconds before landing during which a jump press is remembered.
    pub jump_buffer: f32,
    /// Jumps the wolf may make in the air before landing again. 0 for the grey wolf; the
    /// Double Jump coat gives 1 (`crate::coats`).
    pub air_jumps: u8,
    /// Upward speed of a jump made in the air, in px/s.
    pub air_jump_velocity: f32,
}

impl Default for MovementTuning {
    fn default() -> Self {
        Self {
            hitbox: Vec2::new(14.0, 18.0),
            max_run_speed: 90.0,
            ground_accel: 600.0,
            ground_decel: 700.0,
            air_accel: 400.0,
            jump_velocity: 230.0,
            jump_cut: 0.5,
            coyote_time: 0.10,
            jump_buffer: 0.12,
            air_jumps: 0,
            air_jump_velocity: 0.0,
        }
    }
}

/// Moves `current` toward `target` by at most `max_delta`, without overshooting.
pub fn approach(current: f32, target: f32, max_delta: f32) -> f32 {
    if current < target {
        (current + max_delta).min(target)
    } else {
        (current - max_delta).max(target)
    }
}

/// New horizontal speed for one tick.
///
/// `axis` is -1, 0 or 1. With no input on the ground the wolf slides to a stop using
/// `ground_decel`; in the air it keeps its momentum, which feels less floaty to steer.
pub fn horizontal_speed(vx: f32, axis: f32, grounded: bool, dt: f32, t: &MovementTuning) -> f32 {
    let target = axis * t.max_run_speed;
    let rate = match (grounded, axis == 0.0) {
        (true, true) => t.ground_decel,
        (true, false) => t.ground_accel,
        (false, true) => 0.0,
        (false, false) => t.air_accel,
    };
    approach(vx, target, rate * dt)
}

/// Timers behind coyote time, jump buffering, and the variable jump cut.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct JumpState {
    /// Time left in which a jump is allowed after leaving the ground.
    pub coyote_left: f32,
    /// Time left in which a buffered jump press is still valid.
    pub buffer_left: f32,
    /// True from takeoff until the jump is cut or the wolf starts falling.
    pub rising_from_jump: bool,
    /// True only on the tick the wolf left the ground (for the jump sound).
    pub took_off: bool,
    /// Air jumps left before the wolf lands (refilled on the ground).
    pub air_jumps_left: u8,
    /// A spring threw the wolf on the last tick. It still counts as on the floor then, and
    /// a jump from there would replace the launch with a weaker one.
    pub launched: bool,
}

/// Input for one fixed tick of [`step_jump`].
#[derive(Clone, Copy, Debug, Default)]
pub struct JumpInput {
    /// Jump was pressed since the last tick.
    pub pressed: bool,
    /// Jump is held down right now.
    pub held: bool,
}

/// Advances the jump timers by one tick and returns the new vertical speed.
pub fn step_jump(
    state: &mut JumpState,
    vy: f32,
    grounded: bool,
    input: JumpInput,
    dt: f32,
    t: &MovementTuning,
) -> f32 {
    let mut vy = vy;
    state.took_off = false;
    let launched = std::mem::take(&mut state.launched);
    let standing = grounded && !launched;

    if standing {
        state.coyote_left = t.coyote_time;
        state.rising_from_jump = false;
        state.air_jumps_left = t.air_jumps;
    } else if grounded {
        // Landing on a spring still gives the air jump back, but leaves no ledge to jump off.
        state.coyote_left = 0.0;
        state.rising_from_jump = false;
        state.air_jumps_left = t.air_jumps;
    } else {
        state.coyote_left = (state.coyote_left - dt).max(0.0);
    }

    if input.pressed {
        state.buffer_left = t.jump_buffer;
    } else {
        state.buffer_left = (state.buffer_left - dt).max(0.0);
    }

    if state.buffer_left > 0.0 && state.coyote_left > 0.0 {
        vy = t.jump_velocity;
        state.buffer_left = 0.0;
        state.coyote_left = 0.0;
        state.rising_from_jump = true;
        state.took_off = true;
    } else if input.pressed && !standing && state.air_jumps_left.min(t.air_jumps) > 0 {
        // A fresh press in the air, past coyote time: the Double Jump coat jumps again.
        // `t` caps it: the coat can be taken off in the pause, in mid-air.
        vy = t.air_jump_velocity;
        state.air_jumps_left -= 1;
        state.buffer_left = 0.0;
        state.rising_from_jump = true;
        state.took_off = true;
    } else if state.rising_from_jump && !input.held && vy > 0.0 {
        // Variable height: letting go early cuts the climb.
        vy *= t.jump_cut;
        state.rising_from_jump = false;
    } else if vy <= 0.0 {
        state.rising_from_jump = false;
    }

    vy
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn press() -> JumpInput {
        JumpInput {
            pressed: true,
            held: true,
        }
    }

    fn hold() -> JumpInput {
        JumpInput {
            pressed: false,
            held: true,
        }
    }

    #[test]
    fn approach_does_not_overshoot() {
        assert_eq!(approach(0.0, 90.0, 10.0), 10.0);
        assert_eq!(approach(85.0, 90.0, 10.0), 90.0);
        assert_eq!(approach(-5.0, 0.0, 10.0), 0.0);
        assert_eq!(approach(5.0, 0.0, 10.0), 0.0);
    }

    #[test]
    fn reaches_max_speed_in_about_point_15_seconds() {
        let t = MovementTuning::default();
        let mut vx = 0.0;
        let mut ticks = 0;
        while vx < t.max_run_speed {
            vx = horizontal_speed(vx, 1.0, true, DT, &t);
            ticks += 1;
        }
        assert!((8..=10).contains(&ticks), "took {ticks} ticks");
    }

    #[test]
    fn air_keeps_momentum_without_input() {
        let t = MovementTuning::default();
        assert_eq!(horizontal_speed(60.0, 0.0, false, DT, &t), 60.0);
        assert!(horizontal_speed(60.0, 0.0, true, DT, &t) < 60.0);
    }

    #[test]
    fn grounded_press_jumps() {
        let t = MovementTuning::default();
        let mut s = JumpState::default();
        let vy = step_jump(&mut s, 0.0, true, press(), DT, &t);
        assert_eq!(vy, t.jump_velocity);
        assert!(s.rising_from_jump);
    }

    #[test]
    fn coyote_time_allows_late_jump() {
        let t = MovementTuning::default();
        let mut s = JumpState::default();
        step_jump(&mut s, 0.0, true, JumpInput::default(), DT, &t);
        // Walk off a ledge and press jump 5 ticks (~0.083 s) later.
        for _ in 0..4 {
            step_jump(&mut s, -10.0, false, JumpInput::default(), DT, &t);
        }
        let vy = step_jump(&mut s, -10.0, false, press(), DT, &t);
        assert_eq!(vy, t.jump_velocity);
    }

    #[test]
    fn coyote_time_expires() {
        let t = MovementTuning::default();
        let mut s = JumpState::default();
        step_jump(&mut s, 0.0, true, JumpInput::default(), DT, &t);
        for _ in 0..8 {
            step_jump(&mut s, -10.0, false, JumpInput::default(), DT, &t);
        }
        let vy = step_jump(&mut s, -10.0, false, press(), DT, &t);
        assert_eq!(vy, -10.0);
    }

    #[test]
    fn buffered_press_fires_on_landing() {
        let t = MovementTuning::default();
        let mut s = JumpState::default();
        // Airborne for a while so coyote time is gone, then press 5 ticks before landing.
        for _ in 0..10 {
            step_jump(&mut s, -50.0, false, JumpInput::default(), DT, &t);
        }
        assert_eq!(step_jump(&mut s, -50.0, false, press(), DT, &t), -50.0);
        for _ in 0..4 {
            step_jump(&mut s, -50.0, false, hold(), DT, &t);
        }
        assert_eq!(
            step_jump(&mut s, 0.0, true, hold(), DT, &t),
            t.jump_velocity
        );
    }

    #[test]
    fn releasing_early_cuts_the_jump() {
        let t = MovementTuning::default();
        let mut s = JumpState::default();
        let vy = step_jump(&mut s, 0.0, true, press(), DT, &t);
        let vy = step_jump(&mut s, vy, false, JumpInput::default(), DT, &t);
        assert_eq!(vy, t.jump_velocity * t.jump_cut);
        // The cut happens only once.
        let vy2 = step_jump(&mut s, vy, false, JumpInput::default(), DT, &t);
        assert_eq!(vy2, vy);
    }

    #[test]
    fn full_jump_height_is_about_2_6_tiles() {
        let t = MovementTuning::default();
        let g = 620.0;
        let h = t.jump_velocity * t.jump_velocity / (2.0 * g);
        assert!((h / 16.0 - 2.66).abs() < 0.05, "height {h}");
    }

    #[test]
    fn air_jumps_only_with_the_coat_and_refill_on_landing() {
        let mut s = JumpState::default();
        let grey = MovementTuning::default();
        step_jump(&mut s, 0.0, true, press(), DT, &grey);
        for _ in 0..10 {
            step_jump(&mut s, 50.0, false, hold(), DT, &grey);
        }
        assert_eq!(step_jump(&mut s, 50.0, false, press(), DT, &grey), 50.0);

        let two = MovementTuning {
            air_jumps: 1,
            air_jump_velocity: 200.0,
            ..grey
        };
        let mut s = JumpState::default();
        step_jump(&mut s, 0.0, true, press(), DT, &two);
        for _ in 0..10 {
            step_jump(&mut s, 50.0, false, hold(), DT, &two);
        }
        assert_eq!(step_jump(&mut s, 50.0, false, press(), DT, &two), 200.0);
        assert!(s.took_off);
        assert_eq!(
            step_jump(&mut s, -20.0, false, press(), DT, &two),
            -20.0,
            "only one"
        );
        step_jump(&mut s, 0.0, true, JumpInput::default(), DT, &two);
        assert_eq!(s.air_jumps_left, 1, "landing gives it back");
    }
}
