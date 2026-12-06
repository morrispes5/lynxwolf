//! Sheep behaviors as plain state machines (`docs/GAME_DESIGN.md` section 8).

use serde::Deserialize;

/// Which trick the stage's sheep plays. The `decoy` from the design doc is a trap
/// (`TrapKind::DecoySheep`) placed in front of the real sheep, so it is not listed here.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub enum SheepKind {
    /// Flees when the wolf comes close, stops at walls and ledges, waits, then wanders back.
    Runner {
        /// Distance in px at which the sheep starts to run.
        #[serde(default = "defaults::flee_radius")]
        flee_radius: f32,
        /// Running speed in px/s. Faster than the wolf, so it cannot be caught in the open.
        #[serde(default = "defaults::flee_speed")]
        flee_speed: f32,
        /// Speed when it wanders back toward the wolf, in px/s.
        #[serde(default = "defaults::return_speed")]
        return_speed: f32,
        /// Seconds it waits at a wall before turning around.
        #[serde(default = "defaults::turn_delay_s")]
        turn_delay_s: f32,
    },
    /// "Wolf in sheep's clothing": stands still, shows its teeth when the wolf comes
    /// close. Landing on its head clears the stage; any other touch is a bite.
    WolfDisguise {
        /// Gap in px between the two at which the disguise drops.
        #[serde(default = "defaults::reveal_px")]
        reveal_px: f32,
    },
}

mod defaults {
    pub fn flee_radius() -> f32 {
        64.0
    }
    pub fn flee_speed() -> f32 {
        110.0
    }
    pub fn return_speed() -> f32 {
        50.0
    }
    pub fn turn_delay_s() -> f32 {
        1.5
    }
    pub fn reveal_px() -> f32 {
        24.0
    }
}

/// What a runner sheep is doing right now.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum RunnerState {
    #[default]
    Grazing,
    /// Running in direction -1 or 1.
    Fleeing(f32),
    /// Stuck at a wall or ledge; seconds waited.
    Cornered(f32),
    /// Walking back toward the wolf.
    Returning,
}

/// What the sheep can sense this tick.
#[derive(Clone, Copy, Debug)]
pub struct RunnerSenses {
    /// Signed horizontal distance from the sheep to the wolf (wolf.x - sheep.x).
    pub dx_to_wolf: f32,
    /// Straight-line distance to the wolf.
    pub distance: f32,
    /// A wall or a drop is directly ahead in the given direction.
    pub blocked_left: bool,
    pub blocked_right: bool,
}

/// Advances a runner by one tick. Returns the new state and the horizontal speed to use.
/// Sheep that are not runners stay put.
pub fn step_runner(
    state: RunnerState,
    s: RunnerSenses,
    dt: f32,
    kind: &SheepKind,
) -> (RunnerState, f32) {
    let SheepKind::Runner {
        flee_radius,
        flee_speed,
        return_speed,
        turn_delay_s,
    } = *kind
    else {
        return (state, 0.0);
    };
    let away = if s.dx_to_wolf > 0.0 { -1.0 } else { 1.0 };
    let blocked = |dir: f32| {
        if dir < 0.0 {
            s.blocked_left
        } else {
            s.blocked_right
        }
    };
    let close = s.distance < flee_radius;

    match state {
        RunnerState::Grazing | RunnerState::Returning if close => {
            if blocked(away) {
                // Nowhere to run: this is how the wolf catches it.
                (RunnerState::Cornered(0.0), 0.0)
            } else {
                (RunnerState::Fleeing(away), away * flee_speed)
            }
        }
        RunnerState::Grazing => (state, 0.0),
        RunnerState::Fleeing(dir) if blocked(dir) => (RunnerState::Cornered(0.0), 0.0),
        RunnerState::Fleeing(dir) => (state, dir * flee_speed),
        RunnerState::Cornered(t) if t + dt >= turn_delay_s => (RunnerState::Returning, 0.0),
        RunnerState::Cornered(t) => (RunnerState::Cornered(t + dt), 0.0),
        RunnerState::Returning => {
            let toward = -away;
            if blocked(toward) {
                (RunnerState::Grazing, 0.0)
            } else {
                (state, toward * return_speed)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn runner() -> SheepKind {
        SheepKind::Runner {
            flee_radius: 64.0,
            flee_speed: 110.0,
            return_speed: 50.0,
            turn_delay_s: 1.5,
        }
    }

    fn senses(dx: f32, left: bool, right: bool) -> RunnerSenses {
        RunnerSenses {
            dx_to_wolf: dx,
            distance: dx.abs(),
            blocked_left: left,
            blocked_right: right,
        }
    }

    #[test]
    fn grazes_until_wolf_is_close() {
        let (s, vx) = step_runner(
            RunnerState::Grazing,
            senses(-100.0, false, false),
            DT,
            &runner(),
        );
        assert_eq!((s, vx), (RunnerState::Grazing, 0.0));
    }

    #[test]
    fn flees_away_from_wolf_faster_than_the_wolf() {
        // Wolf on the left: run right.
        let (s, vx) = step_runner(
            RunnerState::Grazing,
            senses(-40.0, false, false),
            DT,
            &runner(),
        );
        assert_eq!(s, RunnerState::Fleeing(1.0));
        assert!(vx > 90.0);
    }

    #[test]
    fn stops_at_wall_waits_then_returns() {
        let k = runner();
        let (mut s, _) = step_runner(
            RunnerState::Fleeing(1.0),
            senses(-200.0, false, true),
            DT,
            &k,
        );
        assert_eq!(s, RunnerState::Cornered(0.0));
        let mut ticks = 0;
        while s != RunnerState::Returning {
            let (next, vx) = step_runner(s, senses(-200.0, false, true), DT, &k);
            assert_eq!(vx, 0.0, "stands still while cornered");
            s = next;
            ticks += 1;
        }
        // Waits about 1.5 s (90 ticks at 60 Hz).
        assert!((89..=91).contains(&ticks), "waited {ticks} ticks");
        let (_, vx) = step_runner(s, senses(-200.0, false, true), DT, &k);
        assert!(vx < 0.0, "walks back toward the wolf on the left");
    }

    #[test]
    fn cornered_sheep_cannot_flee_into_the_wall() {
        let (s, vx) = step_runner(
            RunnerState::Returning,
            senses(-30.0, false, true),
            DT,
            &runner(),
        );
        assert_eq!((s, vx), (RunnerState::Cornered(0.0), 0.0));
    }
}
