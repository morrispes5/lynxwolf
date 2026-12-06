//! `DeathPlugin`: the shared death message. M3 adds the death counter and HUD here.

use bevy::prelude::*;

/// Why the wolf died. Traps use it to count their own kills for the telegraph upgrade.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeathCause {
    /// Fell out of the level. `last_ground` is the last solid the wolf stood on, so a trap
    /// that dropped the wolf (fake ground) can count the death as its own.
    Fell { last_ground: Option<Entity> },
    /// Killed by this trap entity.
    Trap(Entity),
}

/// Sent once per death. Systems in `PhysicsSet::Resolve` react to it: the wolf respawns at
/// its checkpoint, and traps and the sheep reset by their own rules.
#[derive(Message, Clone, Copy, Debug)]
pub struct PlayerDied {
    pub cause: DeathCause,
}

/// Registers the death message.
pub struct DeathPlugin;

impl Plugin for DeathPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<PlayerDied>();
    }
}
