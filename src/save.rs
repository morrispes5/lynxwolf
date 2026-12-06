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
use crate::settings::Settings;
use crate::sheep::StageCleared;

mod store;

pub use store::{SaveError, SaveStore};

/// localStorage key. The `v1` names the storage slot; the JSON keeps its own version.
pub const SAVE_KEY: &str = "lynxwolf.save.v1";
/// Current save format version. Bump it and add a step to [`migrate`] when the format
/// changes. Version 2 added [`Settings`].
pub const SAVE_VERSION: u32 = 2;
/// After a failed write (storage blocked or full), wait this long before trying again, so a
/// broken store is not hit and logged every frame.
const RETRY_AFTER_S: f32 = 2.0;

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
    pub settings: Settings,
}

impl Default for SaveData {
    fn default() -> Self {
        Self {
            version: SAVE_VERSION,
            unlocked_stage: 1,
            deaths_total: 0,
            deaths_per_stage: BTreeMap::new(),
            cleared: Vec::new(),
            settings: Settings::default(),
        }
    }
}

/// Encodes a save as JSON.
pub fn encode(data: &SaveData) -> Result<String, SaveError> {
    serde_json::to_string(data).map_err(|e| SaveError::Format(e.to_string()))
}

/// Decodes a save, upgrading an older format first. A save from a newer game version is
/// rejected rather than guessed at.
pub fn decode(text: &str) -> Result<SaveData, SaveError> {
    let data: SaveData =
        serde_json::from_str(text).map_err(|e| SaveError::Format(e.to_string()))?;
    migrate(data)
}

/// Brings a save up to [`SAVE_VERSION`], one version at a time, oldest first.
fn migrate(mut data: SaveData) -> Result<SaveData, SaveError> {
    while data.version < SAVE_VERSION {
        data = match data.version {
            // v1 had no settings. `#[serde(default)]` already filled them in with the
            // defaults, so the step only stamps the new version.
            1 => SaveData { version: 2, ..data },
            v => return Err(SaveError::Version(v)),
        };
    }
    match data.version {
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
pub fn from_save(data: SaveData) -> (Progress, DeathCounter, Settings) {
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
    (progress, counter, data.settings)
}

/// Builds a save from the game's resources. Dev level deaths are not saved.
pub fn to_save(progress: &Progress, counter: &DeathCounter, settings: &Settings) -> SaveData {
    let mut deaths_per_stage = counter.per_stage.clone();
    deaths_per_stage.remove(&0);
    SaveData {
        version: SAVE_VERSION,
        unlocked_stage: progress.unlocked_stage,
        deaths_total: counter.total,
        deaths_per_stage,
        cleared: progress.cleared.iter().copied().collect(),
        settings: settings.clone(),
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

/// Write bookkeeping.
#[derive(Resource, Debug)]
struct SaveState {
    /// The last JSON written (or loaded). Equal JSON is not written again.
    last_written: Option<String>,
    /// Runs after a failed write; no new attempt until it is finished.
    retry: Timer,
    /// Progress, deaths or settings changed since the last successful write.
    dirty: bool,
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
        let (progress, counter, settings) = from_save(loaded);
        // Nothing has failed yet, so no wait.
        let mut retry = Timer::from_seconds(RETRY_AFTER_S, TimerMode::Once);
        retry.finish();

        app.insert_resource(self.store.clone())
            .insert_resource(progress)
            .insert_resource(counter)
            .insert_resource(settings)
            .insert_resource(SaveState {
                last_written,
                retry,
                dirty: false,
            })
            .add_systems(Update, record_clear)
            .add_systems(Last, flush_save);
    }
}

fn record_clear(
    mut cleared: MessageReader<StageCleared>,
    library: Res<LevelLibrary>,
    mut progress: ResMut<Progress>,
) {
    // Trust the stage in the message, not `ActiveStage`: a level switch in the same frame
    // (Tab, or the next stage loading) must not lose the clear.
    for clear in cleared.read().filter(|c| c.counted) {
        progress.clear(clear.stage, library.last_stage_id());
    }
}

fn flush_save(
    time: Res<Time>,
    exit: MessageReader<AppExit>,
    progress: Res<Progress>,
    counter: Res<DeathCounter>,
    settings: Res<Settings>,
    mut store: ResMut<SaveStore>,
    mut state: ResMut<SaveState>,
) {
    state.retry.tick(time.delta());
    if progress.is_changed() || counter.is_changed() || settings.is_changed() {
        state.dirty = true;
    }
    // Every change is written in the frame it happens: a browser tab can be reloaded or
    // closed at any moment, and the JSON is about 100 bytes, so throttling saves nothing
    // worth the deaths it loses. Only a failed write waits before trying again.
    if !state.dirty || !(state.retry.is_finished() || !exit.is_empty()) {
        return;
    }
    let json = match encode(&to_save(&progress, &counter, &settings)) {
        Ok(json) => json,
        Err(err) => {
            error!("save not encoded: {err}");
            return;
        }
    };
    if state.last_written.as_ref() == Some(&json) {
        state.dirty = false;
        return;
    }
    match store.write(&json) {
        Ok(()) => {
            state.last_written = Some(json);
            state.dirty = false;
        }
        // Stay dirty, so the write is tried again after the retry wait.
        Err(err) => {
            warn!("save not written: {err}");
            state.retry.reset();
        }
    }
}

#[cfg(test)]
mod tests;
