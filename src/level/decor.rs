//! Scenery props placed by level files: grass, ferns, rocks, mushrooms, stumps and a
//! sleepy owl. They have no collider and take part in nothing; the art plugin draws them.
//!
//! The validator keeps them away from traps, checkpoints, the spawn and the sheep
//! (`validate.rs`), so a prop never hides a telegraph or reads as part of a trick.

use bevy::prelude::*;
use serde::Deserialize;

/// What a prop looks like. Most kinds stand on the ground of their tile; vines and moss
/// hang from the tile above ([`DecorKind::hangs`]).
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecorKind {
    Grass,
    Fern,
    Rock,
    Mushrooms,
    Stump,
    /// An owl on a stump that blinks now and then.
    Owl,
    /// A post with a pale lamp (not amber: amber means help).
    Lantern,
    Signpost,
    /// Hangs from the solid tile above, like [`DecorKind::Moss`].
    Vines,
    /// A curtain of moss hanging from a ceiling.
    Moss,
    /// Two tiles wide: it needs ground under its neighbours too (see [`DecorKind::reach`]).
    Tent,
    /// A broken column, drawn dim so it reads as scenery, not as a ledge.
    Pillar,
    /// Pale blue cave crystals.
    Crystals,
    /// Old grey bones, for the cave only.
    Bones,
    /// Bog reeds with brown cattail heads.
    Reeds,
    /// Small pale flowers (violet and white, never warm).
    Flowers,
    /// A little stack of stones, a trail marker.
    Cairn,
    /// A broken wooden fence, rails missing.
    Fence,
    /// A dead, leafless tree, taller than a tile column: scenery, no collision.
    Snag,
    /// A low snow mound on the ground, for the whiteout.
    Drift,
    /// A grey cobweb hanging from a ceiling.
    Cobweb,
    /// A dark bramble with pale thorns: scenery, it does not hurt (traps do).
    Thorns,
    /// A tall standing stone with a worn violet carving.
    Monolith,
    /// A grey heap of cold ash, for the ashfall (grey, never ember red).
    Cinders,
    /// A pale birch, taller than a tile column.
    Birch,
}

impl DecorKind {
    pub const ALL: [DecorKind; 25] = [
        DecorKind::Grass,
        DecorKind::Fern,
        DecorKind::Rock,
        DecorKind::Mushrooms,
        DecorKind::Stump,
        DecorKind::Owl,
        DecorKind::Lantern,
        DecorKind::Signpost,
        DecorKind::Vines,
        DecorKind::Moss,
        DecorKind::Tent,
        DecorKind::Pillar,
        DecorKind::Crystals,
        DecorKind::Bones,
        DecorKind::Reeds,
        DecorKind::Flowers,
        DecorKind::Cairn,
        DecorKind::Fence,
        DecorKind::Snag,
        DecorKind::Drift,
        DecorKind::Cobweb,
        DecorKind::Thorns,
        DecorKind::Monolith,
        DecorKind::Cinders,
        DecorKind::Birch,
    ];

    /// Whether it hangs from the tile above instead of standing on the tile below.
    pub fn hangs(self) -> bool {
        matches!(self, DecorKind::Vines | DecorKind::Moss | DecorKind::Cobweb)
    }

    /// How many tiles it spills past its own on each side.
    pub fn reach(self) -> usize {
        usize::from(self == DecorKind::Tent)
    }
}

/// One prop as written in a level file.
#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(deny_unknown_fields)]
pub struct DecorDef {
    pub kind: DecorKind,
    /// The air tile it stands in (column, row from top); the tile below must be ground,
    /// or for a hanging kind, the tile above.
    pub at: (usize, usize),
}

/// A spawned prop. Its `Transform` is the middle of its feet, on top of the ground, or for
/// a hanging kind the middle of its top, under the ceiling.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decor(pub DecorKind);
