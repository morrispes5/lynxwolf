//! Measures every cue and song, for the things an ear would find unpleasant, since nobody
//! can listen here: `cargo run -q --example loudness`.
//!
//! What the columns say:
//! - `peak`, `dc`, `jump`: largest sample, mean of all samples, largest step from one sample
//!   to the next, all on the rendered samples (full scale is 1.0).
//! - `loud`: K-weighted loudness (the two filters of ITU-R BS.1770) in dB, over windows of
//!   0.4 s taken every 0.1 s. For a song the mean power of the windows within 10 dB of the
//!   mean (the standard's relative gate); for a cue its loudest window, a short cue being
//!   heard as quieter than a long one of the same level.
//! - `phone`: the same after a second-order high-pass at 300 Hz, roughly a phone's speaker.
//! - `low`: share of the energy below 150 Hz, which a phone does not play at all.
//! - `seam`: for a song the step from the last sample to the first; for a cue its first and
//!   last samples, which should both be near zero.
//!
//! Then the mix: each cue against the songs at the default volumes, and the worst sum at
//! full volume (the song's peak and the two or three largest cue peaks all on one sample).

mod measure;

use lynxwolf::audio::music::{render::render, song};
use lynxwolf::audio::synth::{self, SAMPLE_RATE, voice};
use lynxwolf::audio::{Cue, MUSIC_LEVEL};
use lynxwolf::level::data::Music;
use lynxwolf::settings::{MAX_VOLUME, Settings};
use measure::{Numbers, db, measure};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("SONGS          peak   loud  phone    dc  jump   seam  low%");
    let mut songs: Vec<(Music, Numbers)> = Vec::new();
    for music in Music::ALL {
        let n = measure(&render(song(music))?, false);
        println!(
            "{:<12} {:>6.3} {:>6.1} {:>6.1} {:>5.3} {:>5.3} {:>6.4} {:>5.1}",
            format!("{music:?}"),
            n.peak,
            n.loud,
            n.phone,
            n.dc,
            n.jump,
            n.seam,
            n.low * 100.0
        );
        songs.push((music, n));
    }
    let span = |pick: fn(&Numbers) -> f32| {
        let all = songs.iter().map(|(_, n)| pick(n));
        all.clone().fold(f32::MIN, f32::max) - all.fold(f32::MAX, f32::min)
    };
    println!(
        "songs differ by {:.1} dB, on a phone by {:.1} dB\n",
        span(|n| n.loud),
        span(|n| n.phone)
    );

    let defaults = Settings::default();
    let music_db = db(defaults.music_gain() * MUSIC_LEVEL);
    let mid = |pick: fn(&Numbers) -> f32| {
        songs.iter().map(|(_, n)| pick(n)).sum::<f32>() / songs.len() as f32 + music_db
    };
    let (under, under_phone) = (mid(|n| n.loud), mid(|n| n.phone));
    println!(
        "CUES, and over the average song at SOUND {} MUSIC {} (dB)",
        defaults.volume, defaults.music
    );
    println!("cue            peak   loud  phone     dc  jump  start    end  low%  over  phone");
    let mut peaks = Vec::new();
    for cue in Cue::ALL {
        let samples = synth::render(&voice(cue));
        let n = measure(&samples, true);
        let cue_db = db(defaults.gain());
        println!(
            "{:<12} {:>6.3} {:>6.1} {:>6.1} {:>6.3} {:>5.3} {:>6.3} {:>6.3} {:>5.1} {:>5.1} {:>6.1}",
            format!("{cue:?}"),
            n.peak,
            n.loud,
            n.phone,
            n.dc,
            n.jump,
            samples.first().copied().unwrap_or(0.0),
            samples.last().copied().unwrap_or(0.0),
            n.low * 100.0,
            n.loud + cue_db - under,
            n.phone + cue_db - under_phone,
        );
        peaks.push(n.peak);
    }

    let full = Settings {
        volume: MAX_VOLUME,
        music: MAX_VOLUME,
        ..Settings::default()
    };
    peaks.sort_by(|a, b| b.total_cmp(a));
    let song_peak = songs.iter().map(|(_, n)| n.peak).fold(0.0, f32::max);
    println!();
    for cues in [2, 3] {
        let top: f32 = peaks.iter().take(cues).sum();
        let worst = song_peak * full.music_gain() * MUSIC_LEVEL + top * full.gain();
        println!("worst sum at full volume, {cues} cues: {worst:.3} (past 1.0 clips)");
    }
    repeats(Cue::Coin, 0.09);
    repeats(Cue::MenuMove, 0.033);
    println!("sample rate {SAMPLE_RATE} Hz");
    Ok(())
}

/// What a cue asked for again and again adds up to: its copies overlap.
fn repeats(cue: Cue, every_s: f32) {
    let one = synth::render(&voice(cue));
    let step = (every_s * SAMPLE_RATE as f32) as usize;
    let mut sum = vec![0.0f32; step * 20 + one.len()];
    for i in 0..20 {
        for (out, s) in sum.iter_mut().skip(i * step).zip(&one) {
            *out += s;
        }
    }
    let peak = |s: &[f32]| s.iter().fold(0.0f32, |m, x| m.max(x.abs()));
    println!(
        "{cue:?} every {every_s} s: peak {:.3}, one alone {:.3}; {:.0} ms long",
        peak(&sum),
        peak(&one),
        one.len() as f32 * 1000.0 / SAMPLE_RATE as f32
    );
}
