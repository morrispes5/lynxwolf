//! `AudioPlugin`: short generated sound effects and looping background songs.
//!
//! Gameplay never calls audio code. It either writes an [`Sfx`] message (jump, bale bounce,
//! menus) or the plugin hears what already happened through public messages and components
//! (deaths, clears, checkpoints, trap and sheep state, see `cues.rs`). Every sound is made
//! in code: the effects at startup by `synth.rs`, each song by `music/` when it is first
//! needed, one bar a frame. The game ships no audio files.
//!
//! The browser build plays through WebAudio (`web.rs`), the Android app through an output of
//! its own (`android.rs`), let go while the player is away (`away.rs`). The desktop build is
//! silent: it is for quick iteration and tests, and leaving audio libraries out there keeps
//! ALSA out of CI.

#[cfg(target_os = "android")]
mod android;
pub mod away;
pub mod cues;
pub mod effects;
#[cfg(any(target_os = "android", test))]
pub mod link;
pub mod music;
pub mod synth;
#[cfg(any(target_os = "android", test))]
pub mod voice;
pub mod wav;
#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(target_os = "android")]
use android::play;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::death::PlayerDied;
use crate::flow::{GameState, Overlay, ShopMenu};
use crate::level::ActiveStage;
use crate::level::data::Music;
use crate::sheep::StageCleared;
use crate::shop::Purse;

/// Every sound effect in the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cue {
    Jump,
    /// Launched by a hay bale, or bounced off a stomped wolf in sheep's skin.
    Bounce,
    Death,
    Checkpoint,
    Clear,
    /// The sheep's trick: it bolts, or the plush decoy is touched.
    Bleat,
    /// A wolf in sheep's skin shows its teeth.
    Growl,
    /// Warning creak: turf about to give, a crate or gate about to drop.
    Creak,
    /// The drip before the fangs.
    Drop,
    /// Something heavy lands or shuts.
    Slam,
    Crumble,
    Spike,
    /// Fog swallows the wolf.
    Whoosh,
    MenuMove,
    MenuPick,
    /// A lever flips.
    Click,
    /// A bell is rung.
    Ring,
    /// A secret is found.
    Secret,
    /// A coin is taken.
    Coin,
    /// Something is bought in the shop.
    Buy,
    /// The wolf goes through a burrow.
    Dig,
}

impl Cue {
    pub const ALL: [Cue; 21] = [
        Cue::Jump,
        Cue::Bounce,
        Cue::Death,
        Cue::Checkpoint,
        Cue::Clear,
        Cue::Bleat,
        Cue::Growl,
        Cue::Creak,
        Cue::Drop,
        Cue::Slam,
        Cue::Crumble,
        Cue::Spike,
        Cue::Whoosh,
        Cue::MenuMove,
        Cue::MenuPick,
        Cue::Click,
        Cue::Ring,
        Cue::Secret,
        Cue::Coin,
        Cue::Buy,
        Cue::Dig,
    ];
}

/// Asks for a sound. Plugins that write it register it themselves (`add_message` is
/// idempotent), so they keep working in test apps without the audio plugin.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sfx(pub Cue);

/// Turns game events into sounds and plays them.
pub struct AudioPlugin;

impl Plugin for AudioPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Sfx>()
            .add_message::<PlayerDied>()
            .add_message::<StageCleared>()
            .add_plugins(away::plugin)
            .add_systems(
                Update,
                (
                    (
                        cues::on_death,
                        cues::on_clear,
                        cues::on_checkpoint,
                        cues::on_traps,
                        cues::on_sheep,
                    ),
                    play,
                )
                    .chain(),
            );
        #[cfg(target_arch = "wasm32")]
        app.add_systems(Startup, web::setup)
            .add_systems(Update, sync_music);
        #[cfg(target_os = "android")]
        app.add_systems(Startup, android::setup).add_systems(
            Update,
            (
                android::drive_output,
                android::sync_music,
                android::hold_focus,
            ),
        );
    }
}

/// The music sits under the effects: this share of the music volume setting. Songs are
/// brought to one loudness when they are rendered (`music::render::TARGET_RMS`); at this
/// level of 0.41 they were as loud as the loops they replaced (measured in LUFS), before
/// songs and cues were turned down together by [`synth::HEADROOM`].
pub const MUSIC_LEVEL: f32 = 0.41 * synth::HEADROOM;

