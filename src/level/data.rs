//! Level files: the RON format (`assets/levels/*.ron`) and its validation.
//!
//! Format, following `docs/LEVELS.md` with the "pick one tile format" choice made:
//!
//! ```ron
//! LevelData(
//!     id: 1,
//!     name: "Hungry Start",
//!     tiles_ascii: r#"
//! #....
//! #W..C
//! #####
//! "#,
//!     sheep: (kind: Runner(), at: (3, 1)),
//!     traps: [
//!         (kind: HiddenSpike(), at: (2, 1), telegraph: Clear),
//!     ],
//! )
//! ```
//!
//! `at` is (column, row) in tiles, with row 0 at the **top** of `tiles_ascii`, so positions
//! can be read straight off the grid.

use std::fmt;

use serde::Deserialize;

use super::ascii::{self, AsciiLevel};
use crate::sheep::ai::SheepKind;
use crate::traps::kinds::{ResetRule, Telegraph, TrapKind};

/// A level file as written.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct LevelData {
    /// Stage number (1 to 10). Dev levels use 0.
    pub id: u32,
    /// Shown to the player.
    pub name: String,
    /// Terrain grid, legend in [`ascii::parse`].
    pub tiles_ascii: String,
    pub sheep: SheepDef,
    #[serde(default)]
    pub traps: Vec<TrapDef>,
}

/// The stage's sheep.
#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(deny_unknown_fields)]
pub struct SheepDef {
    pub kind: SheepKind,
    /// Tile (column, row from top) the sheep stands in.
    pub at: (usize, usize),
}

/// One placed trap.
#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(deny_unknown_fields)]
pub struct TrapDef {
    pub kind: TrapKind,
    /// Left-most tile (column, row from top).
    pub at: (usize, usize),
    /// Width in tiles.
    #[serde(default = "one")]
    pub width: u32,
    /// Required: every trap must say how it warns the player.
    pub telegraph: Telegraph,
    #[serde(default)]
    pub reset: ResetRule,
}

fn one() -> u32 {
    1
}

/// A parsed and checked level, ready to spawn.
#[derive(Clone, Debug)]
pub struct Level {
    pub data: LevelData,
    pub layout: AsciiLevel,
}

impl Level {
    /// Converts a (column, row-from-top) tile to (column, row-from-bottom).
    pub fn from_top(&self, (col, row): (usize, usize)) -> (usize, usize) {
        (col, self.layout.height.saturating_sub(row + 1))
    }
}

/// Why a level file was rejected.
#[derive(Clone, Debug, PartialEq)]
pub enum LevelError {
    /// Not valid RON, or fields do not match the schema (typos are caught here).
    Syntax(String),
    /// The `tiles_ascii` grid is broken.
    Layout(ascii::ParseError),
    /// Parses, but breaks a design rule.
    Invalid(String),
}

impl fmt::Display for LevelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LevelError::Syntax(msg) => write!(f, "syntax: {msg}"),
            LevelError::Layout(err) => write!(f, "tiles_ascii: {err}"),
            LevelError::Invalid(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for LevelError {}

/// Parses and validates a level file.
pub fn parse_level(text: &str) -> Result<Level, LevelError> {
    let data: LevelData = ron::from_str(text).map_err(|e| LevelError::Syntax(e.to_string()))?;
    let layout = ascii::parse(&data.tiles_ascii).map_err(LevelError::Layout)?;
    let level = Level { data, layout };
    validate(&level)?;
    Ok(level)
}

fn validate(level: &Level) -> Result<(), LevelError> {
    let (w, h) = (level.layout.width, level.layout.height);
    let inside = |(col, row): (usize, usize)| col < w && row < h;
    let invalid = |msg: String| Err(LevelError::Invalid(msg));

    let sheep_at = level.data.sheep.at;
    if !inside(sheep_at) {
        return invalid(format!("sheep at {sheep_at:?} is outside the {w}x{h} grid"));
    }
    let (c, r) = level.from_top(sheep_at);
    if level.layout.is_solid(c, r) {
        return invalid(format!("sheep at {sheep_at:?} is inside solid ground"));
    }

    for (i, trap) in level.data.traps.iter().enumerate() {
        let name = format!("trap #{} ({})", i + 1, trap.kind.id());
        if trap.width == 0 {
            return invalid(format!("{name} has width 0"));
        }
        // Design rule (GAME_DESIGN.md 7.3): every trap warns the player somehow.
        if trap.telegraph == Telegraph::None && !trap.kind.allows_no_telegraph() {
            return invalid(format!("{name} has telegraph None, which is not allowed"));
        }
        for dx in 0..trap.width as usize {
            let tile = (trap.at.0 + dx, trap.at.1);
            if !inside(tile) {
                return invalid(format!("{name} covers {tile:?}, outside the grid"));
            }
            let (c, r) = level.from_top(tile);
            if level.layout.is_solid(c, r) {
                return invalid(format!("{name} overlaps solid ground at {tile:?}"));
            }
            if matches!(trap.kind, TrapKind::HiddenSpike { .. })
                && (r == 0 || !level.layout.is_solid(c, r - 1))
            {
                return invalid(format!("{name} at {tile:?} has no ground to pop out of"));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINIMAL: &str = r##"LevelData(
    id: 0,
    name: "Test",
    tiles_ascii: r#"
#.....#
#W..C.#
#######
"#,
    sheep: (kind: Runner(), at: (5, 1)),
    traps: [
        (kind: HiddenSpike(), at: (2, 1), telegraph: Clear),
        (kind: FakeGround(hold_s: 0.2), at: (2, 0), width: 2, telegraph: Subtle, reset: Never),
    ],
)"##;

    #[test]
    fn parses_minimal_level_with_defaults() {
        let level = parse_level(MINIMAL).unwrap();
        assert_eq!(level.layout.checkpoints, vec![(4, 1)]);
        let traps = &level.data.traps;
        assert_eq!(traps[0].width, 1);
        assert_eq!(traps[0].reset, ResetRule::OnDeath);
        assert_eq!(
            traps[1].kind,
            TrapKind::FakeGround {
                hold_s: 0.2,
                respawn_s: 3.0
            }
        );
        assert_eq!(level.from_top((5, 1)), (5, 1));
        assert_eq!(level.from_top((0, 0)), (0, 2));
    }

    #[test]
    fn typo_in_field_name_is_an_error() {
        let text = MINIMAL.replace("hold_s", "hold_secs");
        assert!(matches!(parse_level(&text), Err(LevelError::Syntax(_))));
    }

    #[test]
    fn missing_telegraph_is_an_error() {
        let text = MINIMAL.replace(", telegraph: Clear", "");
        assert!(matches!(parse_level(&text), Err(LevelError::Syntax(_))));
    }

    #[test]
    fn telegraph_none_breaks_the_design_rule() {
        let text = MINIMAL.replace("telegraph: Clear", "telegraph: None");
        assert!(matches!(parse_level(&text), Err(LevelError::Invalid(_))));
    }

    #[test]
    fn spike_needs_ground_below() {
        let text = MINIMAL.replace("HiddenSpike(), at: (2, 1)", "HiddenSpike(), at: (2, 0)");
        let err = parse_level(&text).unwrap_err();
        assert!(err.to_string().contains("no ground"), "{err}");
    }

    #[test]
    fn sheep_inside_wall_is_an_error() {
        let text = MINIMAL.replace("at: (5, 1)", "at: (6, 1)");
        assert!(matches!(parse_level(&text), Err(LevelError::Invalid(_))));
    }
}
