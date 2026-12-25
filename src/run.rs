//! `RunPlugin`: the current attempt at a stage (deaths and game time since it was entered or
//! restarted) and the player's best clear of each stage. The leaderboard posts these, so they
//! are kept apart from [`crate::death::DeathCounter`], which counts every death ever.
//!
//! Time is counted in fixed ticks, not wall time: pausing stops `FixedUpdate`, and two
//! machines at different frame rates time the same run the same way.

pub mod feats;

use std::collections::BTreeMap;

use bevy::prelude::*;
use lynxwolf_api::rules::ranks_above;
use serde::{Deserialize, Serialize};

use crate::config::FIXED_HZ;
use crate::death::{DeathCause, PlayerDied};
use crate::flow::PlayPhase;
use crate::level::{CurrentLevel, LevelLibrary};
use crate::physics::PhysicsSet;
use crate::sheep::StageCleared;

/// The attempt in progress. Reset when a stage loads, including a restart with `R`; a death
/// and respawn at a checkpoint keeps the same attempt.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StageRun {
    /// Level id being played.
    pub stage: u32,
    /// False for dev levels, which have no board.
    pub counted: bool,
    pub deaths: u32,
    /// Fixed ticks played, pauses excluded.
    pub ticks: u32,
    /// Includes faded coins so clearing an already looted stage still takes skill.
    pub touched_coin: bool,
    /// The sheep was caught: the clock and the death count stop.
    pub finished: bool,
    /// A coat with a skill was worn at some point of the attempt (M17). Such a run is never
    /// a best run, so the board only ranks the grey wolf.
    pub coat_worn: bool,
}

impl StageRun {
    /// Game time of the attempt in milliseconds.
    pub fn time_ms(&self) -> u32 {
        ticks_to_ms(self.ticks)
    }
}

/// One finished run of a stage, as posted to the board.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct BestRun {
    pub deaths: u32,
    pub time_ms: u32,
}

impl BestRun {
    /// True when this run ranks above `other` (fewer deaths, then faster).
    pub fn beats(&self, other: &BestRun) -> bool {
        ranks_above((self.deaths, self.time_ms), (other.deaths, other.time_ms))
    }
}

/// Saved with the progress: the best clear per stage and the last nickname used on the board.
#[derive(Resource, Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Records {
    /// Best clear per stage id.
    pub best_runs: BTreeMap<u32, BestRun>,
    /// Empty until the player first posts a score.
    pub nickname: String,
    /// Optional local display name. Never sent with scores.
    pub player_name: String,
    /// Local trophy progress. Never included in a leaderboard submission.
    pub feats: feats::Feats,
}

impl Records {
    /// Keeps `run` if it is the first or a better clear of `stage`. Returns true if kept.
    pub fn offer(&mut self, stage: u32, run: BestRun) -> bool {
        match self.best_runs.get(&stage) {
            Some(best) if !run.beats(best) => false,
            _ => {
                self.best_runs.insert(stage, run);
                true
            }
        }
    }
}

/// Milliseconds for `ticks` fixed steps at [`FIXED_HZ`], rounded down. Saturates instead of
/// wrapping (a run would need 828 days to get there).
pub fn ticks_to_ms(ticks: u32) -> u32 {
    let ms = u64::from(ticks) * 1000 / FIXED_HZ as u64;
    u32::try_from(ms).unwrap_or(u32::MAX)
}

/// `M:SS.CC`, the way runs are shown on the HUD and the board.
pub fn format_time(ms: u32) -> String {
    let centis = ms / 10;
    format!(
        "{}:{:02}.{:02}",
        centis / 6000,
        (centis / 100) % 60,
        centis % 100
    )
}

/// Registers the attempt tracker and the best-run records.
pub struct RunPlugin;

