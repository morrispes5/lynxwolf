//! `PhysicsPlugin`: gravity and AABB collision against static `Solid` tiles, on a fixed timestep.

pub mod aabb;
pub mod stomp;

use bevy::prelude::*;

use aabb::{Aabb, Contacts, move_and_collide_with};

/// Position of a physics body's center in world pixels. Gameplay reads and writes this,
/// never `Transform`; rendering derives `Transform` from it (see [`sync_transforms`]).
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Position(pub Vec2);

/// Position at the start of the last fixed tick, used to interpolate rendering between ticks.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct PreviousPosition(pub Vec2);

/// Velocity in pixels per second.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Velocity(pub Vec2);

/// The last solid a body stood on. Kept while airborne, so a death by falling can be
/// traced back to the ground that gave way (for example, fake ground).
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LastGround(pub Option<Entity>);

/// Extra velocity from the world (wind), in px/s, added to this tick's move and then
/// cleared. Traps add to it; nothing else needs to undo it.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Push(pub Vec2);

/// Collision box half extents for a moving body.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[require(Position, PreviousPosition, Velocity, Contacts, LastGround, Push)]
pub struct Body {
    pub half: Vec2,
}

/// Static, fully solid box (ground, walls). Uses its `Position` as the center.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[require(Position)]
pub struct Solid {
    pub half: Vec2,
}

/// Makes a `Solid` a one-way platform: it only holds bodies landing on it from above.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct OneWay;

/// A moving solid that takes bodies standing on it along. Whoever moves the solid writes
/// how far it moved this tick (in `PhysicsSet::Control`).
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Carrier {
    pub delta: Vec2,
}

/// Bodies affected by gravity.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Gravity;

/// World gravity settings. Values from `docs/GAME_DESIGN.md` section 4.
#[derive(Resource, Clone, Copy, Debug)]
pub struct PhysicsConfig {
    /// Downward acceleration in px/s².
    pub gravity: f32,
    /// Terminal fall speed in px/s.
    pub max_fall_speed: f32,
}

impl Default for PhysicsConfig {
    fn default() -> Self {
        Self {
            gravity: 620.0,
            max_fall_speed: 300.0,
        }
    }
}

/// Ordering for each fixed gameplay tick.
#[derive(SystemSet, Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub enum PhysicsSet {
    /// Decide velocities (player input, sheep AI) and advance trap states.
    Control,
    /// Gravity and collision.
    Move,
    /// Check overlaps after moving: hazards, checkpoints, the sheep, falling out.
    Interact,
    /// React to what happened this tick: respawn, trap resets.
    Resolve,
}

/// Registers gravity, collision, and render interpolation.
pub struct PhysicsPlugin;

impl Plugin for PhysicsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PhysicsConfig>()
            .configure_sets(
                FixedUpdate,
                (
                    PhysicsSet::Control,
                    PhysicsSet::Move,
                    PhysicsSet::Interact,
                    PhysicsSet::Resolve,
                )
                    .chain(),
            )
            .add_systems(FixedFirst, store_previous_position)
            .add_systems(
                FixedUpdate,
                (apply_gravity, move_bodies)
                    .chain()
                    .in_set(PhysicsSet::Move),
            )
            .add_systems(
                PostUpdate,
                sync_transforms.before(TransformSystems::Propagate),
            );
    }
}

fn store_previous_position(mut bodies: Query<(&Position, &mut PreviousPosition)>) {
    for (pos, mut prev) in &mut bodies {
        prev.0 = pos.0;
    }
}

fn apply_gravity(
    time: Res<Time>,
    config: Res<PhysicsConfig>,
    mut bodies: Query<&mut Velocity, With<Gravity>>,
) {
    let dt = time.delta_secs();
    for mut vel in &mut bodies {
        vel.0.y = (vel.0.y - config.gravity * dt).max(-config.max_fall_speed);
    }
}

/// Every solid this tick, split by kind, with the entity for "what am I standing on".
struct SolidSet {
    entities: Vec<Entity>,
    boxes: Vec<Aabb>,
    one_way: Vec<bool>,
}

