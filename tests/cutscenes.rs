//! Secrets and cutscenes (ROADMAP 6.4): every level's secret names a scene that exists,
//! and on the Secret Lab dev level the wolf walks through a secret wall, finds the page,
//! and the scene stops game time until it ends or is skipped. With every page in the save,
//! clearing the last stage plays the dinner epilogue before the win screen (ROADMAP 7).

mod common;
#[path = "common/keys.rs"]
mod keys;

use std::time::Duration;

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;

use common::{app_with, standing_in, teleport_wolf, tick, wolf};
use keys::key;
use lynxwolf::camera::CameraTarget;
use lynxwolf::cutscene::{
    ActiveScene, CutsceneLibrary, EpiloguePlaying, PlayCutscene, SecretSpot, Step, every_page_found,
};
use lynxwolf::flow::{GameState, PlayPhase};
use lynxwolf::level::LevelLibrary;
use lynxwolf::player::input::InputState;
use lynxwolf::run::StageRun;
use lynxwolf::save::Progress;
use lynxwolf::sheep::{CatchMethod, StageCleared};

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

/// The scene template in the "Add a stage" guide (docs/LEVELS.md) parses as it is.
#[test]
fn the_cutscene_template_parses() {
    let text = include_str!("../docs/cutscene_template.ron");
    lynxwolf::cutscene::parse_scene(text)
        .unwrap_or_else(|err| panic!("docs/cutscene_template.ron: {err}"));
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

/// A page plays its scene only once, so a pause pressed in the very frame that asks for the
/// scene may only put it off.
#[test]
fn a_pause_at_the_wrong_moment_does_not_lose_the_scene() {
    for frame in 0..5 {
        let mut app = app_with(LAB);
        put(&mut app, (16, 6));
        tick(&mut app, frame);
        if phase(&app) == PlayPhase::Cutscene {
            break;
        }
        app.world_mut().resource_mut::<InputState>().back_pressed = true;
        tick(&mut app, 3);
        if phase(&app) == PlayPhase::Paused {
            app.world_mut().resource_mut::<InputState>().back_pressed = true;
        }
        tick(&mut app, 5);
        assert_eq!(page_left(&mut app), 0);
        assert_eq!(phase(&app), PlayPhase::Cutscene, "pause in frame {frame}");
    }
}

#[test]
fn a_scene_put_off_by_a_pause_is_dropped_on_the_way_to_the_title() {
    let mut app = app_with(LAB);
    app.world_mut()
        .resource_mut::<NextState<PlayPhase>>()
        .set(PlayPhase::Paused);
    tick(&mut app, 2);
    app.world_mut()
        .write_message(PlayCutscene("epilogue".to_owned()));
    app.world_mut().resource_mut::<EpiloguePlaying>().0 = true;
    tick(&mut app, 2);
    for to in [GameState::Title, GameState::Playing] {
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(to);
        tick(&mut app, 3);
    }
    assert_eq!(phase(&app), PlayPhase::Running, "no scene left over");
    assert!(!app.world().resource::<EpiloguePlaying>().0);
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
fn a_minute_away_does_not_play_the_scene_to_its_end() {
    let mut app = app_with(LAB);
    put(&mut app, (16, 6));
    tick(&mut app, 3);
    // A hidden browser tab draws nothing, so the next frame is as long as the absence.
    let frame = |s| TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(s));
    app.insert_resource(frame(60.0));
    tick(&mut app, 1);
    app.insert_resource(frame(1.0 / 60.0));
    tick(&mut app, 2);
    assert_eq!(phase(&app), PlayPhase::Cutscene, "the page plays only once");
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

fn state(app: &App) -> GameState {
    *app.world().resource::<State<GameState>>().get()
}

/// Id of the last stage, the one whose clear wins the game.
fn last() -> u32 {
    LevelLibrary::load().last_stage_id()
}

/// The last stage, cleared, with the pages of `found` in the save.
fn clear_last_stage(found: impl IntoIterator<Item = u32>) -> App {
    let last = last();
    let mut app = app_with(&format!("stage_{last:02}.ron"));
    app.world_mut()
        .resource_mut::<Progress>()
        .secrets
        .extend(found);
    app.world_mut().write_message(StageCleared {
        stage: last,
        counted: true,
        how: CatchMethod::Cornered,
    });
    // Long enough for the clear panel.
    tick(&mut app, 150);
    app
}

#[test]
fn every_stage_has_a_page() {
    let library = LevelLibrary::load();
    let stages: Vec<u32> = library.stages().iter().map(|s| s.id).collect();
    assert_eq!(
        library.secret_stage_ids(),
        stages,
        "every stage hides a page"
    );
    let mut progress = Progress::default();
    progress.secrets.extend(1..last());
    assert!(!every_page_found(&library, &progress), "one page short");
    progress.secrets.insert(last());
    assert!(every_page_found(&library, &progress));
}

#[test]
fn all_ten_pages_play_the_dinner_before_the_win_screen() {
    let mut app = clear_last_stage(1..=last());
    assert_eq!(state(&app), GameState::Playing, "not won yet");
    let phase = *app.world().resource::<State<PlayPhase>>().get();
    assert_eq!(phase, PlayPhase::Cutscene, "the dinner plays");
    assert!(app.world().resource::<EpiloguePlaying>().0);
    // Esc skips it, as it does any scene; then the game is won.
    key(&mut app, KeyCode::Escape, true);
    tick(&mut app, 2);
    key(&mut app, KeyCode::Escape, false);
    tick(&mut app, 3);
    assert_eq!(state(&app), GameState::Won);
    assert!(!app.world().resource::<EpiloguePlaying>().0);
}

#[test]
fn the_dinner_also_ends_by_itself() {
    let mut app = clear_last_stage(1..=last());
    // The script is under 15 s; game time is stopped but the scene runs on real time.
    for _ in 0..20 {
        if state(&app) == GameState::Won {
            break;
        }
        tick(&mut app, 60);
    }
    assert_eq!(state(&app), GameState::Won);
}

#[test]
fn a_page_short_goes_straight_to_the_win_screen() {
    let app = clear_last_stage(1..last());
    assert_eq!(state(&app), GameState::Won);
    assert!(!app.world().resource::<EpiloguePlaying>().0);
}
