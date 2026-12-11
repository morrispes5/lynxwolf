//! The background themes and the small synth that renders them: a bell and pluck melody
//! over a bass line, a soft pad and an offbeat tick. They are rendered at startup like the
//! sound effects, so the game ships no music file and nothing has to be downloaded.
//!
//! The tunes are note data in `themes.rs`. Every note ends inside its bar and the pad runs a
//! whole number of cycles, so each loop has no seam.

mod themes;

use std::f32::consts::TAU;

use super::synth::SAMPLE_RATE;
pub use themes::{EMBER, HOLLOW, HUNT};

/// Length of every loop.
pub const BARS: usize = 8;
const BEATS_PER_BAR: f32 = 4.0;
/// Short fade at the end of every note, so a cut note does not click.
const RELEASE_S: f32 = 0.008;

/// How a melody note sounds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tone {
    /// Slower decay with a slightly sharp octave: a small bell.
    Bell,
    /// Faster decay with a twelfth: a plucked string.
    Pluck,
}

#[derive(Clone, Copy, Debug)]
pub struct Note {
    midi: u8,
    /// Start and length inside the bar, in beats.
    beat: f32,
    beats: f32,
    level: f32,
    tone: Tone,
}

/// One looping tune.
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    bpm: f32,
    /// One row per bar, repeated to fill [`BARS`].
    melody: &'static [&'static [Note]],
    /// One bass note per bar, repeated to fill [`BARS`].
    bass: &'static [u8],
    /// Beats in the bar where the bass note is struck, and how long it rings.
    bass_hits: &'static [f32],
    bass_beats: f32,
    bass_level: f32,
    /// Two pad pitches and their levels.
    pad: [(u8, f32); 2],
    tick_level: f32,
}

impl Theme {
    fn beat_s(&self) -> f32 {
        60.0 / self.bpm
    }

    fn bar_s(&self) -> f32 {
        BEATS_PER_BAR * self.beat_s()
    }
}

const PAD_LEVEL: f32 = 0.035;
const PAD_SWELL_HZ: f32 = 0.12;
const TICK_HZ: f32 = 1900.0;
/// Half the length of the offbeat tick, as a fraction of a beat.
const TICK_HALF: f32 = 1.0 / 30.0;

/// Loudest sample after rendering. The music volume is set where it is played.
const PEAK: f32 = 0.9;

/// Samples in one loop of `theme`.
pub fn loop_len(theme: &Theme) -> usize {
    (BARS as f32 * theme.bar_s() * SAMPLE_RATE as f32).round() as usize
}

/// Renders one loop of `theme` to mono samples in -1.0..=1.0.
pub fn render(theme: &Theme) -> Vec<f32> {
    let (beat_s, bar_s) = (theme.beat_s(), theme.bar_s());
    let mut out = vec![0.0f32; loop_len(theme)];
    for bar in 0..BARS {
        let hz = midi_hz(theme.bass[bar % theme.bass.len()]);
        for hit in theme.bass_hits {
            let start = bar as f32 * bar_s + hit * beat_s;
            add(&mut out, start, theme.bass_beats * beat_s, |dt| {
                theme.bass_level * attack(dt, 45.0) * (-dt * 2.0).exp() * (TAU * hz * dt).sin()
            });
        }
    }
    for bar in 0..BARS {
        for note in theme.melody[bar % theme.melody.len()] {
            let hz = midi_hz(note.midi);
            let start = bar as f32 * bar_s + note.beat * beat_s;
            add(&mut out, start, note.beats * beat_s, |dt| {
                let (decay, partial) = match note.tone {
                    Tone::Bell => (3.2, 0.28 * (TAU * hz * 2.01 * dt).sin()),
                    Tone::Pluck => (5.0, 0.12 * (TAU * hz * 3.0 * dt).sin()),
                };
                let tone = (TAU * hz * dt).sin() + partial;
                note.level * attack(dt, 60.0) * (-dt * decay).exp() * tone
            });
        }
    }
    add_pad(&mut out, theme.pad);
    add_ticks(&mut out, theme);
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
fn add_pad(out: &mut [f32], pad: [(u8, f32); 2]) {
    let loop_s = out.len() as f32 / SAMPLE_RATE as f32;
    let whole = |hz: f32| (hz * loop_s).round() / loop_s;
    let swell_hz = whole(PAD_SWELL_HZ);
    let partials = pad.map(|(midi, level)| (whole(midi_hz(midi)), level));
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
fn add_ticks(out: &mut [f32], theme: &Theme) {
    let beat_s = theme.beat_s();
    let half = TICK_HALF * beat_s;
    for beat in 0..BARS * BEATS_PER_BAR as usize {
        let center = (beat as f32 + 0.5) * beat_s;
        add(out, center - half, 2.0 * half, |dt| {
            let shape = 1.0 - ((dt - half) / half).abs();
            theme.tick_level * shape * (TAU * TICK_HZ * dt).sin()
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const THEMES: [(&str, Theme); 3] = [("hunt", HUNT), ("hollow", HOLLOW), ("ember", EMBER)];

    #[test]
    fn each_loop_is_eight_bars_long_and_in_range() {
        for (name, theme) in THEMES {
            let samples = render(&theme);
            assert_eq!(samples.len(), loop_len(&theme), "{name}");
            let seconds = samples.len() as f32 / SAMPLE_RATE as f32;
            let expected = 8.0 * 4.0 * 60.0 / theme.bpm;
            assert!((seconds - expected).abs() < 0.001, "{name}: {seconds} s");
            assert!(samples.iter().all(|s| s.is_finite()), "{name}");
            let peak = samples.iter().fold(0.0f32, |m, s| m.max(s.abs()));
            assert!((peak - PEAK).abs() < 1e-4, "{name}: peak {peak}");
        }
    }

    #[test]
    fn every_note_ends_inside_its_bar() {
        for (name, theme) in THEMES {
            for (bar, notes) in theme.melody.iter().enumerate() {
                for note in *notes {
                    let end = note.beat + note.beats;
                    assert!(end <= BEATS_PER_BAR, "{name} bar {bar}: ends at beat {end}");
                }
            }
            for hit in theme.bass_hits {
                assert!(hit + theme.bass_beats <= BEATS_PER_BAR, "{name}");
            }
            // Rows repeat to fill the loop, so their counts must divide it.
            assert_eq!(BARS % theme.melody.len(), 0, "{name}");
            assert_eq!(BARS % theme.bass.len(), 0, "{name}");
        }
    }

    /// A jump between the last and the first sample would click once a loop.
    #[test]
    fn the_loop_point_has_no_click() {
        for (name, theme) in THEMES {
            let samples = render(&theme);
            let (first, last) = (samples[0], samples[samples.len() - 1]);
            assert!((first - last).abs() < 0.02, "{name}: {last} -> {first}");
        }
    }

    #[test]
    fn the_themes_sound_different() {
        let lens = [HUNT, HOLLOW, EMBER].map(|t| render(&t).len());
        assert_ne!(lens[0], lens[1], "different tempos");
        assert_ne!(lens[0], lens[2], "different tempos");
        assert_ne!(lens[1], lens[2], "different tempos");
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
        assert_eq!(render(&HOLLOW), render(&HOLLOW));
    }
}
