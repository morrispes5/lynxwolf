//! Traps the wolf stands on: the troll platform (a moving log) and the bounce bale.

use bevy::prelude::*;

use super::Trap;
use super::behaviors::TelegraphMark;
use super::kinds::{Telegraph, TrapKind, effective_telegraph};
use super::mech::{MarkOnly, Mech};
use super::timeline::step_platform;
use crate::audio::{Cue, Sfx};
use crate::config::{TILE_SIZE, palette};
use crate::physics::aabb::Contacts;
use crate::physics::{Carrier, LastGround, Position, Velocity};
use crate::player::Player;
use crate::player::tuning::MovementTuning;

type Rider<'a> = (&'a Contacts, &'a LastGround);
type Platform<'a> = (
    Entity,
    &'a Trap,
    &'a mut Mech,
    &'a mut Position,
    &'a mut Carrier,
    Option<&'a Children>,
);

/// True when a wolf stands on `entity` this tick.
fn stands_on<'a>(
    mut wolves: impl Iterator<Item = (&'a Contacts, &'a LastGround)>,
    entity: Entity,
) -> bool {
    wolves.any(|(c, g)| c.floor && g.0 == Some(entity))
}

/// Moves troll platforms and reports how far they moved, so riders move with them.
/// Runs in `Control`, before bodies move.
pub fn update_platforms(
    time: Res<Time>,
    wolves: Query<Rider<'_>, With<Player>>,
    mut traps: Query<Platform<'_>, Without<TelegraphMark>>,
    mut marks: Query<(&mut Visibility, &mut Sprite), MarkOnly>,
) {
    let dt = time.delta_secs();
    for (entity, trap, mut mech, mut pos, mut carrier, kids) in &mut traps {
        let TrapKind::TrollPlatform {
            path_tiles,
            speed,
            reverse_on_step,
            vertical,
        } = trap.kind
        else {
            continue;
        };
        let standing = stands_on(wolves.iter(), entity);
        if standing && !mech.touching && reverse_on_step {
            // The troll: it turns around the moment you trust it.
            mech.dir = -mech.dir;
        }
        mech.touching = standing;

        let path_px = path_tiles as f32 * TILE_SIZE;
        let (offset, dir) = step_platform(mech.offset, mech.dir, speed, path_px, dt);
        mech.offset = offset;
        mech.dir = dir;
        let axis = if vertical { Vec2::Y } else { Vec2::X };
        let next = trap.home + axis * offset;
        carrier.delta = next - pos.0;
        pos.0 = next;

        // No hint at first (the only kind allowed that); a crack after it has killed.
        let level = effective_telegraph(trap.telegraph, trap.deaths_caused);
        for child in kids.into_iter().flatten() {
            if let Ok((mut vis, mut crack)) = marks.get_mut(*child) {
                crack.color = if level == Telegraph::Clear {
                    palette::DANGER_RED
                } else {
                    palette::SHADOW
                };
                vis.set_if_neq(if level == Telegraph::None {
                    Visibility::Hidden
                } else {
                    Visibility::Inherited
                });
            }
        }
    }
}

type Bouncer<'a> = (&'a Contacts, &'a LastGround, &'a mut Velocity);

/// Launches a wolf that lands on a bounce bale. Runs in `Interact`, after the landing.
pub fn bounce_on_bales(
    tuning: Res<MovementTuning>,
    mut wolves: Query<Bouncer<'_>, With<Player>>,
    bales: Query<(Entity, &Trap)>,
    mut sfx: MessageWriter<Sfx>,
) {
    for (contacts, ground, mut vel) in &mut wolves {
        if !contacts.floor || vel.0.y > 0.0 {
            continue;
        }
        let Some(standing_on) = ground.0 else {
            continue;
        };
        if let Ok((_, trap)) = bales.get(standing_on)
            && let TrapKind::BounceBale { boost } = trap.kind
        {
            vel.0.y = tuning.jump_velocity * boost;
            sfx.write(Sfx(Cue::Bounce));
        }
    }
}

/// Shows a bale's springs on Clear.
pub fn show_bale_springs(
    traps: Query<(&Trap, &Children)>,
    mut marks: Query<&mut Visibility, With<TelegraphMark>>,
) {
    for (trap, kids) in &traps {
        if !matches!(trap.kind, TrapKind::BounceBale { .. }) {
            continue;
        }
        let level = effective_telegraph(trap.telegraph, trap.deaths_caused);
        for child in kids.iter() {
            if let Ok(mut vis) = marks.get_mut(child) {
                vis.set_if_neq(if level == Telegraph::Clear {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
            }
        }
    }
}