impl Plugin for RunPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<PlayerDied>()
            .add_message::<StageCleared>()
            .init_resource::<StageRun>()
            .init_resource::<Records>()
            // A catch ends gameplay immediately, even when several fixed ticks run
            // in one frame. The clear panel and level change run in Update.
            .configure_sets(
                FixedUpdate,
                (PhysicsSet::Control, PhysicsSet::Move, PhysicsSet::Interact)
                    .run_if(|run: Res<StageRun>| !run.finished),
            )
            // PostUpdate: after every Update system that changes or loads the level, and before
            // the next frame's fixed ticks, so no tick of the new attempt is lost.
            .add_systems(
                PostUpdate,
                start_run.run_if(resource_changed::<CurrentLevel>),
            )
            .add_systems(
                FixedUpdate,
                (
                    count_tick
                        .in_set(PhysicsSet::Control)
                        .run_if(in_state(PlayPhase::Running)),
                    (count_death, finish_run)
                        .chain()
                        .in_set(PhysicsSet::Resolve),
                ),
            );
    }
}

/// A (re)load of the current level starts a new attempt. Reads the library, not
/// `ActiveStage`, so it does not depend on when the level plugin spawns the level.
fn start_run(current: Res<CurrentLevel>, library: Res<LevelLibrary>, mut run: ResMut<StageRun>) {
    let Some(entry) = library.0.get(current.0) else {
        return;
    };
    *run = StageRun {
        stage: entry.level.data.id,
        counted: entry.file.starts_with("stage_"),
        ..default()
    };
}

fn count_tick(mut run: ResMut<StageRun>) {
    if !run.finished {
        run.ticks = run.ticks.saturating_add(1);
    }
}

fn count_death(
    mut died: MessageReader<PlayerDied>,
    mut run: ResMut<StageRun>,
    mut records: ResMut<Records>,
) {
    for death in died.read() {
        if !run.finished {
            run.deaths = run.deaths.saturating_add(1);
            if run.counted {
                records.feats.died(death.cause == DeathCause::Bitten);
            }
        }
    }
}

/// Stops the attempt at the catch and keeps it if it is the best clear of the stage.
fn finish_run(
    mut cleared: MessageReader<StageCleared>,
    mut run: ResMut<StageRun>,
    mut records: ResMut<Records>,
) {
    for clear in cleared.read() {
        if run.finished || clear.stage != run.stage {
            continue;
        }
        run.finished = true;
        if !clear.counted || !run.counted {
            continue;
        }
        records.feats.cleared(&run);
        if !run.coat_worn {
            let best = BestRun {
                deaths: run.deaths,
                time_ms: run.time_ms(),
            };
            if records.offer(clear.stage, best) {
                info!(
                    "best run of stage {}: {} deaths, {}",
                    clear.stage,
                    best.deaths,
                    format_time(best.time_ms)
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticks_become_milliseconds() {
        assert_eq!(ticks_to_ms(0), 0);
        assert_eq!(ticks_to_ms(60), 1000);
        assert_eq!(ticks_to_ms(90), 1500);
        assert_eq!(ticks_to_ms(1), 16);
    }

    #[test]
    fn times_read_as_minutes_seconds_hundredths() {
        assert_eq!(format_time(0), "0:00.00");
        assert_eq!(format_time(35_204), "0:35.20");
        assert_eq!(format_time(61_000), "1:01.00");
        assert_eq!(format_time(3_600_000), "60:00.00");
    }

    #[test]
    fn only_a_better_run_replaces_the_best() {
        let mut records = Records::default();
        let run = |deaths, time_ms| BestRun { deaths, time_ms };
        assert!(records.offer(1, run(3, 40_000)));
        assert!(!records.offer(1, run(4, 10_000)), "more deaths");
        assert!(!records.offer(1, run(3, 40_000)), "a tie keeps the old one");
        assert!(records.offer(1, run(3, 30_000)), "faster");
        assert!(records.offer(1, run(0, 99_000)), "fewer deaths");
        assert_eq!(records.best_runs[&1], run(0, 99_000));
    }
}
