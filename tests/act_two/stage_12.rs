//! Stage 12, Aurora Steps.

use super::*;

#[test]
fn stage_12_full_clear() {
    let mut app = stage("stage_12.ron");
    // Up onto the first terrace, over its spike, under the fangs, to the lift.
    // Stop short of the shaft: a wolf leaning over it is in the lift's way.
    run(&mut app, &[6.8, 11.2], 24.4);
    check(&mut app, 12, 24.0, "at the lift");
    // Board the lift on its way down, when it is flush with the terrace.
    // The terrace top is 4 tiles up and the high tier's 8; the lift runs from 3 to 9.
    wait_for(&mut app, 600, "the lift at the bottom", |a| {
        platform_top(a, 26) < 3.4
    });
    run(&mut app, &[], 26.6);
    wait_for(&mut app, 600, "the lift at the top", |a| {
        platform_top(a, 26) > 8.6
    });
    run(&mut app, &[], 30.5);
    check(&mut app, 12, 29.0, "on the high tier");
    // Past the crate, the jump down, the fake flag and the small pit, into the fog.
    run(&mut app, &[40.3, 56.4], 61.4);
    check(&mut app, 12, 61.0, "before the fog");
    ride_out_fog(&mut app);
    check(&mut app, 12, 61.0, "the fog wore off");
    run(&mut app, &[67.6], 71.2);
    // The bale throws the wolf up: steer onto the wall.
    keys::key(&mut app, KeyCode::ArrowRight, true);
    wait_for(&mut app, 200, "the wall top", |a| {
        grounded(a) && tx(a) > 73.0
    });
    release(&mut app);
    brake(&mut app);
    // Down to the real flag, under the fangs, and onto the disguise's head.
    run(&mut app, &[], 80.0);
    check(&mut app, 12, 78.0, "at the real flag");
    run(&mut app, &[92.5], 97.0);
    tick(&mut app, 10);
    assert_eq!(
        caught_by(&app),
        Some(CatchMethod::Stomped),
        "stomped the disguise"
    );
    assert_eq!(deaths_on(&app, 12), 0);
}

#[test]
fn stage_12_plank_road_and_secret() {
    let mut app = stage("stage_12.ron");
    put(&mut app, (30, 8));
    // Off the end of the high tier onto the planks, over the fake flag and the fog.
    run(&mut app, &[39.6, 46.4, 54.4], 60.0);
    let road = standing_in(&app, (60, 6)).y;
    let y = common::wolf(&mut app).0.y;
    assert!((y - road).abs() < 1.0, "on the plank road, at y {y}");
    // A hop over the last gap carries the wolf through the room's left face.
    run(&mut app, &[62.2], 64.5);
    walk_into_scene(&mut app);
    assert_eq!(deaths_on(&app, 12), 0);
}

#[test]
fn stage_12_rope_crate_crushes_the_disguise() {
    let mut app = stage("stage_12.ron");
    put(&mut app, (93, 14));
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
