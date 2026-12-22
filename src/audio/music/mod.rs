//! The background songs and the small synth that renders them.
//!
//! A [`Song`] is text: for each section the chords, a lead line, and patterns for the
//! arpeggio, the bass and the drums. `score.rs` turns that text into timed notes,
//! `voices.rs` holds the instruments, and `render.rs` mixes one bar at a time, so a song can
//! be made over a few frames while the game runs. The songs themselves are in `songs/`.
//! Nothing is downloaded and the game ships no music file.
//!
//! [`jukebox`] decides which song is on and keeps only the last few in memory.

pub mod chords;
pub mod jukebox;
pub mod render;
pub mod score;
pub mod songs;
pub mod voices;

use crate::level::data::Music;
use voices::Tone;

/// One looping piece.
#[derive(Clone, Copy, Debug)]
pub struct Song {
    /// The name the player sees (the shop's songs).
    pub title: &'static str,
    pub bpm: f32,
    /// 4, or 3 for a waltz.
    pub beats_per_bar: u32,
    /// Where the second half of a beat starts: 0.5 is straight, about 0.6 swings.
    pub swing: f32,
    /// Sections by index into `sections`, in playing order. The loop starts over after the
    /// last one.
    pub order: &'static [usize],
    pub sections: &'static [Section],
}

/// A few bars that belong together: a verse, a chorus, a bridge.
#[derive(Clone, Copy, Debug)]
pub struct Section {
    /// Bars split by `|`, each one chord or several of equal length: `"Dm | Bb C | F"`.
    /// A chord is a root, a kind (`chords::CHORDS`) and perhaps a bass note: `C/E`.
    pub chords: &'static str,
    /// The tune, one text per bar. A bar's words split it into equal steps: a note (`bb4`),
    /// `-` holds the note before (also over a bar line), `.` rests. Empty: no tune.
    pub lead: &'static [&'static str],
    pub tone: Tone,
    /// A second voice on the chord tone below each lead note.
    pub harmony: bool,
    /// Steps of a bar, each a digit picking a chord tone from the bottom up, or `.`.
    pub arp: &'static str,
    /// Steps of a bar: `r` root, `3`, `5`, `7`, `o` root an octave up, `a` a half step
    /// under the next bar's root, `-` hold, `.` rest.
    pub bass: &'static str,
    /// Steps of a bar per drum: `x` hit, `o` soft hit, `.` nothing.
    pub kick: &'static str,
    pub snare: &'static str,
    pub hat: &'static str,
    /// Level of the held chord, 0.0 for none.
    pub pad: f32,
}

/// A section with nothing in it, to fill in with `..EMPTY`.
pub const EMPTY: Section = Section {
    chords: "",
    lead: &[],
    tone: Tone::Bell,
    harmony: false,
    arp: "",
    bass: "",
    kick: "",
    snare: "",
    hat: "",
    pad: 0.0,
};

/// The notes of each piece.
pub fn song(music: Music) -> &'static Song {
    match music {
        Music::Moonrise => &songs::menus::MOONRISE,
        Music::Den => &songs::menus::DEN,
        Music::Hunt => &songs::act_one::HUNT,
        Music::Mire => &songs::act_one::MIRE,
        Music::Frost => &songs::act_one::FROST,
        Music::Lantern => &songs::act_one::LANTERN,
        Music::Hollow => &songs::act_one::HOLLOW,
        Music::Ember => &songs::act_two::EMBER,
        Music::Storm => &songs::act_two::STORM,
        Music::Clockwork => &songs::act_two::CLOCKWORK,
        Music::Tower => &songs::act_three::TOWER,
        Music::Dawnbreak => &songs::act_three::DAWNBREAK,
    }
}

#[cfg(test)]
mod tests;
