//! Opens the stages that were added after a player finished the game as it then was.

use bevy::prelude::*;

use super::Progress;
use crate::level::LevelLibrary;

/// A clear opens the next stage only if that stage exists then, so whoever cleared the last
/// stage of an older build found the next act locked. The clear is still in the save: open
/// what comes after it.
pub(super) fn open_added_stages(
    library: Option<Res<LevelLibrary>>,
    progress: Option<ResMut<Progress>>,
) {
    let (Some(library), Some(mut progress)) = (library, progress) else {
        return;
    };
    let last = library.last_stage_id();
    // An id past the last stage is not a clear of this game (a hand-edited save).
    let Some(&furthest) = progress.cleared.range(..=last).next_back() else {
        return;
    };
    let next = furthest.saturating_add(1).min(last);
    // Compared first: a write would save the game.
    if next > progress.unlocked_stage {
        progress.unlocked_stage = next;
    }
}
