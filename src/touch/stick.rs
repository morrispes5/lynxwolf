//! The floating analog stick: pure math, so it is tested without an app.
//!
//! The stick's center is wherever the thumb first lands. Dragging past the rim pulls the
//! center along, so turning around never needs the thumb to travel back across the whole
//! base (ROADMAP 3.1).

use bevy::math::Vec2;

/// Horizontal deflection below this share of the radius does nothing, so a resting thumb
/// that wobbles does not walk the wolf.
pub const DEAD_ZONE: f32 = 0.25;

/// One thumb on the stick, in screen game px (see [`super::ScreenSpace`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stick {
    /// Touch id of the thumb, so a second finger (jump) never moves it.
    pub id: u64,
    pub center: Vec2,
    pub thumb: Vec2,
}

impl Stick {
    /// A stick centered under a thumb that just touched down.
    pub fn new(id: u64, at: Vec2) -> Self {
        Self {
            id,
            center: at,
            thumb: at,
        }
    }

    /// Moves the thumb. Past `radius`, the center follows so the knob stays on the rim.
    pub fn drag(&mut self, to: Vec2, radius: f32) {
        self.thumb = to;
        let offset = to - self.center;
        let length = offset.length();
        if length > radius && length > 0.0 {
            self.center = to - offset / length * radius;
        }
    }

    /// Run direction: -1, 0 or 1. Level gaps are tuned for full speed, so there is no
    /// half-speed walk: past the dead zone the wolf runs.
    pub fn axis(&self, radius: f32) -> f32 {
        let dx = self.thumb.x - self.center.x;
        if dx.abs() < DEAD_ZONE * radius {
            0.0
        } else {
            dx.signum()
        }
    }

    /// Where the knob is drawn: under the thumb, never outside the rim.
    pub fn knob(&self, radius: f32) -> Vec2 {
        self.center + (self.thumb - self.center).clamp_length_max(radius)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_moves_stay_in_the_dead_zone() {
        let mut stick = Stick::new(1, Vec2::new(10.0, 10.0));
        assert_eq!(stick.axis(20.0), 0.0);
        stick.drag(Vec2::new(14.0, 30.0), 20.0);
        assert_eq!(stick.axis(20.0), 0.0, "4 px of 20 is inside the dead zone");
        stick.drag(Vec2::new(16.0, 10.0), 20.0);
        assert_eq!(stick.axis(20.0), 1.0);
        stick.drag(Vec2::new(4.0, 10.0), 20.0);
        assert_eq!(stick.axis(20.0), -1.0);
    }

    #[test]
    fn vertical_moves_do_not_run() {
        let mut stick = Stick::new(1, Vec2::ZERO);
        stick.drag(Vec2::new(2.0, -19.0), 20.0);
        assert_eq!(stick.axis(20.0), 0.0);
    }

    #[test]
    fn dragging_past_the_rim_pulls_the_center_along() {
        let mut stick = Stick::new(1, Vec2::ZERO);
        stick.drag(Vec2::new(50.0, 0.0), 20.0);
        assert_eq!(stick.center, Vec2::new(30.0, 0.0));
        assert_eq!(stick.knob(20.0), Vec2::new(50.0, 0.0));
        // Turning around now takes a short move, not 50 px back.
        stick.drag(Vec2::new(24.0, 0.0), 20.0);
        assert_eq!(stick.axis(20.0), -1.0);
    }
}
