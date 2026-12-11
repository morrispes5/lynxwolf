//! Stage 19, Pendulum Pines.

use super::*;

#[test]
fn stage_19_full_clear() {
    let mut app = stage("stage_19.ron");
    // The spike, then the jet and the log on one beat.
    run(&mut app, &[5.4], 13.5);
    check(&mut app, 19, 13.0, "past the spike");
    wait_beat(&mut app, 17, 2.6, 0.5);
    run(&mut app, &[], 36.5);
    check(&mut app, 19, 36.0, "past the jet and the log");
    // The ghost bridge under the log.
    wait_beat(&mut app, 40, 2.6, 2.3);
    run(&mut app, &[37.4, 42.6], 50.5);
    check(&mut app, 19, 50.0, "over the ghost bridge");
    // Ride the tailwind under the three logs.
    wait_beat(&mut app, 52, 3.0, 1.3);
    run(&mut app, &[], 73.0);
    check(&mut app, 19, 72.5, "through the logs on the wind");
    // Past the fake flag, up the step and onto the plateau.
    run(&mut app, &[80.5], 82.6);
    run(&mut app, &[82.9], 85.5);
    check(&mut app, 19, 85.0, "on the plateau");
    // Jump the decoy under the short log, drop off the end, jump the spike.
    wait_log_phase(&mut app, 91, 0.7);
    run(&mut app, &[86.8], 99.0);
    check(&mut app, 19, 98.5, "past the decoy");
    run(&mut app, &[100.4], 104.0);
    check(&mut app, 19, 103.5, "past the spike");
    chase(&mut app);
    assert!(cleared(&app), "caught the sheep");
    assert_eq!(deaths_on(&app, 19), 0);
}

#[test]
fn stage_19_plateau_foot_hides_the_secret() {
    let mut app = stage("stage_19.ron");
    put(&mut app, (99, 14));
    keys::key(&mut app, KeyCode::ArrowLeft, true);
    wait_for(&mut app, 240, "the page's scene", |a| {
        phase(a) == PlayPhase::Cutscene
    });
    release(&mut app);
    assert_eq!(deaths_on(&app, 19), 0);
}

#[test]
fn stage_19_bell_lures_the_sheep_back() {
    let mut app = stage("stage_19.ron");
    put(&mut app, (109, 14));
    tick(&mut app, 120);
    put(&mut app, (106, 14));
    tick(&mut app, 400);
    assert_eq!(
        caught_by(&app),
        Some(CatchMethod::Lured),
        "caught at the bell"
    );
}

#[test]
fn stage_19_the_decoy_stuns_the_wolf_under_the_log() {
    let mut app = stage("stage_19.ron");
    put(&mut app, (85, 11));
    // Walk into the decoy instead of jumping it: stunned, and the log comes round.
    run(&mut app, &[], 92.0);
    tick(&mut app, 180);
    assert!(deaths_on(&app, 19) > 0, "the log should get a stunned wolf");
}
