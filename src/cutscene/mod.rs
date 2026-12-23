//! `CutscenePlugin`: short scripted scenes (ROADMAP 6.4). Scripts are data in
//! `assets/cutscenes/`, embedded at build time like levels. While one plays the game is in
//! `PlayPhase::Cutscene`: game time stops as in pause, so physics, traps and the stage
//! timer wait, and a secret never costs leaderboard time. Jump (or a tap) speeds the scene
//! up; Esc (or the pause button) skips it.

pub mod data;
pub mod epilogue;
pub mod secret;

use std::collections::HashMap;

use bevy::prelude::*;

use crate::audio::Sfx;
use crate::camera::{CameraFocus, CameraTarget, MainCamera};
use crate::config::{TILE_SIZE, VIEW_HEIGHT};
use crate::flow::{GameState, Overlay, PlayPhase, clear_presses};
use crate::level::LevelBounds;
use crate::physics::PhysicsSet;
use crate::player::input::InputState;
pub use data::{Scene, Speaker, Step, parse_scene};
pub use epilogue::{EpiloguePlaying, every_page_found, start_epilogue};
pub use secret::{SecretFound, SecretSpot, spawn_secret};

include!(concat!(env!("OUT_DIR"), "/cutscenes.rs"));

/// How much faster a scene runs while jump is held.
pub const FAST_FORWARD: f32 = 4.0;
/// The most real time one frame moves a scene on, in seconds. A hidden tab draws nothing,
/// and its next frame would otherwise play the whole scene at once: a page plays only once.
const MAX_FRAME_S: f32 = 0.25;
/// The top bar of the scene: a tap there skips it (`crate::ui::cutscene_view`).
pub const SKIP_BAR_PX: f32 = 20.0;

/// Every script that parsed, keyed by file name without `.ron` (`"stage_03"`).
#[derive(Resource, Debug, Default)]
pub struct CutsceneLibrary(pub HashMap<String, Scene>);

impl CutsceneLibrary {
    /// Parses every embedded script. A broken one is logged and left out;
    /// `tests/cutscenes.rs` keeps them from shipping.
    pub fn load() -> Self {
        let mut scenes = HashMap::new();
        for (file, text) in CUTSCENE_FILES {
            let name = file.trim_end_matches(".ron").to_owned();
            match parse_scene(text) {
                Ok(scene) => {
                    scenes.insert(name, scene);
                }
                Err(err) => error!("cutscene {file} skipped: {err}"),
            }
        }
        Self(scenes)
    }
}

/// Asks for a scene by name. It starts when the stage next runs: a pause in the same frame
/// only puts it off, and leaving the stage drops it.
#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub struct PlayCutscene(pub String);

/// The scene on screen, the step it is on and how long that step has run.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct ActiveScene {
    pub scene: Option<Scene>,
    pub step: usize,
    pub elapsed: f32,
    /// Where the camera was when the current `Pan` step began, and that step's index.
    pub pan_from: Option<(usize, Vec2)>,
}

impl ActiveScene {
    /// The step on screen.
    pub fn current(&self) -> Option<&Step> {
        self.scene.as_ref().and_then(|s| s.steps.get(self.step))
    }

    /// Moves the scene on by `dt` seconds. Returns false once it is over.
    pub fn advance(&mut self, dt: f32) -> bool {
        let Some(scene) = &self.scene else {
            return false;
        };
        self.elapsed += dt;
        while let Some(step) = scene.steps.get(self.step) {
            if self.elapsed < step.secs() {
                return true;
            }
            self.elapsed -= step.secs();
            self.step += 1;
        }
        false
    }
}

/// The scene asked for that has not started yet.
#[derive(Resource, Debug, Default)]
struct Pending(Option<String>);

pub struct CutscenePlugin;

impl Plugin for CutscenePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(CutsceneLibrary::load())
            .init_resource::<ActiveScene>()
            .init_resource::<Pending>()
            .init_resource::<EpiloguePlaying>()
            .init_resource::<CameraTarget>()
            .add_message::<PlayCutscene>()
            .add_message::<SecretFound>()
            .add_message::<Sfx>()
            .add_systems(
                FixedUpdate,
                secret::find_secret.in_set(PhysicsSet::Interact),
            )
            .add_systems(
                OnEnter(PlayPhase::Cutscene),
                (
                    clear_presses,
                    |mut time: ResMut<Time<Virtual>>, mut pending: ResMut<Pending>| {
                        time.pause();
                        pending.0 = None;
                    },
                ),
            )
            .add_systems(OnExit(GameState::Playing), drop_pending)
            .add_systems(
                OnExit(PlayPhase::Cutscene),
                (end_scene, epilogue::finish_epilogue),
            )
            .add_systems(
                Update,
                (
                    note_asks,
                    (
                        start_scene.run_if(in_state(PlayPhase::Running)),
                        run_scene.run_if(in_state(PlayPhase::Cutscene)),
                    )
                        .run_if(in_state(Overlay::None)),
                )
                    .chain(),
            );
    }
}

/// Runs in every phase, so that no ask is missed while the stage is paused.
fn note_asks(mut asks: MessageReader<PlayCutscene>, mut pending: ResMut<Pending>) {
    if let Some(PlayCutscene(name)) = asks.read().last() {
        pending.0 = Some(name.clone());
    }
}

