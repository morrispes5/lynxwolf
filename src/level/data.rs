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
use super::decor::DecorDef;
use super::secret::SecretDef;
use super::signs::SignDef;
use crate::objects::ObjectDef;
use crate::sheep::CatchMethod;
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
    /// Background theme while this stage is played.
    #[serde(default)]
    pub music: Music,
    /// Scenery props (no collision), see [`super::decor`].
    #[serde(default)]
    pub decor: Vec<DecorDef>,
    /// The stage's backdrop colors (`crate::art::mood`).
    #[serde(default)]
    pub mood: Mood,
    /// Which ground tiles the stage is drawn with (`crate::art::terrain`).
    #[serde(default)]
    pub biome: Biome,
    /// Tutorial signs, see [`super::signs`].
    #[serde(default)]
    pub signs: Vec<SignDef>,
    /// Helpful objects: springs, levers, doors, cages, bells, ropes (`crate::objects`).
    #[serde(default)]
    pub objects: Vec<ObjectDef>,
    /// Ways to catch this stage's sheep beyond the plain one, for the medal count
    /// (`LevelData::catch_methods`).
    #[serde(default)]
    pub catches: Vec<CatchMethod>,
    /// The stage's secret page and the scene it plays (`super::secret`).
    #[serde(default)]
    pub secret: Option<SecretDef>,
}

impl LevelData {
    /// Every way this stage can be cleared: the sheep's plain way first (cornering a
    /// Runner, stomping a disguise), then the file's extra `catches`.
    pub fn catch_methods(&self) -> Vec<CatchMethod> {
        let plain = match self.sheep.kind {
            SheepKind::Runner { .. } => CatchMethod::Cornered,
            SheepKind::WolfDisguise { .. } => CatchMethod::Stomped,
        };
        let mut all = vec![plain];
        for method in &self.catches {
            if !all.contains(method) {
                all.push(*method);
            }
        }
        all
    }
}

/// The ground's look. It changes only the tile art: collision and traps are the same.
#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Biome {
    /// Mossy forest floor.
    #[default]
    Forest,
    /// Cobbled stone, for the hall, the cave and the ridge.
    Rocky,
    /// Fallen logs on packed earth.
    Logs,
}

/// A stage's backdrop colors. The ten stages are one night, from dusk to the full moon
/// (ROADMAP 4.1); `crate::art::mood` has the colors.
#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Mood {
    /// The colors from before moods, for dev levels.
    #[default]
    Night,
    Dusk,
    Nightfall,
    Moonrise,
    Bog,
    Whiteout,
    LanternCamp,
    Hollow,
    Cavern,
    Ridge,
    FullMoon,
    // Act II, the second night (M14): stages 11 and later.
    /// Slate storm clouds, rain-dark pines.
    Storm,
    /// A clear polar night with a green-teal glow on the horizon and stars.
    Aurora,
    /// Old dark-green forest, thick canopy, fireflies.
    Deepwood,
    /// Grey-violet haze with flakes of ash drifting down (cold ash, not fire).
    Ashfall,
    /// The moon covered: a dim grey ring in a near-black sky, stars.
    Eclipse,
    /// First light at the end of the second night: indigo above, a cold pale band low on
    /// the horizon, the last stars and a thin moon going down.
    Dawn,
}

impl Mood {
    pub const ALL: [Mood; 17] = [
        Mood::Night,
        Mood::Dusk,
        Mood::Nightfall,
        Mood::Moonrise,
        Mood::Bog,
        Mood::Whiteout,
        Mood::LanternCamp,
        Mood::Hollow,
        Mood::Cavern,
        Mood::Ridge,
        Mood::FullMoon,
        Mood::Storm,
        Mood::Aurora,
        Mood::Deepwood,
        Mood::Ashfall,
        Mood::Eclipse,
        Mood::Dawn,
    ];
}

/// Which background theme a stage plays (`crate::audio::music` has the tunes).
#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Music {
    /// The main theme: brisk and cheeky. Also plays in the menus.
    #[default]
    Hunt,
    /// Slower and uneasy, for deeper in the forest.
    Hollow,
    /// Fast and driving, for the second night (Act II).
    Ember,
}

/// The stage's sheep.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct SheepDef {
    pub kind: SheepKind,
    /// Tile (column, row from top) the sheep stands in.
    pub at: (usize, usize),
    /// Lines the sheep says when the wolf first sees it; one is picked per attempt
    /// (`crate::sheep::jokes`). Only glyphs the font has.
    #[serde(default)]
    pub taunts: Vec<String>,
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
    super::validate::validate(&level)?;
    Ok(level)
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
