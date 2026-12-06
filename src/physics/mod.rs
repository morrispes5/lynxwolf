//! `PhysicsPlugin`: gravity and AABB collision against static `Solid` tiles, on a fixed timestep.

pub mod aabb;

use bevy::prelude::*;

use aabb::{Aabb, Contacts, move_and_collide};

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

/// Collision box half extents for a moving body.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[require(Position, PreviousPosition, Velocity, Contacts, LastGround)]
pub struct Body {
    pub half: Vec2,
}

/// Static, fully solid box (ground, walls). Uses its `Position` as the center.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[require(Position)]
pub struct Solid {
    pub half: Vec2,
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

fn move_bodies(
    time: Res<Time>,
    solids: Query<(Entity, &Position, &Solid), Without<Body>>,
    mut bodies: Query<(
        &mut Position,
        &mut Velocity,
        &Body,
        &mut Contacts,
        &mut LastGround,
    )>,
) {
    let dt = time.delta_secs();
    // Collected per tick; fine for the small test levels. A spatial grid can replace this
    // if a stage ever has thousands of solid tiles.
    let solid_boxes: Vec<(Entity, Aabb)> = solids
        .iter()
        .map(|(entity, pos, solid)| (entity, Aabb::new(pos.0, solid.half)))
        .collect();
    let boxes: Vec<Aabb> = solid_boxes.iter().map(|(_, b)| *b).collect();

    for (mut pos, mut vel, body, mut contacts, mut last_ground) in &mut bodies {
        let (center, hit) = move_and_collide(Aabb::new(pos.0, body.half), vel.0 * dt, &boxes);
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
            if let Some((entity, _)) = solid_boxes.iter().find(|(_, s)| feet.is_standing_on(s)) {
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
    for (pos, prev, mut transform) in &mut query {
        let visual = match prev {
            Some(prev) => prev.0.lerp(pos.0, alpha),
            None => pos.0,
        };
        transform.translation.x = visual.x.round();
        transform.translation.y = visual.y.round();
    }
}