impl SolidSet {
    fn split(&self, skip: Option<Entity>) -> (Vec<Aabb>, Vec<Aabb>) {
        let mut full = Vec::new();
        let mut platforms = Vec::new();
        for ((e, b), one_way) in self.entities.iter().zip(&self.boxes).zip(&self.one_way) {
            if Some(*e) == skip {
                continue;
            }
            if *one_way {
                platforms.push(*b);
            } else {
                full.push(*b);
            }
        }
        (full, platforms)
    }
}

type SolidQuery<'a> = (
    Entity,
    &'a Position,
    &'a Solid,
    Option<&'a OneWay>,
    Option<&'a Carrier>,
);
type BodyQuery<'a> = (
    &'a mut Position,
    &'a mut Velocity,
    &'a Body,
    &'a mut Contacts,
    &'a mut LastGround,
    &'a mut Push,
);

fn move_bodies(
    time: Res<Time>,
    solids: Query<SolidQuery<'_>, Without<Body>>,
    mut bodies: Query<BodyQuery<'_>>,
) {
    let dt = time.delta_secs();
    // Collected per tick; fine for our stage sizes. A spatial grid can replace this if a
    // stage ever has thousands of solid runs.
    let set = SolidSet {
        entities: solids.iter().map(|s| s.0).collect(),
        boxes: solids
            .iter()
            .map(|(_, pos, solid, ..)| Aabb::new(pos.0, solid.half))
            .collect(),
        one_way: solids.iter().map(|s| s.3.is_some()).collect(),
    };
    let (full, platforms) = set.split(None);

    for (mut pos, mut vel, body, mut contacts, mut last_ground, mut push) in &mut bodies {
        // Ride a moving platform: move with it first, against everything but the platform.
        let ride = last_ground
            .0
            .filter(|_| contacts.floor)
            .and_then(|e| solids.get(e).ok())
            .and_then(|s| s.4.map(|c| (s.0, c.delta)));
        if let Some((carrier, delta)) = ride
            && delta != Vec2::ZERO
        {
            let (others, others_one_way) = set.split(Some(carrier));
            let (center, _) =
                move_and_collide_with(Aabb::new(pos.0, body.half), delta, &others, &others_one_way);
            pos.0 = center;
        }

        let step = (vel.0 + push.0) * dt;
        push.0 = Vec2::ZERO;
        let (center, hit) =
            move_and_collide_with(Aabb::new(pos.0, body.half), step, &full, &platforms);
        pos.0 = center;
        if (hit.left && vel.0.x < 0.0) || (hit.right && vel.0.x > 0.0) {
            vel.0.x = 0.0;
        }
        if (hit.floor && vel.0.y < 0.0) || (hit.ceiling && vel.0.y > 0.0) {
            vel.0.y = 0.0;
        }
        *contacts = hit;
        if hit.floor {
            let feet = Aabb::new(center, body.half);
            let under = set.boxes.iter().position(|s| feet.is_standing_on(s));
            if let Some(entity) = under.and_then(|i| set.entities.get(i)) {
                last_ground.0 = Some(*entity);
            }
        }
    }
}

/// Writes the interpolated, pixel-snapped position into `Transform`.
///
/// Snapping to whole pixels keeps the low-res art from shimmering; interpolating keeps
/// motion smooth on monitors faster than the 60 Hz physics tick.
pub fn sync_transforms(
    fixed: Res<Time<Fixed>>,
    mut query: Query<(&Position, Option<&PreviousPosition>, &mut Transform)>,
) {
    let alpha = fixed.overstep_fraction();
    for (pos, prev, transform) in &mut query {
        let visual = match prev {
            Some(prev) => prev.0.lerp(pos.0, alpha),
            None => pos.0,
        };
        // Written only when it moves: most of a stage stands still, and a transform marked
        // changed is worked out again with all its children.
        let z = transform.translation.z;
        transform
            .map_unchanged(|t| &mut t.translation)
            .set_if_neq(visual.round().extend(z));
    }
}
