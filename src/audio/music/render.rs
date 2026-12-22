//! Mixes a [`Score`] into samples, one bar at a time.

use std::sync::Arc;

use super::Song;
use super::score::{Event, Score, Sound, write_score};
use super::voices::{Bank, Tone, read};
use crate::audio::synth::SAMPLE_RATE;

/// Loudness every song is brought to, so no stage is louder than another.
pub const TARGET_RMS: f32 = 0.16;
const VIBRATO_HZ: f32 = 5.2;

/// A song being rendered. [`Renderer::step`] does one bar; a bar is a few milliseconds of
/// work, so the game can do one a frame.
#[derive(Debug)]
pub struct Renderer {
    score: Score,
    bank: Arc<Bank>,
    out: Vec<f32>,
    bar: usize,
}

impl Renderer {
    pub fn new(song: &Song, bank: Arc<Bank>) -> Result<Self, String> {
        let score = write_score(song)?;
        let len = (score.seconds * SAMPLE_RATE as f32).round() as usize;
        Ok(Self {
            score,
            bank,
            out: vec![0.0; len],
            bar: 0,
        })
    }

    /// Renders the next bar. Gives the finished loop after the last one.
    pub fn step(&mut self) -> Option<Vec<f32>> {
        if let Some(events) = self.score.bars.get(self.bar) {
            for event in events {
                mix(&mut self.out, &self.bank, event);
            }
            self.bar += 1;
        }
        if self.bar < self.score.bars.len() {
            return None;
        }
        let mut out = std::mem::take(&mut self.out);
        level_out(&mut out);
        Some(out)
    }
}

/// Renders a whole song at once (tests and tools).
pub fn render(song: &Song) -> Result<Vec<f32>, String> {
    let mut renderer = Renderer::new(song, Arc::new(Bank::default()))?;
    loop {
        if let Some(out) = renderer.step() {
            return Ok(out);
        }
    }
}

/// Adds one event. A sound that runs past the end goes on at the start, so the loop has no
/// seam.
fn mix(out: &mut [f32], bank: &Bank, event: &Event) {
    let len = out.len();
    if len == 0 {
        return;
    }
    let first = (event.start_s * SAMPLE_RATE as f32).round() as usize;
    match event.sound {
        Sound::Drum(drum) => {
            for (i, s) in bank.drum(drum).iter().enumerate() {
                out[(first + i) % len] += s * event.level;
            }
        }
        Sound::Note {
            tone,
            midi,
            seconds,
        } => note(out, bank, first, event.level, tone, midi, seconds),
    }
}

fn note(
    out: &mut [f32],
    bank: &Bank,
    first: usize,
    level: f32,
    tone: Tone,
    midi: f32,
    seconds: f32,
) {
    let len = out.len();
    let rate = SAMPLE_RATE as f32;
    let env = tone.envelope();
    let table = bank.table(tone);
    let step = 440.0 * 2f32.powf((midi - 69.0) / 12.0) / rate;
    let decay = (-env.decay / rate).exp();
    let held = (seconds * rate) as usize;
    let release = (env.release_s * rate).max(1.0);
    let (mut phase, mut lfo, mut fall) = (0.0f32, 0.0f32, 1.0f32);
    for i in 0..held + release as usize {
        let rise = (i as f32 / (env.attack_s * rate)).min(1.0);
        let out_fade = if i < held {
            1.0
        } else {
            1.0 - (i - held) as f32 / release
        };
        let body = env.sustain + (1.0 - env.sustain) * fall;
        out[(first + i) % len] += level * rise * out_fade * body * read(table, phase);
        fall *= decay;
        let bend = if env.vibrato > 0.0 {
            lfo = (lfo + VIBRATO_HZ / rate).fract();
            // A triangle is close enough to a sine at this depth.
            1.0 + env.vibrato * (4.0 * (lfo - 0.5).abs() - 1.0)
        } else {
            1.0
        };
        phase = (phase + step * bend).fract();
    }
}

/// Brings the song to [`TARGET_RMS`] and rounds off the few peaks over the top.
fn level_out(out: &mut [f32]) {
    let power: f32 = out.iter().map(|s| s * s).sum::<f32>() / out.len().max(1) as f32;
    if power <= 0.0 {
        return;
    }
    let gain = TARGET_RMS / power.sqrt();
    for s in out {
        *s = soft_clip(*s * gain);
    }
}

/// Straight up to 0.7, then bends toward 1.0.
fn soft_clip(x: f32) -> f32 {
    const KNEE: f32 = 0.7;
    let over = x.abs() - KNEE;
    if over <= 0.0 {
        return x;
    }
    let room = 1.0 - KNEE;
    x.signum() * (KNEE + room * over / (over + room))
}
