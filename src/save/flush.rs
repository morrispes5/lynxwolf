//! Writing the save: every change is stored in the frame it happens, and a failed write is
//! retried after a short wait, or at once when the app is about to be put away.

use bevy::app::AppExit;
use bevy::prelude::*;
use bevy::window::AppLifecycle;

use super::{Progress, SaveData, SaveStore, encode, to_save};
use crate::death::DeathCounter;
use crate::quests::QuestBook;
use crate::run::Records;
use crate::settings::Settings;
use crate::shop::Purse;

/// Write bookkeeping.
#[derive(Resource, Debug)]
pub(super) struct SaveState {
    /// The last JSON written (or loaded). Equal JSON is not written again.
    pub(super) last_written: Option<String>,
    /// Runs after a failed write; no new attempt until it is finished.
    pub(super) retry: Timer,
    /// Progress, deaths or settings changed since the last successful write.
    pub(super) dirty: bool,
}

/// Everything that goes into the save file.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Saved<'w> {
    progress: Res<'w, Progress>,
    counter: Res<'w, DeathCounter>,
    settings: Res<'w, Settings>,
    records: Res<'w, Records>,
    quests: Res<'w, QuestBook>,
    purse: Res<'w, Purse>,
}

impl Saved<'_> {
    fn changed(&self) -> bool {
        self.progress.is_changed()
            || self.counter.is_changed()
            || self.settings.is_changed()
            || self.records.is_changed()
            || self.quests.is_changed()
            || self.purse.is_changed()
    }

    fn data(&self) -> SaveData {
        let mut data = to_save(&self.progress, &self.counter, &self.settings, &self.records);
        data.quests = self.quests.clone();
        data.purse = self.purse.clone();
        data
    }
}

pub(super) fn flush_save(
    // Real time: the game's clock stands still in pause and in a cutscene, and a tab is
    // often closed from there.
    time: Res<Time<Real>>,
    exit: MessageReader<AppExit>,
    mut lifecycle: MessageReader<AppLifecycle>,
    saved: Saved,
    mut store: ResMut<SaveStore>,
    mut state: ResMut<SaveState>,
) {
    state.retry.tick(time.delta());
    if saved.changed() {
        state.dirty = true;
    }
    // Every change is written in the frame it happens: a browser tab can be reloaded or
    // closed at any moment, and the JSON is about 100 bytes, so throttling saves nothing
    // worth the deaths it loses. Only a failed write waits before trying again.
    // A suspended phone app may be ended without running again: no waiting then.
    let leaving = lifecycle
        .read()
        .any(|l| matches!(l, AppLifecycle::WillSuspend | AppLifecycle::Suspended))
        || !exit.is_empty();
    if !state.dirty || !(state.retry.is_finished() || leaving) {
        return;
    }
    let json = match encode(&saved.data()) {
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
