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
        /// Seconds added to the clock, so neighbouring jets can take turns. A positive value
        /// runs the cycle *earlier*; to run `x` s late, use `period_s - x`.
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
        /// Seconds added to the clock (positive = earlier), as for `FlameJet`.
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
        /// Seconds added to the clock (positive = earlier), as for `FlameJet`.
        #[serde(default)]
        offset_s: f32,
    },
    /// "Fake Flag": looks like a checkpoint, lights up when touched, saves nothing.
    FakeCheckpoint {},
    /// "Iron Tooth Gate": slams down when the wolf comes close, crushes, then reopens.
    IronGate {
        /// Trigger reach on each side of the gate, in px. The default is far enough that a
        /// wolf running at full speed is stopped by the shut gate instead of crushed by it.
        #[serde(default = "defaults::gate_trigger_px")]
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
    /// "Swinging Log" (M15): a log on a rope that hangs from the ceiling over its `at` tile
    /// and swings on a clock. Any touch kills. The rope and the log are always in view;
    /// Clear also marks the two ends of the swing.
    Pendulum {
        /// From the top of its `at` tile down to the log's middle, in tiles.
        #[serde(default = "defaults::pendulum_length")]
        length: u32,
        /// Seconds for one swing there and back.
        #[serde(default = "defaults::pendulum_period_s")]
        period_s: f32,
        /// Widest angle from straight down, in degrees.
        #[serde(default = "defaults::pendulum_angle_deg")]
        angle_deg: f32,
        /// Seconds added to the clock (positive = earlier), as for `FlameJet`.
        #[serde(default)]
        offset_s: f32,
    },
    /// "Rising Bog" (M15): mud in a basin that rises on a clock and sinks again. The mud
    /// kills while it is up. Bubbles come first.
    MudTide {
        /// Highest level in tiles, going up from the bottom of its `at` row.
        #[serde(default = "defaults::two")]
        height: u32,
        #[serde(default = "defaults::tide_period_s")]
        period_s: f32,
        /// Seconds to rise (and again to sink).
        #[serde(default = "defaults::tide_rise_s")]
        rise_s: f32,
        /// Seconds it stays at the top.
        #[serde(default = "defaults::tide_high_s")]
        high_s: f32,
        /// Bubbles before it rises.
        #[serde(default = "defaults::warn_s")]
        telegraph_s: f32,
        /// Seconds added to the clock (positive = earlier), as for `FlameJet`.
        #[serde(default)]
        offset_s: f32,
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
            TrapKind::Pendulum { .. } => "pendulum",
            TrapKind::MudTide { .. } => "mud_tide",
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
            | TrapKind::IronGate { height, .. }
            | TrapKind::MudTide { height, .. } => (*height).max(1),
            _ => 1,
        }
    }

    /// Kinds that need solid ground right under their tiles.
    pub fn needs_ground_below(&self) -> bool {
        matches!(
            self,
            TrapKind::HiddenSpike { .. }
                | TrapKind::FlameJet { .. }
                | TrapKind::IronGate { .. }
                | TrapKind::MudTide { .. }
        )
    }

    /// Zones may cover ground (only their bottom row has to be open).
    pub fn is_zone(&self) -> bool {
        matches!(
            self,
            TrapKind::FogInverter { .. } | TrapKind::WindGust { .. } | TrapKind::MudTide { .. }
        )
    }

    /// Kinds that hang from the solid tile above their `at` tile.
    pub fn needs_ceiling_above(&self) -> bool {
        matches!(self, TrapKind::Pendulum { .. })
    }
}

mod defaults;

mod telegraph;
pub use telegraph::{ResetRule, TELEGRAPH_UPGRADE_DEATHS, Telegraph, effective_telegraph};
