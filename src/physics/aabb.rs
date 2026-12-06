//! Axis-aligned bounding box math. Pure functions, no Bevy systems, so it is easy to test.

use bevy::ecs::component::Component;
use bevy::math::Vec2;

/// An axis-aligned box described by its center and half extents.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    /// Center of the box in world pixels.
    pub center: Vec2,
    /// Half of the width and height.
    pub half: Vec2,
}

impl Aabb {
    /// Creates a box from its center and half extents.
    pub fn new(center: Vec2, half: Vec2) -> Self {
        Self { center, half }
    }

    /// Bottom-left corner.
    pub fn min(&self) -> Vec2 {
        self.center - self.half
    }

    /// Top-right corner.
    pub fn max(&self) -> Vec2 {
        self.center + self.half
    }

    /// True when the boxes overlap with positive area. Touching edges do not count,
    /// so a wolf standing exactly on a floor is not "inside" it.
    pub fn overlaps(&self, other: &Aabb) -> bool {
        let (a_min, a_max) = (self.min(), self.max());
        let (b_min, b_max) = (other.min(), other.max());
        a_min.x < b_max.x && a_max.x > b_min.x && a_min.y < b_max.y && a_max.y > b_min.y
    }

    /// True when this box rests on top of `ground`: feet on its top edge (within a small
    /// tolerance) and some horizontal overlap.
    pub fn is_standing_on(&self, ground: &Aabb) -> bool {
        const EPS: f32 = 0.5;
        let feet = self.min().y;
        let top = ground.max().y;
        (feet - top).abs() <= EPS && self.min().x < ground.max().x && self.max().x > ground.min().x
    }
}

/// Which sides of the moving box hit something during [`move_and_collide`].
/// Also stored on each `Body` so gameplay can ask "is the wolf on the ground?".
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Contacts {
    pub left: bool,
    pub right: bool,
    pub floor: bool,
    pub ceiling: bool,
}

/// Moves `body` by `delta` against static `solids`, one axis at a time (X first, then Y).
///
/// Resolving the axes separately is what keeps the player from snagging on tile seams
/// or getting stuck in walls (see `docs/ARCHITECTURE.md` section 8). Returns the new
/// center and which sides made contact.
///
/// Assumes `delta` per tick is smaller than a tile, which holds for our speeds
/// (300 px/s max fall at 60 Hz is 5 px per tick, tiles are 16 px).
pub fn move_and_collide(body: Aabb, delta: Vec2, solids: &[Aabb]) -> (Vec2, Contacts) {
    move_and_collide_with(body, delta, solids, &[])
}

