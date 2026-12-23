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

use serde::{Deserialize, Serialize};

use super::ascii::{self, AsciiLevel};
use super::decor::DecorDef;
use super::secret::SecretDef;
use super::signs::SignDef;
use super::totem::TotemDef;
use crate::objects::ObjectDef;
use crate::sheep::CatchMethod;
use crate::sheep::ai::SheepKind;
use crate::traps::kinds::{ResetRule, Telegraph, TrapKind};

/// A level file as written.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct LevelData {
    /// Stage number (1 to 30). Dev levels use 0.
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
    /// A coat's totem hidden in the stage (M17, `super::totem`).
    #[serde(default)]
    pub coat: Option<TotemDef>,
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

/// A stage's backdrop colors. The first ten stages are one night, from dusk to the full moon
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

/// Which song a stage plays (`crate::audio::music` has the notes).
#[derive(
    Deserialize, Serialize, Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash,
)]
pub enum Music {
    /// The main theme: the title and the menus, and stage 10 under the full moon.
    Moonrise,
    /// The shop.
    Den,
    /// Brisk and cheeky.
    #[default]
    Hunt,
    /// A silly swing for the bogs.
    Mire,
    /// Slow and glassy, for fog and northern lights.
    Frost,
    /// A waltz for the lantern camp.
    Lantern,
    /// Slower and uneasy, for deeper in the forest.
    Hollow,
    /// Fast and driving.
    Ember,
    /// A gallop with a wide chorus, for storms.
    Storm,
    /// Plucked, over a tick and a tock, for stages that keep time.
    Clockwork,
    /// Always climbing, for stages with floors.
    Tower,
    /// The main theme in major, for the last stage of an act.
    Dawnbreak,
}

impl Music {
    pub const ALL: [Music; 12] = [
        Music::Moonrise,
        Music::Den,
        Music::Hunt,
        Music::Mire,
        Music::Frost,
        Music::Lantern,
        Music::Hollow,
        Music::Ember,
        Music::Storm,
        Music::Clockwork,
        Music::Tower,
        Music::Dawnbreak,
    ];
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
    /// A coin's tile as the save keeps it: (column, row from the top).
    pub fn coin_tile(&self, (col, row): (usize, usize)) -> (u16, u16) {
        let (col, row) = self.from_top((col, row));
        (col as u16, row as u16)
    }

    /// Every coin of the stage, as the save keeps them.
    pub fn coins(&self) -> impl Iterator<Item = (u16, u16)> + '_ {
        self.layout.coins.iter().map(|at| self.coin_tile(*at))
    }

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
#[path = "data_tests.rs"]
mod tests;
