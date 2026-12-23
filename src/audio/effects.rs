//! The numbers behind each sound effect, for `synth.rs` to play.

use super::Cue;
use super::synth::{Voice, Wave};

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
            volume: 0.16,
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
            volume: 0.28,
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
            volume: 0.21,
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
            volume: 0.32,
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
        // Short and quiet: ten in a row must not tire.
        Cue::Coin => Voice {
            from_hz: 988.0,
            to_hz: 988.0,
            sustain_s: 0.07,
            decay_s: 0.12,
            volume: 0.14,
            steps: &[1.0, 1.335],
            ..BASE
        },
        Cue::Buy => Voice {
            wave: Wave::Triangle,
            from_hz: 587.0,
            to_hz: 587.0,
            sustain_s: 0.24,
            decay_s: 0.25,
            volume: 0.3,
            steps: &[1.0, 1.5, 1.335, 2.0],
            ..BASE
        },
        // Down a hole and up again.
        Cue::Dig => Voice {
            wave: Wave::Triangle,
            from_hz: 330.0,
            to_hz: 300.0,
            sustain_s: 0.24,
            decay_s: 0.08,
            volume: 0.3,
            steps: &[1.0, 0.75, 0.56, 0.75, 1.12],
            ..BASE
        },
    }
}