/// What decides the song: the screen that is up, the stage, the shop and the purse.
#[derive(SystemParam)]
pub struct NowPlaying<'w> {
    state: Option<Res<'w, State<GameState>>>,
    overlay: Option<Res<'w, State<Overlay>>>,
    stage: Option<Res<'w, ActiveStage>>,
    menu: Option<Res<'w, ShopMenu>>,
    purse: Option<Res<'w, Purse>>,
}

impl NowPlaying<'_> {
    /// The song that belongs to what is on screen now.
    pub fn song(&self) -> Music {
        let playing = self
            .state
            .as_ref()
            .is_some_and(|s| *s.get() == GameState::Playing);
        let shop = self
            .overlay
            .as_ref()
            .is_some_and(|o| *o.get() == Overlay::Shop);
        song_for(
            playing.then(|| self.stage.as_ref().map_or(Music::default(), |s| s.music)),
            shop.then(|| self.menu.as_ref().map_or(Music::Den, |m| m.song())),
            self.purse.as_ref().and_then(|p| p.song),
        )
    }
}

/// The stage's own song while a stage is played, the shop's while it is open, and in the
/// other menus the one the player chose for the title, or else the main theme.
pub fn song_for(stage: Option<Music>, shop: Option<Music>, chosen: Option<Music>) -> Music {
    stage.or(shop).or(chosen).unwrap_or(Music::Moonrise)
}

/// Follows the music volume setting and what is on screen. While a new song is being
/// rendered the old one fades out, so the change is heard at once.
#[cfg(target_arch = "wasm32")]
fn sync_music(
    settings: Option<Res<crate::settings::Settings>>,
    playing: NowPlaying,
    audio: Option<NonSendMut<web::WebAudio>>,
    mut jukebox: Local<music::jukebox::Jukebox>,
    mut last: Local<Option<(Music, u8)>>,
) {
    let (Some(settings), Some(mut audio)) = (settings, audio) else {
        return;
    };
    // A muted player's browser does not have to render songs.
    if settings.music == 0 && last.is_none() {
        return;
    }
    let theme = playing.song();
    let change = jukebox.step(theme);
    if let Some(old) = change.drop {
        audio.drop_music(old);
    }
    let loaded = change.load.is_some();
    if let Some((music, samples)) = change.load {
        audio.load_music(music, &samples);
    }
    if loaded || *last != Some((theme, settings.music)) {
        *last = Some((theme, settings.music));
        audio.set_music(theme, settings.music_gain() * MUSIC_LEVEL);
    }
}

/// Plays each cue asked for this frame once: three spikes popping together are one sound.
#[cfg(target_arch = "wasm32")]
fn play(
    sfx: MessageReader<Sfx>,
    settings: Option<Res<crate::settings::Settings>>,
    audio: Option<NonSend<web::WebAudio>>,
) {
    let cues = this_frames_cues(sfx);
    let Some(audio) = audio else {
        return;
    };
    let gain = settings.map_or(1.0, |s| s.gain());
    for cue in cues {
        audio.play(cue, gain);
    }
}

/// The cues asked for this frame, each once: three spikes popping together are one sound.
/// Always reads them all, so they do not pile up when there is no sound.
fn this_frames_cues(mut sfx: MessageReader<Sfx>) -> Vec<Cue> {
    let mut cues: Vec<Cue> = sfx.read().map(|s| s.0).collect();
    cues.sort_by_key(|c| *c as u8);
    cues.dedup();
    cues
}

/// Desktop builds are silent; the cues are still read so they do not pile up.
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
fn play(sfx: MessageReader<Sfx>) {
    for cue in this_frames_cues(sfx) {
        trace!("sfx {cue:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menus_play_the_main_theme_and_stages_their_own() {
        for music in Music::ALL {
            assert_eq!(song_for(Some(music), None, None), music);
            assert_eq!(song_for(None, Some(music), None), music);
            assert_eq!(song_for(None, None, Some(music)), music);
            // The title's song never replaces a stage's.
            assert_eq!(song_for(Some(music), None, Some(Music::Frost)), music);
        }
        assert_eq!(song_for(None, None, None), Music::Moonrise);
    }
}
