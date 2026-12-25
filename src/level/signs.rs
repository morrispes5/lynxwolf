//! Tutorial signs: a wooden sign in the level whose words show in a bubble while the wolf
//! stands near it (ROADMAP 5.1). The level file places them; `crate::ui::sign_view` draws
//! the bubble and the art plugin draws the post like a signpost prop.

use bevy::prelude::*;
use serde::Deserialize;

use crate::config::TILE_SIZE;
use crate::traps::Trap;
use crate::traps::kinds::TrapKind;
use crate::traps::mech::Mech;
use crate::ui::font::{has_glyph, text_width};

/// The widest a sign's words may be, in font pixels: the bubble must fit on screen with
/// room around it (the view is 480 px wide and the bubble is drawn at scale 1).
pub const MAX_SIGN_WIDTH: u32 = 200;

/// A run window calibrated for a standing start at the sign's center.
#[derive(Component, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SwingCue {
    pub col: usize,
    pub start_s: f32,
    pub window_s: f32,
    pub go: String,
}

impl SwingCue {
    pub(super) fn check(&self, traps: &[super::data::TrapDef]) -> Result<(), String> {
        check_words(&self.go)?;
        let mut periods = traps.iter().filter_map(|t| match t.kind {
            TrapKind::Pendulum { period_s, .. } if t.at.0 == self.col => Some(period_s),
            _ => None,
        });
        let Some(period) = periods.next() else {
            return Err("missing pendulum for sign".into());
        };
        if periods.next().is_some()
            || !(0.0..period).contains(&self.start_s)
            || !(0.0 < self.window_s && self.window_s < period)
        {
            return Err("invalid or ambiguous pendulum window".into());
        }
        Ok(())
    }

    /// The real trap clock pauses and resets with the log. Starting closer to the log
    /// shortens the run, so delay the signal by that much travel time.
    pub fn ready<'a>(
        &self,
        dx: f32,
        speed: f32,
        traps: impl Iterator<Item = (&'a Trap, &'a Mech)>,
    ) -> bool {
        let anchor = (self.col as f32 + 0.5) * TILE_SIZE;
        traps
            .filter(|(t, _)| t.home.x == anchor)
            .any(|(trap, mech)| {
                let TrapKind::Pendulum { period_s, .. } = trap.kind else {
                    return false;
                };
                (mech.clock - self.start_s - dx / speed).rem_euclid(period_s) < self.window_s
            })
    }
}

/// One placed sign.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SignDef {
    /// Tile (column, row from top) the post stands in.
    pub at: (usize, usize),
    /// The words, for keyboard players.
    pub text: String,
    /// Other words for touch players, when the keyboard words would not fit (arrow keys
    /// against the stick). `None` shows `text` to everyone.
    #[serde(default)]
    pub touch: Option<String>,
    /// Optional start signal from the pendulum guarding this stretch.
    #[serde(default)]
    pub swing: Option<SwingCue>,
}

/// A sign in the stage. Its transform sits at the post's feet.
#[derive(Component, Clone, Debug, PartialEq)]
pub struct Sign {
    pub text: String,
    pub touch: Option<String>,
}

impl Sign {
    /// The words to show for the current input device.
    pub fn words(&self, touch: bool) -> &str {
        match (&self.touch, touch) {
            (Some(words), true) => words,
            _ => &self.text,
        }
    }
}

impl From<&SignDef> for Sign {
    fn from(def: &SignDef) -> Self {
        Self {
            text: def.text.clone(),
            touch: def.touch.clone(),
        }
    }
}

/// Checks a sign's words: not empty, only glyphs the bitmap font has (anything else would
/// draw as `?`), and narrow enough for the bubble.
pub fn check_words(words: &str) -> Result<(), String> {
    if words.trim().is_empty() {
        return Err("has no words".into());
    }
    if let Some(c) = words.chars().find(|&c| !has_glyph(c)) {
        return Err(format!("uses {c:?}, which the font cannot draw"));
    }
    let width = text_width(words);
    if width > MAX_SIGN_WIDTH {
        return Err(format!(
            "is {width} px wide; keep it under {MAX_SIGN_WIDTH} px"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::font::{ARROW_LEFT, ARROW_RIGHT, STICK};

    #[test]
    fn words_follow_the_device() {
        let sign = Sign {
            text: "KEYS".into(),
            touch: Some("STICK".into()),
        };
        assert_eq!(sign.words(false), "KEYS");
        assert_eq!(sign.words(true), "STICK");
        let plain = Sign {
            text: "SAME".into(),
            touch: None,
        };
        assert_eq!(plain.words(true), "SAME");
    }

    #[test]
    fn words_must_be_drawable_and_short() {
        assert!(check_words(&format!("{ARROW_LEFT} {ARROW_RIGHT}: MOVE")).is_ok());
        assert!(check_words(&format!("{STICK}: MOVE")).is_ok());
        assert!(check_words("RED: IT HURTS").is_ok());
        assert!(check_words("  ").is_err());
        let err = check_words("DON'T (REALLY)").unwrap_err();
        assert!(err.contains("'('"), "{err}");
        assert!(check_words(&"W".repeat(40)).is_err());
    }
}
