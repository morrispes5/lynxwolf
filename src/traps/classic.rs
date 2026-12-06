//! State machines of the first two traps (M2): fake ground and hidden spike.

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
}
