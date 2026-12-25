//! Trophies are derived from the save, including local challenge progress in Records.

use crate::death::DeathCounter;
use crate::level::LevelLibrary;
use crate::quests::QuestBook;
use crate::run::Records;
use crate::save::Progress;
use crate::shop::Purse;

mod score;
mod watch;

pub(crate) use watch::Known;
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
    AvoidCoins,
    SameTrap,
    PerfectCampaign,
    AllPages,
    SheepBites,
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

/// In screen order. The last page groups the seven Wolf Tales together.
pub const TROPHIES: [Trophy; 29] = [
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
    trophy(
        "VEGETARIAN WOLF",
        "CLEAR WITHOUT TOUCHING EVEN FADED COINS",
        Goal::AvoidCoins,
    ),
    trophy("PROFESSIONAL VICTIM", "DIE 100 TIMES", Goal::Deaths(100)),
    trophy(
        "YOU AGAIN?!",
        "DIE TO THE SAME TRAP 10 TIMES",
        Goal::SameTrap,
    ),
    trophy(
        "WHO'S HUNTING WHO?",
        "GET BITTEN BY THE GOAL SHEEP 50 TIMES",
        Goal::SheepBites,
    ),
    trophy("SHERLOCK WOLF", "FIND EVERY SECRET PAGE", Goal::AllPages),
    trophy(
        "CAPITALIST WOLF",
        "TAKE EVERY COIN IN THE GAME",
        Goal::AllCoins,
    ),
    trophy(
        "PERFECT PREDATOR",
        "CLEAR 1-30 IN ORDER WITHOUT DYING",
        Goal::PerfectCampaign,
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
