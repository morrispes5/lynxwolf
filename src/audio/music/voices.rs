//! The instruments: one cycle of each tone as a table, its envelope, and three drums.
//!
//! Table lookup keeps rendering cheap (a phone renders a song while a stage loads); a sine
//! call per partial and sample was about ten times slower.

use std::f32::consts::TAU;

use crate::audio::synth::SAMPLE_RATE;

const TABLE: usize = 2048;

/// How a note sounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// Slow decay with a bright octave.
    Bell,
    /// Short, a plucked string.
    Pluck,
    /// Held and hollow, a small reed pipe.
    Reed,
    /// Held and soft, with a little vibrato.
    Flute,
    /// A tiny comb and pins, two octaves of shimmer.
    MusicBox,
    /// Round, with enough upper partials to be heard on a phone's speaker.
    Bass,
    /// The held chord behind everything.
    Pad,
}

impl Tone {
    pub const ALL: [Tone; 7] = [
        Tone::Bell,
        Tone::Pluck,
        Tone::Reed,
        Tone::Flute,
        Tone::MusicBox,
        Tone::Bass,
        Tone::Pad,
    ];

    /// Level of each partial, starting at the pitch itself.
    fn partials(self) -> &'static [f32] {
        match self {
            Tone::Bell => &[1.0, 0.30, 0.06, 0.10],
            Tone::Pluck => &[1.0, 0.38, 0.22, 0.10, 0.06],
            Tone::Reed => &[1.0, 0.04, 0.34, 0.03, 0.17, 0.0, 0.07],
            Tone::Flute => &[1.0, 0.16, 0.06],
            Tone::MusicBox => &[1.0, 0.0, 0.05, 0.34, 0.0, 0.08],
            Tone::Bass => &[1.0, 0.60, 0.34, 0.16, 0.08],
            Tone::Pad => &[1.0, 0.36, 0.22, 0.10, 0.08],
        }
    }

    pub(super) fn envelope(self) -> Envelope {
        let env = |attack_s, decay, sustain, release_s, vibrato| Envelope {
            attack_s,
            decay,
            sustain,
            release_s,
            vibrato,
        };
        match self {
            Tone::Bell => env(0.004, 2.8, 0.0, 0.12, 0.0),
            Tone::Pluck => env(0.003, 5.5, 0.0, 0.05, 0.0),
            Tone::Reed => env(0.012, 5.0, 0.62, 0.05, 0.004),
            Tone::Flute => env(0.035, 3.0, 0.80, 0.09, 0.005),
            Tone::MusicBox => env(0.002, 3.6, 0.0, 0.20, 0.0),
            Tone::Bass => env(0.006, 2.4, 0.25, 0.04, 0.0),
            Tone::Pad => env(0.18, 0.5, 0.80, 0.30, 0.0),
        }
    }
}

/// How a note's level moves: up over `attack_s`, down at `decay` per second to `sustain`,
/// and out over `release_s` after the note's length.
#[derive(Clone, Copy, Debug)]
pub(super) struct Envelope {
    pub attack_s: f32,
    pub decay: f32,
    pub sustain: f32,
    pub release_s: f32,
    /// Depth of the vibrato, as a share of the pitch.
    pub vibrato: f32,
}

/// The three drums.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drum {
    Kick,
    Snare,
    Hat,
}

/// Every table and drum hit, made once.
#[derive(Debug)]
pub struct Bank {
    tables: Vec<Vec<f32>>,
    drums: [Vec<f32>; 3],
}

impl Default for Bank {
    fn default() -> Self {
        Self {
            tables: Tone::ALL.iter().map(|t| table(t.partials())).collect(),
            drums: [kick(), snare(), hat()],
        }
    }
}

impl Bank {
    pub(super) fn table(&self, tone: Tone) -> &[f32] {
        self.tables.get(tone as usize).map_or(&[], Vec::as_slice)
    }

    pub(super) fn drum(&self, drum: Drum) -> &[f32] {
        &self.drums[drum as usize]
    }
}

fn table(partials: &[f32]) -> Vec<f32> {
    let total: f32 = partials.iter().sum();
    (0..TABLE)
        .map(|i| {
            let at = TAU * i as f32 / TABLE as f32;
            let sum: f32 = partials
                .iter()
                .enumerate()
                .map(|(p, level)| level * (at * (p + 1) as f32).sin())
                .sum();
            sum / total
        })
        .collect()
}

/// Reads a table at `phase` cycles (0.0 to 1.0).
pub(super) fn read(table: &[f32], phase: f32) -> f32 {
    let at = phase * TABLE as f32;
    let i = at as usize;
    let (a, b) = (
        table.get(i % TABLE).copied().unwrap_or(0.0),
        table.get((i + 1) % TABLE).copied().unwrap_or(0.0),
    );
    a + (b - a) * at.fract()
}

fn seconds(s: f32) -> impl Iterator<Item = f32> {
    let count = (s * SAMPLE_RATE as f32) as usize;
    (0..count).map(|i| i as f32 / SAMPLE_RATE as f32)
}

/// A sine that falls from 130 Hz to 48 Hz.
fn kick() -> Vec<f32> {
    let mut phase = 0.0f32;
    seconds(0.20)
        .map(|t| {
            let hz = 48.0 + 82.0 * (-t * 32.0).exp();
            phase = (phase + hz / SAMPLE_RATE as f32).fract();
            (TAU * phase).sin() * (-t * 15.0).exp() * (1.0 - t / 0.20)
        })
        .collect()
}

/// Noise over a short low tone.
fn snare() -> Vec<f32> {
    let mut noise = Noise(0x2F6E_2B1D);
    seconds(0.15)
        .map(|t| {
            let body = 0.45 * (TAU * 185.0 * t).sin() * (-t * 30.0).exp();
            (body + 0.55 * noise.next() * (-t * 24.0).exp()) * (1.0 - t / 0.15)
        })
        .collect()
}

/// The top of the noise only: each sample minus the one before.
fn hat() -> Vec<f32> {
    let mut noise = Noise(0x51C6_4E6D);
    let mut last = 0.0f32;
    seconds(0.05)
        .map(|t| {
            let now = noise.next();
            let high = (now - last) * 0.5;
            last = now;
            high * (-t * 70.0).exp() * (1.0 - t / 0.05)
        })
        .collect()
}

/// Xorshift noise with a fixed seed, so a song renders the same every time.
struct Noise(u32);

impl Noise {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32 * 2.0 - 1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tone_has_its_table_in_range() {
        let bank = Bank::default();
        for tone in Tone::ALL {
            let table = bank.table(tone);
            assert_eq!(table.len(), TABLE, "{tone:?}");
            assert!(table.iter().all(|s| s.abs() <= 1.0), "{tone:?}");
            assert!(table.iter().any(|s| s.abs() > 0.3), "{tone:?} is silent");
        }
    }

    #[test]
    fn drums_end_quietly() {
        let bank = Bank::default();
        for drum in [Drum::Kick, Drum::Snare, Drum::Hat] {
            let hit = bank.drum(drum);
            assert!(hit.iter().any(|s| s.abs() > 0.2), "{drum:?} is silent");
            assert!(hit.last().is_some_and(|s| s.abs() < 0.01), "{drum:?} cuts");
        }
    }
}
