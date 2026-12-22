//! Helpful objects as level data (`objects` in a level file, ROADMAP 6.1). Objects help the
//! player and may use amber accents; traps stay the things that hurt or lie, and the two
//! lists stay separate.

use serde::Deserialize;

/// Which object, and its settings.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub enum ObjectKind {
    /// Launches the wolf up when it lands on it, always the same height. An honest bale.
    Spring,
    /// Flips when the wolf runs into it, and switches every door and cage with its `id`.
    Lever {
        id: u8,
        /// Flips on once and stays on; otherwise each touch toggles it.
        #[serde(default)]
        once: bool,
    },
    /// A wall `height` tiles tall (upward from its tile) that is open while a lever with
    /// its `id` is on.
    Door {
        id: u8,
        #[serde(default = "two")]
        height: u8,
    },
    /// Hangs under a ceiling and drops to the floor when a lever with its `id` is pulled.
    /// A Runner sheep under it when it lands is caught.
    Cage { id: u8 },
    /// Rings when touched; a Runner sheep within [`super::BELL_REACH_TILES`] walks to it
    /// for [`super::BELL_LURE_S`] seconds.
    Bell,
    /// A crate hanging `length` tiles under a ceiling. The wolf bites the rope (runs into
    /// it) and the crate falls; once down it is a box to stand on.
    Rope {
        #[serde(default = "two")]
        length: u8,
    },
    /// A tunnel the sheep dug (M20). Burrows come in pairs with the same `id`: the wolf
    /// goes in one and comes out of the other. The way out only works again once the wolf
    /// has stepped off it.
    Burrow { id: u8 },
}

fn two() -> u8 {
    2
}

impl ObjectKind {
    /// Short name for messages.
    pub fn id(&self) -> &'static str {
        match self {
            ObjectKind::Spring => "spring",
            ObjectKind::Lever { .. } => "lever",
            ObjectKind::Door { .. } => "door",
            ObjectKind::Cage { .. } => "cage",
            ObjectKind::Bell => "bell",
            ObjectKind::Rope { .. } => "rope",
            ObjectKind::Burrow { .. } => "burrow",
        }
    }

    /// Whether it hangs from the solid tile above instead of standing on the tile below.
    pub fn hangs(&self) -> bool {
        matches!(self, ObjectKind::Cage { .. } | ObjectKind::Rope { .. })
    }

    /// The lever id it belongs to: its own for a lever, the one it answers to for a door
    /// or cage.
    pub fn link(&self) -> Option<(u8, bool)> {
        match *self {
            ObjectKind::Lever { id, .. } => Some((id, true)),
            ObjectKind::Door { id, .. } | ObjectKind::Cage { id } => Some((id, false)),
            _ => None,
        }
    }
}

/// One object as written in a level file.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ObjectDef {
    pub kind: ObjectKind,
    /// The air tile it stands in (column, row from top). A door's bottom tile; a cage's or
    /// a rope's top tile, right under the ceiling.
    pub at: (usize, usize),
}
