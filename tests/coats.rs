//! Headless tests for M17: coats are owned only once found, each skill does what its coat
//! says on the dev level `coat_lab.ron`, the grey wolf can do none of it, and a run in a
//! coat never becomes a best run.

mod common;
#[path = "common/keys.rs"]
mod keys;

use bevy::prelude::*;

use common::setup::load;
use common::{app_with, app_with_save, standing_in, teleport_wolf, tick, wolf};
use keys::key;
use lynxwolf::coats::{ActiveSkill, Skill};
use lynxwolf::config::TILE_SIZE;
use lynxwolf::death::DeathCounter;
use lynxwolf::physics::Velocity;
use lynxwolf::player::Player;
use lynxwolf::run::{Records, StageRun};
use lynxwolf::save::{Progress, decode};
use lynxwolf::settings::{Settings, WolfSkin};
use lynxwolf::sheep::{CatchMethod, StageCleared};
use lynxwolf::traps::Trap;
use lynxwolf::traps::kinds::{Telegraph, TrapKind};

const LAB: &str = "coat_lab.ron";

/// Owns `coat` and wears it; the skill applies from the next frame.
fn wear(app: &mut App, coat: WolfSkin) {
    if coat != WolfSkin::Grey {
        app.world_mut()
            .resource_mut::<Progress>()
            .coats
            .insert(coat);
    }
    app.world_mut().resource_mut::<Settings>().skin = coat;
    tick(app, 1);
}

fn lab(coat: WolfSkin) -> App {
    let mut app = app_with(LAB);
    wear(&mut app, coat);
    app
}

fn deaths(app: &App) -> u32 {
    app.world()
        .resource::<DeathCounter>()
        .per_stage
        .get(&0)
        .copied()
        .unwrap_or(0)
}

/// Wolf x in tiles.
fn col(app: &mut App) -> f32 {
    wolf(app).0.x / TILE_SIZE
}

/// From standing in column `from`, runs right and jumps at once, holding both; with
/// `again`, lets go of jump near the top of the first jump and presses it again.
fn leap(app: &mut App, from: usize, again: bool) -> f32 {
    let start = standing_in(app, (from, 9));
    teleport_wolf(app, start);
    tick(app, 3);
    key(app, KeyCode::ArrowRight, true);
    key(app, KeyCode::Space, true);
    if again {
        tick(app, 20);
        key(app, KeyCode::Space, false);
        tick(app, 1);
        key(app, KeyCode::Space, true);
    }
    tick(app, 70);
    key(app, KeyCode::Space, false);
    key(app, KeyCode::ArrowRight, false);
    tick(app, 2);
    col(app)
}

#[test]
fn a_new_save_owns_only_the_grey_wolf_and_cannot_wear_another() {
    let mut app = app_with(LAB);
    assert!(app.world().resource::<Progress>().coats.is_empty());
    app.world_mut().resource_mut::<Settings>().skin = WolfSkin::Glacier;
    tick(&mut app, 1);
    assert_eq!(app.world().resource::<Settings>().skin, WolfSkin::Grey);
    assert_eq!(app.world().resource::<ActiveSkill>().0, None);
}

#[test]
fn an_old_save_in_a_coat_comes_back_grey() {
    let v9 = r#"{"version": 9, "unlocked_stage": 4, "settings": {"skin": "tempest"}}"#;
    assert_eq!(decode(v9).unwrap().settings.skin, WolfSkin::Grey);
    let mut app = app_with_save(LAB, Some(v9.to_owned()));
    tick(&mut app, 1);
    assert_eq!(app.world().resource::<Settings>().skin, WolfSkin::Grey);
    assert_eq!(app.world().resource::<Progress>().unlocked_stage, 4);
}

#[test]
fn only_high_jump_gets_on_the_three_tile_block() {
    // The block is cols 8 to 10; past col 11 means the wolf went over it.
    assert!(leap(&mut lab(WolfSkin::Grey), 6, false) < 8.0);
    assert!(leap(&mut lab(WolfSkin::Glacier), 6, false) > 11.0);
}

#[test]
fn only_double_jump_gets_on_the_four_tile_block() {
    // The block is cols 16 to 18.
    assert!(leap(&mut lab(WolfSkin::Grey), 14, true) < 16.0);
    assert!(
        leap(&mut lab(WolfSkin::Glacier), 14, false) < 16.0,
        "high jump is not enough"
    );
    assert!(leap(&mut lab(WolfSkin::Tempest), 14, true) > 19.0);
}

#[test]
fn fire_hide_walks_through_the_flame() {
    for (coat, through) in [(WolfSkin::Grey, false), (WolfSkin::Cinder, true)] {
        let mut app = lab(coat);
        let spot = standing_in(&app, (21, 9));
        teleport_wolf(&mut app, spot);
        key(&mut app, KeyCode::ArrowRight, true);
        tick(&mut app, 50);
        assert_eq!(deaths(&app) == 0, through, "{coat:?}");
        assert_eq!(col(&mut app) > 25.0, through, "{coat:?}");
    }
}

#[test]
fn light_step_stands_on_dark_turf() {
    for (coat, holds) in [(WolfSkin::Grey, false), (WolfSkin::Bracken, true)] {
        let mut app = lab(coat);
        let spot = standing_in(&app, (31, 9));
        teleport_wolf(&mut app, spot);
        tick(&mut app, 120);
        assert_eq!(deaths(&app) == 0, holds, "{coat:?}");
    }
}

