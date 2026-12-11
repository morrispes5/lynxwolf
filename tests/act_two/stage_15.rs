//! Stage 15, Eclipse (the Act II finale).

use super::*;

#[test]
fn stage_15_full_clear() {
    let mut app = stage("stage_15.ron");
    // The spike and the soft turf, back to back.
    run(&mut app, &[3.4, 8.2], 13.5);
    check(&mut app, 15, 13.0, "past the spike and the turf");
    // The headwind: go as soon as it drops.
    run(&mut app, &[], 19.6);
    wait_for(&mut app, 400, "the headwind", |a| {
        cycle_at(a, 22) == Cycle::On
    });
    wait_for(&mut app, 200, "the headwind dropping", |a| {
        cycle_at(a, 22) != Cycle::On
    });
    run(&mut app, &[24.4], 31.0);
    check(&mut app, 15, 30.0, "over the headwind pit");
    // The ghost stairs: up each step as it firms up.
    run(&mut app, &[], 40.3);
    wait_for(&mut app, 300, "first step gone", |a| !ghost_solid(a, 42));
    wait_for(&mut app, 300, "first step back", |a| ghost_solid(a, 42));
    run(&mut app, &[40.6], 42.6);
    wait_for(&mut app, 200, "second step", |a| ghost_solid(a, 45));
    run(&mut app, &[43.0], 45.6);
    wait_for(&mut app, 200, "third step", |a| ghost_solid(a, 48));
    run(&mut app, &[46.0], 48.6);
    run(&mut app, &[49.3], 52.5);
    check(&mut app, 15, 52.0, "up the ghost stairs");
    ride_out_fog(&mut app);
    check(&mut app, 15, 52.0, "the fog wore off");
    // A running jump off the tier's end clears the decoy below it.
    run(&mut app, &[61.6], 68.6);
    check(&mut app, 15, 68.0, "past the decoy");
    // The gate shuts in front of a careful wolf and lifts for good.
    tick(&mut app, 200);
    // Past the fake flag; the tailwind carries the wolf over the pit.
    run(&mut app, &[], 78.0);
    wait_for(&mut app, 400, "the gust's warning", |a| {
        cycle_at(a, 82) == Cycle::Warn
    });
    wait_for(&mut app, 100, "the gust", |a| cycle_at(a, 82) == Cycle::On);
    run(&mut app, &[80.4], 89.0);
    check(&mut app, 15, 88.0, "over the tailwind pit");
    // Under the low ceiling: over the sheepskin, past the fangs, onto the disguise's head.
    run(&mut app, &[101.9, 110.5], 116.0);
    tick(&mut app, 10);
    assert_eq!(
        caught_by(&app),
        Some(CatchMethod::Stomped),
        "stomped the disguise"
    );
    assert_eq!(deaths_on(&app, 15), 0);
}

#[test]
fn stage_15_tier_foot_hides_the_secret() {
    let mut app = stage("stage_15.ron");
    put(&mut app, (65, 14));
    // Turn back after the jump down and walk into the tier's foot.
    keys::key(&mut app, KeyCode::ArrowLeft, true);
    wait_for(&mut app, 240, "the page's scene", |a| {
        phase(a) == PlayPhase::Cutscene
    });
    release(&mut app);
    assert_eq!(deaths_on(&app, 15), 0);
}

#[test]
fn stage_15_rope_crate_crushes_the_disguise() {
    let mut app = stage("stage_15.ron");
    put(&mut app, (111, 14));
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
fn stage_15_headwind_stops_a_jump_over_its_pit() {
    let mut app = stage("stage_15.ron");
    // A jump from the edge while the gust blows gets nowhere near the far side.
    put(&mut app, (24, 14));
    wait_for(&mut app, 400, "the headwind's warning", |a| {
        cycle_at(a, 22) == Cycle::Warn
    });
    wait_for(&mut app, 100, "the headwind", |a| {
        cycle_at(a, 22) == Cycle::On
    });
    keys::key(&mut app, KeyCode::ArrowRight, true);
    keys::key(&mut app, KeyCode::Space, true);
    tick(&mut app, 20);
    release(&mut app);
    tick(&mut app, 60);
    let x = tx(&mut app);
    assert!(
        x < 28.0,
        "the gust should keep the wolf off the far side, wolf at {x}"
    );
}
