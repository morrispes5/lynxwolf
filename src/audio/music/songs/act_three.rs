//! The third night, stages 21 to 30, and the end of an act.

use crate::audio::music::voices::Tone;
use crate::audio::music::{EMPTY, Section, Song};

/// The tower: F minor, a tune that keeps climbing and has to start again.
pub const TOWER: Song = Song {
    title: "UPSTAIRS",
    bpm: 122.0,
    beats_per_bar: 4,
    swing: 0.5,
    order: &[0, 0, 1, 2, 1],
    sections: &[
        Section {
            chords: "Fm | Ab | Bbm | C | Fm | Ab | Db | C7",
            lead: &[
                "f5 - c5 - f5 g5 ab5 -",
                "c6 - - ab5 eb5 - - .",
                "bb4 - db5 - f5 - bb5 -",
                "g5 - - e5 c5 - - .",
                "f5 - c5 - f5 g5 ab5 -",
                "eb6 - - c6 ab5 - c6 -",
                "db6 - ab5 - f5 - ab5 -",
                "bb5 - g5 - e5 - c5 -",
            ],
            tone: Tone::Bell,
            arp: "0123012301230123",
            bass: "r.r.o.r.",
            kick: "x...x...",
            snare: "..x...x.",
            hat: ".x.x.x.x",
            pad: 0.8,
            ..EMPTY
        },
        Section {
            chords: "Db | Eb | Cm | Fm | Db | Eb | Ab | C7",
            lead: &[
                "f5 - ab5 - db6 - - c6",
                "bb5 - - - g5 - bb5 -",
                "c6 - eb6 - g5 - - bb5",
                "ab5 - - - f5 - - -",
                "f5 - ab5 - db6 - eb6 f6",
                "eb6 - - - bb5 - g5 -",
                "c6 - - - ab5 - eb5 -",
                "e5 - g5 - bb5 - c6 -",
            ],
            tone: Tone::Reed,
            harmony: true,
            arp: "0123432101234321",
            bass: "r.rr5.oa",
            kick: "x..xx.x.",
            snare: "..x...x.",
            hat: "xxxxxxxx",
            pad: 1.1,
        },
        Section {
            chords: "Fm | Fm | Bbm | Bbm | Db | Eb | C | C7",
            lead: &[
                "f4 . ab4 . c5 . f5 .",
                "ab5 - - - g5 - f5 -",
                "bb4 . db5 . f5 . bb5 .",
                "db6 - - - c6 - bb5 -",
                "db5 . f5 . ab5 . db6 .",
                "eb5 . g5 . bb5 . eb6 .",
                "e5 . g5 . c6 . e6 .",
                "g6 - - e6 - - bb5 -",
            ],
            tone: Tone::MusicBox,
            bass: "r-------",
            kick: "x.......",
            hat: "o.o.o.o.",
            pad: 1.3,
            ..EMPTY
        },
    ],
};

/// The last stage of an act: the motif in D major, as the sky gets light.
pub const DAWNBREAK: Song = Song {
    title: "DAWNBREAK",
    bpm: 116.0,
    beats_per_bar: 4,
    swing: 0.5,
    order: &[0, 1, 2, 0, 1],
    sections: &[
        Section {
            chords: "D | Bm | G | A | D | F#m | G | A",
            lead: &[
                "d5 - f#5 a5 - - g5 f#5",
                "d5 - - f#5 - - d5 b4",
                "b4 - d5 g5 - - f#5 d5",
                "e5 - - - a5 - - .",
                "d5 - f#5 a5 - - d6 a5",
                "c#6 - - a5 f#5 - a5 -",
                "b5 - - g5 - - b5 d6",
                "c#6 - - - e5 - a5 -",
            ],
            tone: Tone::Bell,
            arp: "0.1.2.1.0.1.2.3.",
            bass: "r--r5-r-",
            kick: "x...x...",
            snare: "..x...x.",
            hat: "x.x.x.x.",
            pad: 1.0,
            ..EMPTY
        },
        Section {
            chords: "G | A | F#m | Bm | G | A | D | D7",
            lead: &[
                "d6 - - b5 - - g5 -",
                "e6 - - c#6 - - a5 -",
                "f#6 - - e6 c#6 - a5 -",
                "d6 - - - b5 - f#5 -",
                "g5 - b5 - d6 - g6 -",
                "e6 - - - c#6 - e6 -",
                "d6 - - - - - a5 -",
                "f#5 - a5 - d6 - c6 .",
            ],
            tone: Tone::Reed,
            harmony: true,
            arp: "0123213201232132",
            bass: "r-r5o-5a",
            kick: "x..xx.x.",
            snare: "..x...x.",
            hat: "xoxoxoxo",
            pad: 1.2,
        },
        Section {
            chords: "Bm | G | D | A | Bm | G | Em | A",
            lead: &[
                ". f#5 b5 - d6 - c#6 b5",
                ". d5 g5 - b5 - a5 g5",
                ". d5 f#5 - a5 - g5 f#5",
                "e5 - - - - - . .",
                ". f#5 b5 - d6 - e6 f#6",
                ". g5 b5 - d6 - - -",
                "e5 - g5 - b5 - d6 -",
                "c#6 - - - a5 - - -",
            ],
            tone: Tone::Flute,
            arp: "0.1.2.1.",
            bass: "r---5---",
            hat: "..o...o.",
            pad: 1.3,
            ..EMPTY
        },
    ],
};
