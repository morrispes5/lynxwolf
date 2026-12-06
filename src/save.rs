//! `SavePlugin`: progress and death counts, stored as versioned JSON.
//!
//! The browser build keeps the save in `localStorage` under [`SAVE_KEY`]; the native build
//! uses a file. Every storage call returns a `Result`: blocked storage (private browsing,
//! a full disk) is logged and the game keeps running without saving.

use std::collections::{BTreeMap, BTreeSet};

use bevy::app::AppExit;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::death::DeathCounter;
use crate::level::LevelLibrary;
use crate::sheep::StageCleared;

mod store;

pub use store::{SaveError, SaveStore};

/// localStorage key. The `v1` names the storage slot; the JSON keeps its own version.
pub const SAVE_KEY: &str = "lynxwolf.save.v1";
/// Current save format version. Bump it and add a step to [`decode`] when the format changes.
pub const SAVE_VERSION: u32 = 1;
/// Deaths are saved at most this often, so a death streak does not hammer storage.
const SAVE_COOLDOWN_S: f32 = 2.0;

/// The save file, as in `docs/ARCHITECTURE.md` section 9. Missing fields take their defaults,
/// so a hand-edited or partial save still loads.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(default)]
pub struct SaveData {
    pub version: u32,
    pub unlocked_stage: u32,
    pub deaths_total: u64,
    pub deaths_per_stage: BTreeMap<u32, u32>,
    pub cleared: Vec<u32>,
}

impl Default for SaveData {
    fn default() -> Self {
        Self {
            version: SAVE_VERSION,
            unlocked_stage: 1,
            deaths_total: 0,
            deaths_per_stage: BTreeMap::new(),
            cleared: Vec::new(),
        }
    }
}

/// Encodes a save as JSON.
pub fn encode(data: &SaveData) -> Result<String, SaveError> {
    serde_json::to_string(data).map_err(|e| SaveError::Format(e.to_string()))
}

/// Decodes a save. A save from a newer game version is rejected rather than guessed at.
pub fn decode(text: &str) -> Result<SaveData, SaveError> {
    let data: SaveData =
        serde_json::from_str(text).map_err(|e| SaveError::Format(e.to_string()))?;
    match data.version {
        // Migration steps from older versions go here, oldest first.
        SAVE_VERSION => Ok(data),
        v => Err(SaveError::Version(v)),
    }
}

/// Stages unlocked and cleared. Stage select (M3) reads it.
#[derive(Resource, Clone, Debug, PartialEq, Eq)]
pub struct Progress {
    /// Highest stage id the player may start. Stage 1 is always open.
    pub unlocked_stage: u32,
    pub cleared: BTreeSet<u32>,
}

impl Default for Progress {
    fn default() -> Self {
        Self {
            unlocked_stage: 1,
            cleared: BTreeSet::new(),
        }
    }
}

impl Progress {
    /// Marks `stage` cleared and opens the next one, up to `last_stage`.
    pub fn clear(&mut self, stage: u32, last_stage: u32) {
        self.cleared.insert(stage);
        let next = stage.saturating_add(1).min(last_stage.max(1));
        self.unlocked_stage = self.unlocked_stage.max(next);
    }
}

/// Splits a save into the game's resources. Dev level ids (0) are dropped.
pub fn from_save(data: SaveData) -> (Progress, DeathCounter) {
    let mut per_stage = data.deaths_per_stage;
    per_stage.remove(&0);
    let progress = Progress {
        unlocked_stage: data.unlocked_stage.max(1),
        cleared: data.cleared.into_iter().filter(|&id| id > 0).collect(),
    };
    let counter = DeathCounter {
        per_stage,
        total: data.deaths_total,
    };
    (progress, counter)
}

/// Builds a save from the game's resources. Dev level deaths are not saved.
pub fn to_save(progress: &Progress, counter: &DeathCounter) -> SaveData {
    let mut deaths_per_stage = counter.per_stage.clone();
    deaths_per_stage.remove(&0);
    SaveData {
        version: SAVE_VERSION,
        unlocked_stage: progress.unlocked_stage,
        deaths_total: counter.total,
        deaths_per_stage,
        cleared: progress.cleared.iter().copied().collect(),
    }
}

