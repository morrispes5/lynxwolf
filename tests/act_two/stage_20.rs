//! Stage 20, First Light (the Act II finale).

use super::*;

#[test]
fn stage_20_full_clear() {
    let mut app = stage("stage_20.ron");
    // The spike, then the bog under the log.
    run(&mut app, &[4.4], 10.5);
    check(&mut app, 20, 10.0, "past the spike");
    wait_for(&mut app, 600, "the bog's dry spell", |a| {
        trap_clock(a, 15) >= 6.6
    });
    run(&mut app, &[], 23.5);
    check(&mut app, 20, 23.0, "through the bog under the log");
    // The jet and the log on one beat.
    wait_beat(&mut app, 27, 2.6, 0.5);
    run(&mut app, &[], 41.5);
    check(&mut app, 20, 41.0, "past the jet and the log");
    // The stones and the log over the third.
    wait_bog_sunk(&mut app, 43);
    run(&mut app, &[42.2, 46.4], 50.6);
    check(&mut app, 20, 50.0, "on the second stone");
    wait_log_phase(&mut app, 55, 0.3);
    run(&mut app, &[51.4, 56.4, 61.4], 68.5);
    check(&mut app, 20, 68.0, "over the stones");
    // The tailwind under three logs.
    wait_beat(&mut app, 70, 3.0, 1.3);
    run(&mut app, &[], 92.0);
    check(&mut app, 20, 91.5, "through the logs on the wind");
    // Up the step onto the plateau, over the decoy under the short log.
    run(&mut app, &[92.5], 94.6);
    run(&mut app, &[94.9], 97.5);
    check(&mut app, 20, 97.0, "on the plateau");
    wait_log_phase(&mut app, 103, 0.7);
    run(&mut app, &[98.8], 111.0);
    check(&mut app, 20, 110.5, "past the decoy");
    // Under the low ceiling: past the fangs, over the sheepskin, onto the disguise's head.
    run(&mut app, &[115.9, 124.5], 131.0);
    tick(&mut app, 10);
    assert_eq!(
        caught_by(&app),
        Some(CatchMethod::Stomped),
        "stomped the disguise"
    );
    assert_eq!(deaths_on(&app, 20), 0);
}

#[test]
fn stage_20_plateau_foot_hides_the_secret() {
    let mut app = stage("stage_20.ron");
    put(&mut app, (111, 14));
    keys::key(&mut app, KeyCode::ArrowLeft, true);
    wait_for(&mut app, 240, "the page's scene", |a| {
        phase(a) == PlayPhase::Cutscene
    });
    release(&mut app);
    assert_eq!(deaths_on(&app, 20), 0);
}

#[test]
fn stage_20_rope_crate_crushes_the_disguise() {
    let mut app = stage("stage_20.ron");
    put(&mut app, (125, 14));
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
