//! The dinner epilogue (ROADMAP 7): once every scrapbook page is found, clearing the last
//! stage plays one more scene before the win screen.

use bevy::prelude::*;

use super::PlayCutscene;
use crate::flow::GameState;
use crate::level::LevelLibrary;
use crate::save::Progress;

/// The epilogue's script: `assets/cutscenes/epilogue.ron`.
pub const EPILOGUE_SCENE: &str = "epilogue";

/// True while the epilogue plays, so its end goes on to the win screen instead of back to
/// the stage.
#[derive(Resource, Debug, Default)]
pub struct EpiloguePlaying(pub bool);

/// True when every real stage that has a secret has it in the save. A library with no
/// secrets has no epilogue.
pub fn every_page_found(library: &LevelLibrary, progress: &Progress) -> bool {
    let ids = library.secret_stage_ids();
    !ids.is_empty() && ids.iter().all(|id| progress.secrets.contains(id))
}

/// Called when the last stage is cleared: starts the epilogue and returns true when it is
/// due, so the caller waits for it instead of going straight to the win screen.
pub fn start_epilogue(
    library: &LevelLibrary,
    progress: Option<&Progress>,
    playing: &mut EpiloguePlaying,
    scenes: &mut MessageWriter<PlayCutscene>,
) -> bool {
    if !progress.is_some_and(|p| every_page_found(library, p)) {
        return false;
    }
    playing.0 = true;
    scenes.write(PlayCutscene(EPILOGUE_SCENE.to_owned()));
    true
}

/// When the epilogue's scene ends (or is skipped), the game is won.
pub(super) fn finish_epilogue(
    mut playing: ResMut<EpiloguePlaying>,
    mut next: ResMut<NextState<GameState>>,
) {
    if std::mem::take(&mut playing.0) {
        next.set(GameState::Won);
    }
}
