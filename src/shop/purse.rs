//! The purse: coins earned and spent, what was bought and what is in use. Part of the save
//! (version 11).

use std::collections::{BTreeMap, BTreeSet};

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::goods::{Gear, Good, Trail};
use crate::level::data::Music;
use crate::save::Progress;

/// Coins for the first clear of a stage.
pub const PAY_CLEAR: u32 = 5;
/// Coins for a scrapbook page.
pub const PAY_PAGE: u32 = 5;
/// Coins for a daily quest. This is the income that never ends.
pub const PAY_QUEST: u32 = 10;

/// A coin's tile, (column, row from the top), as in the level file. A coin that is moved in
/// the file can be taken again, which costs nothing.
pub type CoinTile = (u16, u16);

#[derive(Resource, Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Purse {
    pub coins: u32,
    /// The coins taken in each stage, by stage id.
    pub taken: BTreeMap<u32, BTreeSet<CoinTile>>,
    /// Stages whose first clear was paid.
    pub paid_clears: BTreeSet<u32>,
    /// Stages whose page was paid.
    pub paid_pages: BTreeSet<u32>,
    pub owned: BTreeSet<Good>,
    pub gear: Option<Gear>,
    pub trail: Option<Trail>,
    /// The title's song, if not the main theme.
    pub song: Option<Music>,
}

/// What picking a good in the shop did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deal {
    /// Paid for, and put on at once.
    Bought,
    PutOn,
    TakenOff,
    /// Not enough coins; this many are missing.
    Short(u32),
}

impl Purse {
    /// True while nothing was earned: such a purse is left out of the save.
    pub fn is_blank(&self) -> bool {
        *self == Self::default()
    }

    pub fn earn(&mut self, coins: u32) {
        self.coins = self.coins.saturating_add(coins);
    }

    pub fn has_taken(&self, stage: u32, tile: CoinTile) -> bool {
        self.taken.get(&stage).is_some_and(|t| t.contains(&tile))
    }

    /// Banks a coin of `stage`. False if it was taken before.
    pub fn take(&mut self, stage: u32, tile: CoinTile) -> bool {
        let new = self.taken.entry(stage).or_default().insert(tile);
        if new {
            self.earn(1);
        }
        new
    }

    /// How many of `coins` (a stage's coins now) are taken. Coins that were moved or
    /// removed since do not count.
    pub fn count_taken(&self, stage: u32, coins: impl IntoIterator<Item = CoinTile>) -> usize {
        coins
            .into_iter()
            .filter(|tile| self.has_taken(stage, *tile))
            .count()
    }

    /// Whether a clear or a page of `progress` was not paid yet.
    pub fn owes(&self, progress: &Progress) -> bool {
        !progress.cleared.is_subset(&self.paid_clears)
            || !progress.secrets.is_subset(&self.paid_pages)
    }

    /// Pays for every clear and page not paid yet.
    pub fn settle(&mut self, progress: &Progress) {
        for stage in &progress.cleared {
            if self.paid_clears.insert(*stage) {
                self.earn(PAY_CLEAR);
            }
        }
        for stage in &progress.secrets {
            if self.paid_pages.insert(*stage) {
                self.earn(PAY_PAGE);
            }
        }
    }

    pub fn owns(&self, good: Good) -> bool {
        self.owned.contains(&good)
    }

    /// Whether `good` is worn, follows the wolf or plays on the title now.
    pub fn uses(&self, good: Good) -> bool {
        match good {
            Good::Gear(gear) => self.gear == Some(gear),
            Good::Trail(trail) => self.trail == Some(trail),
            Good::Song(music) => self.song == Some(music),
        }
    }

    /// Picks `good` on the shelf: buys it if it can be paid for, or else puts an owned one
    /// on or takes it off.
    pub fn deal(&mut self, good: Good) -> Deal {
        if self.owns(good) {
            let on = !self.uses(good);
            self.set_use(good, on);
            return if on { Deal::PutOn } else { Deal::TakenOff };
        }
        match self.coins.checked_sub(good.price()) {
            Some(left) => {
                self.coins = left;
                self.owned.insert(good);
                self.set_use(good, true);
                Deal::Bought
            }
            None => Deal::Short(good.price() - self.coins),
        }
    }

    fn set_use(&mut self, good: Good, on: bool) {
        match good {
            Good::Gear(gear) => self.gear = on.then_some(gear),
            Good::Trail(trail) => self.trail = on.then_some(trail),
            Good::Song(music) => self.song = on.then_some(music),
        }
    }

    /// Takes off what is not owned (a hand-edited save).
    pub fn check(mut self) -> Self {
        self.gear = self.gear.filter(|g| self.owned.contains(&Good::Gear(*g)));
        self.trail = self.trail.filter(|t| self.owned.contains(&Good::Trail(*t)));
        self.song = self.song.filter(|m| self.owned.contains(&Good::Song(*m)));
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCARF: Good = Good::Gear(Gear::Scarf);

    #[test]
    fn a_coin_pays_once() {
        let mut purse = Purse::default();
        assert!(purse.take(3, (10, 4)));
        assert!(!purse.take(3, (10, 4)));
        assert!(purse.take(4, (10, 4)), "the same tile on another stage");
        assert_eq!(purse.coins, 2);
        assert_eq!(purse.count_taken(3, [(10, 4), (11, 4)]), 1);
    }

    #[test]
    fn buying_needs_the_price_and_never_goes_below_zero() {
        let mut purse = Purse::default();
        purse.earn(SCARF.price() - 1);
        assert_eq!(purse.deal(SCARF), Deal::Short(1));
        assert_eq!(purse.coins, SCARF.price() - 1);
        assert!(!purse.owns(SCARF));
        purse.earn(1);
        assert_eq!(purse.deal(SCARF), Deal::Bought);
        assert_eq!(purse.coins, 0);
        assert!(purse.owns(SCARF) && purse.uses(SCARF));
    }

    #[test]
    fn an_owned_good_goes_on_and_off_for_free() {
        let mut purse = Purse::default();
        purse.earn(1_000);
        let hat = Good::Gear(Gear::StrawHat);
        purse.deal(SCARF);
        purse.deal(hat);
        let left = purse.coins;
        assert!(!purse.uses(SCARF), "one thing worn at a time");
        assert_eq!(purse.deal(hat), Deal::TakenOff);
        assert_eq!(purse.gear, None);
        assert_eq!(purse.deal(SCARF), Deal::PutOn);
        assert_eq!(purse.coins, left);
    }

    #[test]
    fn clears_and_pages_are_paid_once() {
        let mut progress = Progress::default();
        progress.cleared.extend([1, 2]);
        progress.secrets.insert(2);
        let mut purse = Purse::default();
        assert!(purse.owes(&progress));
        purse.settle(&progress);
        assert_eq!(purse.coins, 2 * PAY_CLEAR + PAY_PAGE);
        assert!(!purse.owes(&progress));
        purse.settle(&progress);
        assert_eq!(purse.coins, 2 * PAY_CLEAR + PAY_PAGE);
    }

    #[test]
    fn a_hand_edited_save_wears_nothing_it_does_not_own() {
        let purse = Purse {
            gear: Some(Gear::Crown),
            song: Some(Music::Storm),
            ..Purse::default()
        };
        assert_eq!(purse.check(), Purse::default());
    }
}
