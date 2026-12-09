//! A tiny sound-effect synthesizer in the spirit of jsfxr: one oscillator with a pitch
//! slide, optional vibrato and note steps, and an attack/sustain/decay envelope.
//!
//! Every sound is generated from the numbers below at startup, so the game ships no
//! audio files and every effect is original.

use super::Cue;

/// Samples per second. Plenty for chiptune effects, and half the work of 44.1 kHz.
pub const SAMPLE_RATE: u32 = 22_050;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wave {
    Square,
    Saw,
    Triangle,
    /// Random levels, held for one period of the current pitch (crunchy noise).
    Noise,
}

/// One effect.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Voice {
    pub wave: Wave,
    /// Pitch at the start and at the end, in Hz; the slide is exponential.
    pub from_hz: f32,
    pub to_hz: f32,
    pub attack_s: f32,
    pub sustain_s: f32,
    pub decay_s: f32,
    /// Peak level, 0.0 to 1.0.
    pub volume: f32,
    /// Vibrato speed (Hz) and depth (fraction of the pitch).
    pub vibrato: (f32, f32),
    /// Pitch multipliers played in equal parts of the sound (an arpeggio). Empty: none.
    pub steps: &'static [f32],
}

const BASE: Voice = Voice {
    wave: Wave::Square,
    from_hz: 440.0,
    to_hz: 440.0,
    attack_s: 0.005,
    sustain_s: 0.05,
    decay_s: 0.1,
    volume: 0.3,
    vibrato: (0.0, 0.0),
    steps: &[],
};

/// The sound of each cue.
pub fn voice(cue: Cue) -> Voice {
    match cue {
        Cue::Jump => Voice {
            from_hz: 280.0,
            to_hz: 620.0,
            sustain_s: 0.04,
            decay_s: 0.08,
            volume: 0.22,
            ..BASE
        },
        Cue::Bounce => Voice {
            wave: Wave::Triangle,
            from_hz: 180.0,
            to_hz: 900.0,
            sustain_s: 0.08,
            decay_s: 0.12,
            volume: 0.45,
            ..BASE
        },
        Cue::Death => Voice {
            wave: Wave::Saw,
            from_hz: 520.0,
            to_hz: 70.0,
            sustain_s: 0.12,
            decay_s: 0.3,
            volume: 0.3,
            vibrato: (18.0, 0.08),
            ..BASE
        },
        Cue::Checkpoint => Voice {
            from_hz: 660.0,
            to_hz: 660.0,
            sustain_s: 0.12,
            decay_s: 0.12,
            volume: 0.2,
            steps: &[1.0, 1.5],
            ..BASE
        },
        Cue::Clear => Voice {
            from_hz: 523.0,
            to_hz: 523.0,
            sustain_s: 0.4,
            decay_s: 0.3,
            volume: 0.2,
            steps: &[1.0, 1.26, 1.5, 2.0],
            ..BASE
        },
        Cue::Bleat => Voice {
            wave: Wave::Square,
            from_hz: 420.0,
            to_hz: 330.0,
            attack_s: 0.02,
            sustain_s: 0.22,
            decay_s: 0.15,
            volume: 0.2,
            vibrato: (9.0, 0.12),
            ..BASE
        },
        Cue::Growl => Voice {
            wave: Wave::Saw,
            from_hz: 110.0,
            to_hz: 80.0,
            attack_s: 0.03,
            sustain_s: 0.25,
            decay_s: 0.15,
            volume: 0.3,
            vibrato: (24.0, 0.2),
            ..BASE
        },
        Cue::Creak => Voice {
            wave: Wave::Saw,
            from_hz: 140.0,
            to_hz: 190.0,
            attack_s: 0.02,
            sustain_s: 0.15,
            decay_s: 0.08,
            volume: 0.18,
            vibrato: (30.0, 0.1),
            ..BASE
        },
        Cue::Drop => Voice {
            wave: Wave::Triangle,
            from_hz: 1100.0,
            to_hz: 300.0,
            sustain_s: 0.12,
            decay_s: 0.1,
            volume: 0.3,
            ..BASE
        },
        Cue::Slam => Voice {
            wave: Wave::Noise,
            from_hz: 900.0,
            to_hz: 120.0,
            sustain_s: 0.06,
            decay_s: 0.25,
            volume: 0.45,
            ..BASE
        },
        Cue::Crumble => Voice {
            wave: Wave::Noise,
            from_hz: 2400.0,
            to_hz: 600.0,
            attack_s: 0.02,
            sustain_s: 0.2,
            decay_s: 0.15,
            volume: 0.25,
            ..BASE
        },
        Cue::Spike => Voice {
            wave: Wave::Noise,
            from_hz: 6000.0,
            to_hz: 3000.0,
            sustain_s: 0.02,
            decay_s: 0.06,
            volume: 0.35,
            ..BASE
        },
        Cue::Whoosh => Voice {
            wave: Wave::Noise,
            from_hz: 800.0,
            to_hz: 3000.0,
            attack_s: 0.1,
            sustain_s: 0.1,
            decay_s: 0.2,
            volume: 0.15,
            ..BASE
        },
        Cue::MenuMove => Voice {
            from_hz: 880.0,
            to_hz: 880.0,
            sustain_s: 0.02,
            decay_s: 0.03,
            volume: 0.12,
            ..BASE
        },
        Cue::MenuPick => Voice {
            from_hz: 660.0,
            to_hz: 1320.0,
            sustain_s: 0.05,
            decay_s: 0.06,
            volume: 0.15,
            ..BASE
        },
        // A short wooden tock, low so it is not confused with the menu blips.
        Cue::Click => Voice {
            wave: Wave::Triangle,
            from_hz: 420.0,
            to_hz: 260.0,
            sustain_s: 0.02,
            decay_s: 0.05,
            volume: 0.22,
            ..BASE
        },
        // A bright bell: two partials as steps, with a long decay.
        Cue::Ring => Voice {
            wave: Wave::Triangle,
            from_hz: 988.0,
            to_hz: 980.0,
            sustain_s: 0.05,
            decay_s: 0.6,
            volume: 0.2,
            vibrato: (6.0, 0.01),
            steps: &[1.0, 1.5, 1.0],
            ..BASE
        },
        // A rising sparkle: kinder than the clear fanfare, so it reads as a bonus.
        Cue::Secret => Voice {
            wave: Wave::Triangle,
            from_hz: 784.0,
            to_hz: 784.0,
            sustain_s: 0.3,
            decay_s: 0.5,
            volume: 0.2,
            vibrato: (5.0, 0.008),
            steps: &[1.0, 1.26, 1.5, 2.0, 2.52],
            ..BASE
        },
    }
}

