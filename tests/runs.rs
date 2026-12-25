//! Headless tests for the attempt tracker (M5): deaths and game time of the run that
//! catches the sheep, and the best-run records written to the save.

#[path = "common/keys.rs"]
mod keys;
#[path = "common/play.rs"]
mod play;
#[path = "common/setup.rs"]
mod setup;

use bevy::prelude::*;

use lynxwolf::flow::PlayPhase;
use lynxwolf::level::{LevelLibrary, tile_center};
use lynxwolf::physics::{Position, PreviousPosition, Velocity};
use lynxwolf::player::Player;
use lynxwolf::run::StageRun;
use lynxwolf::save::{SaveStore, decode};
use lynxwolf::sheep::{CatchMethod, StageCleared};
use play::{records, stage_one, tap};
use setup::tick;

fn run(app: &App) -> StageRun {
    *app.world().resource::<StageRun>()
}

/// Stage 1, as in the other tests: the spike at tile (36, 14).
fn die_on_spike(app: &mut App) {
    let library = app.world().resource::<LevelLibrary>();
    let level = &library.0[library
        .0
        .iter()
        .position(|e| e.file == "stage_01.ron")
        .unwrap()]
    .level;
    let (col, row) = level.from_top((36, 14));
    let spot = tile_center(col, row) - Vec2::new(0.0, 16.0 / 2.0 - 9.0);
    let mut q = app
        .world_mut()
        .query_filtered::<(&mut Position, &mut PreviousPosition, &mut Velocity), With<Player>>();
    let (mut pos, mut prev, mut vel) = q.single_mut(app.world_mut()).unwrap();
    pos.0 = spot;
    prev.0 = spot;
    vel.0 = Vec2::ZERO;
    tick(app, 15);
}

fn catch_sheep(app: &mut App, stage: u32) {
    app.world_mut().write_message(StageCleared {
        stage,
        counted: true,
        how: CatchMethod::Cornered,
    });
    tick(app, 1);
}

#[test]
fn a_clear_records_the_deaths_and_time_of_that_attempt() {
    let mut app = stage_one();
    die_on_spike(&mut app);
    tick(&mut app, 30);
    let before = run(&app);
    assert_eq!(before.stage, 1);
    assert_eq!(before.deaths, 1, "a respawn keeps the attempt");
    assert!(before.ticks > 30, "the clock runs: {}", before.ticks);

    catch_sheep(&mut app, 1);
    let done = run(&app);
    assert!(done.finished);
    tick(&mut app, 20);
    assert_eq!(run(&app).ticks, done.ticks, "the clock stops at the catch");

    let best = records(&app).best_runs[&1];
    assert_eq!(best.deaths, 1);
    assert_eq!(best.time_ms, done.time_ms());

    // Written to the save at once, like the death counter.
    let text = app.world().resource::<SaveStore>().read().unwrap().unwrap();
    assert_eq!(decode(&text).unwrap().records.best_runs[&1], best);
}

#[test]
fn restarting_starts_a_new_attempt() {
    let mut app = stage_one();
    die_on_spike(&mut app);
    assert_eq!(run(&app).deaths, 1);
    tap(&mut app, KeyCode::KeyR);
    let fresh = run(&app);
    assert_eq!(fresh.deaths, 0);
    assert!(fresh.ticks < 5, "clock restarted: {}", fresh.ticks);
}

/// Review finding (#9): the reset ran unordered with the level change, so it could land a
/// frame late and drop the new attempt's first fixed ticks. One fixed tick runs per frame
/// here, so the count must match the frames exactly.
#[test]
fn a_restart_counts_every_tick_of_the_new_attempt() {
    let mut app = stage_one();
    tick(&mut app, 30);
    keys::key(&mut app, KeyCode::KeyR, true);
    tick(&mut app, 1);
    assert_eq!(run(&app).ticks, 0, "reset before the next fixed tick");
    keys::key(&mut app, KeyCode::KeyR, false);
    tick(&mut app, 10);
    assert_eq!(run(&app).ticks, 10);
}

#[test]
fn pausing_stops_the_clock() {
    let mut app = stage_one();
    tap(&mut app, KeyCode::Escape);
    let phase = *app.world().resource::<State<PlayPhase>>().get();
    assert_eq!(phase, PlayPhase::Paused);
    let paused_at = run(&app).ticks;
    tick(&mut app, 60);
    assert_eq!(run(&app).ticks, paused_at);
}

#[test]
fn a_worse_clear_does_not_replace_the_best() {
    let mut app = stage_one();
    catch_sheep(&mut app, 1);
    let first = records(&app).best_runs[&1];

    tap(&mut app, KeyCode::KeyR);
    die_on_spike(&mut app);
    catch_sheep(&mut app, 1);
    assert_eq!(
        records(&app).best_runs[&1],
        first,
        "more deaths: not better"
    );
}

#[test]
fn dying_to_the_same_spike_counts_across_restarts_and_reloads() {
    let mut app = stage_one();
    for _ in 0..9 {
        die_on_spike(&mut app);
    }
    assert_eq!(records(&app).feats.most_deaths(), 9);
    let save = app.world().resource::<SaveStore>().read().unwrap();
    let mut again = setup::base_app(save);
    setup::load(&mut again, "stage_01.ron");
    tap(&mut again, KeyCode::KeyR);
    die_on_spike(&mut again);
    let feats = records(&again).feats;
    assert_eq!(feats.most_deaths(), 10);
    assert_eq!(feats.bites, 0);
}

#[test]
fn a_faded_coin_still_breaks_the_no_coin_attempt() {
    let mut app = stage_one();
    for _ in 0..2 {
        let mut q = app
            .world_mut()
            .query_filtered::<&mut Position, With<Player>>();
        q.single_mut(app.world_mut()).unwrap().0 = tile_center(10, 4);
        catch_sheep(&mut app, 1);
        assert!(run(&app).touched_coin);
        assert!(!records(&app).feats.avoided_coins);
        tap(&mut app, KeyCode::KeyR);
        assert!(!run(&app).touched_coin);
    }
    catch_sheep(&mut app, 1);
    assert!(records(&app).feats.avoided_coins);
}
