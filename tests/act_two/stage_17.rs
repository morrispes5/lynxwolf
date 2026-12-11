//! Stage 17, Swing Hall.

use super::*;

#[test]
fn stage_17_full_clear() {
    let mut app = stage("stage_17.ron");
    // The first log: go as it swings back toward the wall behind you.
    run(&mut app, &[], 10.8);
    wait_log_phase(&mut app, 15, 0.55);
    run(&mut app, &[], 18.5);
    check(&mut app, 17, 18.0, "under the first log");
    // The pair a beat apart.
    wait_log_phase(&mut app, 24, 0.45);
    run(&mut app, &[], 33.5);
    check(&mut app, 17, 33.0, "under the pair");
    // The log over the pit.
    wait_log_phase(&mut app, 38, 0.15);
    run(&mut app, &[36.3], 45.0);
    check(&mut app, 17, 44.5, "over the pit");
    // The low hall: three fast logs in a wave.
    run(&mut app, &[], 47.0);
    wait_log_phase(&mut app, 52, 0.5);
    run(&mut app, &[], 67.5);
    check(&mut app, 17, 67.0, "through the low hall");
    // The gate shuts in front of a careful wolf and lifts for good.
    run(&mut app, &[], 68.0);
    tick(&mut app, 200);
    // Past the fake flag to the real one, then the log over the landing.
    run(&mut app, &[], 79.5);
    wait_log_phase(&mut app, 88, 0.55);
    run(&mut app, &[80.3], 93.0);
    check(&mut app, 17, 92.5, "past the landing log");
    // Under the low ceiling: over the sheepskin, onto the disguise's head.
    run(&mut app, &[97.9, 103.5], 112.0);
    tick(&mut app, 10);
    assert_eq!(
        caught_by(&app),
        Some(CatchMethod::Stomped),
        "stomped the disguise"
    );
    assert_eq!(deaths_on(&app, 17), 0);
}

#[test]
fn stage_17_wall_behind_the_spawn_hides_the_secret() {
    let mut app = stage("stage_17.ron");
    keys::key(&mut app, KeyCode::ArrowLeft, true);
    wait_for(&mut app, 240, "the page's scene", |a| {
        phase(a) == PlayPhase::Cutscene
    });
    release(&mut app);
    assert_eq!(deaths_on(&app, 17), 0);
}

#[test]
fn stage_17_rope_crate_crushes_the_disguise() {
    let mut app = stage("stage_17.ron");
    put(&mut app, (104, 14));
    keys::key(&mut app, KeyCode::ArrowRight, true);
    keys::key(&mut app, KeyCode::Space, true);
    tick(&mut app, 20);
    release(&mut app);
    tick(&mut app, 90);
    assert_eq!(
        caught_by(&app),
        Some(CatchMethod::Crushed),
        "the crate got it"
    );
}

#[test]
fn stage_17_walking_into_a_log_kills() {
    let mut app = stage("stage_17.ron");
    // Straight in, on the wrong beat: the log comes back at the wolf.
    run(&mut app, &[], 10.8);
    wait_log_phase(&mut app, 15, 0.05);
    run(&mut app, &[], 18.5);
    assert!(deaths_on(&app, 17) > 0, "the log should have hit the wolf");
}