fn drop_pending(mut pending: ResMut<Pending>, mut epilogue: ResMut<EpiloguePlaying>) {
    pending.0 = None;
    epilogue.0 = false;
}

/// `Pending` is emptied only when the scene is on (`OnEnter`): a pause key read in the same
/// frame can still win over the phase set here.
fn start_scene(
    mut pending: ResMut<Pending>,
    library: Res<CutsceneLibrary>,
    mut active: ResMut<ActiveScene>,
    mut phase: ResMut<NextState<PlayPhase>>,
) {
    let Some(name) = &pending.0 else {
        return;
    };
    let Some(scene) = library.0.get(name) else {
        warn!("no cutscene named {name:?}");
        pending.0 = None;
        return;
    };
    *active = ActiveScene {
        scene: Some(scene.clone()),
        ..default()
    };
    phase.set(PlayPhase::Cutscene);
}

fn run_scene(
    time: Res<Time<Real>>,
    mut input: ResMut<InputState>,
    bounds: Res<LevelBounds>,
    mut active: ResMut<ActiveScene>,
    (mut camera, focus): (ResMut<CameraTarget>, Query<&CameraFocus, With<MainCamera>>),
    mut phase: ResMut<NextState<PlayPhase>>,
) {
    let tap = input.tap.take();
    // Esc skips; so does a tap on the top bar, where the touch hint says so.
    let skip = std::mem::take(&mut input.back_pressed)
        | tap.is_some_and(|at| at.y > VIEW_HEIGHT / 2.0 - SKIP_BAR_PX);
    // Any other tap, or a confirm press, finishes the line on screen.
    let next = std::mem::take(&mut input.confirm_pressed) | tap.is_some();
    let speed = if input.jump_held { FAST_FORWARD } else { 1.0 };
    let mut dt = time.delta_secs().min(MAX_FRAME_S) * speed;
    if next && let Some(step) = active.current() {
        dt = dt.max(step.secs() - active.elapsed);
    }
    if skip || !active.advance(dt) {
        phase.set(PlayPhase::Running);
        return;
    }
    let step = active.step;
    if let Some(&Step::Pan { to, secs }) = active.current() {
        // The pan starts where the camera is: a step's first frame records it.
        let from = match active.pan_from {
            Some((at, from)) if at == step => from,
            _ => {
                let from = camera
                    .0
                    .or_else(|| focus.iter().next().map(|f| f.0))
                    .unwrap_or_default();
                active.pan_from = Some((step, from));
                from
            }
        };
        let to = pan_target(to, &bounds);
        camera.0 = Some(pan_position(from, to, active.elapsed / secs));
    }
}

/// The camera `t` of the way through a pan (0 to 1), eased in and out.
pub fn pan_position(from: Vec2, to: Vec2, t: f32) -> Vec2 {
    let t = t.clamp(0.0, 1.0);
    from.lerp(to, t * t * (3.0 - 2.0 * t))
}

/// World position of tile (col, row from top) in a level of `bounds`.
pub fn pan_target((col, row): (usize, usize), bounds: &LevelBounds) -> Vec2 {
    Vec2::new(
        (col as f32 + 0.5) * TILE_SIZE,
        bounds.max.y - (row as f32 + 0.5) * TILE_SIZE,
    )
}

fn end_scene(
    mut active: ResMut<ActiveScene>,
    mut camera: ResMut<CameraTarget>,
    mut input: ResMut<InputState>,
    mut time: ResMut<Time<Virtual>>,
) {
    *active = ActiveScene::default();
    camera.0 = None;
    input.clear_presses();
    time.unpause();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn active(steps: &str) -> ActiveScene {
        ActiveScene {
            scene: Some(parse_scene(&format!("Scene(steps: [{steps}])")).unwrap()),
            ..default()
        }
    }

    #[test]
    fn a_scene_steps_through_and_ends() {
        let mut scene = active("Wait(secs: 1.0), Wait(secs: 2.0)");
        assert!(scene.advance(0.5));
        assert_eq!(scene.step, 0);
        assert!(scene.advance(0.75));
        assert_eq!(scene.step, 1);
        assert!((scene.elapsed - 0.25).abs() < 1e-6);
        assert!(!scene.advance(2.0), "over");
        assert!(!ActiveScene::default().advance(1.0));
    }

    #[test]
    fn a_pan_eases_from_start_to_end() {
        let (from, to) = (Vec2::ZERO, Vec2::new(100.0, 40.0));
        assert_eq!(pan_position(from, to, 0.0), from);
        assert_eq!(pan_position(from, to, 0.5), Vec2::new(50.0, 20.0));
        assert_eq!(pan_position(from, to, 1.0), to);
        assert_eq!(pan_position(from, to, 3.0), to, "stays at the end");
        assert!(pan_position(from, to, 0.1).x < 10.0, "eases in");
    }

    #[test]
    fn pan_targets_count_rows_from_the_top() {
        let bounds = LevelBounds {
            min: Vec2::ZERO,
            max: Vec2::new(160.0, 80.0),
        };
        assert_eq!(pan_target((0, 0), &bounds), Vec2::new(8.0, 72.0));
        assert_eq!(pan_target((2, 4), &bounds), Vec2::new(40.0, 8.0));
    }
}
