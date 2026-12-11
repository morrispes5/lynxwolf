//! The background themes as note data. All are original, written for Lynxwolf: `HUNT` by
//! Codex (PR #11, see `assets/CREDITS.md`), `HOLLOW` for the later stages, `EMBER` for
//! Act II.

use super::Tone::{Bell, Pluck};
use super::{Note, Theme};

const fn n(midi: u8, beat: f32, beats: f32, level: f32, tone: super::Tone) -> Note {
    Note {
        midi,
        beat,
        beats,
        level,
        tone,
    }
}

/// Stages 1 to 5 and the menus: D minor, 112 BPM, a cheeky bell melody over a pulsing bass.
pub const HUNT: Theme = Theme {
    bpm: 112.0,
    melody: &[
        &[
            n(74, 0.0, 0.38, 0.23, Bell),
            n(77, 0.5, 0.32, 0.19, Bell),
            n(81, 1.0, 0.55, 0.23, Bell),
            n(79, 1.75, 0.25, 0.14, Pluck),
            n(74, 2.0, 0.35, 0.20, Bell),
            n(72, 2.5, 0.35, 0.18, Pluck),
            n(69, 3.0, 0.75, 0.22, Bell),
        ],
        &[
            n(74, 0.0, 0.35, 0.20, Bell),
            n(77, 0.5, 0.35, 0.17, Pluck),
            n(84, 1.0, 0.55, 0.24, Bell),
            n(81, 1.75, 0.25, 0.15, Pluck),
            n(79, 2.0, 0.45, 0.20, Bell),
            n(77, 2.75, 0.30, 0.16, Pluck),
            n(74, 3.25, 0.50, 0.20, Bell),
        ],
        &[
            n(72, 0.0, 0.35, 0.20, Bell),
            n(76, 0.5, 0.35, 0.18, Pluck),
            n(79, 1.0, 0.55, 0.24, Bell),
            n(77, 1.75, 0.25, 0.15, Pluck),
            n(72, 2.0, 0.35, 0.20, Bell),
            n(74, 2.5, 0.35, 0.18, Pluck),
            n(76, 3.0, 0.75, 0.22, Bell),
        ],
        &[
            n(69, 0.0, 0.40, 0.19, Bell),
            n(72, 0.5, 0.35, 0.18, Pluck),
            n(77, 1.0, 0.55, 0.23, Bell),
            n(76, 1.75, 0.25, 0.14, Pluck),
            n(74, 2.0, 0.35, 0.20, Bell),
            n(72, 2.5, 0.35, 0.17, Pluck),
            n(69, 3.0, 0.75, 0.23, Bell),
        ],
    ],
    bass: &[38, 45, 41, 48, 36, 43, 33, 40],
    bass_hits: &[0.0, 2.0],
    bass_beats: 1.5,
    bass_level: 0.20,
    pad: [(50, 1.0), (57, 0.6)],
    tick_level: 0.045,
};

/// Stages 6 to 10, deeper in the forest: A minor at 92 BPM, long bell notes, a flat second
/// (B flat) and the raised seventh (G sharp) for unease, one long bass note a bar, and a
/// quiet tick.
pub const HOLLOW: Theme = Theme {
    bpm: 92.0,
    melody: &[
        &[
            n(76, 0.0, 1.0, 0.20, Bell),
            n(72, 1.5, 0.5, 0.14, Pluck),
            n(69, 2.0, 1.5, 0.20, Bell),
        ],
        &[
            n(77, 0.0, 0.75, 0.18, Bell),
            n(76, 1.0, 0.5, 0.14, Pluck),
            n(70, 2.0, 1.75, 0.20, Bell),
        ],
        &[
            n(74, 0.0, 1.0, 0.20, Bell),
            n(77, 1.5, 0.5, 0.14, Pluck),
            n(81, 2.0, 1.0, 0.18, Bell),
            n(79, 3.0, 0.75, 0.14, Pluck),
        ],
        &[n(76, 0.0, 1.5, 0.20, Bell), n(68, 2.0, 1.75, 0.18, Bell)],
        &[
            n(69, 0.0, 0.5, 0.18, Pluck),
            n(72, 0.5, 0.5, 0.16, Pluck),
            n(76, 1.0, 1.0, 0.20, Bell),
            n(81, 2.5, 1.25, 0.20, Bell),
        ],
        &[
            n(79, 0.0, 0.75, 0.18, Bell),
            n(77, 1.0, 0.5, 0.14, Pluck),
            n(76, 1.5, 0.5, 0.14, Pluck),
            n(70, 2.0, 1.75, 0.20, Bell),
        ],
        &[
            n(74, 0.0, 1.0, 0.18, Bell),
            n(72, 1.5, 0.5, 0.14, Pluck),
            n(71, 2.0, 0.5, 0.14, Pluck),
            n(68, 2.5, 1.25, 0.18, Bell),
        ],
        &[n(69, 0.0, 3.75, 0.22, Bell)],
    ],
    bass: &[45, 46, 38, 40, 45, 41, 38, 40],
    bass_hits: &[0.0],
    bass_beats: 3.5,
    bass_level: 0.22,
    pad: [(45, 1.0), (52, 0.6)],
    tick_level: 0.02,
};

/// Act II, stages 11 and on: E minor with a Phrygian flat second (F) at 128 BPM. A driving
/// four-on-the-floor bass and short pluck runs that climb and fall back, so the second night
/// feels faster than the first without getting louder.
pub const EMBER: Theme = Theme {
    bpm: 128.0,
    melody: &[
        &[
            n(76, 0.0, 0.25, 0.18, Pluck),
            n(77, 0.5, 0.25, 0.16, Pluck),
            n(79, 1.0, 0.5, 0.20, Bell),
            n(76, 2.0, 0.25, 0.16, Pluck),
            n(74, 2.5, 0.25, 0.15, Pluck),
            n(71, 3.0, 0.75, 0.20, Bell),
        ],
        &[
            n(76, 0.0, 0.25, 0.18, Pluck),
            n(79, 0.5, 0.25, 0.16, Pluck),
            n(83, 1.0, 0.75, 0.21, Bell),
            n(81, 2.0, 0.25, 0.16, Pluck),
            n(79, 2.5, 0.25, 0.15, Pluck),
            n(77, 3.0, 0.75, 0.20, Bell),
        ],
        &[
            n(72, 0.0, 0.25, 0.18, Pluck),
            n(76, 0.5, 0.25, 0.16, Pluck),
            n(79, 1.0, 0.5, 0.20, Bell),
            n(81, 1.75, 0.25, 0.15, Pluck),
            n(79, 2.0, 0.5, 0.18, Bell),
            n(76, 3.0, 0.75, 0.20, Bell),
        ],
        &[
            n(71, 0.0, 0.5, 0.19, Bell),
            n(74, 0.75, 0.25, 0.15, Pluck),
            n(77, 1.0, 0.5, 0.20, Bell),
            n(75, 2.0, 0.5, 0.18, Bell),
            n(76, 2.5, 1.25, 0.22, Bell),
        ],
    ],
    bass: &[40, 41, 36, 35, 40, 41, 38, 35],
    bass_hits: &[0.0, 1.0, 2.0, 3.0],
    bass_beats: 0.75,
    bass_level: 0.18,
    pad: [(52, 1.0), (59, 0.6)],
    tick_level: 0.035,
};
