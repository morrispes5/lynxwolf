//! `AudioPlugin`: short generated sound effects and a looping background theme.
//!
//! Gameplay never calls audio code. It either writes an [`Sfx`] message (jump, bale bounce,
//! menus) or the plugin hears what already happened through public messages and components
//! (deaths, clears, checkpoints, trap and sheep state, see `cues.rs`). Every sound is
//! rendered at startup (effects by `synth.rs`, the theme by `music.rs`), so the game ships
//! no audio files.
//!
//! The browser build plays through WebAudio (`web.rs`). The native build is silent: it is
//! for quick iteration and tests, and leaving `bevy_audio` out keeps ALSA out of CI.

pub mod cues;
pub mod music;
pub mod synth;
#[cfg(target_arch = "wasm32")]
mod web;

use bevy::prelude::*;

use crate::death::PlayerDied;
use crate::sheep::StageCleared;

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
}

impl Cue {
    pub const ALL: [Cue; 15] = [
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
            .add_systems(Update, sync_music_volume);
    }
}

/// The theme sits under the effects: this share of the player's volume.
pub const MUSIC_LEVEL: f32 = 0.35;

/// Follows the volume setting (0 mutes the music too).
#[cfg(target_arch = "wasm32")]
fn sync_music_volume(
    settings: Option<Res<crate::settings::Settings>>,
    audio: Option<NonSend<web::WebAudio>>,
) {
    let (Some(settings), Some(audio)) = (settings, audio) else {
        return;
    };
    if settings.is_changed() || audio.is_added() {
        audio.set_music_gain(settings.gain() * MUSIC_LEVEL);
    }
}

/// Plays each cue asked for this frame once: three spikes popping together are one sound.
#[cfg(target_arch = "wasm32")]
fn play(
    mut sfx: MessageReader<Sfx>,
    settings: Option<Res<crate::settings::Settings>>,
    audio: Option<NonSend<web::WebAudio>>,
) {
    let mut cues: Vec<Cue> = sfx.read().map(|s| s.0).collect();
    let Some(audio) = audio else {
        return;
    };
    cues.sort_by_key(|c| *c as u8);
    cues.dedup();
    let gain = settings.map_or(1.0, |s| s.gain());
    for cue in cues {
        audio.play(cue, gain);
    }
}

/// Native builds are silent; the cues are still read so they do not pile up.
#[cfg(not(target_arch = "wasm32"))]
fn play(mut sfx: MessageReader<Sfx>) {
    for Sfx(cue) in sfx.read() {
        trace!("sfx {cue:?}");
    }
}
