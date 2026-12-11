//! Stage 18, Sunken Belfry.

use super::*;

#[test]
fn stage_18_full_clear() {
    let mut app = stage("stage_18.ron");
    // The bog under the log: go as the bog sinks and the log swings back toward you.
    run(&mut app, &[], 10.5);
    wait_for(&mut app, 600, "the bog's dry spell", |a| {
        trap_clock(a, 15) >= 6.6
    });
    run(&mut app, &[], 20.5);
    check(&mut app, 18, 20.0, "through the bog under the log");
    // The stepping stones, and the gap under the short log.
    run(&mut app, &[], 29.5);
    wait_bog_sunk(&mut app, 31);
    run(&mut app, &[30.2, 34.4], 38.6);
    check(&mut app, 18, 38.0, "on the second stone");
    // Waiting here is safe: the log never reaches the second stone.
    tick(&mut app, 200);
    check(&mut app, 18, 38.0, "waiting on the second stone");
    wait_log_phase(&mut app, 43, 0.3);
    run(&mut app, &[39.4, 44.4, 49.4], 54.6);
    check(&mut app, 18, 54.0, "over the stones");
    // Past the spring, then the headwind over the bog.
    run(&mut app, &[55.2], 68.5);
    check(&mut app, 18, 68.0, "past the spring");
    wait_for(&mut app, 900, "the bog's dry spell", |a| {
        trap_clock(a, 75) % 6.0 >= 4.0
    });
    run(&mut app, &[], 81.0);
    check(&mut app, 18, 80.5, "through the headwind bog");
    // The soft turf over the pit, the spike, the last log.
    run(&mut app, &[84.8, 90.4], 96.0);
    check(&mut app, 18, 95.5, "past the turf and the spike");
    wait_log_phase(&mut app, 100, 0.55);
    run(&mut app, &[], 104.5);
    check(&mut app, 18, 104.0, "under the last log");
    chase(&mut app);
    assert!(cleared(&app), "caught the sheep");
    assert_eq!(deaths_on(&app, 18), 0);
}

#[test]
fn stage_18_spring_leads_to_the_secret() {
    let mut app = stage("stage_18.ron");
    put(&mut app, (54, 14));
    // Hop onto the spring and ride it up onto the plank road, then walk into the room.
    run(&mut app, &[54.9], 56.5);
    wait_for(&mut app, 120, "up on the plank road", |a| {
        grounded(a) && common::wolf(a).0.y > 5.5 * 16.0
    });
    walk_into_scene(&mut app);
    assert_eq!(deaths_on(&app, 18), 0);
}

#[test]
fn stage_18_lever_cages_the_sheep_at_the_wall() {
    let mut app = stage("stage_18.ron");
    put(&mut app, (109, 14));
    tick(&mut app, 60);
    put(&mut app, (106, 14));
    keys::key(&mut app, KeyCode::ArrowRight, true);
    tick(&mut app, 20);
    release(&mut app);
    tick(&mut app, 90);
    assert_eq!(
        caught_by(&app),
        Some(CatchMethod::Caged),
        "caged at the wall"
    );
}
