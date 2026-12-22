//! What the reach search tries from every spot: walks, falls and jumps, with turns in the air.

use bevy::math::Vec2;

/// One thing to try: what the player presses.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    pub axis: f32,
    /// Starts at full speed.
    pub running: bool,
    pub jump: bool,
    pub hold: usize,
    /// At this tick, hold this direction instead.
    pub turn: Option<(usize, f32)>,
    /// Presses jump again in the air at this tick.
    pub again: Option<usize>,
    /// Soft blocks are gone.
    pub fallen: bool,
    pub windy: bool,
}

/// How one plan ended.
#[derive(Clone, Copy, Debug)]
pub struct End {
    pub at: Vec2,
    /// Above 0 when it landed on something that throws it up, at this speed.
    pub launch: f32,
    pub ticks: usize,
}

/// Every plan with these jump holds and moments to turn, in ticks. `air_jump`: also with a
/// second jump in the air. `windy`: also with the wind blowing.
pub fn plans(
    launched: bool,
    holds: &[usize],
    turns_at: &[usize],
    air_jump: bool,
    windy: bool,
) -> Vec<Plan> {
    let mut out = Vec::new();
    for axis in [-1.0, 0.0, 1.0f32] {
        for running in [false, true] {
            if running && axis == 0.0 {
                continue;
            }
            let base = Plan {
                axis,
                running,
                jump: false,
                hold: 0,
                turn: None,
                again: None,
                fallen: false,
                windy: false,
            };
            if !launched {
                out.extend([false, true].map(|fallen| Plan { fallen, ..base }));
            }
            let mut turns = vec![None];
            for &tick in turns_at {
                turns.extend(
                    [-1.0, 0.0, 1.0]
                        .into_iter()
                        .filter(|to| *to != axis)
                        .map(|to| Some((tick, to))),
                );
            }
            let holds: &[usize] = if launched { &[0] } else { holds };
            let mut agains = vec![None];
            if air_jump {
                agains.extend([10, 20, 30].map(Some));
            }
            for &hold in holds {
                for &turn in &turns {
                    for &again in &agains {
                        out.push(Plan {
                            jump: !launched,
                            hold,
                            turn,
                            again,
                            ..base
                        });
                    }
                }
            }
        }
    }
    if windy {
        let windy: Vec<Plan> = out.iter().map(|p| Plan { windy: true, ..*p }).collect();
        out.extend(windy);
    }
    out
}
