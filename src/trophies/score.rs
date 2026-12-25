//! How far along each [`Goal`] is. Only the real stages (`stage_XX.ron`) count, so an id a
//! hand-edited save makes up wins nothing.

use std::collections::BTreeSet;

use super::{Book, Goal, Score};
use crate::level::data::Level;
use crate::quests::act_of;
use crate::run::feats::{BITES, CAMPAIGN, SAME_TRAP};
use crate::settings::WolfSkin;
use crate::sheep::CatchMethod;
use crate::shop::Good;

impl Book<'_> {
    /// How far along `goal` is.
    pub fn score(&self, goal: Goal) -> Score {
        let cleared = |l: &Level| self.progress.cleared.contains(&l.data.id);
        let flawless = |l: &Level| {
            let best = self.records.best_runs.get(&l.data.id);
            best.is_some_and(|run| run.deaths == 0)
        };
        let found = |l: &Level| self.progress.secrets.contains(&l.data.id);
        let feats = &self.records.feats;
        match goal {
            Goal::AvoidCoins => Score::new(feats.avoided_coins.into(), 1),
            Goal::SameTrap => Score::new(feats.most_deaths().into(), SAME_TRAP.into()),
            Goal::SheepBites => Score::new(feats.bites.into(), BITES.into()),
            Goal::PerfectCampaign => at_least(feats.perfect_through.into(), CAMPAIGN),
            Goal::AllPages => self.every(|l| l.data.secret.is_some(), found),
            Goal::Cleared(n) => at_least(self.count(cleared), n),
            Goal::Act(act) => self.every(|l| act_of(l.data.id) == act, cleared),
            Goal::Pages(n) => at_least(self.count(|l| l.data.secret.is_some() && found(l)), n),
            Goal::ActPages(act) => self.every(
                |l| act_of(l.data.id) == act && l.data.secret.is_some(),
                found,
            ),
            Goal::StageCoins => self.best_stage_coins(),
            Goal::AllCoins => {
                let (have, need) = self.stages().fold((0, 0), |(have, need), l| {
                    let (h, n) = self.coins(l);
                    (have + h, need + n)
                });
                Score::new(have, need)
            }
            Goal::Ways => {
                let ways: BTreeSet<CatchMethod> = self
                    .stages()
                    .filter_map(|l| self.progress.catches.get(&l.data.id))
                    .flatten()
                    .copied()
                    .collect();
                Score::new(ways.len() as u64, CatchMethod::ALL.len() as u64)
            }
            Goal::AllWays => {
                let (mut have, mut need) = (0, 0);
                for level in self.stages() {
                    let done = self.progress.catches.get(&level.data.id);
                    for way in level.data.catch_methods() {
                        need += 1;
                        have += u64::from(done.is_some_and(|d| d.contains(&way)));
                    }
                }
                Score::new(have, need)
            }
            Goal::Flawless(n) => at_least(self.count(flawless), n),
            Goal::AllFlawless => self.every(|_| true, flawless),
            Goal::Coats(n) => at_least(self.coats(), n),
            // The grey wolf is nobody's prize.
            Goal::AllCoats => Score::new(self.coats(), WolfSkin::ALL.len() as u64 - 1),
            Goal::PerfectDays(n) => at_least(self.quests.perfect_days.into(), n),
            Goal::Streak(n) => at_least(self.quests.best_streak.into(), n),
            Goal::Quests(n) => at_least(self.quests.done_total.into(), n),
            Goal::Deaths(n) => Score::new(self.deaths.total, n),
            Goal::Bought(n) => at_least(self.bought(), n),
            Goal::AllBought => Score::new(self.bought(), Good::all().count() as u64),
        }
    }

    fn stages(&self) -> impl Iterator<Item = &Level> {
        self.levels
            .0
            .iter()
            .filter(|e| e.file.starts_with("stage_"))
            .map(|e| &e.level)
    }

    fn count(&self, is: impl Fn(&Level) -> bool) -> u64 {
        self.stages().filter(|l| is(l)).count() as u64
    }

    /// `done` on every stage that `of` picks.
    fn every(&self, of: impl Fn(&Level) -> bool, done: impl Fn(&Level) -> bool) -> Score {
        let need = self.count(&of);
        Score::new(self.count(|l| of(l) && done(l)), need)
    }

    /// Coins of a stage: taken, and there are.
    fn coins(&self, level: &Level) -> (u64, u64) {
        let taken = self.purse.count_taken(level.data.id, level.coins());
        (taken as u64, level.coins().count() as u64)
    }

    /// The stage nearest to having all its coins taken.
    fn best_stage_coins(&self) -> Score {
        self.stages()
            .map(|l| self.coins(l))
            .filter(|(_, need)| *need > 0)
            // Fractions compared without rounding; a tie goes to the smaller stage.
            .max_by(|(a, b), (c, d)| (a * d).cmp(&(c * b)).then(d.cmp(b)))
            .map_or(Score::new(0, 0), |(have, need)| Score::new(have, need))
    }

    fn coats(&self) -> u64 {
        let won = |c: &&WolfSkin| **c != WolfSkin::Grey;
        self.progress.coats.iter().filter(won).count() as u64
    }

    fn bought(&self) -> u64 {
        Good::all().filter(|g| self.purse.owns(*g)).count() as u64
    }
}

fn at_least(have: u64, need: u32) -> Score {
    Score::new(have, need.into())
}
