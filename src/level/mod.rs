//! `LevelPlugin`: loads stages from `assets/levels/*.ron`, spawns them, and reloads them on
//! restart or after the sheep is caught.

pub mod ascii;
pub mod checkpoint;
pub mod data;
pub mod decor;
pub mod library;
pub mod markers;
pub mod secret;
pub mod signs;
mod spawn;
pub mod totem;
pub(crate) mod validate;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::config::TILE_SIZE;
use crate::cutscene::{EpiloguePlaying, PlayCutscene, start_epilogue};
use crate::dev::DevShortcuts;
use crate::flow::{GameState, PlayPhase};
use crate::physics::PhysicsSet;
use crate::player::input::InputState;
use crate::player::tuning::MovementTuning;
use crate::save::Progress;
use crate::sheep::StageCleared;
use checkpoint::{color_flags, touch_checkpoints};
pub use library::{LEVEL_FILES, LevelLibrary, LibraryEntry, StageInfo};
pub use markers::{Ground, Plank, SecretWall, Sky};
use spawn::spawn_level;

/// World-space rectangle covered by the current level, in px. The camera and the
/// fall-out check use it.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct LevelBounds {
    pub min: Vec2,
    pub max: Vec2,
}

impl Default for LevelBounds {
    fn default() -> Self {
        Self {
            min: Vec2::ZERO,
            max: Vec2::new(crate::config::VIEW_WIDTH, crate::config::VIEW_HEIGHT),
        }
    }
}

/// Marks every entity that belongs to the loaded stage, so a reload can despawn them together.
#[derive(Component, Debug, Default)]
pub struct StageEntity;

/// The level on screen, by its id from the level file. Death counting, saves, and the HUD
/// read it; only `LevelPlugin` writes it.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct ActiveStage {
    pub id: u32,
    pub name: String,
    /// True for real stages (`stage_XX.ron`). Dev levels such as the sandbox do not count
    /// toward the total deaths or the save file.
    pub counted: bool,
    /// The stage's background theme.
    pub music: data::Music,
    /// The stage's backdrop colors.
    pub mood: data::Mood,
    /// The stage's ground tiles.
    pub biome: data::Biome,
}

/// Index into [`LevelLibrary`] of the level being played. Changing it (or marking it
/// changed) reloads the level.
#[derive(Resource, Debug, Default, Clone, Copy)]
pub struct CurrentLevel(pub usize);

/// Counts down from the catch to loading the next stage.
#[derive(Resource, Debug, Default)]
struct ClearDelay(Option<Timer>);

/// Seconds between catching the sheep and the next stage. The CAUGHT panel is up as long, and
/// its three lines and the sheep's joke were gone before they could be read at 1.5 s.
pub(crate) const CLEAR_DELAY_S: f32 = 2.4;

/// Loads and reloads levels.
pub struct LevelPlugin;

impl Plugin for LevelPlugin {
    fn build(&self, app: &mut App) {
        let library = LevelLibrary::load();
        let start = CurrentLevel(library.first_stage());
        app.insert_resource(library)
            .insert_resource(start)
            .init_resource::<LevelBounds>()
            .init_resource::<ActiveStage>()
            .init_resource::<ClearDelay>()
            .init_resource::<DevShortcuts>()
            .add_systems(
                Update,
                (
                    handle_level_keys.run_if(in_state(PlayPhase::Running)),
                    advance_after_clear,
                    load_level.run_if(resource_changed::<CurrentLevel>),
                    color_flags,
                )
                    .chain()
                    .run_if(in_state(GameState::Playing)),
            )
            .add_systems(OnEnter(GameState::Playing), reload_current)
            .add_systems(OnExit(GameState::Playing), unload_level)
            .add_systems(FixedUpdate, touch_checkpoints.in_set(PhysicsSet::Interact));
    }
}

/// Center of tile (`col`, `row`) in world px, with row 0 at the bottom.
pub fn tile_center(col: usize, row: usize) -> Vec2 {
    Vec2::new(
        (col as f32 + 0.5) * TILE_SIZE,
        (row as f32 + 0.5) * TILE_SIZE,
    )
}

