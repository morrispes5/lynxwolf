//! The first night, stages 1 to 10.

use crate::audio::music::voices::Tone;
use crate::audio::music::{EMPTY, Section, Song};

const HUNT_VERSE: &[&str] = &[
    "d5 - f5 - a5 - - g5 d5 - c5 - a4 - - -",
    "d5 - f5 - c6 - - a5 g5 - - f5 d5 - - -",
    "c5 - e5 - g5 - - f5 c5 - d5 - e5 - - -",
    "a4 - c5 - f5 - - e5 d5 - c5 - a4 - - -",
    "d5 - f5 - a5 - - g5 d5 - c5 - a4 - - -",
    "d5 - f5 - c6 - - a5 g5 - - f5 d5 - - -",
    "c5 - e5 - g5 - - f5 c5 - d5 - e5 - - -",
    "a4 - c5 - e5 - - d5 c5 - b4 - a4 - - -",
];

/// The hunt: D minor, brisk and cheeky. The verse is the melody of PR #11's first loop; the
/// chorus and the tiptoe bridge are new.
pub const HUNT: Song = Song {
    title: "THE HUNT",
    bpm: 112.0,
    beats_per_bar: 4,
    swing: 0.5,
    order: &[0, 1, 2, 0, 1],
    sections: &[
        Section {
            chords: "Dm | Dm7 | C | F | Dm | Bb | C | Am",
            lead: HUNT_VERSE,
            tone: Tone::Bell,
            arp: "..1...2...1...2.",
            bass: "r--.r-5.",
            kick: "x...x...",
            snare: "..x...x.",
            hat: ".x.x.x.x",
            pad: 0.8,
            ..EMPTY
        },
        Section {
            chords: "Gm | C | F | Bb | Gm | A7 | Dm | Dm",
            lead: &[
                "g5 - - a5 bb5 - a5 - g5 - d5 - bb4 - d5 -",
                "e5 - - f5 g5 - e5 - c5 - e5 - g5 - - -",
                "a5 - - bb5 c6 - a5 - f5 - a5 - c6 - - -",
                "bb5 - a5 - g5 - f5 - d5 - - - f5 - g5 -",
                "bb5 - - a5 g5 - bb5 - d6 - - - bb5 - g5 -",
                "a5 - - g5 e5 - g5 - c#5 - - - e5 - g5 -",
                "f5 - - e5 d5 - a4 - d5 - f5 - a5 - - -",
                "d5 - - - . . a4 . c5 . d5 . f5 . g5 .",
            ],
            tone: Tone::Reed,
            harmony: true,
            arp: "0.1.2.1.",
            bass: "r.rr5.oa",
            kick: "x..xx...",
            snare: "..x...x.",
            hat: "xxxxxxxx",
            pad: 0.8,
        },
        Section {
            chords: "Dm | Dm | Bb | A | Dm | Gm | Bb | A7",
            lead: &[
                "d5 . . a4 . . d5 . . . f5 . . e5 . .",
                "d5 . . a4 . . c5 . . . a4 . . . . .",
                "d5 . . bb4 . . d5 . . . f5 . . d5 . .",
                "c#5 . . a4 . . c#5 . . . e5 . . . . .",
                "d5 . . a4 . . d5 . . . f5 . . a5 . .",
                "g5 . . d5 . . g5 . . . bb5 . . g5 . .",
                "f5 . . d5 . . f5 . . . bb5 . . a5 . .",
                "a5 . g5 . e5 . c#5 . e5 . . . a4 . . .",
            ],
            tone: Tone::Pluck,
            bass: "r...5...",
            kick: "x.......",
            hat: "..o.o.oo",
            pad: 0.6,
            ..EMPTY
        },
    ],
};

