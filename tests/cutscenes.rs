//! Secrets and cutscenes (ROADMAP 6.4): every level's secret names a scene that exists,
//! and on the Secret Lab dev level the wolf walks through a secret wall, finds the page,
//! and the scene stops game time until it ends or is skipped.

mod common;
#[path = "common/keys.rs"]
mod keys;

use bevy::prelude::*;

use common::{app_with, standing_in, teleport_wolf, tick, wolf};
use keys::key;
use lynxwolf::camera::CameraTarget;
use lynxwolf::cutscene::{ActiveScene, CutsceneLibrary, SecretSpot, Step};
use lynxwolf::flow::PlayPhase;
use lynxwolf::level::LevelLibrary;
use lynxwolf::player::input::InputState;
use lynxwolf::run::StageRun;

const LAB: &str = "secret_lab.ron";

#[test]
fn every_secret_plays_a_scene_that_fits_its_level() {
    let levels = LevelLibrary::load();
    let scenes = CutsceneLibrary::load();
    for entry in &levels.0 {
        let Some(secret) = &entry.level.data.secret else {
            continue;
        };
        let scene = scenes
            .0
            .get(&secret.scene)
            .unwrap_or_else(|| panic!("{}: no scene {:?}", entry.file, secret.scene));
        let layout = &entry.level.layout;
        for step in &scene.steps {
            if let Step::Pan { to, .. } = step {
                assert!(
                    to.0 < layout.width && to.1 < layout.height,
                    "{}: pan to {to:?} is off the grid",
                    entry.file
                );
            }
        }
    }
}

#[test]
fn every_scene_file_parses() {
    assert_eq!(
        CutsceneLibrary::load().0.len(),
        lynxwolf::cutscene::CUTSCENE_FILES.len(),
        "a script failed to parse; run the game to see which"
    );
}

fn put(app: &mut App, at: (usize, usize)) {
    let spot = standing_in(app, at);
    teleport_wolf(app, spot);
}

fn phase(app: &App) -> PlayPhase {
    *app.world().resource::<State<PlayPhase>>().get()
}

fn page_left(app: &mut App) -> usize {
    let mut q = app.world_mut().query::<&SecretSpot>();
    q.iter(app.world()).count()
}

#[test]
fn the_wolf_walks_through_a_secret_wall() {
    let mut app = app_with(LAB);
    put(&mut app, (9, 6));
    key(&mut app, KeyCode::ArrowRight, true);
    tick(&mut app, 90);
    let (pos, _) = wolf(&mut app);
    let beyond = standing_in(&app, (13, 6)).x;
    assert!(pos.x > beyond, "through the wall, at {}", pos.x);
}

#[test]
fn the_page_plays_its_scene_with_game_time_stopped() {
    let mut app = app_with(LAB);
    put(&mut app, (16, 6));
    tick(&mut app, 3);
    assert_eq!(page_left(&mut app), 0, "the page is taken");
    assert_eq!(phase(&app), PlayPhase::Cutscene);
    assert!(app.world().resource::<ActiveScene>().scene.is_some());

    let ticks = app.world().resource::<StageRun>().ticks;
    let (pos, _) = wolf(&mut app);
    tick(&mut app, 60);
    assert_eq!(
        app.world().resource::<StageRun>().ticks,
        ticks,
        "the stage timer waits"
    );
    assert_eq!(wolf(&mut app).0, pos, "physics waits");

    app.world_mut().resource_mut::<InputState>().back_pressed = true;
    tick(&mut app, 2);
    assert_eq!(phase(&app), PlayPhase::Running, "Esc skips");
    assert!(app.world().resource::<ActiveScene>().scene.is_none());
    tick(&mut app, 10);
    assert!(
        app.world().resource::<StageRun>().ticks > ticks,
        "time runs again"
    );
}

#[test]
fn a_pan_takes_the_time_the_script_gives_it() {
    let mut app = app_with(LAB);
    put(&mut app, (16, 6));
    tick(&mut app, 3);
    let end = standing_in(&app, (30, 6));
    // The lab scene opens with a one-second pan to (30, 6).
    tick(&mut app, 20);
    let early = app.world().resource::<CameraTarget>().0.expect("panning");
    assert!(early.x < end.x - 16.0, "still on its way at {early}");
    tick(&mut app, 45);
    let done = app.world().resource::<CameraTarget>().0.expect("held");
    assert!((done.x - end.x).abs() < 0.5, "arrived at {done}");
}

#[test]
fn a_scene_ends_by_itself() {
    let mut app = app_with(LAB);
    put(&mut app, (16, 6));
    tick(&mut app, 3);
    assert_eq!(phase(&app), PlayPhase::Cutscene);
    // The lab scene is 10.5 s; give it 11 at 60 frames a second.
    tick(&mut app, 11 * 60);
    assert_eq!(phase(&app), PlayPhase::Running);
}

#[test]
fn holding_jump_speeds_the_scene_up() {
    let mut app = app_with(LAB);
    put(&mut app, (16, 6));
    tick(&mut app, 3);
    key(&mut app, KeyCode::Space, true);
    // A quarter of the time, plus a little.
    tick(&mut app, 11 * 60 / 4 + 10);
    assert_eq!(phase(&app), PlayPhase::Running);
}
