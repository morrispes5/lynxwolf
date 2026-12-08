//! The background theme: an eight-bar loop in D minor at 112 BPM, a bell melody over a
//! pulsing bass, a soft pad and an offbeat tick. It is rendered at startup like the sound
//! effects, so the game ships no music file and nothing has to be downloaded.
//!
//! The tune was composed for Lynxwolf (first as a script in the art and music pull request,
//! see `assets/CREDITS.md`) and is kept here as data. Every note ends inside its bar and the
//! pad runs a whole number of cycles, so the loop has no seam.

use std::f32::consts::TAU;

use super::synth::SAMPLE_RATE;

const BPM: f32 = 112.0;
const BEAT_S: f32 = 60.0 / BPM;
const BAR_S: f32 = 4.0 * BEAT_S;
/// Length of the loop: the bass line once, the melody phrase twice.
pub const BARS: usize = 8;
/// Short fade at the end of every note, so a cut note does not click.
const RELEASE_S: f32 = 0.008;

/// How a melody note sounds.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Tone {
    /// Slower decay with a slightly sharp octave: a small bell.
    Bell,
    /// Faster decay with a twelfth: a plucked string.
    Pluck,
}

#[derive(Clone, Copy, Debug)]
struct Note {
    midi: u8,
    /// Start and length inside the bar, in beats.
    beat: f32,
    beats: f32,
    level: f32,
    tone: Tone,
}

const fn n(midi: u8, beat: f32, beats: f32, level: f32, tone: Tone) -> Note {
    Note {
        midi,
        beat,
        beats,
        level,
        tone,
    }
}

use Tone::{Bell, Pluck};

/// The four-bar melody phrase, one row per bar.
const MELODY: [[Note; 7]; 4] = [
    [
        n(74, 0.0, 0.38, 0.23, Bell),
        n(77, 0.5, 0.32, 0.19, Bell),
        n(81, 1.0, 0.55, 0.23, Bell),
        n(79, 1.75, 0.25, 0.14, Pluck),
        n(74, 2.0, 0.35, 0.20, Bell),
        n(72, 2.5, 0.35, 0.18, Pluck),
        n(69, 3.0, 0.75, 0.22, Bell),
    ],
    [
        n(74, 0.0, 0.35, 0.20, Bell),
        n(77, 0.5, 0.35, 0.17, Pluck),
        n(84, 1.0, 0.55, 0.24, Bell),
        n(81, 1.75, 0.25, 0.15, Pluck),
        n(79, 2.0, 0.45, 0.20, Bell),
        n(77, 2.75, 0.30, 0.16, Pluck),
        n(74, 3.25, 0.50, 0.20, Bell),
    ],
    [
        n(72, 0.0, 0.35, 0.20, Bell),
        n(76, 0.5, 0.35, 0.18, Pluck),
        n(79, 1.0, 0.55, 0.24, Bell),
        n(77, 1.75, 0.25, 0.15, Pluck),
        n(72, 2.0, 0.35, 0.20, Bell),
        n(74, 2.5, 0.35, 0.18, Pluck),
        n(76, 3.0, 0.75, 0.22, Bell),
    ],
    [
        n(69, 0.0, 0.40, 0.19, Bell),
        n(72, 0.5, 0.35, 0.18, Pluck),
        n(77, 1.0, 0.55, 0.23, Bell),
        n(76, 1.75, 0.25, 0.14, Pluck),
        n(74, 2.0, 0.35, 0.20, Bell),
        n(72, 2.5, 0.35, 0.17, Pluck),
        n(69, 3.0, 0.75, 0.23, Bell),
    ],
];

/// One bass note per bar, struck on beats 1 and 3.
const BASS: [u8; BARS] = [38, 45, 41, 48, 36, 43, 33, 40];
const BASS_HITS: [f32; 2] = [0.0, 2.0];
const BASS_BEATS: f32 = 1.5;
const BASS_LEVEL: f32 = 0.20;

/// The pad: a soft fifth on D, with a slow swell.
const PAD: [(u8, f32); 2] = [(50, 1.0), (57, 0.6)];
const PAD_LEVEL: f32 = 0.035;
const PAD_SWELL_HZ: f32 = 0.12;

const TICK_HZ: f32 = 1900.0;
const TICK_LEVEL: f32 = 0.045;
/// Half the length of the offbeat tick, as a fraction of a beat.
const TICK_HALF: f32 = 1.0 / 30.0;

/// Loudest sample after rendering. The music volume is set where it is played.
const PEAK: f32 = 0.9;

/// Samples in one loop.
pub fn loop_len() -> usize {
    (BARS as f32 * BAR_S * SAMPLE_RATE as f32).round() as usize
}

