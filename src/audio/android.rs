//! Sound in the Android app, through `bevy_audio` (AAudio): the same generated effects and
//! songs the browser build plays through WebAudio (`web.rs`).

use bevy::audio::{
    AudioPlayer, AudioSink, AudioSinkPlayback, AudioSource, PlaybackSettings, Volume,
};
use bevy::prelude::*;

use super::away::Away;
use super::music::jukebox::Jukebox;
use super::synth::{SAMPLE_RATE, render, voice};
use super::wav::wav_bytes;
use super::{Cue, MUSIC_LEVEL, NowPlaying, Sfx, this_frames_cues};
use crate::level::data::Music;

/// Every cue as a sound, indexed by `Cue as usize`.
#[derive(Resource, Debug)]
pub struct Sounds(Vec<Handle<AudioSource>>);

/// A looping song. The loaded ones all loop all the time; those not on are at volume zero,
/// so going back to a song never restarts it.
#[derive(Component, Debug)]
pub struct LoadedSong(Music);

fn source(samples: &[f32]) -> AudioSource {
    AudioSource {
        bytes: wav_bytes(samples, SAMPLE_RATE).into(),
    }
}

/// Renders every cue. Songs are made when they are first needed (`sync_music`).
pub fn setup(mut commands: Commands, mut sources: ResMut<Assets<AudioSource>>) {
    let cues = Cue::ALL
        .iter()
        .map(|&cue| sources.add(source(&render(&voice(cue)))))
        .collect();
    commands.insert_resource(Sounds(cues));
}

/// Pauses every sound while the player is away and lets it go on where it was afterwards.
/// The audio thread reads the pause by itself, so it holds when the updates stop.
pub fn hush_while_away(away: Res<Away>, sinks: Query<&AudioSink>) {
    let away = away.is_away();
    for sink in &sinks {
        if away && !sink.is_paused() {
            sink.pause();
        } else if !away && sink.is_paused() {
            sink.play();
        }
    }
}

/// Plays each cue asked for this frame once.
pub fn play(
    mut commands: Commands,
    sfx: MessageReader<Sfx>,
    settings: Option<Res<crate::settings::Settings>>,
    sounds: Option<Res<Sounds>>,
    away: Res<Away>,
) {
    let cues = this_frames_cues(sfx);
    let gain = settings.map_or(1.0, |s| s.gain());
    let Some(sounds) = sounds else {
        return;
    };
    // A cue that could not be heard now is dropped, not played late.
    if gain <= 0.0 || away.is_away() {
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

/// Follows the music volume setting and what is on screen, and loads and drops songs as the
/// jukebox says. A volume is set every frame it differs: a song's sink only appears once
/// its sound is ready.
pub fn sync_music(
    mut commands: Commands,
    mut sources: ResMut<Assets<AudioSource>>,
    settings: Option<Res<crate::settings::Settings>>,
    playing: NowPlaying,
    mut songs: Query<(Entity, &LoadedSong, Option<&mut AudioSink>)>,
    mut jukebox: Local<Jukebox>,
    away: Res<Away>,
) {
    let Some(settings) = settings else {
        return;
    };
    let theme = playing.song();
    let gain = settings.music_gain() * MUSIC_LEVEL;
    let change = jukebox.step(theme);
    for (entity, LoadedSong(music), sink) in &mut songs {
        if change.drop == Some(*music) {
            // The sound asset goes with its last handle.
            commands.entity(entity).despawn();
            continue;
        }
        let volume = Volume::Linear(if *music == theme { gain } else { 0.0 });
        if let Some(mut sink) = sink
            && sink.volume() != volume
        {
            sink.set_volume(volume);
        }
    }
    if let Some((music, samples)) = change.load {
        let mut playback = PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0));
        playback.paused = away.is_away();
        commands.spawn((
            Name::new("Music"),
            LoadedSong(music),
            AudioPlayer::new(sources.add(source(&samples))),
            playback,
        ));
    }
}
