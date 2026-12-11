//! Stage 16, Rising Mire.

use super::*;

#[test]
fn stage_16_full_clear() {
    let mut app = stage("stage_16.ron");
    // The first bog: wait for it to sink, then wade.
    run(&mut app, &[], 8.4);
    wait_bog_sunk(&mut app, 12);
    run(&mut app, &[], 17.4);
    check(&mut app, 16, 17.0, "through the first bog");
    // Over the pit into the slower bog, as soon as it sinks.
    wait_bog_sunk(&mut app, 24);
    run(&mut app, &[18.3], 28.5);
    check(&mut app, 16, 28.0, "through the second bog");
    // Up onto the plank road, then the ghost plank on its beat.
    run(&mut app, &[34.3], 38.4);
    check(&mut app, 16, 38.0, "on the first plank");
    wait_for(&mut app, 300, "the ghost plank gone", |a| {
        !ghost_solid(a, 43)
    });
    wait_for(&mut app, 300, "the ghost plank back", |a| {
        ghost_solid(a, 43)
    });
    run(&mut app, &[39.4, 44.4, 50.4], 55.5);
    check(&mut app, 16, 55.0, "off the plank road");
    // Two bogs that take turns around the stump.
    run(&mut app, &[], 58.4);
    wait_bog_sunk(&mut app, 62);
    run(&mut app, &[62.8], 65.8);
    check(&mut app, 16, 65.0, "on the stump");
    wait_bog_sunk(&mut app, 69);
    run(&mut app, &[], 73.0);
    check(&mut app, 16, 72.5, "through the last bog");
    // The spike, the soft turf over the pit, the step and the mound.
    run(&mut app, &[74.4, 79.8], 85.0);
    run(&mut app, &[85.0], 87.2);
    run(&mut app, &[87.4], 96.0);
    check(&mut app, 16, 95.0, "over the mound");
    chase(&mut app);
    assert!(cleared(&app), "caught the sheep");
    assert_eq!(deaths_on(&app, 16), 0);
}

#[test]
fn stage_16_mound_foot_hides_the_secret() {
    let mut app = stage("stage_16.ron");
    put(&mut app, (96, 14));
    keys::key(&mut app, KeyCode::ArrowLeft, true);
    wait_for(&mut app, 240, "the page's scene", |a| {
        phase(a) == PlayPhase::Cutscene
    });
    release(&mut app);
    assert_eq!(deaths_on(&app, 16), 0);
}

#[test]
fn stage_16_bell_lures_the_sheep_back() {
    let mut app = stage("stage_16.ron");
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

#[test]
fn stage_16_a_risen_bog_kills() {
    let mut app = stage("stage_16.ron");
    // Standing in the first bog through a whole beat is a death.
    put(&mut app, (12, 14));
    wait_for(&mut app, 400, "the bog to take the wolf", |a| {
        deaths_on(a, 16) > 0
    });
}
