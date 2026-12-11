//! Sound in the Android app, through `bevy_audio` (AAudio): the same generated effects and
//! themes the browser build plays through WebAudio (`web.rs`).

use bevy::audio::{
    AudioPlayer, AudioSink, AudioSinkPlayback, AudioSource, PlaybackSettings, Volume,
};
use bevy::prelude::*;

use super::synth::{SAMPLE_RATE, render, voice};
use super::wav::wav_bytes;
use super::{Cue, MUSIC_LEVEL, Sfx, music, theme_for, this_frames_cues};
use crate::level::data::Music;

/// Every cue as a sound, indexed by `Cue as usize`.
#[derive(Resource, Debug)]
pub struct Sounds(Vec<Handle<AudioSource>>);

/// A looping theme. Both loop all the time; the one not on is at volume zero, so a switch
/// never restarts a tune.
#[derive(Component, Debug)]
pub struct Theme(Music);

fn source(samples: &[f32]) -> AudioSource {
    AudioSource {
        bytes: wav_bytes(samples, SAMPLE_RATE).into(),
    }
}

/// Renders every cue and starts every theme, silent until the music volume is set.
pub fn setup(mut commands: Commands, mut sources: ResMut<Assets<AudioSource>>) {
    let cues = Cue::ALL
        .iter()
        .map(|&cue| sources.add(source(&render(&voice(cue)))))
        .collect();
    commands.insert_resource(Sounds(cues));
    let themes = [
        (Music::Hunt, &music::HUNT),
        (Music::Hollow, &music::HOLLOW),
        (Music::Ember, &music::EMBER),
    ];
    for (theme, notes) in themes {
        commands.spawn((
            Name::new("Music"),
            Theme(theme),
            AudioPlayer::new(sources.add(source(&music::render(notes)))),
            PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0)),
        ));
    }
}

/// Plays each cue asked for this frame once.
pub fn play(
    mut commands: Commands,
    sfx: MessageReader<Sfx>,
    settings: Option<Res<crate::settings::Settings>>,
    sounds: Option<Res<Sounds>>,
) {
    let cues = this_frames_cues(sfx);
    let gain = settings.map_or(1.0, |s| s.gain());
    let Some(sounds) = sounds else {
        return;
    };
    if gain <= 0.0 {
        return;
    }
    for cue in cues {
        if let Some(sound) = sounds.0.get(cue as usize) {
            commands.spawn((
                AudioPlayer::new(sound.clone()),
                PlaybackSettings::DESPAWN.with_volume(Volume::Linear(gain)),
            ));
        }
    }
}

/// Follows the music volume setting and the stage's theme.
pub fn sync_music(
    settings: Option<Res<crate::settings::Settings>>,
    stage: Option<Res<crate::level::ActiveStage>>,
    state: Option<Res<State<crate::flow::GameState>>>,
    mut themes: Query<(&Theme, &mut AudioSink)>,
    mut last: Local<Option<(Music, u8)>>,
) {
    let Some(settings) = settings else {
        return;
    };
    // A theme's sink appears once its sound is ready; wait for both.
    if themes.iter().count() < 2 {
        return;
    }
    let playing = state.is_some_and(|s| *s.get() == crate::flow::GameState::Playing);
    let theme = theme_for(playing, stage.map_or(Music::Hunt, |s| s.music));
    if *last == Some((theme, settings.music)) {
        return;
    }
    *last = Some((theme, settings.music));
    let gain = settings.music_gain() * MUSIC_LEVEL;
    for (Theme(which), mut sink) in &mut themes {
        let volume = if *which == theme { gain } else { 0.0 };
        sink.set_volume(Volume::Linear(volume));
    }
}