/// Loads the save when the app is built and writes it back on changes.
pub struct SavePlugin {
    pub store: SaveStore,
}

impl Default for SavePlugin {
    /// localStorage in the browser, a file next to the game natively.
    fn default() -> Self {
        Self {
            store: SaveStore::platform_default(),
        }
    }
}

impl SavePlugin {
    /// Keeps the save in memory only, starting from `initial` (tests use this).
    pub fn in_memory(initial: Option<String>) -> Self {
        Self {
            store: SaveStore::Memory(initial),
        }
    }
}

/// Throttle state for writes.
#[derive(Resource, Debug)]
struct SaveState {
    /// The last JSON written (or loaded). Equal JSON is not written again.
    last_written: Option<String>,
    cooldown: Timer,
    /// Progress or deaths changed since the last write.
    dirty: bool,
    /// Write on the next flush, cooldown or not (stage cleared, app exit).
    urgent: bool,
}

impl Plugin for SavePlugin {
    fn build(&self, app: &mut App) {
        // Load now, not in `Startup`, so every plugin sees the saved counts from frame one.
        let loaded = match self.store.read() {
            Ok(Some(text)) => decode(&text).unwrap_or_else(|err| {
                warn!("save ignored, starting fresh: {err}");
                SaveData::default()
            }),
            Ok(None) => SaveData::default(),
            Err(err) => {
                warn!("save could not be read, starting fresh: {err}");
                SaveData::default()
            }
        };
        let last_written = encode(&loaded).ok();
        let (progress, counter) = from_save(loaded);
        // Start with the cooldown already over, so the first change is written at once.
        let mut cooldown = Timer::from_seconds(SAVE_COOLDOWN_S, TimerMode::Once);
        cooldown.finish();

        app.insert_resource(self.store.clone())
            .insert_resource(progress)
            .insert_resource(counter)
            .insert_resource(SaveState {
                last_written,
                cooldown,
                dirty: false,
                urgent: false,
            })
            .add_systems(Update, record_clear)
            .add_systems(Last, flush_save);
    }
}

fn record_clear(
    mut cleared: MessageReader<StageCleared>,
    library: Res<LevelLibrary>,
    mut progress: ResMut<Progress>,
    mut state: ResMut<SaveState>,
) {
    // Trust the stage in the message, not `ActiveStage`: a level switch in the same frame
    // (Tab, or the next stage loading) must not lose the clear.
    for clear in cleared.read().filter(|c| c.counted) {
        progress.clear(clear.stage, library.last_stage_id());
        state.urgent = true;
    }
}

fn flush_save(
    time: Res<Time>,
    exit: MessageReader<AppExit>,
    progress: Res<Progress>,
    counter: Res<DeathCounter>,
    mut store: ResMut<SaveStore>,
    mut state: ResMut<SaveState>,
) {
    state.cooldown.tick(time.delta());
    if progress.is_changed() || counter.is_changed() {
        state.dirty = true;
    }
    let urgent = state.urgent || !exit.is_empty();
    // Leading-edge throttle: the first change after a quiet spell is written at once, then
    // at most once per cooldown. The page can close without warning, so do not wait longer.
    if !state.dirty || !(urgent || state.cooldown.is_finished()) {
        return;
    }
    let json = match encode(&to_save(&progress, &counter)) {
        Ok(json) => json,
        Err(err) => {
            error!("save not encoded: {err}");
            return;
        }
    };
    state.urgent = false;
    if state.last_written.as_ref() == Some(&json) {
        state.dirty = false;
        return;
    }
    match store.write(&json) {
        Ok(()) => {
            state.last_written = Some(json);
            state.dirty = false;
        }
        // Stay dirty, so the next cooldown tries again.
        Err(err) => warn!("save not written: {err}"),
    }
    state.cooldown.reset();
}

#[cfg(test)]
mod tests;