/// The bog: G minor, a swinging tuba walk with a silly half-step slide.
pub const MIRE: Song = Song {
    title: "MUD BOOTS",
    bpm: 104.0,
    beats_per_bar: 4,
    swing: 0.64,
    order: &[0, 1, 2, 0],
    sections: &[
        Section {
            chords: "Gm | Gm | Cm | Gm | Eb | D7 | Gm | D7",
            lead: &[
                "g4 . bb4 d5 . c#5 d5 .",
                "bb4 . g4 . d5 - - .",
                "c5 . eb5 g5 . f#5 g5 .",
                "eb5 . d5 bb4 g4 - - .",
                "g5 . eb5 . bb4 . eb5 g5",
                "f#5 - d5 . c5 . a4 .",
                "bb4 . d5 g5 . f5 d5 bb4",
                "a4 . c5 . d5 - - .",
            ],
            tone: Tone::Reed,
            arp: "..1...2.",
            bass: "r.5.r.5.",
            kick: "x...x...",
            snare: "..o...x.",
            hat: "x.xox.xo",
            pad: 0.5,
            ..EMPTY
        },
        Section {
            chords: "Cm | F7 | Bb | Eb | Adim | D7 | Gm | D7",
            lead: &[
                "c5 - eb5 g5 - eb5 c5 .",
                "a4 - c5 f5 - eb5 c5 .",
                "bb4 - d5 f5 - d5 bb4 .",
                "g4 - bb4 eb5 - d5 bb4 .",
                "c5 . eb5 . a5 - g5 eb5",
                "f#5 . a5 . d5 - c5 a4",
                "bb4 . a4 . g4 - - -",
                ". . f#5 . a5 . d5 .",
            ],
            tone: Tone::Bell,
            harmony: true,
            arp: ".1.2.1.2",
            bass: "r.5.o.5a",
            kick: "x..xx...",
            snare: "..x...x.",
            hat: "x.xox.xo",
            pad: 0.8,
        },
        Section {
            chords: "Gm | Gm | Eb | D | Gm | Cm | D7 | D7",
            lead: &[
                ". . . . . . . .",
                ". . g5 . bb5 . g5 .",
                ". . . . . . . .",
                ". . f#5 . a5 . f#5 .",
                ". . . . g5 . bb5 .",
                ". . c6 . g5 . eb5 .",
                "d5 . f#5 . a5 . c6 .",
                "a5 . f#5 . d5 - - .",
            ],
            tone: Tone::Pluck,
            bass: "r.r5.5oa",
            kick: "x..x.x..",
            snare: "...o..x.",
            hat: "xoxoxoxo",
            pad: 0.4,
            ..EMPTY
        },
    ],
};

/// Fog and northern lights: E minor on a music box, slow, with wide leaps.
pub const FROST: Song = Song {
    title: "THIN ICE",
    bpm: 84.0,
    beats_per_bar: 4,
    swing: 0.5,
    order: &[0, 1, 0],
    sections: &[
        Section {
            chords: "Em7 | Cmaj7 | G | D | Em7 | Cmaj7 | Am7 | B7",
            lead: &[
                "e5 - b5 - g5 - f#5 -",
                "e5 - - - g5 - b4 -",
                "d5 - b5 - g5 - d5 -",
                "f#5 - - - a5 - - -",
                "e5 - b5 - d6 - b5 -",
                "c6 - - - g5 - e5 -",
                "a5 - g5 - e5 - c5 -",
                "d#5 - - - f#5 - b5 -",
            ],
            tone: Tone::MusicBox,
            arp: "0.2.3.2.1.2.3.2.",
            bass: "r-------",
            hat: "..o...o.",
            pad: 1.3,
            ..EMPTY
        },
        Section {
            chords: "Cmaj7 | D | Bm7 | Em7 | Cmaj7 | D | G | B7",
            lead: &[
                "g5 - - b5 - - e6 -",
                "d6 - - a5 - - f#5 -",
                "b5 - - d6 - - f#6 -",
                "e6 - - - b5 - g5 -",
                "g5 - - b5 - - e6 -",
                "f#6 - - e6 d6 - a5 -",
                "b5 - - - g5 - d5 -",
                "d#5 - f#5 - a5 - b5 -",
            ],
            tone: Tone::Flute,
            harmony: true,
            arp: "0123213201232132",
            bass: "r---5---",
            kick: "x.......",
            snare: "....o...",
            hat: "x.o.x.o.",
            pad: 1.3,
        },
    ],
};

