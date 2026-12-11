//! Stage 13, Deepwood Hollow.

use super::*;

#[test]
fn stage_13_full_clear() {
    let mut app = stage("stage_13.ron");
    // Over the spike and the pit, onto the bale.
    run(&mut app, &[4.2, 9.5, 15.6], 18.0);
    keys::key(&mut app, KeyCode::ArrowRight, true);
    wait_for(&mut app, 200, "the plateau", |a| {
        grounded(a) && tx(a) > 22.5
    });
    release(&mut app);
    brake(&mut app);
    check(&mut app, 13, 22.0, "on the plateau");
    // Over the spike, then stop in the fog and let it pass.
    run(&mut app, &[24.4], 27.6);
    ride_out_fog(&mut app);
    check(&mut app, 13, 27.0, "the fog wore off");
    // Over the soft turf and down to the flag.
    run(&mut app, &[32.8], 40.5);
    check(&mut app, 13, 40.0, "at the flag");
    // Up the step plank and onto the ledge, into the lever, and back off the ledge.
    run(&mut app, &[41.2], 42.6);
    run(&mut app, &[42.8], 46.0);
    run(&mut app, &[], 48.0);
    run_left(&mut app, &[], 43.0);
    // Under the ledge and the fangs, through the open door.
    run(&mut app, &[], 66.0);
    check(&mut app, 13, 65.0, "through the door");
    // Past the fake flag. The log: board it on its way back; it carries you over.
    run(&mut app, &[], 74.5);
    let mut last = platform_x(&mut app, 77);
    wait_for(&mut app, 900, "the log coming back", |a| {
        let x = platform_x(a, 77);
        let back = x < last && x < 78.5;
        last = x;
        back
    });
    run(&mut app, &[75.3], 77.5);
    wait_for(&mut app, 600, "the log at its far end", |a| {
        platform_x(a, 77) > 83.5
    });
    run(&mut app, &[85.0], 88.0);
    check(&mut app, 13, 87.0, "over the log pit");
    // The gate shuts in front of a careful wolf and lifts for good; then the spike.
    run(&mut app, &[], 87.6);
    tick(&mut app, 200);
    run(&mut app, &[93.4], 97.0);
    check(&mut app, 13, 96.0, "past the gate and the spike");
    chase(&mut app);
    assert!(cleared(&app), "the sheep was caught");
    assert_eq!(deaths_on(&app, 13), 0);
}

#[test]
fn stage_13_ledge_end_hides_the_secret() {
    let mut app = stage("stage_13.ron");
    put(&mut app, (52, 10));
    walk_into_scene(&mut app);
    assert_eq!(deaths_on(&app, 13), 0);
}

#[test]
fn stage_13_lever_cages_the_sheep_at_the_wall() {
    let mut app = stage("stage_13.ron");
    // Scare it to the far wall, then pull the lever: the cage drops on it.
    put(&mut app, (101, 14));
    tick(&mut app, 60);
    put(&mut app, (99, 14));
    tick(&mut app, 90);
    assert_eq!(
        caught_by(&app),
        Some(CatchMethod::Caged),
        "caged at the wall"
    );
}
