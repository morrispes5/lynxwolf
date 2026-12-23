//! One sound as the Android app plays it: a cue once, or a song round and round. Its volume
//! can be changed and its place read while the audio thread plays it, so that a song goes on
//! where it was after the output is opened anew.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};

use super::synth::SAMPLE_RATE;

/// Samples a change of volume takes, 15 ms. Done in one step it is a click, as when a song
/// is switched in the middle of a note.
const RAMP: u32 = SAMPLE_RATE * 15 / 1000;

/// What the game and the audio thread share about a [`Voice`].
#[derive(Debug, Default)]
pub struct Control {
    gain: AtomicU32,
    at: AtomicUsize,
    stopped: AtomicBool,
}

impl Control {
    /// Sets the volume, 0.0 to 1.0.
    pub fn set_gain(&self, gain: f32) {
        self.gain.store(gain.to_bits(), Ordering::Relaxed);
    }

    /// Ends the voice for good.
    pub fn stop(&self) {
        self.stopped.store(true, Ordering::Relaxed);
    }

    fn gain(&self) -> f32 {
        f32::from_bits(self.gain.load(Ordering::Relaxed))
    }
}

/// Mono samples being played. Ends after the last one, unless it loops.
#[derive(Debug)]
pub struct Voice {
    samples: Arc<[f32]>,
    at: usize,
    looped: bool,
    control: Arc<Control>,
    /// The volume heard now, on its way to `target` by `step` for `left` more samples.
    gain: f32,
    target: f32,
    step: f32,
    left: u32,
}

impl Voice {
    /// Starts where `control` last was, which is the beginning for a new one.
    pub fn new(samples: Arc<[f32]>, looped: bool, control: Arc<Control>) -> Self {
        let at = control.at.load(Ordering::Relaxed);
        // In the middle of a song (the output was opened again) it fades in: the first sample
        // may be anywhere on the wave, and that jump is a click too.
        let gain = if at == 0 { control.gain() } else { 0.0 };
        Self {
            samples,
            at,
            looped,
            control,
            gain,
            target: gain,
            step: 0.0,
            left: 0,
        }
    }

    /// The volume for the next sample.
    fn ramp(&mut self) -> f32 {
        let want = self.control.gain();
        if want != self.target {
            self.target = want;
            self.step = (want - self.gain) / RAMP as f32;
            self.left = RAMP;
        }
        if self.left > 0 {
            self.left -= 1;
            self.gain = if self.left == 0 {
                self.target
            } else {
                self.gain + self.step
            };
        }
        self.gain
    }
}

impl Iterator for Voice {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.control.stopped.load(Ordering::Relaxed) {
            return None;
        }
        if self.at >= self.samples.len() && self.looped {
            self.at = 0;
        }
        let sample = *self.samples.get(self.at)?;
        self.at += 1;
        self.control.at.store(self.at, Ordering::Relaxed);
        Some(sample.clamp(-1.0, 1.0) * self.ramp())
    }
}

/// Silence that counts how often it is asked for. It stays on an output as long as that
/// lives, so a count that stops means the output does.
#[derive(Debug)]
pub struct Heartbeat(pub Arc<AtomicUsize>);

impl Iterator for Heartbeat {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        self.0.fetch_add(1, Ordering::Relaxed);
        Some(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn control(gain: f32) -> Arc<Control> {
        let control = Arc::new(Control::default());
        control.set_gain(gain);
        control
    }

    #[test]
    fn a_cue_plays_once_at_its_volume() {
        let voice = Voice::new([1.0, -2.0].into(), false, control(0.5));
        assert_eq!(voice.collect::<Vec<_>>(), [0.5, -0.5]);
    }

    #[test]
    fn a_song_loops_and_goes_on_where_it_was() {
        let samples: Arc<[f32]> = [0.1, 0.2, 0.3].into();
        let control = control(1.0);
        let mut first = Voice::new(samples.clone(), true, control.clone());
        let heard: Vec<_> = first.by_ref().take(5).collect();
        assert_eq!(heard, [0.1, 0.2, 0.3, 0.1, 0.2]);
        drop(first);
        // It fades in, and then plays what comes after so many samples: the third is next.
        let fade = RAMP as usize;
        let again: Vec<_> = Voice::new(samples.clone(), true, control)
            .take(fade + 2)
            .collect();
        assert!(again[0] < 0.01, "{}", again[0]);
        assert_eq!(again[fade..], [samples[(2 + fade) % 3], samples[fade % 3]]);
    }

    #[test]
    fn a_volume_change_is_heard_and_a_stop_ends_it() {
        let control = control(0.0);
        let mut voice = Voice::new([1.0].into(), true, control.clone());
        assert_eq!(voice.next(), Some(0.0));
        control.set_gain(1.0);
        let rise: Vec<f32> = voice.by_ref().take(RAMP as usize).collect();
        assert_eq!(rise.last(), Some(&1.0));
        control.stop();
        assert_eq!(voice.next(), None);
    }

    #[test]
    fn a_volume_change_is_a_ramp_not_a_step() {
        let control = control(1.0);
        let mut voice = Voice::new([1.0].into(), true, control.clone());
        assert_eq!(voice.next(), Some(1.0));
        control.set_gain(0.0);
        let fall: Vec<f32> = voice.by_ref().take(RAMP as usize + 1).collect();
        let largest = fall
            .windows(2)
            .fold(1.0 - fall[0], |m: f32, w| m.max(w[0] - w[1]));
        assert!(largest < 0.01, "{largest}");
        assert_eq!(fall.last(), Some(&0.0));
    }

    #[test]
    fn a_heartbeat_is_silent_endless_and_counted() {
        let beats = Arc::new(AtomicUsize::new(0));
        let heard: Vec<_> = Heartbeat(beats.clone()).take(3).collect();
        assert_eq!(heard, [0.0, 0.0, 0.0]);
        assert_eq!(beats.load(Ordering::Relaxed), 3);
    }

    #[test]
    fn an_empty_song_ends() {
        let mut voice = Voice::new(Vec::new().into(), true, control(1.0));
        assert_eq!(voice.next(), None);
    }
}
