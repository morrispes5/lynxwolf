//! Persistent facts that cannot be reconstructed from best times or the coin purse.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::traps::Trap;

pub const CAMPAIGN: u32 = 30;
pub const BITES: u8 = 50;
pub const SAME_TRAP: u8 = 10;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Feats {
    pub avoided_coins: bool,
    pub bites: u8,
    /// Last consecutive stage cleared from 1 without dying. A completed streak is permanent.
    pub perfect_through: u32,
    /// Deaths by placement, folded down to the winning entry once the trophy is earned.
    pub trap_deaths: BTreeMap<String, u8>,
}

impl Feats {
    pub fn most_deaths(&self) -> u8 {
        self.trap_deaths.values().copied().max().unwrap_or(0)
    }

    pub(crate) fn trap_kill(&mut self, stage: u32, trap: &Trap, kills: u32) {
        if self.most_deaths() >= SAME_TRAP {
            return;
        }
        // Entity ids and moving hazards' current positions change across attempts.
        let key = format!("{stage}/{}/{}/{}", trap.kind.id(), trap.home.x, trap.home.y);
        let count = self.trap_deaths.entry(key).or_default();
        *count = count
            .saturating_add(kills.min(u32::from(SAME_TRAP)) as u8)
            .min(SAME_TRAP);
        if *count == SAME_TRAP {
            self.trap_deaths.retain(|_, n| *n == SAME_TRAP);
        }
    }

    pub(super) fn died(&mut self, bitten: bool) {
        if self.perfect_through < CAMPAIGN {
            self.perfect_through = 0;
        }
        if bitten {
            self.bites = self.bites.saturating_add(1).min(BITES);
        }
    }

    pub(super) fn cleared(&mut self, run: &super::StageRun) {
        self.avoided_coins |= !run.touched_coin;
        if self.perfect_through < CAMPAIGN {
            self.perfect_through = match run.stage {
                1 if run.deaths == 0 => 1,
                n if run.deaths == 0 && n == self.perfect_through + 1 => n,
                _ => 0,
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::StageRun;

    #[test]
    fn perfect_predator_needs_consecutive_clears_and_stays_won() {
        let clear = |stage, deaths| StageRun {
            stage,
            deaths,
            ..StageRun::default()
        };
        let mut feats = Feats::default();
        feats.cleared(&clear(1, 0));
        feats.cleared(&clear(3, 0));
        assert_eq!(feats.perfect_through, 0);
        feats.cleared(&clear(1, 0));
        feats.died(false);
        assert_eq!(feats.perfect_through, 0);
        feats.cleared(&clear(1, 1));
        assert_eq!(feats.perfect_through, 0);
        for stage in 1..=CAMPAIGN {
            feats.cleared(&clear(stage, 0));
            assert_eq!(feats.perfect_through, stage);
        }
        feats.died(true);
        feats.cleared(&clear(1, 0));
        assert_eq!(feats.perfect_through, CAMPAIGN);
    }
}
