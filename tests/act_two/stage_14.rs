//! Stage 14, Cinder Run.

use super::*;

/// Waits for the jet at `col` to finish a burn.
fn after_burn(app: &mut App, col: usize) {
    wait_for(app, 300, "the jet burning", |a| {
        cycle_at(a, col) == Cycle::On
    });
    wait_for(app, 300, "the jet dying", |a| cycle_at(a, col) != Cycle::On);
}

#[test]
fn stage_14_full_clear() {
    let mut app = stage("stage_14.ron");
    run(&mut app, &[], 9.4);
    // Run just behind the wave of jets, then over the spike and the pit.
    after_burn(&mut app, 11);
    run(&mut app, &[16.2, 20.6], 25.0);
    check(&mut app, 14, 24.0, "past the jets and the pit");
    // Past the fake flag to the ghost pit; hop on each row of blocks as it firms up.
    run(&mut app, &[], 34.8);
    wait_for(&mut app, 300, "first blocks gone", |a| !ghost_solid(a, 37));
    wait_for(&mut app, 300, "first blocks back", |a| ghost_solid(a, 37));
    run(&mut app, &[35.3], 37.5);
    wait_for(&mut app, 200, "second blocks", |a| ghost_solid(a, 41));
    run(&mut app, &[38.4], 40.8);
    wait_for(&mut app, 200, "third blocks", |a| ghost_solid(a, 45));
    run(&mut app, &[42.4], 44.8);
    run(&mut app, &[46.3], 51.5);
    check(&mut app, 14, 51.0, "over the ghost pit");
    // The gate shuts in front of a careful wolf and lifts for good.
    tick(&mut app, 200);
    // The corridor: wait between the jets and go when the one ahead dies.
    run(&mut app, &[], 59.2);
    for (jet, rest) in [(61, 62.8), (65, 66.8)] {
        after_burn(&mut app, jet);
        run(&mut app, &[], rest);
        check(&mut app, 14, rest, "between the jets");
    }
    after_burn(&mut app, 69);
    run(&mut app, &[75.4], 82.0);
    check(&mut app, 14, 81.0, "out of the corridor, over the pit");
    // Over the wolf in the sheepskin and the plush decoy, then corner the sheep.
    run(&mut app, &[89.9, 96.0], 100.5);
    check(&mut app, 14, 100.0, "past the skin and the decoy");
    chase(&mut app);
    assert!(cleared(&app), "the sheep was caught");
    assert_eq!(deaths_on(&app, 14), 0);
}

#[test]
fn stage_14_slab_end_hides_the_secret() {
    let mut app = stage("stage_14.ron");
    put(&mut app, (55, 14));
    // Up the step plank, onto the slab, and along it into the rock's left face.
    run(&mut app, &[55.6], 56.8);
    run(&mut app, &[57.0], 60.5);
    walk_into_scene(&mut app);
    assert_eq!(deaths_on(&app, 14), 0);
}

#[test]
fn stage_14_bell_lures_the_sheep_back() {
    let mut app = stage("stage_14.ron");
    // Scare it to the dead end first, then ring the bell and wait.
    put(&mut app, (105, 14));
    tick(&mut app, 120);
    put(&mut app, (102, 14));
    tick(&mut app, 400);
    assert_eq!(
        caught_by(&app),
        Some(CatchMethod::Lured),
        "caught at the bell"
    );
}
