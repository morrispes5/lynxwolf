//! Every level file, embedded at build time by `build.rs` and parsed once at startup.

use bevy::prelude::*;

use super::data::{Level, parse_level};

include!(concat!(env!("OUT_DIR"), "/levels.rs"));

/// A real stage as the stage select shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StageInfo {
    /// Index into [`LevelLibrary`].
    pub index: usize,
    pub id: u32,
    pub name: String,
}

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
    pub fn first_stage(&self) -> usize {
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
    /// Dev levels (not named `stage_XX`) are skipped.
    pub fn next_stage(&self, index: usize) -> usize {
        self.0
            .iter()
            .enumerate()
            .skip(index + 1)
            .find(|(_, e)| e.file.starts_with("stage_"))
            .map_or(index, |(i, _)| i)
    }
}

impl LevelLibrary {
    /// Real stages (`stage_XX.ron`) in id order.
    pub fn stages(&self) -> Vec<StageInfo> {
        let mut stages: Vec<StageInfo> = self
            .0
            .iter()
            .enumerate()
            .filter(|(_, e)| e.file.starts_with("stage_"))
            .map(|(index, e)| StageInfo {
                index,
                id: e.level.data.id,
                name: e.level.data.name.clone(),
            })
            .collect();
        stages.sort_by_key(|s| s.id);
        stages
    }

    /// Ids of the real stages that hide a secret page, in id order.
    pub fn secret_stage_ids(&self) -> Vec<u32> {
        let mut ids: Vec<u32> = self
            .0
            .iter()
            .filter(|e| e.file.starts_with("stage_") && e.level.data.secret.is_some())
            .map(|e| e.level.data.id)
            .collect();
        ids.sort_unstable();
        ids
    }

    /// True when the level at `index` is a real stage, not a dev level.
    pub fn is_stage(&self, index: usize) -> bool {
        self.0
            .get(index)
            .is_some_and(|e| e.file.starts_with("stage_"))
    }
}
