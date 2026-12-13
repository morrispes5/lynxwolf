//! Runtime state shared by the M3 traps, plus the two systems every one of them uses:
//! lethal boxes and the reset on death.
//!
//! Behavior systems derive position, solidity, and looks from [`Mech`] every tick, so a
//! reset only has to put `Mech` back to its start.

use bevy::prelude::*;

use super::Trap;
use super::behaviors::TelegraphMark;
use super::kinds::{ResetRule, TrapKind};
use super::timeline::Drop;
use crate::coats::{ActiveSkill, Skill};
use crate::death::{DeathCause, PlayerDied};
use crate::physics::aabb::Aabb;
use crate::physics::{Body, Position, Solid};
use crate::player::Player;

/// Runtime state of an M3 trap. Each kind uses the fields it needs.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Mech {
    /// One-shot progress (droppers, lures).
    pub drop: Drop,
    /// Seconds since the trap (re)started, for cycles.
    pub clock: f32,
    /// Platform: distance from its start along its path, in px.
    pub offset: f32,
    /// Platform: +1 or -1.
    pub dir: f32,
    /// The wolf was on or in this trap last tick (to react on entry only).
    pub touching: bool,
}

impl Mech {
    /// State at stage start and after a reset.
    pub fn start(kind: &TrapKind) -> Self {
        let dir = match kind {
            TrapKind::TrollPlatform { path_tiles, .. } if *path_tiles < 0 => -1.0,
            _ => 1.0,
        };
        Self { dir, ..default() }
    }
}

/// A box that kills the wolf while `on`. Centered on the trap's `Position`.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Hazard {
    pub half: Vec2,
    pub on: bool,
}

/// Kills the wolf on any live hazard. One death per tick at most. Fire Hide (M17) walks
/// through flame jets.
pub fn kill_on_hazards(
    wolves: Query<(&Position, &Body), With<Player>>,
    hazards: Query<(Entity, &Hazard, &Position, Option<&Trap>)>,
    skill: Option<Res<ActiveSkill>>,
    mut deaths: MessageWriter<PlayerDied>,
) {
    let fireproof = skill.is_some_and(|s| s.0 == Some(Skill::FireHide));
    let burns = |trap: Option<&Trap>| {
        !(fireproof && trap.is_some_and(|t| matches!(t.kind, TrapKind::FlameJet { .. })))
    };
    for (wolf_pos, wolf_body) in &wolves {
        let wolf = Aabb::new(wolf_pos.0, wolf_body.half);
        let hit = hazards.iter().find(|(_, h, pos, trap)| {
            h.on && burns(*trap) && wolf.overlaps(&Aabb::new(pos.0, h.half))
        });
        if let Some((entity, ..)) = hit {
            deaths.write(PlayerDied {
                cause: DeathCause::Trap(entity),
            });
        }
    }
}

/// Puts `OnDeath` traps back to their start. Death counting for the telegraph upgrade is
/// done for every trap in `behaviors::reset_traps_on_death`.
pub fn reset_mechs(mut deaths: MessageReader<PlayerDied>, mut traps: Query<(&Trap, &mut Mech)>) {
    if deaths.read().count() == 0 {
        return;
    }
    for (trap, mut mech) in &mut traps {
        if trap.reset == ResetRule::OnDeath {
            *mech = Mech::start(&trap.kind);
        }
    }
}

/// Adds or removes `Solid` so the entity matches `wanted`.
pub fn sync_solid(commands: &mut Commands, entity: Entity, has: bool, wanted: bool, half: Vec2) {
    match (has, wanted) {
        (false, true) => {
            commands.entity(entity).insert(Solid { half });
        }
        (true, false) => {
            commands.entity(entity).remove::<Solid>();
        }
        _ => {}
    }
}

/// The wolf's box, for traps that only need where it is.
pub type WolfBox<'a> = (&'a Position, &'a Body);
/// The wolf, kept apart from traps so trap systems can write their own `Position`.
pub type WolfOnly = (With<Player>, Without<Trap>);
/// Child marks of a trap (never the trap itself, so both can be queried mutably).
pub type MarkOnly = (With<TelegraphMark>, Without<Trap>);
/// The parts of a mark that the trap systems animate.
pub type MarkParts<'a> = (&'a mut Transform, &'a mut Visibility, &'a mut Sprite);

/// Collects the wolf boxes this tick (there is one wolf, but nothing here assumes it).
pub fn wolf_boxes(wolves: &Query<WolfBox<'_>, WolfOnly>) -> Vec<Aabb> {
    wolves.iter().map(|(p, b)| Aabb::new(p.0, b.half)).collect()
}