#[test]
fn steady_is_not_moved_by_the_wind() {
    for (coat, moved) in [(WolfSkin::Grey, true), (WolfSkin::Dune, false)] {
        let mut app = lab(coat);
        let spot = standing_in(&app, (39, 9));
        teleport_wolf(&mut app, spot);
        tick(&mut app, 2);
        let before = col(&mut app);
        tick(&mut app, 30);
        assert_eq!(before - col(&mut app) > 0.5, moved, "{coat:?}");
    }
}

#[test]
fn clear_sight_shows_every_warning_clear() {
    for (coat, shown) in [
        (WolfSkin::Grey, Telegraph::Subtle),
        (WolfSkin::Orchid, Telegraph::Clear),
    ] {
        let mut app = lab(coat);
        let world = app.world_mut();
        let mut q = world.query::<&Trap>();
        let spike = q
            .iter(world)
            .find(|t| matches!(t.kind, TrapKind::HiddenSpike { .. }))
            .expect("the lab spike");
        assert_eq!(spike.shown_telegraph(), shown, "{coat:?}");
    }
}

#[test]
fn every_coat_gives_its_own_skill() {
    for coat in WolfSkin::ALL {
        let app = lab(coat);
        assert_eq!(app.world().resource::<ActiveSkill>().0, coat.skill());
    }
    assert_eq!(WolfSkin::Glacier.skill(), Some(Skill::HighJump));
}

#[test]
fn a_dev_level_totem_is_found_but_not_kept() {
    let mut app = lab(WolfSkin::Grey);
    let spot = standing_in(&app, (45, 9));
    teleport_wolf(&mut app, spot);
    key(&mut app, KeyCode::ArrowRight, true);
    tick(&mut app, 30);
    let world = app.world_mut();
    let mut q = world.query::<&lynxwolf::coats::totem::CoatTotem>();
    assert_eq!(q.iter(world).count(), 0, "the totem was picked up");
    assert!(!app.world().resource::<Progress>().owns(WolfSkin::Glacier));
}

#[test]
fn a_run_in_a_coat_is_never_a_best_run() {
    let mut app = app_with(LAB);
    load(&mut app, "stage_01.ron");
    wear(&mut app, WolfSkin::Glacier);
    tick(&mut app, 5);
    assert!(app.world().resource::<StageRun>().coat_worn);
    app.world_mut().write_message(StageCleared {
        stage: 1,
        counted: true,
        how: CatchMethod::Cornered,
    });
    tick(&mut app, 1);
    assert!(app.world().resource::<Records>().best_runs.is_empty());
    // The clear itself still counts.
    assert!(app.world().resource::<Progress>().cleared.contains(&1));

    // Back in grey, a new attempt can be a best run.
    wear(&mut app, WolfSkin::Grey);
    load(&mut app, "stage_01.ron");
    assert!(!app.world().resource::<StageRun>().coat_worn);
    app.world_mut().write_message(StageCleared {
        stage: 1,
        counted: true,
        how: CatchMethod::Cornered,
    });
    tick(&mut app, 1);
    assert!(app.world().resource::<Records>().best_runs.contains_key(&1));
}

#[test]
fn owned_coats_and_the_worn_one_survive_a_reload() {
    let mut app = lab(WolfSkin::Tempest);
    tick(&mut app, 2);
    let text = app
        .world()
        .resource::<lynxwolf::save::SaveStore>()
        .read()
        .unwrap()
        .expect("the coat was saved");
    let data = decode(&text).unwrap();
    assert_eq!(data.coats, vec![WolfSkin::Tempest]);
    assert_eq!(data.settings.skin, WolfSkin::Tempest);

    let mut again = app_with_save(LAB, Some(text));
    tick(&mut again, 1);
    assert!(again.world().resource::<Progress>().owns(WolfSkin::Tempest));
    assert_eq!(
        again.world().resource::<ActiveSkill>().0,
        Some(Skill::DoubleJump)
    );
}

/// Jumps in the Tempest coat and changes to `coat` in the air, as the pause's settings
/// allow, then presses jump on the way down. Returns the vertical speed right after.
fn press_after_changing_to(coat: WolfSkin) -> f32 {
    let mut app = lab(WolfSkin::Tempest);
    let start = standing_in(&app, (3, 9));
    teleport_wolf(&mut app, start);
    tick(&mut app, 3);
    key(&mut app, KeyCode::Space, true);
    tick(&mut app, 1);
    key(&mut app, KeyCode::Space, false);
    wear(&mut app, coat);
    tick(&mut app, 12);
    key(&mut app, KeyCode::Space, true);
    tick(&mut app, 1);
    let mut wolves = app.world_mut().query_filtered::<&Velocity, With<Player>>();
    wolves.single(app.world()).expect("one wolf").0.y
}

#[test]
fn a_coat_taken_off_in_the_air_takes_its_air_jump_along() {
    assert!(press_after_changing_to(WolfSkin::Tempest) > 150.0);
    let grey = press_after_changing_to(WolfSkin::Grey);
    assert!(grey < -20.0, "the grey wolf keeps falling, not {grey}");
}
