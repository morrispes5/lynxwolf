//! Stage 11, Storm Crossing.

use super::*;

#[test]
fn stage_11_full_clear() {
    let mut app = stage("stage_11.ron");
    // Over the spike, over the first pit, over the soft turf.
    run(&mut app, &[4.2, 10.5, 16.3], 20.2);
    check(&mut app, 11, 20.0, "past the soft turf");
    // The five-tile pit: go when the tailwind starts to blow.
    wait_for(&mut app, 400, "the gust's warning", |a| {
        cycle_at(a, 24) == Cycle::Warn
    });
    wait_for(&mut app, 100, "the gust", |a| cycle_at(a, 24) == Cycle::On);
    run(&mut app, &[22.4], 30.0);
    check(&mut app, 11, 28.0, "over the wind pit");
    // The jets take turns: go when the second one lights.
    wait_for(&mut app, 300, "jet 36 off", |a| {
        cycle_at(a, 36) != Cycle::On
    });
    wait_for(&mut app, 300, "jet 36 on", |a| cycle_at(a, 36) == Cycle::On);
    run(&mut app, &[], 38.5);
    check(&mut app, 11, 38.0, "past the jets");
    // The log: board it on its way back, near its start; it turns and carries you over.
    let mut last = platform_x(&mut app, 41);
    wait_for(&mut app, 900, "the log coming back", |a| {
        let x = platform_x(a, 41);
        let back = x < last && x < 42.5;
        last = x;
        back
    });
    run(&mut app, &[39.3], 41.5);
    wait_for(&mut app, 600, "the log at its far end", |a| {
        platform_x(a, 41) > 47.5
    });
    run(&mut app, &[49.0], 52.0);
    check(&mut app, 11, 51.0, "over the log pit");
    // Over the spring, to the ghost pit's edge.
    run(&mut app, &[52.2], 61.8);
    check(&mut app, 11, 60.0, "at the ghost pit");
    wait_for(&mut app, 300, "first blocks gone", |a| !ghost_solid(a, 64));
    wait_for(&mut app, 300, "first blocks back", |a| ghost_solid(a, 64));
    run(&mut app, &[62.3], 64.5);
    wait_for(&mut app, 200, "second blocks", |a| ghost_solid(a, 68));
    run(&mut app, &[65.4], 67.8);
    run(&mut app, &[69.3], 75.0);
    check(&mut app, 11, 73.0, "over the ghost pit");
    // The gate shuts in front of a careful wolf and lifts for good.
    run(&mut app, &[], 80.5);
    tick(&mut app, 200);
    // Over the decoy, then corner the sheep.
    run(&mut app, &[90.3], 95.0);
    check(&mut app, 11, 94.0, "past the gate and the decoy");
    chase(&mut app);
    assert!(cleared(&app), "the sheep was caught");
    assert_eq!(deaths_on(&app, 11), 0);
}

#[test]
fn stage_11_spring_road_and_secret() {
    let mut app = stage("stage_11.ron");
    // Drop onto the spring from just above it.
    let over = standing_in(&app, (53, 14)) + Vec2::new(0.0, 12.0);
    teleport_wolf(&mut app, over);
    wait_for(&mut app, 60, "the launch", |a| !grounded(a) && tx(a) < 54.0);
    tick(&mut app, 8);
    // The spring throws the wolf up; steer onto the plank road.
    keys::key(&mut app, KeyCode::ArrowRight, true);
    wait_for(&mut app, 200, "the plank road", |a| {
        grounded(a) && tx(a) > 54.5
    });
    release(&mut app);
    brake(&mut app);
    let road = standing_in(&app, (56, 10)).y;
    let y = common::wolf(&mut app).0.y;
    assert!((y - road).abs() < 1.0, "on the plank road, at y {y}");
    run(&mut app, &[59.2, 65.2], 70.0);
    // A hop up onto the last plank carries the wolf through the rock's left face.
    run(&mut app, &[70.6], 73.0);
    walk_into_scene(&mut app);
    assert_eq!(deaths_on(&app, 11), 0);
}

#[test]
fn stage_11_bell_lures_the_sheep_back() {
    let mut app = stage("stage_11.ron");
    // Scare it to the dead end first, then ring the bell and wait.
    put(&mut app, (101, 14));
    tick(&mut app, 120);
    put(&mut app, (98, 14));
    tick(&mut app, 400);
    assert_eq!(
        caught_by(&app),
        Some(CatchMethod::Lured),
        "caught at the bell"
    );
}
