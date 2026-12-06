//! Trap kinds as they appear in level files, with their tuning parameters.
//!
//! Names and default numbers follow the trap catalog in `docs/GAME_DESIGN.md` section 7.
//! Adding a trap = a `TrapKind` variant here + its pure step logic (`classic.rs`,
//! `timeline.rs`) + one behavior system.

pub use super::classic::{FakeGroundPhase, SpikePhase, step_fake_ground, step_spike};

use serde::Deserialize;

/// What a trap does, with its tuning parameters. Fields left out of a level file use the
/// catalog defaults. Sizes are in tiles, times in seconds, speeds in px/s.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub enum TrapKind {
    /// "Crumbling Turf": solid until the wolf stands on it, then holds briefly and falls.
    FakeGround {
        /// Seconds the turf holds after the wolf first stands on it.
        #[serde(default = "defaults::hold_s")]
        hold_s: f32,
        /// Seconds after falling until it comes back. 0 = stays gone until the stage resets.
        #[serde(default = "defaults::respawn_s")]
        respawn_s: f32,
    },
    /// "Sneaky Tuft": a spike that pops out of the floor when the wolf comes close.
    HiddenSpike {
        /// Horizontal reach of the trigger zone beyond each side of the spike, in px.
        #[serde(default = "defaults::trigger_px")]
        trigger_px: f32,
        /// Seconds from trigger until the spike is fully up.
        #[serde(default = "defaults::pop_time_s")]
        pop_time_s: f32,
    },
    /// "Crate of Doom": hangs in the air, drops when the wolf passes under it, and stays
    /// where it lands as a block to stand on.
    FallingCrate {
        /// Extra trigger reach beyond each side of the crate, in px.
        #[serde(default = "defaults::crate_trigger_px")]
        trigger_px: f32,
        #[serde(default = "defaults::drop_delay_s")]
        drop_delay_s: f32,
    },
    /// "Overconfident Log": a platform moving back and forth that turns around when the
    /// wolf steps on it.
    TrollPlatform {
        /// How far it travels from its start, in tiles. Negative moves left (or down).
        #[serde(default = "defaults::path_tiles")]
        path_tiles: i32,
        #[serde(default = "defaults::platform_speed")]
        speed: f32,
        #[serde(default = "defaults::yes")]
        reverse_on_step: bool,
        /// Moves up and down instead of left and right.
        #[serde(default)]
        vertical: bool,
    },
    /// "Lantern Jet": a flame column from the floor on a timer.
    FlameJet {
        #[serde(default = "defaults::jet_period_s")]
        period_s: f32,
        #[serde(default = "defaults::jet_on_s")]
        on_s: f32,
        /// Heat shimmer before it fires.
        #[serde(default = "defaults::warn_s")]
        telegraph_s: f32,
        /// Flame height in tiles.
        #[serde(default = "defaults::two")]
        height: u32,
        /// Shifts the cycle, so neighbouring jets can take turns.
        #[serde(default)]
        offset_s: f32,
    },
    /// "Fog Patch": entering it swaps left and right for a while.
    FogInverter {
        /// Zone height in tiles, going up from `at`.
        #[serde(default = "defaults::four")]
        height: u32,
        #[serde(default = "defaults::fog_s")]
        duration_s: f32,
    },
    /// "Fangs Above": a drip falls first, then the fangs.
    CeilingFangs {
        #[serde(default = "defaults::crate_trigger_px")]
        trigger_px: f32,
        /// Seconds between the drip and the fangs.
        #[serde(default = "defaults::drip_s")]
        drip_s: f32,
        #[serde(default = "defaults::fang_speed")]
        drop_speed: f32,
    },
    /// "Hay Bale Bouncer": landing on it launches the wolf.
    BounceBale {
        /// Launch speed as a multiple of the normal jump.
        #[serde(default = "defaults::boost")]
        boost: f32,
    },
    /// "Ghost Blocks": blocks that come and go on a cycle, flickering before they vanish.
    GhostBlocks {
        #[serde(default = "defaults::ghost_period_s")]
        period_s: f32,
        /// Seconds per cycle the blocks are solid.
        #[serde(default = "defaults::ghost_solid_s")]
        solid_s: f32,
        #[serde(default = "defaults::warn_s")]
        flicker_s: f32,
        #[serde(default)]
        offset_s: f32,
    },
    /// "Gust Fan": pushes the wolf sideways on a timer.
    WindGust {
        #[serde(default = "defaults::wind_period_s")]
        period_s: f32,
        #[serde(default = "defaults::wind_on_s")]
        on_s: f32,
        /// Leaves blow before the gust.
        #[serde(default = "defaults::warn_s")]
        telegraph_s: f32,
        /// Push in px/s; negative blows left.
        #[serde(default = "defaults::wind_force")]
        force: f32,
        /// Zone height in tiles, going up from `at`.
        #[serde(default = "defaults::four")]
        height: u32,
        #[serde(default)]
        offset_s: f32,
    },
    /// "Fake Flag": looks like a checkpoint, lights up when touched, saves nothing.
    FakeCheckpoint {},
    /// "Iron Tooth Gate": slams down when the wolf comes close, crushes, then reopens.
    IronGate {
        /// Trigger reach on each side of the gate, in px.
        #[serde(default = "defaults::trigger_px")]
        trigger_px: f32,
        #[serde(default = "defaults::slam_delay_s")]
        slam_delay_s: f32,
        /// Seconds the gate stays shut before it lifts for good.
        #[serde(default = "defaults::reopen_s")]
        reopen_s: f32,
        /// Gate height in tiles, going up from `at` (which is on the floor).
        #[serde(default = "defaults::three")]
        height: u32,
    },
    /// A plush doll that looks like the sheep. Touching it stuns the wolf.
    DecoySheep {
        /// Seconds the wolf cannot move (`GAME_DESIGN.md` 8.1: "loses 2 s").
        #[serde(default = "defaults::stun_s")]
        stun_s: f32,
    },
    /// Looks like a sheep, turns into a wolf up close. Side touch kills; a stomp from above
    /// knocks it out.
    WolfInSheepSkin {
        #[serde(default = "defaults::reveal_px")]
        reveal_px: f32,
    },
}