/// [`move_and_collide`] plus one-way platforms: they only stop a body moving down whose
/// feet were at or above the platform top before the move, so the wolf can jump up
/// through them and land on top.
pub fn move_and_collide_with(
    body: Aabb,
    delta: Vec2,
    solids: &[Aabb],
    one_way: &[Aabb],
) -> (Vec2, Contacts) {
    let mut contacts = Contacts::default();
    let mut center = body.center;

    center.x += delta.x;
    for solid in solids {
        let moved = Aabb::new(center, body.half);
        if !moved.overlaps(solid) {
            continue;
        }
        if delta.x > 0.0 {
            center.x = solid.min().x - body.half.x;
            contacts.right = true;
        } else if delta.x < 0.0 {
            center.x = solid.max().x + body.half.x;
            contacts.left = true;
        }
    }

    center.y += delta.y;
    for solid in solids {
        let moved = Aabb::new(center, body.half);
        if !moved.overlaps(solid) {
            continue;
        }
        if delta.y > 0.0 {
            center.y = solid.min().y - body.half.y;
            contacts.ceiling = true;
        } else if delta.y < 0.0 {
            center.y = solid.max().y + body.half.y;
            contacts.floor = true;
        }
    }

    if delta.y < 0.0 {
        // Small tolerance: a body resting on a platform sits exactly on its top.
        const EPS: f32 = 0.01;
        let feet_before = body.min().y;
        for platform in one_way {
            let moved = Aabb::new(center, body.half);
            let top = platform.max().y;
            if moved.overlaps(platform) && feet_before >= top - EPS {
                center.y = top + body.half.y;
                contacts.floor = true;
            }
        }
    }

    (center, contacts)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tile(x: f32, y: f32) -> Aabb {
        Aabb::new(Vec2::new(x, y), Vec2::splat(8.0))
    }

    fn wolf(x: f32, y: f32) -> Aabb {
        Aabb::new(Vec2::new(x, y), Vec2::new(7.0, 9.0))
    }

    #[test]
    fn one_way_platform_catches_from_above_only() {
        let platform = [tile(0.0, 0.0)];
        // Falling onto it: lands on top (y = 8 + 9).
        let (c, hit) = move_and_collide_with(wolf(0.0, 18.0), Vec2::new(0.0, -3.0), &[], &platform);
        assert_eq!(c.y, 17.0);
        assert!(hit.floor);
        // Jumping up from below: passes through.
        let (c, hit) = move_and_collide_with(wolf(0.0, -12.0), Vec2::new(0.0, 4.0), &[], &platform);
        assert_eq!(c.y, -8.0);
        assert_eq!(hit, Contacts::default());
        // Falling while already inside it (jumped halfway up): keeps falling through.
        let (c, hit) = move_and_collide_with(wolf(0.0, 4.0), Vec2::new(0.0, -3.0), &[], &platform);
        assert_eq!(c.y, 1.0);
        assert!(!hit.floor);
        // Walking sideways into it never blocks.
        let (c, _) = move_and_collide_with(wolf(-15.0, 0.0), Vec2::new(3.0, 0.0), &[], &platform);
        assert_eq!(c.x, -12.0);
    }

    #[test]
    fn touching_edges_do_not_overlap() {
        let floor = tile(0.0, 0.0);
        // Wolf bottom (y - 9) sits exactly on floor top (y = 8).
        assert!(!wolf(0.0, 17.0).overlaps(&floor));
        assert!(wolf(0.0, 16.9).overlaps(&floor));
    }

    #[test]
    fn standing_on_needs_feet_on_top_and_overlap() {
        let floor = tile(0.0, 0.0);
        assert!(wolf(0.0, 17.0).is_standing_on(&floor));
        assert!(wolf(14.0, 17.0).is_standing_on(&floor));
        assert!(
            !wolf(16.0, 17.0).is_standing_on(&floor),
            "only touching the corner"
        );
        assert!(!wolf(0.0, 20.0).is_standing_on(&floor), "in the air");
    }

    #[test]
    fn falling_lands_on_floor() {
        let floor = [tile(0.0, 0.0), tile(16.0, 0.0)];
        let (pos, contacts) = move_and_collide(wolf(8.0, 20.0), Vec2::new(0.0, -5.0), &floor);
        assert_eq!(pos.y, 17.0);
        assert!(contacts.floor);
        assert!(!contacts.ceiling);
    }

    #[test]
    fn running_into_wall_stops_at_its_face() {
        let wall = [tile(32.0, 17.0)];
        let (pos, contacts) = move_and_collide(wolf(15.0, 17.0), Vec2::new(4.0, 0.0), &wall);
        assert_eq!(pos.x, 32.0 - 8.0 - 7.0);
        assert!(contacts.right);
    }

    #[test]
    fn running_along_a_flat_floor_does_not_snag_on_seams() {
        let floor: Vec<Aabb> = (0..4).map(|i| tile(i as f32 * 16.0, 0.0)).collect();
        let (pos, contacts) = move_and_collide(wolf(8.0, 17.0), Vec2::new(3.0, -0.5), &floor);
        assert_eq!(pos, Vec2::new(11.0, 17.0));
        assert!(contacts.floor);
        assert!(!contacts.left && !contacts.right);
    }

    #[test]
    fn jumping_into_ceiling_bonks() {
        let ceiling = [tile(0.0, 40.0)];
        let (pos, contacts) = move_and_collide(wolf(0.0, 20.0), Vec2::new(0.0, 4.0), &ceiling);
        assert_eq!(pos.y, 32.0 - 9.0);
        assert!(contacts.ceiling);
    }
}
