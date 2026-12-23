//! Trophies: goals across the whole game. Each one is a pure function of what the save
//! already holds, so there is no new save data and no reward: whoever has done a thing has
//! the trophy at once, and nothing can be lost or paid twice.

use crate::death::DeathCounter;
use crate::level::LevelLibrary;
use crate::quests::QuestBook;
use crate::run::Records;
use crate::save::Progress;
use crate::shop::Purse;

mod score;
mod watch;

pub use watch::{Saved, TrophyWon, plugin};

/// What a trophy asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goal {
    /// Stages cleared, any of them.
    Cleared(u32),
    /// Every stage of this act (1 is the first ten).
    Act(u32),
    /// Scrapbook pages found, any of them.
    Pages(u32),
    /// Every page of this act.
    ActPages(u32),
    /// Every coin of one stage.
    StageCoins,
    AllCoins,
    /// Each way to catch a sheep, on any stage.
    Ways,
    /// Every way of every stage.
    AllWays,
    /// Stages with a clear without a death. Best runs are grey wolf runs only.
    Flawless(u32),
    AllFlawless,
    /// Coats won from totems.
    Coats(u32),
    AllCoats,
    PerfectDays(u32),
    /// Best streak of days.
    Streak(u32),
    Quests(u32),
    Deaths(u64),
    /// Things bought in the shop.
    Bought(u32),
    AllBought,
}

/// One trophy: its name, what to do, in the bitmap font.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Trophy {
    pub name: &'static str,
    pub line: &'static str,
    pub goal: Goal,
}

const fn trophy(name: &'static str, line: &'static str, goal: Goal) -> Trophy {
    Trophy { name, line, goal }
}

/// Every trophy, in the order the screen shows them: easy ones first in each kind.
pub const TROPHIES: [Trophy; 24] = [
    trophy("FIRST BITE", "CATCH YOUR FIRST SHEEP", Goal::Cleared(1)),
    trophy("ONE LONG NIGHT", "CLEAR EVERY STAGE OF ACT I", Goal::Act(1)),
    trophy("NIGHT SHIFT", "CLEAR EVERY STAGE OF ACT II", Goal::Act(2)),
    trophy(
        "UP WITH THE SUN",
        "CLEAR EVERY STAGE OF ACT III",
        Goal::Act(3),
    ),
    trophy("NOSY WOLF", "FIND A SECRET PAGE", Goal::Pages(1)),
    trophy(
        "BEDTIME READING",
        "FIND EVERY PAGE OF ACT I",
        Goal::ActPages(1),
    ),
    trophy("LATE FEES", "FIND EVERY PAGE OF ACT II", Goal::ActPages(2)),
    trophy(
        "THE WHOLE STORY",
        "FIND EVERY PAGE OF ACT III",
        Goal::ActPages(3),
    ),
    trophy(
        "SWEPT CLEAN",
        "TAKE EVERY COIN OF ONE STAGE",
        Goal::StageCoins,
    ),
    trophy(
        "NOT ONE LEFT",
        "TAKE EVERY COIN IN THE GAME",
        Goal::AllCoins,
    ),
    trophy(
        "FIVE WAYS HOME",
        "CATCH A SHEEP EACH OF FIVE WAYS",
        Goal::Ways,
    ),
    trophy(
        "SHEEP SCHOLAR",
        "EVERY WAY OF CATCH ON EVERY STAGE",
        Goal::AllWays,
    ),
    trophy(
        "NOT A SCRATCH",
        "CLEAR A STAGE, NO DEATHS, IN GREY",
        Goal::Flawless(1),
    ),
    trophy(
        "UNTROLLABLE",
        "CLEAR 10 STAGES LIKE THAT",
        Goal::Flawless(10),
    ),
    trophy(
        "HILL LEGEND",
        "CLEAR EVERY STAGE LIKE THAT",
        Goal::AllFlawless,
    ),
    trophy("FRESH FUR", "WIN A COAT FROM A TOTEM", Goal::Coats(1)),
    trophy("FULL WARDROBE", "WIN EVERY COAT", Goal::AllCoats),
    trophy(
        "TIDY DAY",
        "FINISH ALL QUESTS OF ONE DAY",
        Goal::PerfectDays(1),
    ),
    trophy("SEVEN MOONS", "KEEP A STREAK OF 7 DAYS", Goal::Streak(7)),
    trophy("BUSY PAWS", "FINISH 50 DAILY QUESTS", Goal::Quests(50)),
    trophy(
        "HUNDRED TUMBLES",
        "GET TROLLED 100 TIMES",
        Goal::Deaths(100),
    ),
    trophy(
        "PROUDLY TROLLED",
        "GET TROLLED 1000 TIMES",
        Goal::Deaths(1000),
    ),
    trophy(
        "OWL'S CUSTOMER",
        "BUY SOMETHING IN THE SHOP",
        Goal::Bought(1),
    ),
    trophy(
        "THE OWL RETIRES",
        "BUY EVERYTHING IN THE SHOP",
        Goal::AllBought,
    ),
];

/// How far along a trophy is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Score {
    pub have: u64,
    pub need: u64,
}

impl Score {
    /// A goal with nothing to do (an act with no stages) is never won.
    pub fn won(self) -> bool {
        self.need > 0 && self.have >= self.need
    }

    /// `have` stops at `need`: 130 deaths of 100 reads as 100/100.
    fn new(have: u64, need: u64) -> Self {
        Self {
            have: have.min(need),
            need,
        }
    }
}

/// Everything the trophies are read from.
#[derive(Clone, Copy)]
pub struct Book<'a> {
    pub levels: &'a LevelLibrary,
    pub progress: &'a Progress,
    pub deaths: &'a DeathCounter,
    pub records: &'a Records,
    pub quests: &'a QuestBook,
    pub purse: &'a Purse,
}

impl Book<'_> {
    /// The score of each of [`TROPHIES`], in the same order.
    pub fn scores(&self) -> Vec<Score> {
        TROPHIES.iter().map(|t| self.score(t.goal)).collect()
    }

    /// How many trophies are won.
    pub fn won(&self) -> usize {
        self.scores().into_iter().filter(|s| s.won()).count()
    }
}