/// Small deterministic noise source (xorshift), so a cue sounds the same every time.
fn noise(state: &mut u32) -> f32 {
    *state ^= *state << 13;
    *state ^= *state >> 17;
    *state ^= *state << 5;
    (*state as f32 / u32::MAX as f32) * 2.0 - 1.0
}

/// Renders a voice to mono samples in -1.0..=1.0.
pub fn render(v: &Voice) -> Vec<f32> {
    let length = v.attack_s + v.sustain_s + v.decay_s;
    let count = (length * SAMPLE_RATE as f32).ceil() as usize;
    let dt = 1.0 / SAMPLE_RATE as f32;
    let mut out = Vec::with_capacity(count);
    let mut phase = 0.0f32;
    let mut rng = 0x9e37_79b9u32;
    let mut held = noise(&mut rng);
    for i in 0..count {
        let t = i as f32 * dt;
        let progress = t / length;
        let mut hz = v.from_hz * (v.to_hz / v.from_hz).powf(progress);
        if !v.steps.is_empty() {
            let step = ((progress * v.steps.len() as f32) as usize).min(v.steps.len() - 1);
            hz *= v.steps[step];
        }
        let (vib_hz, vib_depth) = v.vibrato;
        hz *= 1.0 + vib_depth * (std::f32::consts::TAU * vib_hz * t).sin();
        let before = phase;
        phase = (phase + hz * dt).fract();
        let sample = match v.wave {
            Wave::Square => {
                if phase < 0.5 {
                    1.0
                } else {
                    -1.0
                }
            }
            Wave::Saw => phase * 2.0 - 1.0,
            Wave::Triangle => 1.0 - 4.0 * (phase - 0.5).abs(),
            Wave::Noise => {
                if phase < before {
                    held = noise(&mut rng);
                }
                held
            }
        };
        out.push(sample * envelope(v, t) * v.volume);
    }
    out
}

fn envelope(v: &Voice, t: f32) -> f32 {
    if t < v.attack_s {
        t / v.attack_s.max(f32::EPSILON)
    } else if t < v.attack_s + v.sustain_s {
        1.0
    } else {
        let into_decay = t - v.attack_s - v.sustain_s;
        (1.0 - into_decay / v.decay_s.max(f32::EPSILON)).max(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_cue_renders_a_short_audible_clip() {
        for cue in Cue::ALL {
            let v = voice(cue);
            let samples = render(&v);
            let seconds = samples.len() as f32 / SAMPLE_RATE as f32;
            assert!((0.05..=1.0).contains(&seconds), "{cue:?}: {seconds} s");
            let peak = samples.iter().fold(0.0f32, |m, s| m.max(s.abs()));
            assert!(peak > 0.05 && peak <= 1.0, "{cue:?}: peak {peak}");
        }
    }

    #[test]
    fn clips_fade_out_instead_of_clicking() {
        for cue in Cue::ALL {
            let samples = render(&voice(cue));
            let last = samples.last().copied().unwrap_or(0.0);
            assert!(last.abs() < 0.02, "{cue:?} ends at {last}");
        }
    }

    #[test]
    fn rendering_is_deterministic() {
        assert_eq!(render(&voice(Cue::Slam)), render(&voice(Cue::Slam)));
    }
}
