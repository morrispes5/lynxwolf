//! `DeathPlugin`: the shared death message and the death counter (per stage and total).

use std::collections::BTreeMap;

use bevy::prelude::*;

use crate::level::ActiveStage;
use crate::physics::PhysicsSet;

/// Why the wolf died. Traps use it to count their own kills for the telegraph upgrade.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeathCause {
    /// Fell out of the level. `last_ground` is the last solid the wolf stood on, so a trap
    /// that dropped the wolf (fake ground) can count the death as its own.
    Fell { last_ground: Option<Entity> },
    /// Killed by this trap entity.
    Trap(Entity),
    /// Walked into the stage's disguised sheep instead of stomping it.
    Bitten,
}

/// Sent once per death. Systems in `PhysicsSet::Resolve` react to it: the wolf respawns at
/// its checkpoint, and traps and the sheep reset by their own rules.
#[derive(Message, Clone, Copy, Debug)]
pub struct PlayerDied {
    pub cause: DeathCause,
}

/// Every death the player has had: the "troll meter". `SavePlugin` loads and stores it.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct DeathCounter {
    /// Deaths per level id, over all attempts.
    pub per_stage: BTreeMap<u32, u32>,
    /// Deaths in real stages only (dev levels such as the sandbox do not count).
    pub total: u64,
}

impl DeathCounter {
    /// Deaths so far in level `id`.
    pub fn stage(&self, id: u32) -> u32 {
        self.per_stage.get(&id).copied().unwrap_or(0)
    }

    /// Counts one death in `stage`.
    pub fn record(&mut self, stage: &ActiveStage) {
        let count = self.per_stage.entry(stage.id).or_default();
        *count = count.saturating_add(1);
        if stage.counted {
            self.total = self.total.saturating_add(1);
        }
    }
}

/// Registers the death message and counts deaths.
pub struct DeathPlugin;

impl Plugin for DeathPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<PlayerDied>()
            .init_resource::<DeathCounter>()
            .add_systems(FixedUpdate, count_deaths.in_set(PhysicsSet::Resolve));
    }
}

fn count_deaths(
    mut deaths: MessageReader<PlayerDied>,
    stage: Res<ActiveStage>,
    mut counter: ResMut<DeathCounter>,
) {
    for _ in deaths.read() {
        counter.record(&stage);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stage(id: u32, counted: bool) -> ActiveStage {
        ActiveStage {
            id,
            name: String::new(),
            counted,
            music: Default::default(),
            mood: Default::default(),
            biome: Default::default(),
        }
    }

    #[test]
    fn counts_per_stage_and_total() {
        let mut counter = DeathCounter::default();
        counter.record(&stage(1, true));
        counter.record(&stage(1, true));
        counter.record(&stage(2, true));
        assert_eq!(counter.stage(1), 2);
        assert_eq!(counter.stage(2), 1);
        assert_eq!(counter.stage(3), 0);
        assert_eq!(counter.total, 3);
    }

    #[test]
    fn dev_levels_stay_out_of_the_total() {
        let mut counter = DeathCounter::default();
        counter.record(&stage(0, false));
        assert_eq!(counter.stage(0), 1);
        assert_eq!(counter.total, 0);
    }

    #[test]
    fn counter_saturates_instead_of_overflowing() {
        let mut counter = DeathCounter {
            per_stage: BTreeMap::from([(1, u32::MAX)]),
            total: u64::MAX,
        };
        counter.record(&stage(1, true));
        assert_eq!(counter.stage(1), u32::MAX);
        assert_eq!(counter.total, u64::MAX);
    }
}
