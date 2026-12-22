//! The main theme and the shop's song.

use crate::audio::music::voices::Tone;
use crate::audio::music::{EMPTY, Section, Song};

/// The main theme (title, menus and the full moon of stage 10): D minor, unhurried. The
/// motif alone, then with the band, a chorus that lifts to F, a quiet bridge, and home.
pub const MOONRISE: Song = Song {
    title: "MOONRISE",
    bpm: 100.0,
    beats_per_bar: 4,
    swing: 0.5,
    order: &[0, 1, 2, 3, 2],
    sections: &[
        Section {
            chords: "Dm | Bb | F | C | Dm | Bb | Gm | A7",
            lead: MOONRISE_VERSE,
            tone: Tone::Flute,
            arp: "0.1.2.1.",
            bass: "r-------",
            pad: 1.0,
            ..EMPTY
        },
        Section {
            chords: "Dm | Bb | F | C | Dm | Bb | Gm | A7",
            lead: MOONRISE_VERSE,
            tone: Tone::Bell,
            harmony: true,
            arp: "0121321201213212",
            bass: "r--r5-r-",
            kick: "x...x...",
            snare: "..o...x.",
            hat: "x.x.x.x.",
            pad: 0.8,
        },
        Section {
            chords: "F | C/E | Dm | Bb | F | C | Bb | C7",
            lead: &[
                "a5 - - c6 - - f6 -",
                "e6 - - d6 c6 - g5 -",
                "a5 - - d6 - - c6 a5",
                "bb5 - - - f5 - g5 -",
                "a5 - - c6 - - f6 -",
                "g6 - - f6 e6 - c6 -",
                "d6 - - f6 - - d6 bb5",
                "c6 - - - g5 - a5 bb5",
            ],
            tone: Tone::Bell,
            harmony: true,
            arp: "0123213201232132",
            bass: "r-r5o-5a",
            kick: "x..x..x.",
            snare: "..x...x.",
            hat: "xoxoxoxo",
            pad: 1.0,
        },
        Section {
            chords: "Gm | Am | Bb | F/A | Gm | Dm | Edim | A7",
            lead: &[
                ". . d5 g5 bb5 - a5 g5",
                "a5 - - - e5 - - .",
                ". . f5 bb5 d6 - c6 bb5",
                "c6 - - - a5 - - .",
                "bb5 - a5 g5 d5 - g5 -",
                "a5 - f5 - d5 - - -",
                "g5 - bb5 - e5 - g5 -",
                "a5 - - - c#5 - e5 g5",
            ],
            tone: Tone::Flute,
            arp: "0.2.1.3.",
            bass: "r---5---",
            hat: "..o...o.",
            pad: 1.2,
            ..EMPTY
        },
    ],
};

const MOONRISE_VERSE: &[&str] = &[
    "d5 - f5 a5 - - g5 f5",
    "d5 - - f5 - - d5 -",
    "c5 - f5 g5 a5 - - g5",
    "g5 - e5 - c5 - - .",
    "d5 - f5 a5 - - c6 a5",
    "bb5 - - a5 g5 - f5 -",
    "g5 - bb5 - d6 - c6 bb5",
    "a5 - - - c#5 - e5 -",
];

/// The shop: a lazy swing in F with sevenths, like a den with a fire going.
pub const DEN: Song = Song {
    title: "THE DEN",
    bpm: 92.0,
    beats_per_bar: 4,
    swing: 0.62,
    order: &[0, 1, 0],
    sections: &[
        Section {
            chords: "Fmaj7 | Dm7 | Gm7 | C7 | Am7 | Dm7 | Gm7 C7 | Fmaj7",
            lead: &[
                "a4 - c5 e5 - d5 c5 .",
                "a4 - f4 . a4 c5 - .",
                "bb4 - d5 f5 - d5 bb4 .",
                "g4 - bb4 - e5 - - .",
                "g5 - e5 c5 - e5 g5 .",
                "f5 - d5 . c5 a4 - .",
                "bb4 - d5 - e5 - g5 -",
                "a5 - - - f5 - . .",
            ],
            tone: Tone::Reed,
            arp: ".1.2.3.2",
            bass: "r.5.o.5a",
            kick: "x...x...",
            snare: "..o...o.",
            hat: "x.xox.xo",
            pad: 0.9,
            ..EMPTY
        },
        Section {
            chords: "Bbmaj7 | Bbm6 | Am7 | D7 | Gm7 | C7 | Fmaj7 | C7",
            lead: &[
                "d5 - f5 a5 - f5 d5 .",
                "db5 - f5 g5 - f5 db5 .",
                "c5 - e5 g5 - e5 c5 .",
                "f#5 - - d5 a4 - c5 .",
                "bb4 - d5 g5 - f5 d5 .",
                "e5 - - g5 bb5 - g5 .",
                "a5 - - - c6 - - .",
                "bb5 - g5 - e5 - c5 .",
            ],
            tone: Tone::MusicBox,
            harmony: true,
            arp: ".0.1.2.1",
            bass: "r-5-o-5a",
            kick: "x...x...",
            snare: "..o...x.",
            hat: "x.xox.xo",
            pad: 1.0,
        },
    ],
};