const LANTERN_VERSE: &[&str] = &[
    "a4 - c5 - e5 -",
    "a5 - - - g5 e5",
    "f5 - - - e5 -",
    "c5 - - - . .",
    "g4 - c5 - e5 -",
    "g5 - - - f5 e5",
    "e5 - - - d5 -",
    "b4 - - - . .",
    "a4 - c5 - e5 -",
    "a5 - - - b5 c6",
    "d6 - - - c6 a5",
    "f5 - - - . .",
    "a5 - g5 - f5 -",
    "e5 - g#4 - b4 -",
    "a4 - - - - -",
    ". . . . e5 -",
];

/// The lantern camp: a waltz in A minor that turns warm in the middle.
pub const LANTERN: Song = Song {
    title: "LANTERN WALTZ",
    bpm: 138.0,
    beats_per_bar: 3,
    swing: 0.5,
    order: &[0, 1, 0],
    sections: &[
        Section {
            chords: "Am | Am | F | F | C | C | E7 | E7 | Am | Am | Dm | Dm | F | E7 | Am | Am",
            lead: LANTERN_VERSE,
            tone: Tone::Reed,
            arp: "..1.2.",
            bass: "r-----",
            kick: "x.....",
            hat: "..x.x.",
            pad: 0.8,
            ..EMPTY
        },
        Section {
            chords: "F | G | C | Am | F | G | C | C7 | F | G | Em | Am | Dm | E7 | Am | Am",
            lead: &[
                "a5 - - - c6 -",
                "b5 - - - g5 -",
                "e5 - g5 - c6 -",
                "a5 - - - e5 -",
                "a5 - - - c6 -",
                "d6 - - - b5 -",
                "c6 - - - - -",
                ". . bb5 - g5 -",
                "a5 - - - f5 -",
                "g5 - - - d5 -",
                "g5 - - - b4 -",
                "c5 - - - e5 -",
                "f5 - - - a5 -",
                "g#5 - - - e5 -",
                "a5 - - - - -",
                ". . . . . .",
            ],
            tone: Tone::Bell,
            harmony: true,
            arp: "012321",
            bass: "r---5-",
            kick: "x.....",
            snare: "..o.o.",
            hat: "x.x.x.",
            pad: 1.1,
        },
    ],
};

/// Deeper in the forest: A minor with a flat second and a raised seventh. The verse is the
/// loop of M6; the middle, where the trees open for a moment, is new.
pub const HOLLOW: Song = Song {
    title: "HOLLOW WOOD",
    bpm: 92.0,
    beats_per_bar: 4,
    swing: 0.5,
    order: &[0, 1, 0],
    sections: &[
        Section {
            chords: "Am | Bb | Dm | E7 | Am | Edim | E7 | Am",
            lead: &[
                "e5 - - c5 a4 - - .",
                "f5 - e5 . bb4 - - -",
                "d5 - - f5 a5 - g5 .",
                "e5 - - . g#4 - - -",
                "a4 c5 e5 - . a5 - .",
                "g5 . f5 e5 bb4 - - -",
                "d5 - - c5 b4 g#4 - .",
                "a4 - - - - - - .",
            ],
            tone: Tone::Bell,
            arp: "0...2...",
            bass: "r------.",
            hat: ".o...o..",
            pad: 1.2,
            ..EMPTY
        },
        Section {
            chords: "Dm | Am | Dm | Am | F | C | Bb | E7",
            lead: &[
                ". a4 d5 f5 a5 - - -",
                "g5 - e5 - c5 - - -",
                ". a4 d5 f5 a5 - b5 -",
                "c6 - b5 - a5 - - -",
                ". c5 f5 a5 c6 - - -",
                "b5 - g5 - e5 - - -",
                "d5 - f5 - bb5 - a5 -",
                "g#5 - - - e5 - - -",
            ],
            tone: Tone::Flute,
            harmony: true,
            arp: "0.1.2.1.",
            bass: "r---5---",
            kick: "x...o...",
            hat: "..o...o.",
            pad: 1.2,
            ..EMPTY
        },
    ],
};