/// Renders one loop of the theme to mono samples in -1.0..=1.0.
pub fn render() -> Vec<f32> {
    let len = loop_len();
    let mut out = vec![0.0f32; len];
    for (bar, &midi) in BASS.iter().enumerate() {
        for hit in BASS_HITS {
            let hz = midi_hz(midi);
            let start = bar as f32 * BAR_S + hit * BEAT_S;
            add(&mut out, start, BASS_BEATS * BEAT_S, |dt| {
                BASS_LEVEL * attack(dt, 45.0) * (-dt * 2.0).exp() * (TAU * hz * dt).sin()
            });
        }
    }
    for bar in 0..BARS {
        for note in MELODY[bar % MELODY.len()] {
            let hz = midi_hz(note.midi);
            let start = bar as f32 * BAR_S + note.beat * BEAT_S;
            add(&mut out, start, note.beats * BEAT_S, |dt| {
                let (decay, partial) = match note.tone {
                    Bell => (3.2, 0.28 * (TAU * hz * 2.01 * dt).sin()),
                    Pluck => (5.0, 0.12 * (TAU * hz * 3.0 * dt).sin()),
                };
                let tone = (TAU * hz * dt).sin() + partial;
                note.level * attack(dt, 60.0) * (-dt * decay).exp() * tone
            });
        }
    }
    add_pad(&mut out);
    add_ticks(&mut out);
    let peak = out.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    if peak > 0.0 {
        let scale = PEAK / peak;
        for s in &mut out {
            *s *= scale;
        }
    }
    out
}

fn midi_hz(midi: u8) -> f32 {
    440.0 * 2f32.powf((f32::from(midi) - 69.0) / 12.0)
}

fn attack(dt: f32, rate: f32) -> f32 {
    (dt * rate).min(1.0)
}

/// Adds a note of `length_s` starting at `start_s`; `voice` gets the time since its start.
fn add(out: &mut [f32], start_s: f32, length_s: f32, voice: impl Fn(f32) -> f32) {
    let rate = SAMPLE_RATE as f32;
    let first = (start_s * rate).round() as usize;
    let count = (length_s * rate).round() as usize;
    for i in 0..count {
        let Some(sample) = out.get_mut(first + i) else {
            return;
        };
        let dt = i as f32 / rate;
        let release = ((length_s - dt) / RELEASE_S).min(1.0);
        *sample += voice(dt) * release;
    }
}

/// The pad's pitches are nudged to a whole number of cycles per loop (under 0.1 Hz off),
/// so the loop point falls on a zero crossing of every partial.
fn add_pad(out: &mut [f32]) {
    let loop_s = out.len() as f32 / SAMPLE_RATE as f32;
    let whole = |hz: f32| (hz * loop_s).round() / loop_s;
    let swell_hz = whole(PAD_SWELL_HZ);
    let partials = PAD.map(|(midi, level)| (whole(midi_hz(midi)), level));
    // Phases in cycles, kept small so f32 stays exact over the whole loop.
    let mut phases = [0.0f32; 2];
    let mut swell = 0.0f32;
    let step = 1.0 / SAMPLE_RATE as f32;
    for sample in out.iter_mut() {
        let sum: f32 = phases
            .iter()
            .zip(&partials)
            .map(|(phase, (_, level))| level * (TAU * phase).sin())
            .sum();
        *sample += PAD_LEVEL * sum * (0.8 + 0.2 * (TAU * swell).sin());
        for (phase, (hz, _)) in phases.iter_mut().zip(&partials) {
            *phase = (*phase + hz * step).fract();
        }
        swell = (swell + swell_hz * step).fract();
    }
}

/// A short high tick on every offbeat.
fn add_ticks(out: &mut [f32]) {
    let beats = BARS * 4;
    for beat in 0..beats {
        let center = (beat as f32 + 0.5) * BEAT_S;
        let half = TICK_HALF * BEAT_S;
        add(out, center - half, 2.0 * half, |dt| {
            let shape = 1.0 - ((dt - half) / half).abs();
            TICK_LEVEL * shape * (TAU * TICK_HZ * dt).sin()
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_loop_is_eight_bars_long_and_in_range() {
        let samples = render();
        assert_eq!(samples.len(), loop_len());
        let seconds = samples.len() as f32 / SAMPLE_RATE as f32;
        assert!(
            (seconds - 8.0 * 4.0 * 60.0 / 112.0).abs() < 0.001,
            "{seconds} s"
        );
        assert!(samples.iter().all(|s| s.is_finite()));
        let peak = samples.iter().fold(0.0f32, |m, s| m.max(s.abs()));
        assert!((peak - PEAK).abs() < 1e-4, "peak {peak}");
    }

    #[test]
    fn every_note_ends_inside_its_bar() {
        for (bar, notes) in MELODY.iter().enumerate() {
            for note in notes {
                let end = note.beat + note.beats;
                assert!(
                    end <= 4.0,
                    "bar {bar}: note {} ends at beat {end}",
                    note.midi
                );
            }
        }
        for hit in BASS_HITS {
            assert!(hit + BASS_BEATS <= 4.0);
        }
    }

    /// A jump between the last and the first sample would click every 17 seconds.
    #[test]
    fn the_loop_point_has_no_click() {
        let samples = render();
        let (first, last) = (samples[0], samples[samples.len() - 1]);
        // A step of about one sample of the pad, far under the notes' own steps.
        assert!((first - last).abs() < 0.02, "{last} -> {first}");
    }

    #[test]
    fn notes_fade_out_instead_of_cutting() {
        let mut out = vec![0.0f32; SAMPLE_RATE as usize];
        add(&mut out, 0.0, 0.5, |_| 1.0);
        let end = (0.5 * SAMPLE_RATE as f32) as usize;
        assert!(out[end - 1] < 0.1, "last sample {}", out[end - 1]);
        assert_eq!(out[end + 1], 0.0);
    }

    #[test]
    fn rendering_is_deterministic() {
        assert_eq!(render(), render());
    }
}
