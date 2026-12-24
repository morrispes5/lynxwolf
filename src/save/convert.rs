//! Between the save file and the game's resources.

use super::{Progress, SAVE_VERSION, SaveData};
use crate::death::DeathCounter;
use crate::quests::QuestBook;
use crate::run::Records;
use crate::settings::{Settings, WolfSkin};
use crate::shop::Purse;

/// Splits a save into the game's resources. Dev level ids (0) are dropped.
pub fn from_save(data: SaveData) -> (Progress, DeathCounter, Settings, Records) {
    let mut per_stage = data.deaths_per_stage;
    per_stage.remove(&0);
    let progress = Progress {
        unlocked_stage: data.unlocked_stage.max(1),
        cleared: data.cleared.into_iter().filter(|&id| id > 0).collect(),
        secrets: data.secrets.into_iter().filter(|&id| id > 0).collect(),
        coats: data
            .coats
            .into_iter()
            .filter(|c| *c != WolfSkin::Grey)
            .collect(),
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
    if !records.player_name.is_empty() {
        records.player_name =
            lynxwolf_api::rules::normalize_nickname(&records.player_name).unwrap_or_default();
    }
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
        coats: progress.coats.iter().copied().collect(),
        catches: progress
            .catches
            .iter()
            .map(|(id, ways)| (*id, ways.iter().copied().collect()))
            .collect(),
        quests: QuestBook::default(),
        purse: Purse::default(),
    }
}
