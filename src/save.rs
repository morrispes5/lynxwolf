//! `SavePlugin`: progress and death counts, stored as versioned JSON.
//!
//! The browser build keeps the save in `localStorage` under [`SAVE_KEY`]; the native build
//! uses a file. Every storage call returns a `Result`: blocked storage (private browsing,
//! a full disk) is logged and the game keeps running without saving.

use std::collections::{BTreeMap, BTreeSet};

use bevy::prelude::*;
use bevy::window::AppLifecycle;
use serde::{Deserialize, Serialize};

use crate::cutscene::SecretFound;
use crate::level::LevelLibrary;
use crate::quests::QuestBook;
use crate::run::Records;
use crate::settings::{Settings, WolfSkin};
use crate::sheep::{CatchMethod, StageCleared};
use crate::shop::Purse;

mod aside;
pub mod backup;
mod catch_up;
mod convert;
mod flush;
mod salvage;
mod store;
pub(crate) mod transfer;

pub use convert::{from_save, to_save};

use flush::{SaveState, flush_save};
pub use store::{SaveError, SaveStore};

/// localStorage key. The `v1` names the storage slot; the JSON keeps its own version.
pub const SAVE_KEY: &str = "lynxwolf.save.v1";
/// Current save format version. Bump it and add a step to [`migrate`] when the format
/// changes. Version 2 added [`Settings`]; version 3 added [`Records`] (best runs and the
/// leaderboard nickname); version 4 added the music volume; version 5 added the touch
/// controls' settings; version 6 added the hints switch; version 7 added the wolf's coat;
/// version 8 added the found secrets and the ways each stage was cleared (medals);
/// version 9 added the daily quests and the streak ([`QuestBook`]); version 10 added the
/// owned coats (M17); version 11 added the coins and what they bought ([`Purse`], M18);
/// version 12 added the streak rewards' paid day and the quest kinds of coins and coats.
/// Version 13 added an optional local player name, separate from the leaderboard.
/// Version 14 adds the local trophy counters in records.feats.
pub const SAVE_VERSION: u32 = 14;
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
    /// Coats won from their totems (M17). The grey wolf is always owned and never listed.
    pub coats: Vec<WolfSkin>,
    /// Coins and what they bought (M18). Left out while no coin was ever earned.
    #[serde(skip_serializing_if = "Purse::is_blank")]
    pub purse: Purse,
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
            coats: Vec::new(),
            purse: Purse::default(),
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
            // v9 let every coat be worn. From v10 a coat is won from its totem, so every
            // player starts again in the grey wolf with no coat owned (owner's choice,
            // 13 Dec 2026).
            9 => {
                let mut data = SaveData {
                    version: 10,
                    ..data
                };
                data.settings.skin = WolfSkin::Grey;
                data.coats.clear();
                data
            }
            // v10 had no coins. The purse starts empty, and `shop::pay_progress` pays for
            // the clears and pages already in the save on the first frame.
            10 => SaveData {
                version: 11,
                ..data
            },
            // v11 had no streak rewards. A streak already past a paying length is not paid
            // after the fact; the next length pays as for anyone. The step also keeps an
            // older build from reading the new quest kinds.
            11 => SaveData {
                version: 12,
                ..data
            },
            // Keep the existing board nickname private to that screen.
            12 => SaveData {
                version: 13,
                ..data
            },
            // Old saves retain all derived trophies. No guess at the order of past clears.
            13 => SaveData {
                version: 14,
                ..data
            },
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
    /// Coats won from their totems (M17), never the grey wolf.
    pub coats: BTreeSet<WolfSkin>,
}

impl Default for Progress {
    fn default() -> Self {
        Self {
            unlocked_stage: 1,
            cleared: BTreeSet::new(),
            secrets: BTreeSet::new(),
            catches: BTreeMap::new(),
            coats: BTreeSet::new(),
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

    /// True for the grey wolf and every coat whose totem was found.
    pub fn owns(&self, coat: WolfSkin) -> bool {
        coat == WolfSkin::Grey || self.coats.contains(&coat)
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
        let loaded = aside::load(&self.store);
        let last_written = encode(&loaded).ok();
        let quests = loaded.quests.clone();
        let purse = loaded.purse.clone().check();
        let (progress, counter, settings, records) = from_save(loaded);
        // Nothing has failed yet, so no wait.
        let mut retry = Timer::from_seconds(RETRY_AFTER_S, TimerMode::Once);
        retry.finish();

        app.insert_resource(self.store.clone())
            .insert_resource(backup::Previous(self.store.previous()))
            .insert_resource(progress)
            .insert_resource(counter)
            .insert_resource(settings)
            .insert_resource(records)
            .insert_resource(quests)
            .insert_resource(purse)
            .insert_resource(SaveState {
                last_written,
                retry,
                dirty: false,
            })
            .add_systems(Startup, catch_up::open_added_stages)
            // The window plugin adds it too; headless tests have none.
            .add_message::<AppLifecycle>()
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
