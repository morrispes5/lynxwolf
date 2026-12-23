//! What can be measured about how the game sounds: songs as loud as each other, the cues
//! that matter for play over the music, nothing past full scale, no clicks. It measures as
//! `examples/loudness.rs` does.

#[path = "../examples/measure/mod.rs"]
mod measure;

use lynxwolf::audio::music::{render::render, song};
use lynxwolf::audio::synth::{self, voice};
use lynxwolf::audio::{Cue, MUSIC_LEVEL};
use lynxwolf::level::data::Music;
use lynxwolf::settings::{MAX_VOLUME, Settings};
use measure::{Numbers, db, measure};

fn cue(cue: Cue) -> Numbers {
    measure(&synth::render(&voice(cue)), true)
}

/// One test for all that needs the songs, so that they are rendered once.
#[test]
fn songs_are_even_and_leave_room_for_the_cues() {
    let songs: Vec<(Music, Numbers)> = Music::ALL
        .into_iter()
        .map(|m| (m, measure(&render(song(m)).unwrap(), false)))
        .collect();
    let span = |pick: fn(&Numbers) -> f32| {
        let all = songs.iter().map(|(_, n)| pick(n));
        all.clone().fold(f32::MIN, f32::max) - all.fold(f32::MAX, f32::min)
    };
    assert!(span(|n| n.loud) < 2.0, "{}", span(|n| n.loud));
    assert!(span(|n| n.phone) < 2.5, "on a phone {}", span(|n| n.phone));
    for (music, n) in &songs {
        assert!(n.seam < 0.05 && n.seam < n.jump, "{music:?}: {n:?}");
        assert!(n.dc.abs() < 0.01, "{music:?}: {n:?}");
        // Most of a song has to be where a small speaker plays it.
        assert!(n.low < 0.5, "{music:?}: {n:?}");
    }

    // Full volume: a song and the two loudest cues, all peaking on one sample.
    let mut peaks: Vec<f32> = Cue::ALL.into_iter().map(|c| cue(c).peak).collect();
    peaks.sort_by(|a, b| b.total_cmp(a));
    let full = Settings {
        volume: MAX_VOLUME,
        music: MAX_VOLUME,
        ..Settings::default()
    };
    let song_peak = songs.iter().map(|(_, n)| n.peak).fold(0.0, f32::max);
    let worst = song_peak * full.music_gain() * MUSIC_LEVEL + (peaks[0] + peaks[1]) * full.gain();
    assert!(worst <= 1.0, "{worst} clips");

    // Default volumes: what warns or tells the player something is over the music.
    let defaults = Settings::default();
    let music = songs.iter().map(|(_, n)| n.loud).sum::<f32>() / songs.len() as f32
        + db(defaults.music_gain() * MUSIC_LEVEL);
    for matters in [
        Cue::Jump,
        Cue::Death,
        Cue::Checkpoint,
        Cue::Clear,
        Cue::Bleat,
        Cue::Growl,
        Cue::Creak,
        Cue::Drop,
        Cue::Slam,
        Cue::Spike,
        Cue::Coin,
    ] {
        let over = cue(matters).loud + db(defaults.gain()) - music;
        assert!(over > 1.5, "{matters:?} is {over} dB over the music");
    }
}

#[test]
fn cues_start_and_end_at_rest() {
    for c in Cue::ALL {
        let samples = synth::render(&voice(c));
        let first = samples.first().copied().unwrap();
        let last = samples.last().copied().unwrap();
        assert!(
            first.abs() < 0.01 && last.abs() < 0.01,
            "{c:?}: {first} {last}"
        );
        assert!(cue(c).dc.abs() < 0.01, "{c:?}");
    }
}
