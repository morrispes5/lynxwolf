//! Trap kinds as they appear in level files, and the pure state machines behind them.
//!
//! Names and default numbers follow the trap catalog in `docs/GAME_DESIGN.md` section 7.
//! Adding a trap = a `TrapKind` variant + its step function here + one behavior system.

use serde::Deserialize;

/// What a trap does, with its tuning parameters. Fields left out of a level file use the
/// catalog defaults.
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
}

impl TrapKind {
    /// Id used in docs and error messages.
    pub fn id(&self) -> &'static str {
        match self {
            TrapKind::FakeGround { .. } => "fake_ground",
            TrapKind::HiddenSpike { .. } => "hidden_spike",
        }
    }

    /// Whether this kind may ship with no telegraph at all (`docs/GAME_DESIGN.md` 7.3:
    /// only `troll_platform` may, and it is not implemented yet).
    pub fn allows_no_telegraph(&self) -> bool {
        false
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

/// Runtime phase of a fake ground tile.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum FakeGroundPhase {
    #[default]
    Intact,
    /// Wolf has stood on it; seconds held so far.
    Holding(f32),
    /// Fallen; seconds since it fell.
    Fallen(f32),
}

impl FakeGroundPhase {
    /// True while the wolf can stand on it.
    pub fn is_solid(&self) -> bool {
        !matches!(self, FakeGroundPhase::Fallen(_))
    }
}

/// Advances a fake ground tile by one tick.
pub fn step_fake_ground(
    phase: FakeGroundPhase,
    stood_on: bool,
    dt: f32,
    hold_s: f32,
    respawn_s: f32,
) -> FakeGroundPhase {
    match phase {
        FakeGroundPhase::Intact if stood_on => FakeGroundPhase::Holding(0.0),
        FakeGroundPhase::Intact => phase,
        // Once triggered it falls even if the wolf jumps off: that is the trick.
        FakeGroundPhase::Holding(t) if t + dt >= hold_s => FakeGroundPhase::Fallen(0.0),
        FakeGroundPhase::Holding(t) => FakeGroundPhase::Holding(t + dt),
        FakeGroundPhase::Fallen(t) if respawn_s > 0.0 && t + dt >= respawn_s => {
            FakeGroundPhase::Intact
        }
        FakeGroundPhase::Fallen(t) => FakeGroundPhase::Fallen(t + dt),
    }
}

/// Runtime phase of a hidden spike.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum SpikePhase {
    #[default]
    Hidden,
    /// Popping up; 0.0 to 1.0.
    Rising(f32),
    Up,
}

impl SpikePhase {
    /// How far out the spike is, 0.0 to 1.0.
    pub fn extension(&self) -> f32 {
        match self {
            SpikePhase::Hidden => 0.0,
            SpikePhase::Rising(p) => *p,
            SpikePhase::Up => 1.0,
        }
    }

    /// The spike only kills once it is at least half out, so a spike that pops
    /// right under the wolf's feet on the same frame is survivable.
    pub fn is_lethal(&self) -> bool {
        self.extension() >= 0.5
    }
}

/// Advances a hidden spike by one tick.
pub fn step_spike(phase: SpikePhase, wolf_in_zone: bool, dt: f32, pop_time_s: f32) -> SpikePhase {
    match phase {
        SpikePhase::Hidden if wolf_in_zone => SpikePhase::Rising(0.0),
        SpikePhase::Hidden => phase,
        SpikePhase::Rising(p) => {
            let p = if pop_time_s <= 0.0 {
                1.0
            } else {
                p + dt / pop_time_s
            };
            if p >= 1.0 {
                SpikePhase::Up
            } else {
                SpikePhase::Rising(p)
            }
        }
        SpikePhase::Up => phase,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    #[test]
    fn fake_ground_holds_then_falls_then_returns() {
        let mut p = FakeGroundPhase::Intact;
        p = step_fake_ground(p, false, DT, 0.4, 3.0);
        assert_eq!(p, FakeGroundPhase::Intact);
        p = step_fake_ground(p, true, DT, 0.4, 3.0);
        assert!(matches!(p, FakeGroundPhase::Holding(_)));
        // Jumping off does not save it.
        let mut ticks = 0;
        while p.is_solid() {
            p = step_fake_ground(p, false, DT, 0.4, 3.0);
            ticks += 1;
        }
        assert!((23..=25).contains(&ticks), "fell after {ticks} ticks");
        let mut ticks = 0;
        while !p.is_solid() {
            p = step_fake_ground(p, false, DT, 0.4, 3.0);
            ticks += 1;
        }
        // Back after about 3 s (180 ticks at 60 Hz).
        assert!(
            (179..=181).contains(&ticks),
            "came back after {ticks} ticks"
        );
        assert_eq!(p, FakeGroundPhase::Intact);
    }

    #[test]
    fn fake_ground_with_zero_respawn_stays_gone() {
        let mut p = FakeGroundPhase::Fallen(0.0);
        for _ in 0..1000 {
            p = step_fake_ground(p, false, DT, 0.4, 0.0);
        }
        assert!(!p.is_solid());
    }

    #[test]
    fn spike_pops_fast_and_is_lethal_from_halfway() {
        let mut p = step_spike(SpikePhase::Hidden, true, DT, 0.1);
        assert!(!p.is_lethal(), "must not kill on the trigger frame");
        let mut ticks = 0;
        while p != SpikePhase::Up {
            p = step_spike(p, false, DT, 0.1);
            ticks += 1;
        }
        assert!(ticks <= 7, "took {ticks} ticks");
        assert!(p.is_lethal());
        assert!(!step_spike(SpikePhase::Hidden, false, DT, 0.1).is_lethal());
    }

    #[test]
    fn telegraph_upgrades_after_two_deaths() {
        assert_eq!(effective_telegraph(Telegraph::Subtle, 1), Telegraph::Subtle);
        assert_eq!(effective_telegraph(Telegraph::Subtle, 2), Telegraph::Clear);
        assert_eq!(effective_telegraph(Telegraph::None, 5), Telegraph::Subtle);
        assert_eq!(effective_telegraph(Telegraph::Clear, 9), Telegraph::Clear);
    }
}
