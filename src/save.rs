//! `SavePlugin`: progress and death counts, stored as versioned JSON.
//!
//! The browser build keeps the save in `localStorage` under [`SAVE_KEY`]; the native build
//! uses a file. Every storage call returns a `Result`: blocked storage (private browsing,
//! a full disk) is logged and the game keeps running without saving.

use std::collections::{BTreeMap, BTreeSet};

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::cutscene::SecretFound;
use crate::death::DeathCounter;
use crate::level::LevelLibrary;
use crate::quests::QuestBook;
use crate::run::Records;
use crate::settings::Settings;
use crate::sheep::{CatchMethod, StageCleared};

mod flush;
mod store;

use flush::{SaveState, flush_save};
pub use store::{SaveError, SaveStore};

/// localStorage key. The `v1` names the storage slot; the JSON keeps its own version.
pub const SAVE_KEY: &str = "lynxwolf.save.v1";
/// Current save format version. Bump it and add a step to [`migrate`] when the format
/// changes. Version 2 added [`Settings`]; version 3 added [`Records`] (best runs and the
/// leaderboard nickname); version 4 added the music volume; version 5 added the touch
/// controls' settings; version 6 added the hints switch; version 7 added the wolf's coat;
/// version 8 added the found secrets and the ways each stage was cleared (medals);
/// version 9 added the daily quests and the streak ([`QuestBook`]).
pub const SAVE_VERSION: u32 = 9;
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
    pub records: Records,
    /// Stage ids whose secret page was found.
    pub secrets: Vec<u32>,
    /// The ways each stage has been cleared, by stage id.
    pub catches: BTreeMap<u32, Vec<CatchMethod>>,
    /// Today's quests and the streak (M13). Left out while nothing has been done with it:
    /// the same day rolls the same quests again, and a save is only written when something
    /// happened (tests/progress.rs).
    #[serde(skip_serializing_if = "QuestBook::is_blank")]
    pub quests: QuestBook,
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
            records: Records::default(),
            secrets: Vec::new(),
            catches: BTreeMap::new(),
            quests: QuestBook::default(),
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
            // v2 had no records; the default (no best runs, no nickname) is right.
            2 => SaveData { version: 3, ..data },
            // v3 had one volume for everything. Music starts at that volume, so a player
            // who had muted the game does not hear the new theme.
            3 => {
                let mut data = SaveData { version: 4, ..data };
                data.settings.music = data.settings.volume;
                data
            }
            // v4 had no touch settings; the defaults (medium, not swapped, vibration on)
            // were filled in by `#[serde(default)]`.
            4 => SaveData { version: 5, ..data },
            // v5 had no hints switch; the default (on) was filled in by `#[serde(default)]`.
            5 => SaveData { version: 6, ..data },
            // v6 had no coat; the grey wolf was filled in by `#[serde(default)]`.
            6 => SaveData { version: 7, ..data },
            // v7 had no medals. No secret was found before v8, and the ways old clears
            // used were not kept, so both start empty; a stage's next clear adds its way.
            7 => SaveData { version: 8, ..data },
            // v8 had no quests; `#[serde(default)]` gave an empty book, and the first
            // frame rolls today's quests. The streak starts at zero.
            8 => SaveData { version: 9, ..data },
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
    /// Stage ids whose secret was found.
    pub secrets: BTreeSet<u32>,
    /// The ways each stage has been cleared.
    pub catches: BTreeMap<u32, BTreeSet<CatchMethod>>,
}

impl Default for Progress {
    fn default() -> Self {
        Self {
            unlocked_stage: 1,
            cleared: BTreeSet::new(),
            secrets: BTreeSet::new(),
            catches: BTreeMap::new(),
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
pub fn from_save(data: SaveData) -> (Progress, DeathCounter, Settings, Records) {
    let mut per_stage = data.deaths_per_stage;
    per_stage.remove(&0);
    let progress = Progress {
        unlocked_stage: data.unlocked_stage.max(1),
        cleared: data.cleared.into_iter().filter(|&id| id > 0).collect(),
        secrets: data.secrets.into_iter().filter(|&id| id > 0).collect(),
        catches: data
            .catches
            .into_iter()
            .filter(|(id, _)| *id > 0)
            .map(|(id, ways)| (id, ways.into_iter().collect()))
            .collect(),
    };
    let counter = DeathCounter {
        per_stage,
        total: data.deaths_total,
    };
    let mut records = data.records;
    records.best_runs.remove(&0);
    (progress, counter, data.settings, records)
}

/// Builds a save from the game's resources. Dev level deaths are not saved.
pub fn to_save(
    progress: &Progress,
    counter: &DeathCounter,
    settings: &Settings,
    records: &Records,
) -> SaveData {
    let mut deaths_per_stage = counter.per_stage.clone();
    deaths_per_stage.remove(&0);
    SaveData {
        version: SAVE_VERSION,
        unlocked_stage: progress.unlocked_stage,
        deaths_total: counter.total,
        deaths_per_stage,
        cleared: progress.cleared.iter().copied().collect(),
        settings: settings.clone(),
        records: records.clone(),
        secrets: progress.secrets.iter().copied().collect(),
        catches: progress
            .catches
            .iter()
            .map(|(id, ways)| (*id, ways.iter().copied().collect()))
            .collect(),
        quests: QuestBook::default(),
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
        let quests = loaded.quests.clone();
        let (progress, counter, settings, records) = from_save(loaded);
        // Nothing has failed yet, so no wait.
        let mut retry = Timer::from_seconds(RETRY_AFTER_S, TimerMode::Once);
        retry.finish();

        app.insert_resource(self.store.clone())
            .insert_resource(progress)
            .insert_resource(counter)
            .insert_resource(settings)
            .insert_resource(records)
            .insert_resource(quests)
            .insert_resource(SaveState {
                last_written,
                retry,
                dirty: false,
            })
            .add_systems(Update, (record_clear, record_secret))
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
        progress
            .catches
            .entry(clear.stage)
            .or_default()
            .insert(clear.how);
    }
}

fn record_secret(mut found: MessageReader<SecretFound>, mut progress: ResMut<Progress>) {
    for secret in found.read().filter(|s| s.counted) {
        progress.secrets.insert(secret.stage);
    }
}

#[cfg(test)]
mod tests;
