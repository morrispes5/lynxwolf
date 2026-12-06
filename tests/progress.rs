//! Headless tests for the death counter and the save file: deaths are counted per stage and
//! in total, written to storage (throttled), restored on the next start, and a caught sheep
//! marks its stage cleared at once.

mod common;

use bevy::prelude::*;

use common::{app_with, app_with_save, standing_in, teleport_wolf, tick, wolf};
use lynxwolf::death::DeathCounter;
use lynxwolf::physics::Position;
use lynxwolf::save::{Progress, SaveData, SaveStore, decode};
use lynxwolf::sheep::Sheep;

/// Walks the wolf into the stage 1 spike and waits for the respawn.
fn die_on_spike(app: &mut App) {
    let spot = standing_in(app, (29, 14));
    teleport_wolf(app, spot);
    tick(app, 15);
}

fn saved(app: &App) -> Option<SaveData> {
    let text = app.world().resource::<SaveStore>().read().unwrap()?;
    Some(decode(&text).unwrap())
}

fn counter(app: &App) -> DeathCounter {
    app.world().resource::<DeathCounter>().clone()
}

#[test]
fn deaths_are_counted_and_saved_with_a_throttle() {
    let mut app = app_with("stage_01.ron");
    assert_eq!(saved(&app), None, "nothing to save before the first death");

    die_on_spike(&mut app);
    assert_eq!(counter(&app).stage(1), 1);
    assert_eq!(counter(&app).total, 1);
    let first = saved(&app).expect("first death is written right away");
    assert_eq!(first.deaths_total, 1);
    assert_eq!(first.deaths_per_stage.get(&1), Some(&1));

    // A second death inside the cooldown waits for it to end.
    die_on_spike(&mut app);
    assert_eq!(counter(&app).total, 2);
    assert_eq!(saved(&app).unwrap().deaths_total, 1, "still throttled");
    tick(&mut app, 130);
    assert_eq!(
        saved(&app).unwrap().deaths_total,
        2,
        "written after cooldown"
    );
}

#[test]
fn counter_survives_a_reload() {
    let save = r#"{"version":1,"unlocked_stage":1,"deaths_total":9,
        "deaths_per_stage":{"1":7},"cleared":[]}"#;
    let mut app = app_with_save("stage_01.ron", Some(save.to_owned()));
    assert_eq!(counter(&app).stage(1), 7);
    assert_eq!(counter(&app).total, 9);

    die_on_spike(&mut app);
    let (pos, spawn) = wolf(&mut app);
    assert!(pos.distance(spawn) < 2.0, "wolf respawned");
    assert_eq!(counter(&app).stage(1), 8);
    assert_eq!(saved(&app).unwrap().deaths_total, 10);
}

#[test]
fn broken_save_starts_fresh_instead_of_crashing() {
    let app = app_with_save("stage_01.ron", Some("{ broken".to_owned()));
    assert_eq!(counter(&app), DeathCounter::default());
    assert_eq!(*app.world().resource::<Progress>(), Progress::default());
}

#[test]
fn catching_the_sheep_marks_the_stage_cleared_at_once() {
    let mut app = app_with("stage_01.ron");
    // Use up the cooldown with a death, so only an urgent write can land in time.
    die_on_spike(&mut app);

    let sheep = {
        let world = app.world_mut();
        world
            .query_filtered::<&Position, With<Sheep>>()
            .single(world)
            .unwrap()
            .0
    };
    let feet = standing_in(&app, (54, 14));
    teleport_wolf(&mut app, Vec2::new(sheep.x, feet.y));
    tick(&mut app, 3);

    let progress = app.world().resource::<Progress>().clone();
    assert!(progress.cleared.contains(&1));
    let save = saved(&app).unwrap();
    assert_eq!(save.cleared, vec![1], "clear is written without waiting");
    assert_eq!(save.deaths_total, 1);
}

#[test]
fn sandbox_deaths_stay_out_of_the_save() {
    let mut app = app_with("sandbox.ron");
    let (start, _) = wolf(&mut app);
    teleport_wolf(&mut app, Vec2::new(start.x, -500.0));
    tick(&mut app, 3);
    assert_eq!(counter(&app).stage(0), 1, "HUD still shows sandbox deaths");
    assert_eq!(counter(&app).total, 0);
    tick(&mut app, 130);
    assert_eq!(saved(&app), None, "nothing worth saving happened");
}
