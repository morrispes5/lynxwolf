//! Stomp or bite: how the wolf met an enemy it can kill by landing on it.

use bevy::prelude::*;

use super::aabb::Aabb;

/// Bounce after stomping an enemy, as a fraction of the jump speed.
pub const STOMP_BOUNCE: f32 = 0.7;

/// How the wolf met a stompable enemy this tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Contact {
    None,
    /// Landed on its head.
    Stomp,
    /// Anything else: side or below.
    Bite,
}

/// Classifies a touch: a stomp when the wolf is falling and its feet were above the
/// enemy's head at the start of the tick (with a little slack for fast falls).
pub fn contact(wolf: Aabb, wolf_prev: Vec2, wolf_vy: f32, enemy: Aabb) -> Contact {
    if !wolf.overlaps(&enemy) {
        return Contact::None;
    }
    let feet_before = wolf_prev.y - wolf.half.y;
    if wolf_vy <= 0.0 && feet_before >= enemy.max().y - 3.0 {
        Contact::Stomp
    } else {
        Contact::Bite
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stomp_needs_feet_above_the_head() {
        let enemy = Aabb::new(Vec2::new(0.0, 5.0), Vec2::new(6.0, 5.0));
        // Wolf half height 9; head of the enemy at y = 10.
        let falling_onto = Aabb::new(Vec2::new(0.0, 17.0), Vec2::new(7.0, 9.0));
        assert_eq!(
            contact(falling_onto, Vec2::new(0.0, 20.0), -100.0, enemy),
            Contact::Stomp
        );
        let from_side = Aabb::new(Vec2::new(10.0, 9.0), Vec2::new(7.0, 9.0));
        assert_eq!(
            contact(from_side, Vec2::new(12.0, 9.0), 0.0, enemy),
            Contact::Bite
        );
        let far = Aabb::new(Vec2::new(40.0, 9.0), Vec2::new(7.0, 9.0));
        assert_eq!(
            contact(far, Vec2::new(40.0, 9.0), 0.0, enemy),
            Contact::None
        );
    }
}
