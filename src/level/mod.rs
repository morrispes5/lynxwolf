//! `LevelPlugin`: loads stages from `assets/levels/*.ron`, spawns them, and reloads them on
//! restart or after the sheep is caught.

pub mod ascii;
pub mod checkpoint;
pub mod data;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::config::{TILE_SIZE, palette};
use crate::physics::{PhysicsSet, Position, Solid};
use crate::player::input::InputState;
use crate::player::{spawn_player, tuning::MovementTuning};
use crate::sheep::{StageCleared, spawn_sheep};
use crate::traps::{TrapPlacement, spawn_trap};
use checkpoint::{color_flags, spawn_checkpoint, touch_checkpoints};
use data::{Level, parse_level};

include!(concat!(env!("OUT_DIR"), "/levels.rs"));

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

/// One embedded level file that parsed and passed validation.
#[derive(Debug)]
pub struct LibraryEntry {
    pub file: &'static str,
    pub level: Level,
}

/// All playable levels, parsed once at startup (we never re-read files on a reset).
#[derive(Resource, Debug, Default)]
pub struct LevelLibrary(pub Vec<LibraryEntry>);

impl LevelLibrary {
    /// Parses every embedded level. Broken files are logged and left out, so one bad
    /// file cannot take the whole game down. `tests/level_parse.rs` keeps them from shipping.
    pub fn load() -> Self {
        let mut entries = Vec::new();
        for (file, text) in LEVEL_FILES {
            match parse_level(text) {
                Ok(level) => entries.push(LibraryEntry { file, level }),
                Err(err) => error!("level {file} skipped: {err}"),
            }
        }
        Self(entries)
    }

    /// Index of the first real stage (a `stage_XX.ron` file), if any.
    fn first_stage(&self) -> usize {
        self.0
            .iter()
            .position(|e| e.file.starts_with("stage_"))
            .unwrap_or(0)
    }

    /// Highest stage id in the library: clearing it finishes the game.
    pub fn last_stage_id(&self) -> u32 {
        self.0
            .iter()
            .filter(|e| e.file.starts_with("stage_"))
            .map(|e| e.level.data.id)
            .max()
            .unwrap_or(1)
    }

    /// The stage after `index`, or `index` itself when it is the last one.
    /// Dev levels (not named `stage_XX`) are skipped. Real progression comes in M3.
    fn next_stage(&self, index: usize) -> usize {
        self.0
            .iter()
            .enumerate()
            .skip(index + 1)
            .find(|(_, e)| e.file.starts_with("stage_"))
            .map_or(index, |(i, _)| i)
    }
}

/// The level on screen, by its id from the level file. Death counting, saves, and the HUD
/// read it; only `LevelPlugin` writes it.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct ActiveStage {
    pub id: u32,
    pub name: String,
    /// True for real stages (`stage_XX.ron`). Dev levels such as the sandbox do not count
    /// toward the total deaths or the save file.
    pub counted: bool,
}

/// Index into [`LevelLibrary`] of the level being played. Changing it (or marking it
/// changed) reloads the level.
#[derive(Resource, Debug, Default, Clone, Copy)]
pub struct CurrentLevel(pub usize);

/// Counts down from the catch to loading the next stage.
#[derive(Resource, Debug, Default)]
struct ClearDelay(Option<Timer>);

/// Seconds between catching the sheep and the next stage.
const CLEAR_DELAY_S: f32 = 1.5;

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
            .add_systems(
                Update,
                (
                    handle_level_keys,
                    advance_after_clear,
                    load_level.run_if(resource_changed::<CurrentLevel>),
                    color_flags,
                )
                    .chain(),
            )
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

/// `R` restarts the stage. `Tab` jumps to the next level file, including dev levels such as
/// `sandbox.ron`; it is a stand-in until the M3 stage select.
fn handle_level_keys(
    mut input: ResMut<InputState>,
    library: Res<LevelLibrary>,
    mut current: ResMut<CurrentLevel>,
) {
    if std::mem::take(&mut input.restart_pressed) {
        current.set_changed();
    }
    if std::mem::take(&mut input.next_level_pressed) && !library.0.is_empty() {
        current.0 = (current.0 + 1) % library.0.len();
    }
}

fn advance_after_clear(
    time: Res<Time>,
    mut cleared: MessageReader<StageCleared>,
    mut delay: ResMut<ClearDelay>,
    library: Res<LevelLibrary>,
    mut current: ResMut<CurrentLevel>,
) {
    if cleared.read().count() > 0 && delay.0.is_none() {
        info!("stage cleared");
        delay.0 = Some(Timer::from_seconds(CLEAR_DELAY_S, TimerMode::Once));
    }
    if let Some(timer) = delay.0.as_mut()
        && timer.tick(time.delta()).just_finished()
    {
        delay.0 = None;
        current.0 = library.next_stage(current.0);
        // Reload even when this was the last stage.
        current.set_changed();
    }
}

/// Level-wide resources that a (re)load rewrites.
#[derive(SystemParam)]
struct LoadTargets<'w> {
    bounds: ResMut<'w, LevelBounds>,
    delay: ResMut<'w, ClearDelay>,
    active: ResMut<'w, ActiveStage>,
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
    });
    spawn_level(&mut commands, &mut targets.bounds, &entry.level, &tuning);
}

fn spawn_level(
    commands: &mut Commands,
    bounds: &mut LevelBounds,
    level: &Level,
    tuning: &MovementTuning,
) {
    let layout = &level.layout;
    let size = Vec2::new(layout.width as f32, layout.height as f32) * TILE_SIZE;
    *bounds = LevelBounds {
        min: Vec2::ZERO,
        max: size,
    };

    commands.spawn((
        Name::new("Sky"),
        StageEntity,
        Sprite::from_color(palette::NIGHT_FOG, size),
        Transform::from_translation((size / 2.0).extend(-10.0)),
    ));

    for run in &layout.solids {
        let run_size = Vec2::new(run.len as f32 * TILE_SIZE, TILE_SIZE);
        let left = tile_center(run.col, run.row) - Vec2::new(TILE_SIZE / 2.0, 0.0);
        let center = left + Vec2::new(run_size.x / 2.0, 0.0);
        commands.spawn((
            Name::new("Ground"),
            StageEntity,
            Solid {
                half: run_size / 2.0,
            },
            Position(center),
            Sprite::from_color(palette::STONE, run_size),
            Transform::from_translation(center.extend(0.0)),
        ));
    }

    for &(col, row) in &layout.checkpoints {
        spawn_checkpoint(commands, tile_center(col, row), tuning.hitbox.y / 2.0);
    }

    for trap in &level.data.traps {
        let (col, row) = level.from_top(trap.at);
        spawn_trap(
            commands,
            TrapPlacement {
                kind: trap.kind,
                telegraph: trap.telegraph,
                reset: trap.reset,
                first_tile: tile_center(col, row),
                width: trap.width,
            },
        );
    }

    let (col, row) = level.from_top(level.data.sheep.at);
    spawn_sheep(commands, level.data.sheep.kind, tile_center(col, row));

    // The wolf stands with its feet on the bottom of the spawn tile.
    let (col, row) = layout.spawn;
    let feet = tile_center(col, row) - Vec2::new(0.0, TILE_SIZE / 2.0);
    let spawn = feet + Vec2::new(0.0, tuning.hitbox.y / 2.0);
    let player = spawn_player(commands, spawn, tuning);
    commands.entity(player).insert(StageEntity);
}
