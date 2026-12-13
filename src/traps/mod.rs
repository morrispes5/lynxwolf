//! `TrapPlugin`: data-driven traps. Each trap has a trigger, a behavior, and a reset rule
//! (`docs/ARCHITECTURE.md` section 6). Levels place them; this plugin runs them.

pub mod behaviors;
pub mod classic;
pub mod cycles;
pub mod droppers;
pub mod hints;
pub mod kinds;
pub mod lures;
pub mod mech;
pub mod movers;
mod spawn;
pub mod swings;
pub mod timeline;

use bevy::prelude::*;

use crate::audio::Sfx;
use crate::coats::{ActiveSkill, Skill, SkillSet};
use crate::physics::PhysicsSet;
use behaviors::{
    kill_on_spikes, reset_traps_on_death, show_telegraphs, update_fake_ground, update_spikes,
};
use kinds::{ResetRule, Telegraph, TrapKind};
pub use spawn::spawn_trap;

/// A placed trap. Runtime state lives in `FakeGround`/`HiddenSpike` (M2 kinds) or
/// [`mech::Mech`] (M3 kinds).
#[derive(Component, Clone, Copy, Debug)]
pub struct Trap {
    pub kind: TrapKind,
    /// Telegraph strength from the level file, before upgrades.
    pub telegraph: Telegraph,
    pub reset: ResetRule,
    /// How often this trap has killed the wolf. Drives the telegraph upgrade.
    pub deaths_caused: u32,
    /// Center of the trap's area in world px when untriggered.
    pub home: Vec2,
    /// Size of the trap's area in world px.
    pub size: Vec2,
    /// The worn coat's Clear Sight (M17): every warning shows as Clear. Copied from
    /// [`crate::coats::ActiveSkill`] by [`share_clear_sight`].
    pub clear_sight: bool,
}

impl Trap {
    /// The telegraph to show now: the level file's, upgraded after deaths, or Clear with
    /// Clear Sight.
    pub fn shown_telegraph(&self) -> Telegraph {
        if self.clear_sight {
            Telegraph::Clear
        } else {
            kinds::effective_telegraph(self.telegraph, self.deaths_caused)
        }
    }
}

/// Copies Clear Sight onto every trap, touching only those that change.
fn share_clear_sight(skill: Option<Res<ActiveSkill>>, mut traps: Query<&mut Trap>) {
    let sight = skill.is_some_and(|s| s.0 == Some(Skill::ClearSight));
    for mut trap in &mut traps {
        if trap.clear_sight != sight {
            trap.clear_sight = sight;
        }
    }
}

/// Where and how to place a trap, already converted to world space by the level loader.
#[derive(Clone, Copy, Debug)]
pub struct TrapPlacement {
    pub kind: TrapKind,
    pub telegraph: Telegraph,
    pub reset: ResetRule,
    /// Center of the left-most tile the trap covers.
    pub first_tile: Vec2,
    /// Width in tiles.
    pub width: u32,
    /// World y of the highest floor under the trap (where droppers land). Below the level
    /// when there is none.
    pub floor_y: f32,
}

/// Registers trap behavior systems.
pub struct TrapPlugin;

impl Plugin for TrapPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Sfx>()
            .add_systems(PreUpdate, share_clear_sight.after(SkillSet))
            .add_systems(
                FixedUpdate,
                (
                    update_fake_ground,
                    update_spikes,
                    droppers::update_droppers,
                    cycles::update_cycles,
                    movers::update_platforms,
                    swings::update_swings,
                )
                    .in_set(PhysicsSet::Control),
            )
            .add_systems(
                FixedUpdate,
                (
                    kill_on_spikes,
                    mech::kill_on_hazards,
                    movers::bounce_on_bales,
                    lures::update_lures,
                )
                    .in_set(PhysicsSet::Interact),
            )
            .add_systems(
                FixedUpdate,
                (reset_traps_on_death, mech::reset_mechs).in_set(PhysicsSet::Resolve),
            )
            .add_systems(
                Update,
                (
                    show_telegraphs,
                    movers::show_bale_springs,
                    lures::show_flag_notch,
                ),
            );
    }
}
