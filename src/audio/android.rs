//! Sound in the Android app: the same generated effects and songs the browser build plays
//! through WebAudio (`web.rs`), on an output the game opens itself (`output`). It is opened
//! anew when its device goes (headphones, a Bluetooth speaker) and let go while the player
//! is away. `bevy_audio` is not used: it opens its output once and never again.

mod focus;
mod output;
mod stream;

use std::sync::Arc;
use std::sync::mpsc::Sender;

use bevy::prelude::*;

use super::away::{Away, OutputLost};
use super::link::wants_focus;
use super::music::jukebox::Jukebox;
use super::synth::{render, voice};
use super::voice::{Control, Voice};
use super::{Cue, MUSIC_LEVEL, NowPlaying, Sfx, this_frames_cues};
use crate::level::data::Music;
use output::Output;

/// Every sound the app holds, and the output they play on.
#[derive(Resource)]
pub struct Speaker {
    output: Output,
    /// Indexed by `Cue as usize`.
    cues: Vec<Arc<[f32]>>,
    /// The loaded songs. They all loop all the time; those not on are at volume zero, so
    /// going back to a song never restarts it.
    songs: Vec<LoadedSong>,
}

struct LoadedSong {
    music: Music,
    samples: Arc<[f32]>,
    control: Arc<Control>,
}

impl LoadedSong {
    fn voice(&self) -> Voice {
        Voice::new(self.samples.clone(), true, self.control.clone())
    }
}

/// Renders every cue and starts the focus thread. Songs are made when they are first needed
/// (`sync_music`), the output when the first frame asks for it (`drive_output`).
pub fn setup(mut commands: Commands) {
    let cues = Cue::ALL
        .iter()
        .map(|&cue| render(&voice(cue)).into())
        .collect();
    commands.insert_resource(Speaker {
        output: Output::default(),
        cues,
        songs: Vec::new(),
    });
    commands.insert_resource(FocusLine(focus::start()));
}

/// Keeps the output open while the player is here, and closed while they are away. A new
/// output gets every loaded song again, each where it was.
pub fn drive_output(
    speaker: Option<ResMut<Speaker>>,
    away: Res<Away>,
    time: Res<Time<Real>>,
    mut lost: MessageWriter<OutputLost>,
) {
    let Some(mut speaker) = speaker else {
        return;
    };
    let speaker = &mut *speaker;
    let seen = speaker.output.drive(time.elapsed(), !away.is_away());
    if seen.lost {
        lost.write(OutputLost);
    }
    if seen.fresh {
        for song in &speaker.songs {
            speaker.output.add(song.voice());
        }
    }
}

/// Plays each cue asked for this frame once.
pub fn play(
    sfx: MessageReader<Sfx>,
    settings: Option<Res<crate::settings::Settings>>,
    speaker: Option<Res<Speaker>>,
    away: Res<Away>,
) {
    let cues = this_frames_cues(sfx);
    let gain = settings.map_or(1.0, |s| s.gain());
    let Some(speaker) = speaker else {
        return;
    };
    // A cue that could not be heard now is dropped, not played late.
    if gain <= 0.0 || away.is_away() {
        return;
    }
    for cue in cues {
        if let Some(samples) = speaker.cues.get(cue as usize) {
            let control = Arc::new(Control::default());
            control.set_gain(gain);
            speaker
                .output
                .add(Voice::new(samples.clone(), false, control));
        }
    }
}

/// Follows the music volume setting and what is on screen, and loads and drops songs as the
/// jukebox says.
pub fn sync_music(
    speaker: Option<ResMut<Speaker>>,
    settings: Option<Res<crate::settings::Settings>>,
    playing: NowPlaying,
    mut jukebox: Local<Jukebox>,
) {
    let (Some(mut speaker), Some(settings)) = (speaker, settings) else {
        return;
    };
    let theme = playing.song();
    let gain = settings.music_gain() * MUSIC_LEVEL;
    let change = jukebox.step(theme);
    speaker.songs.retain(|song| {
        let keep = change.drop != Some(song.music);
        if !keep {
            song.control.stop();
        }
        keep
    });
    if let Some((music, samples)) = change.load {
        let song = LoadedSong {
            music,
            samples: samples.into(),
            control: Arc::default(),
        };
        speaker.output.add(song.voice());
        speaker.songs.push(song);
    }
    for song in &speaker.songs {
        let on = song.music == theme;
        song.control.set_gain(if on { gain } else { 0.0 });
    }
}

/// Where to say whether the game wants audio focus.
#[derive(Resource)]
pub struct FocusLine(Sender<bool>);

/// Asks for audio focus and gives it back as the player comes, goes and turns music off.
pub fn hold_focus(
    line: Option<Res<FocusLine>>,
    settings: Option<Res<crate::settings::Settings>>,
    away: Res<Away>,
    mut held: Local<bool>,
) {
    let (Some(line), Some(settings)) = (line, settings) else {
        return;
    };
    let wanted = wants_focus(away.is_away(), settings.music);
    if wanted != *held {
        *held = wanted;
        // Refused only when the focus thread has ended, which it has logged.
        let _ = line.0.send(wanted);
    }
}
