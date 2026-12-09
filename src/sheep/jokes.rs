//! The sheep's words (ROADMAP 5.3): a taunt when the wolf first sees it, and joke lines on
//! a death and on a catch (`GAME_DESIGN.md` 8.3). The view is `crate::ui::joke_view`.
//!
//! Every line uses only glyphs the bitmap font has; the tests check the pools here and the
//! loader checks the taunts in level files.

use bevy::prelude::*;

/// The stage's taunts, from its level file, on the sheep entity.
#[derive(Component, Clone, Debug, Default, PartialEq)]
pub struct Taunts(pub Vec<String>);

/// Shown after a death, one at random (never the same twice in a row).
pub const DEATH_JOKES: [&str; 10] = [
    "SHEEP DIDN'T EVEN WAIT FOR YOU.",
    "THAT WAS A SOCK WITH AMBITIONS.",
    "TRUST NOTHING WITH WOOL.",
    "THE SHEEP IS TAKING NOTES.",
    "BAA-D LUCK.",
    "THE GRASS SAW THAT.",
    "SOMEWHERE, A SHEEP IS LAUGHING.",
    "WOLVES DON'T GIVE UP. RIGHT?",
    "THE FOREST WILL TALK ABOUT THIS.",
    "HUNGRY AND HUMBLE.",
];

/// Shown on the CAUGHT panel.
pub const CLEAR_JOKES: [&str; 6] = [
    "NOM. WORTH EVERY DEATH.",
    "WOOL IN YOUR TEETH FOR A WEEK.",
    "THE OTHER SHEEP HEARD ABOUT THIS.",
    "DINNER IS SERVED. FINALLY.",
    "ONE SHEEP DOWN. THE FLOCK IS NERVOUS.",
    "IT TASTED LIKE REVENGE.",
];

/// A small seeded picker: the same seed gives the same lines, which keeps tests exact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JokeDeck {
    state: u64,
    last: Option<usize>,
}

impl JokeDeck {
    pub fn new(seed: u64) -> Self {
        Self {
            // xorshift has one bad state, zero.
            state: seed | 1,
            last: None,
        }
    }

    /// An index into a pool of `len` lines, never the one picked last (when `len` > 1).
    pub fn pick(&mut self, len: usize) -> usize {
        if len == 0 {
            return 0;
        }
        loop {
            self.state ^= self.state << 13;
            self.state ^= self.state >> 7;
            self.state ^= self.state << 17;
            let i = (self.state % len as u64) as usize;
            if len == 1 || self.last != Some(i) {
                self.last = Some(i);
                return i;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::signs::check_words;

    #[test]
    fn every_joke_is_drawable_and_short() {
        for line in DEATH_JOKES.iter().chain(&CLEAR_JOKES) {
            assert!(check_words(line).is_ok(), "{line}");
        }
    }

    #[test]
    fn the_deck_never_repeats_a_line_twice_in_a_row() {
        let mut deck = JokeDeck::new(42);
        let picks: Vec<usize> = (0..200).map(|_| deck.pick(DEATH_JOKES.len())).collect();
        assert!(picks.windows(2).all(|w| w[0] != w[1]));
        assert!(picks.iter().all(|&i| i < DEATH_JOKES.len()));
        // Over many picks, every line comes up.
        for i in 0..DEATH_JOKES.len() {
            assert!(picks.contains(&i), "line {i} never picked");
        }
        assert_eq!(JokeDeck::new(1).pick(1), 0);
        assert_eq!(JokeDeck::new(1).pick(0), 0);
    }
}
