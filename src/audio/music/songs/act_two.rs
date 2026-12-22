//! The second night, stages 11 to 20.

use crate::audio::music::voices::Tone;
use crate::audio::music::{EMPTY, Section, Song};

/// E minor with a Phrygian flat second, fast and driving. The verse is the loop of M15.
pub const EMBER: Song = Song {
    title: "EMBER RUN",
    bpm: 128.0,
    beats_per_bar: 4,
    swing: 0.5,
    order: &[0, 1, 0, 2, 1],
    sections: &[
        Section {
            chords: "Em | Fmaj7 | C | Bdim | Em | Fmaj7 | Am7 | B7",
            lead: &[
                "e5 . f5 . g5 - . . e5 . d5 . b4 - - .",
                "e5 . g5 . c6 - - . a5 . g5 . f5 - - .",
                "c5 . e5 . g5 - . a5 g5 - . . e5 - - .",
                "b4 - . d5 f5 - . . d5 - b4 - - - - .",
                "e5 . f5 . g5 - . . e5 . d5 . b4 - - .",
                "e5 . g5 . c6 - - . a5 . g5 . f5 - - .",
                "c5 . e5 . g5 - . a5 g5 - . . e5 - - .",
                "b4 - . d#5 f#5 - . . a5 - f#5 - d#5 - - .",
            ],
            tone: Tone::Bell,
            arp: "0.0.1.0.2.0.1.0.",
            bass: "rrrrrrrr",
            kick: "x.x.x.x.",
            snare: "..x...x.",
            hat: ".x.x.x.x",
            pad: 0.6,
            ..EMPTY
        },
        Section {
            chords: "Am | Em | F | C | Am | Em | F | B7",
            lead: &[
                "a5 - - - c6 - b5 a5",
                "g5 - - - e5 - - .",
                "a5 - - - c6 - d6 c6",
                "g5 - - - - - e5 .",
                "a5 - - - c6 - e6 d6",
                "b5 - - - g5 - b5 -",
                "c6 - a5 - f5 - a5 -",
                "b5 - - - d#5 - f#5 -",
            ],
            tone: Tone::Reed,
            harmony: true,
            arp: "0123212301232123",
            bass: "r.rr5.ro",
            kick: "x.x.x.x.",
            snare: "..x...x.",
            hat: "xxxxxxxx",
            pad: 1.0,
        },
        Section {
            chords: "Em | Em | F | F | Em | Em | G | B7",
            lead: &[
                "e5 . . . b4 . . . e5 . . . g5 . . .",
                "f#5 . . . e5 . . . b4 . . . . . . .",
                "f5 . . . c5 . . . f5 . . . a5 . . .",
                "g5 . . . f5 . . . c5 . . . . . . .",
                "e5 . b4 . e5 . g5 . b5 . g5 . e5 . b4 .",
                "e5 . b4 . e5 . g5 . b5 . d6 . b5 . g5 .",
                "g5 . d5 . g5 . b5 . d6 . b5 . g5 . d5 .",
                "f#5 . b4 . d#5 . f#5 . a5 . b5 . d#6 - - .",
            ],
            tone: Tone::Pluck,
            bass: "r...r.r.",
            kick: "x...x...",
            hat: "..x...x.",
            pad: 0.9,
            ..EMPTY
        },
    ],
};

/// Storm over the ridge: C minor at a gallop, with a wide half-time chorus.
pub const STORM: Song = Song {
    title: "HEADWIND",
    bpm: 144.0,
    beats_per_bar: 4,
    swing: 0.5,
    order: &[0, 0, 1, 0, 1],
    sections: &[
        Section {
            chords: "Cm | Cm | Ab | Bb | Cm | Eb | Fm | G7",
            lead: &[
                "c5 . c5 eb5 g5 - f5 eb5",
                "d5 . bb4 . c5 - - .",
                "c5 . eb5 ab5 - g5 eb5 c5",
                "d5 . f5 bb5 - ab5 f5 .",
                "g5 . g5 c6 - bb5 g5 eb5",
                "bb5 - g5 . eb5 - g5 -",
                "ab5 - f5 - c5 - f5 ab5",
                "g5 - - - b4 - d5 -",
            ],
            tone: Tone::Reed,
            arp: "0.2.1.2.0.2.1.2.",
            bass: "r.rrr.rr",
            kick: "x..xx...",
            snare: "..x...x.",
            hat: "xoxoxoxo",
            pad: 0.7,
            ..EMPTY
        },
        Section {
            chords: "Ab | Bb | Gm | Cm | Ab | Bb | G7 | G7",
            lead: &[
                "c6 - - - - - bb5 ab5",
                "bb5 - - - f5 - - -",
                "g5 - - - - - bb5 d6",
                "c6 - - - g5 - - -",
                "eb6 - - - - - d6 c6",
                "d6 - - - bb5 - f5 -",
                "g5 - - b5 - - d6 -",
                "f6 - d6 - b5 - g5 -",
            ],
            tone: Tone::Bell,
            harmony: true,
            arp: "0123212301232123",
            bass: "r---5-r-",
            kick: "x.....x.",
            snare: "....x...",
            hat: "x.x.x.x.",
            pad: 1.3,
        },
    ],
};

/// For the stages that keep time: A harmonic minor, plucked, over a tick and a tock.
pub const CLOCKWORK: Song = Song {
    title: "TICK TOCK",
    bpm: 108.0,
    beats_per_bar: 4,
    swing: 0.5,
    order: &[0, 1, 0, 1],
    sections: &[
        Section {
            chords: "Am | E7 | Am | E7 | Dm | Am | F | E7",
            lead: &[
                "a5 . e5 . c5 . e5 . a5 . b5 . c6 . a5 .",
                "b5 . g#5 . e5 . g#5 . b5 - - - . . . .",
                "c6 . a5 . e5 . a5 . c6 . d6 . e6 . c6 .",
                "d6 . b5 . g#5 . b5 . e5 - - - . . . .",
                "f5 . a5 . d6 . a5 . f5 . a5 . d6 - - -",
                "e5 . a5 . c6 . a5 . e5 . a5 . c6 - - -",
                "f5 . a5 . c6 . a5 . f5 . g5 . a5 . f5 .",
                "e5 . g#5 . b5 . d6 . e6 - - - . . . .",
            ],
            tone: Tone::Pluck,
            bass: "r...5...",
            kick: "x...x...",
            hat: "x.o.x.o.",
            pad: 0.6,
            ..EMPTY
        },
        Section {
            chords: "C | G | Am | Em | F | C | Dm | E7",
            lead: &[
                "g5 - e5 g5 c6 - b5 c6",
                "d6 - - - b5 - g5 -",
                "c6 - a5 c6 e6 - d6 c6",
                "b5 - - - g5 - e5 -",
                "a5 - f5 a5 c6 - d6 c6",
                "g5 - - - e5 - c5 -",
                "f5 - a5 - d6 - c6 -",
                "b5 - - - g#5 - e5 -",
            ],
            tone: Tone::Bell,
            harmony: true,
            arp: "0.1.2.1.0.1.2.3.",
            bass: "r.5.o.5.",
            kick: "x...x...",
            snare: "..x...x.",
            hat: "xoxoxoxo",
            pad: 1.0,
        },
    ],
};
