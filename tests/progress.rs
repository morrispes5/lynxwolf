//! Headless tests for the death counter and the save file: deaths are counted per stage and
//! in total, written to storage at once, restored on the next start, and a caught sheep
//! marks its stage cleared at once.

mod common;

use bevy::prelude::*;

use common::{app_with, app_with_save, standing_in, teleport_wolf, tick, wolf};
use lynxwolf::death::DeathCounter;
use lynxwolf::flow::GameState;
use lynxwolf::level::{ActiveStage, CurrentLevel, LevelLibrary};
use lynxwolf::physics::Position;
use lynxwolf::player::input::InputState;
use lynxwolf::save::{Progress, SaveData, SaveStore, decode};
use lynxwolf::sheep::{CatchMethod, Sheep, StageCleared};

/// Walks the wolf into the stage 1 spike and waits for the respawn.
fn die_on_spike(app: &mut App) {
    let spot = standing_in(app, (36, 14));
    teleport_wolf(app, spot);
    tick(app, 15);
}

fn saved(app: &App) -> Option<SaveData> {
    let text = app.world().resource::<SaveStore>().read().unwrap()?;
    Some(decode(&text).unwrap())
}

fn store_text(app: &App) -> String {
    app.world()
        .resource::<SaveStore>()
        .read()
        .unwrap()
        .expect("something was saved")
}

fn counter(app: &App) -> DeathCounter {
    app.world().resource::<DeathCounter>().clone()
}

#[test]
fn every_death_is_saved_at_once() {
    let mut app = app_with("stage_01.ron");
    assert_eq!(saved(&app), None, "nothing to save before the first death");

    die_on_spike(&mut app);
    assert_eq!(counter(&app).stage(1), 1);
    assert_eq!(counter(&app).total, 1);
    let first = saved(&app).expect("first death is written right away");
    assert_eq!(first.deaths_total, 1);
    assert_eq!(first.deaths_per_stage.get(&1), Some(&1));

    // A second death right after is saved too: a reload at this moment must not lose it
    // (playtest bug: two quick deaths, reload, the second was gone).
    die_on_spike(&mut app);
    assert_eq!(counter(&app).total, 2);
    let second = saved(&app).unwrap();
    assert_eq!(second.deaths_total, 2, "no waiting between writes");
    assert_eq!(second.deaths_per_stage.get(&1), Some(&2));

    // What a reload would load shows both deaths.
    let reloaded = app_with_save("stage_01.ron", Some(store_text(&app)));
    assert_eq!(counter(&reloaded).total, 2);
    assert_eq!(counter(&reloaded).stage(1), 2);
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

/// Puts the wolf right on top of the sheep, so the next physics tick catches it.
fn wolf_onto_sheep(app: &mut App) {
    let sheep = {
        let world = app.world_mut();
        world
            .query_filtered::<&Position, With<Sheep>>()
            .single(world)
            .unwrap()
            .0
    };
    let feet = standing_in(app, (54, 14));
    teleport_wolf(app, Vec2::new(sheep.x, feet.y));
}

#[test]
fn clear_is_kept_when_the_level_switches_in_the_same_frame() {
    let mut app = app_with("stage_01.ron");
    wolf_onto_sheep(&mut app);
    // Tab in the very frame of the catch: the level changes before the save reads the clear.
    app.world_mut()
        .resource_mut::<InputState>()
        .next_level_pressed = true;
    tick(&mut app, 1);

    let library = app.world().resource::<LevelLibrary>();
    let current = app.world().resource::<CurrentLevel>().0;
    assert!(
        !library.0[current].file.starts_with("stage_01"),
        "Tab switched away from stage 1 in the same frame"
    );
    assert!(app.world().resource::<Progress>().cleared.contains(&1));
    tick(&mut app, 1);
    assert_eq!(saved(&app).unwrap().cleared, vec![1]);
}

#[test]
fn clear_is_saved_for_the_stage_named_in_the_message() {
    // The race behind the test above depends on the order the scheduler picks, so also pin
    // the contract directly: a clear read while another level is active still counts for the
    // stage it names.
    let mut app = app_with("sandbox.ron");
    app.world_mut().write_message(StageCleared {
        stage: 1,
        counted: true,
        how: CatchMethod::Cornered,
    });
    tick(&mut app, 1);
    assert!(app.world().resource::<Progress>().cleared.contains(&1));

    app.world_mut().write_message(StageCleared {
        stage: 0,
        counted: false,
        how: CatchMethod::Cornered,
    });
    tick(&mut app, 1);
    assert!(!app.world().resource::<Progress>().cleared.contains(&0));
}

#[test]
fn catching_the_sheep_marks_the_stage_cleared_at_once() {
    let mut app = app_with("stage_01.ron");
    // A death first, so the clear is a second write right after another one.
    die_on_spike(&mut app);
    wolf_onto_sheep(&mut app);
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

#[test]
fn there_are_at_least_ten_stages() {
    let app = app_with("stage_01.ron");
    let library = app.world().resource::<LevelLibrary>();
    let ids: Vec<u32> = library.stages().iter().map(|s| s.id).collect();
    // Later stages may follow (docs/LEVELS.md, "Add a stage"); the first ten stay.
    assert!(ids.starts_with(&(1..=10).collect::<Vec<_>>()), "{ids:?}");
}

#[test]
fn clearing_every_stage_in_order_wins_the_game() {
    let mut app = app_with("stage_01.ron");
    let last = app.world().resource::<LevelLibrary>().last_stage_id();
    for expected in 1..=last {
        let stage = app.world().resource::<ActiveStage>().id;
        assert_eq!(stage, expected, "stages play in order");
        app.world_mut().write_message(StageCleared {
            stage,
            counted: true,
            how: CatchMethod::Cornered,
        });
        // Long enough for the clear panel and the next load.
        tick(&mut app, 150);
    }
    let state = app.world().resource::<State<GameState>>();
    assert_eq!(*state.get(), GameState::Won);
}

#[test]
fn medals_survive_a_reload() {
    use lynxwolf::cutscene::SecretFound;
    let mut app = app_with("sandbox.ron");
    app.world_mut().write_message(StageCleared {
        stage: 2,
        counted: true,
        how: CatchMethod::Caged,
    });
    app.world_mut().write_message(SecretFound {
        stage: 3,
        counted: true,
    });
    // A dev level's secret is not kept.
    app.world_mut().write_message(SecretFound {
        stage: 0,
        counted: false,
    });
    tick(&mut app, 2);
    let text = store_text(&app);

    let mut again = app_with_save("sandbox.ron", Some(text));
    tick(&mut again, 1);
    let progress = again.world().resource::<Progress>();
    assert!(progress.catches[&2].contains(&CatchMethod::Caged));
    assert_eq!(progress.secrets.iter().copied().collect::<Vec<_>>(), [3]);
}