impl TrapKind {
    /// Id used in docs and error messages.
    pub fn id(&self) -> &'static str {
        match self {
            TrapKind::FakeGround { .. } => "fake_ground",
            TrapKind::HiddenSpike { .. } => "hidden_spike",
            TrapKind::FallingCrate { .. } => "falling_crate",
            TrapKind::TrollPlatform { .. } => "troll_platform",
            TrapKind::FlameJet { .. } => "flame_jet",
            TrapKind::FogInverter { .. } => "fog_inverter",
            TrapKind::CeilingFangs { .. } => "ceiling_fangs",
            TrapKind::BounceBale { .. } => "bounce_bale",
            TrapKind::GhostBlocks { .. } => "ghost_blocks",
            TrapKind::WindGust { .. } => "wind_gust",
            TrapKind::FakeCheckpoint {} => "fake_checkpoint",
            TrapKind::IronGate { .. } => "iron_gate",
            TrapKind::DecoySheep { .. } => "decoy_sheep",
            TrapKind::WolfInSheepSkin { .. } => "wolf_in_sheep_skin",
        }
    }

    /// Whether this kind may ship with no telegraph at all (`docs/GAME_DESIGN.md` 7.3:
    /// only `troll_platform`, which shows a crack after its first kill).
    pub fn allows_no_telegraph(&self) -> bool {
        matches!(self, TrapKind::TrollPlatform { .. })
    }

    /// Height of the trap's area in tiles, going up from its `at` row.
    pub fn height_tiles(&self) -> u32 {
        match self {
            TrapKind::FlameJet { height, .. }
            | TrapKind::FogInverter { height, .. }
            | TrapKind::WindGust { height, .. }
            | TrapKind::IronGate { height, .. } => (*height).max(1),
            _ => 1,
        }
    }

    /// Kinds that need solid ground right under their tiles.
    pub fn needs_ground_below(&self) -> bool {
        matches!(
            self,
            TrapKind::HiddenSpike { .. } | TrapKind::FlameJet { .. } | TrapKind::IronGate { .. }
        )
    }

    /// Zones may cover ground (only their bottom row has to be open).
    pub fn is_zone(&self) -> bool {
        matches!(
            self,
            TrapKind::FogInverter { .. } | TrapKind::WindGust { .. }
        )
    }
}

