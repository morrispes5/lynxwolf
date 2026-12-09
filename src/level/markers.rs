//! Public markers on level geometry, so the art plugin can dress it without knowing how
//! the level was built.

use bevy::prelude::*;

/// A horizontal run of solid ground tiles (one row of the ASCII layout).
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Ground;

/// The thin drawn plank of a one-way platform (a child of the collider).
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Plank;

/// The flat background behind the whole level.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Sky;

/// A secret wall (`%` in the layout): a [`Ground`] run with no collider. The art fades it
/// while the wolf is inside, so the player sees they found something.
#[derive(Component, Clone, Copy, Debug)]
pub struct SecretWall {
    pub half: Vec2,
}
