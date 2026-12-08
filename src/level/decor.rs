//! Scenery props placed by level files: grass, ferns, rocks, mushrooms, stumps and a
//! sleepy owl. They have no collider and take part in nothing; the art plugin draws them.
//!
//! The validator keeps them away from traps, checkpoints, the spawn and the sheep
//! (`validate.rs`), so a prop never hides a telegraph or reads as part of a trick.

use bevy::prelude::*;
use serde::Deserialize;

/// What a prop looks like. Every kind stands on the ground of its tile.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecorKind {
    Grass,
    Fern,
    Rock,
    Mushrooms,
    Stump,
    /// An owl on a stump that blinks now and then.
    Owl,
}

impl DecorKind {
    pub const ALL: [DecorKind; 6] = [
        DecorKind::Grass,
        DecorKind::Fern,
        DecorKind::Rock,
        DecorKind::Mushrooms,
        DecorKind::Stump,
        DecorKind::Owl,
    ];
}

/// One prop as written in a level file.
#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(deny_unknown_fields)]
pub struct DecorDef {
    pub kind: DecorKind,
    /// The air tile it stands in (column, row from top); the tile below must be ground.
    pub at: (usize, usize),
}

/// A spawned prop. Its `Transform` is the middle of its feet, on top of the ground.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decor(pub DecorKind);