mod defaults {
    pub fn hold_s() -> f32 {
        0.4
    }
    pub fn respawn_s() -> f32 {
        3.0
    }
    pub fn trigger_px() -> f32 {
        24.0
    }
    pub fn pop_time_s() -> f32 {
        0.1
    }
    pub fn crate_trigger_px() -> f32 {
        8.0
    }
    pub fn drop_delay_s() -> f32 {
        0.2
    }
    pub fn path_tiles() -> i32 {
        4
    }
    pub fn platform_speed() -> f32 {
        40.0
    }
    pub fn yes() -> bool {
        true
    }
    pub fn jet_period_s() -> f32 {
        2.4
    }
    pub fn jet_on_s() -> f32 {
        0.8
    }
    pub fn warn_s() -> f32 {
        0.6
    }
    pub fn two() -> u32 {
        2
    }
    pub fn three() -> u32 {
        3
    }
    pub fn four() -> u32 {
        4
    }
    pub fn fog_s() -> f32 {
        2.5
    }
    pub fn drip_s() -> f32 {
        0.6
    }
    pub fn fang_speed() -> f32 {
        260.0
    }
    pub fn boost() -> f32 {
        1.4
    }
    pub fn ghost_period_s() -> f32 {
        3.0
    }
    pub fn ghost_solid_s() -> f32 {
        1.8
    }
    pub fn wind_period_s() -> f32 {
        3.0
    }
    pub fn wind_on_s() -> f32 {
        1.2
    }
    pub fn wind_force() -> f32 {
        70.0
    }
    pub fn slam_delay_s() -> f32 {
        0.3
    }
    pub fn reopen_s() -> f32 {
        2.0
    }
    pub fn stun_s() -> f32 {
        2.0
    }
    pub fn reveal_px() -> f32 {
        24.0
    }
}

/// How visible the warning for a trap is.
#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Telegraph {
    /// Fully hidden.
    None,
    /// Only visible if you look for it.
    #[default]
    Subtle,
    /// Obvious, at least after one death.
    Clear,
}

impl Telegraph {
    /// One step more visible. Used after the wolf dies to the same trap twice.
    pub fn upgraded(self) -> Telegraph {
        match self {
            Telegraph::None => Telegraph::Subtle,
            Telegraph::Subtle | Telegraph::Clear => Telegraph::Clear,
        }
    }
}

/// Deaths on the same trap after which its telegraph gets stronger (`GAME_DESIGN.md` 7.3).
pub const TELEGRAPH_UPGRADE_DEATHS: u32 = 2;

/// The telegraph to show, given how often this trap has killed the wolf.
pub fn effective_telegraph(base: Telegraph, deaths_caused: u32) -> Telegraph {
    if deaths_caused >= TELEGRAPH_UPGRADE_DEATHS {
        base.upgraded()
    } else {
        base
    }
}

/// What happens to a trap when the wolf dies.
#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ResetRule {
    /// Back to its starting state, so the trick can be learned and tried again.
    #[default]
    OnDeath,
    /// Stays as it is (for example, a bridge that stays broken).
    Never,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn telegraph_upgrades_after_two_deaths() {
        assert_eq!(effective_telegraph(Telegraph::Subtle, 1), Telegraph::Subtle);
        assert_eq!(effective_telegraph(Telegraph::Subtle, 2), Telegraph::Clear);
        assert_eq!(effective_telegraph(Telegraph::None, 5), Telegraph::Subtle);
        assert_eq!(effective_telegraph(Telegraph::Clear, 9), Telegraph::Clear);
    }
}