/// Entering `Playing` always (re)loads, even when the same stage is picked again.
fn reload_current(mut current: ResMut<CurrentLevel>) {
    current.set_changed();
}

fn unload_level(
    mut commands: Commands,
    old: Query<Entity, With<StageEntity>>,
    mut delay: ResMut<ClearDelay>,
) {
    for entity in &old {
        commands.entity(entity).despawn();
    }
    delay.0 = None;
}

/// `R` restarts the stage. `Tab` jumps to the next level file, dev levels such as
/// `sandbox.ron` included, ignoring locks, when [`DevShortcuts`] are on. `Escape` (pause)
/// is handled by `crate::flow`.
fn handle_level_keys(
    mut input: ResMut<InputState>,
    library: Res<LevelLibrary>,
    dev: Res<DevShortcuts>,
    mut current: ResMut<CurrentLevel>,
) {
    if std::mem::take(&mut input.restart_pressed) {
        current.set_changed();
    }
    let skip = std::mem::take(&mut input.next_level_pressed) && dev.0;
    if skip && !library.0.is_empty() {
        current.0 = (current.0 + 1) % library.0.len();
    }
}

/// What the last stage's clear needs to decide on the epilogue.
#[derive(SystemParam)]
struct EpilogueParams<'w> {
    progress: Option<Res<'w, Progress>>,
    playing: ResMut<'w, EpiloguePlaying>,
    scenes: MessageWriter<'w, PlayCutscene>,
}

fn advance_after_clear(
    time: Res<Time>,
    mut cleared: MessageReader<StageCleared>,
    mut delay: ResMut<ClearDelay>,
    library: Res<LevelLibrary>,
    mut current: ResMut<CurrentLevel>,
    mut next_state: ResMut<NextState<GameState>>,
    mut epilogue: EpilogueParams,
) {
    if cleared.read().count() > 0 && delay.0.is_none() {
        info!("stage cleared");
        delay.0 = Some(Timer::from_seconds(CLEAR_DELAY_S, TimerMode::Once));
    }
    if let Some(timer) = delay.0.as_mut()
        && timer.tick(time.delta()).just_finished()
    {
        delay.0 = None;
        let next = library.next_stage(current.0);
        if library.is_stage(current.0) && next == current.0 {
            // The last stage: the game is won, after the epilogue if every page was found
            // (`crate::cutscene::epilogue` goes on to the win screen when it ends).
            let progress = epilogue.progress.as_deref();
            if !start_epilogue(
                &library,
                progress,
                &mut epilogue.playing,
                &mut epilogue.scenes,
            ) {
                next_state.set(GameState::Won);
            }
        } else {
            current.0 = next;
            current.set_changed();
        }
    }
}

/// Level-wide resources that a (re)load rewrites.
#[derive(SystemParam)]
struct LoadTargets<'w> {
    bounds: ResMut<'w, LevelBounds>,
    delay: ResMut<'w, ClearDelay>,
    active: ResMut<'w, ActiveStage>,
    input: ResMut<'w, InputState>,
}

fn load_level(
    mut commands: Commands,
    library: Res<LevelLibrary>,
    current: Res<CurrentLevel>,
    old: Query<Entity, With<StageEntity>>,
    mut targets: LoadTargets,
    tuning: Res<MovementTuning>,
) {
    for entity in &old {
        commands.entity(entity).despawn();
    }
    targets.delay.0 = None;
    // Playtest: a run key held through the stage change sent the wolf straight into the
    // stage 8 fangs, death after death. A stage starts still until the keys are let go.
    targets.input.run_held_off = true;
    let Some(entry) = library.0.get(current.0) else {
        error!("no level to load (index {})", current.0);
        return;
    };
    info!("loading {} ({})", entry.file, entry.level.data.name);
    // Only mark it changed for a new stage, so a restart does not replay the stage banner.
    targets.active.set_if_neq(ActiveStage {
        id: entry.level.data.id,
        name: entry.level.data.name.clone(),
        counted: entry.file.starts_with("stage_"),
        music: entry.level.data.music,
        mood: entry.level.data.mood,
        biome: entry.level.data.biome,
    });
    spawn_level(&mut commands, &mut targets.bounds, &entry.level, &tuning);
}
