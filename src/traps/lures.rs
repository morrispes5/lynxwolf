//! Traps that trick rather than hurt (or hurt only up close): the fog patch, the decoy
//! sheep, the wolf in sheep's skin, and the fake flag.

use bevy::prelude::*;

use super::Trap;
use super::behaviors::TelegraphMark;
use super::kinds::{Telegraph, TrapKind};
use super::mech::{MarkOnly, Mech};
use super::timeline::Phase;
use crate::config::palette;
use crate::death::{DeathCause, PlayerDied};
use crate::physics::aabb::Aabb;
use crate::physics::stomp::{Contact, STOMP_BOUNCE, contact};
use crate::physics::{Body, Position, PreviousPosition, Velocity};
use crate::player::tuning::MovementTuning;
use crate::player::{ControlEffects, Player};

type Wolf<'a> = (
    &'a Position,
    &'a PreviousPosition,
    &'a Body,
    &'a mut Velocity,
    &'a mut ControlEffects,
);
type Lure<'a> = (
    Entity,
    &'a Trap,
    &'a mut Mech,
    &'a mut Sprite,
    &'a mut Visibility,
    Option<&'a Children>,
);

/// The notch on a fake flag (see [`show_flag_notch`]).
#[derive(Component, Debug)]
pub struct FlagNotch;

/// Shows the fake flag's notch while its telegraph is Clear and it is not lit yet. Red
/// against amber is hard to see for many color-blind players; a cut flag is not.
pub fn show_flag_notch(
    traps: Query<(&Trap, &Mech, &Children)>,
    mut notches: Query<&mut Visibility, With<FlagNotch>>,
) {
    for (trap, mech, children) in &traps {
        let level = trap.shown_telegraph();
        let shown = level == Telegraph::Clear && mech.drop.phase != Phase::Active;
        let wanted = if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        for child in children {
            if let Ok(mut vis) = notches.get_mut(*child) {
                vis.set_if_neq(wanted);
            }
        }
    }
}

/// Runs in `Interact`: the wolf has moved, now see what it touched.
pub fn update_lures(
    tuning: Res<MovementTuning>,
    mut wolves: Query<Wolf<'_>, (With<Player>, Without<Trap>)>,
    mut traps: Query<Lure<'_>, Without<TelegraphMark>>,
    mut marks: Query<&mut Sprite, MarkOnly>,
    mut deaths: MessageWriter<PlayerDied>,
) {
    for (entity, trap, mut mech, mut sprite, mut vis, kids) in &mut traps {
        let level = trap.shown_telegraph();
        let area = Aabb::new(trap.home, trap.size / 2.0);
        for (pos, prev, body, mut vel, mut effects) in &mut wolves {
            let wolf = Aabb::new(pos.0, body.half);
            let inside = wolf.overlaps(&area);
            match trap.kind {
                TrapKind::FogInverter { duration_s, .. } => {
                    // Flips the controls on entry; walking around inside does not stack.
                    if inside && !mech.touching {
                        effects.inverted_s = duration_s;
                        mech.drop.phase = Phase::Active;
                    }
                    if effects.inverted_s <= 0.0 {
                        mech.drop.phase = Phase::Idle;
                    }
                    mech.touching = inside;
                }
                TrapKind::DecoySheep { stun_s } => {
                    if inside && mech.drop.phase == Phase::Idle {
                        effects.stunned_s = stun_s;
                        mech.drop.phase = Phase::Spent;
                    }
                }
                TrapKind::WolfInSheepSkin { reveal_px } => match mech.drop.phase {
                    Phase::Idle => {
                        let near = (wolf.center - area.center).abs();
                        if near.x <= area.half.x + wolf.half.x + reveal_px
                            && near.y <= area.half.y + wolf.half.y + reveal_px
                        {
                            mech.drop.phase = Phase::Active;
                        }
                    }
                    Phase::Active => match contact(wolf, prev.0, vel.0.y, area) {
                        Contact::Stomp => {
                            mech.drop.phase = Phase::Spent;
                            vel.0.y = tuning.jump_velocity * STOMP_BOUNCE;
                        }
                        Contact::Bite => {
                            deaths.write(PlayerDied {
                                cause: DeathCause::Trap(entity),
                            });
                        }
                        Contact::None => {}
                    },
                    _ => {}
                },
                TrapKind::FakeCheckpoint {} => {
                    // It lights up like a real flag. That is the joke: it saves nothing.
                    if inside {
                        mech.drop.phase = Phase::Active;
                    }
                }
                _ => {}
            }
        }
        let (sprite, vis) = (sprite.reborrow(), vis.reborrow());
        look(&trap.kind, level, mech.drop.phase, sprite, vis);
        for child in kids.into_iter().flatten() {
            if let Ok(mark) = marks.get_mut(*child)
                && let Some(color) = mark_color(&trap.kind, level, mech.drop.phase)
            {
                mark.map_unchanged(|s| &mut s.color).set_if_neq(color);
            }
        }
    }
}

fn look(
    kind: &TrapKind,
    level: Telegraph,
    phase: Phase,
    sprite: Mut<Sprite>,
    mut vis: Mut<Visibility>,
) {
    let (color, visible) = match kind {
        TrapKind::FogInverter { .. } => {
            // Clear: the patch is red before it bites; Subtle: only while it is flipping you.
            let red = phase == Phase::Active || level == Telegraph::Clear;
            let color = if red {
                palette::DANGER_RED.with_alpha(0.3)
            } else {
                palette::FOG
            };
            (color, true)
        }
        TrapKind::DecoySheep { .. } => match phase {
            // Knocked over: a flat grey doll.
            Phase::Spent => (palette::STONE, true),
            _ => (palette::SHEEP_WHITE, true),
        },
        TrapKind::WolfInSheepSkin { .. } => match phase {
            Phase::Idle => (palette::SHEEP_WHITE, true),
            Phase::Active => (palette::WOLF_GREY, true),
            _ => (palette::WOLF_GREY, false),
        },
        TrapKind::FakeCheckpoint {} => (Color::NONE, true),
        _ => return,
    };
    sprite.map_unchanged(|s| &mut s.color).set_if_neq(color);
    vis.set_if_neq(if visible {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
}

/// Color of the detail that gives a lure away. `None` for every other kind: their marks
/// (ropes, floor shadows, bubbles) belong to their own systems, and this one runs last.
fn mark_color(kind: &TrapKind, level: Telegraph, phase: Phase) -> Option<Color> {
    Some(match kind {
        // The decoy's flat shadow: there on Subtle, plus a visible seam on Clear.
        TrapKind::DecoySheep { .. } if phase == Phase::Spent => Color::NONE,
        TrapKind::DecoySheep { .. } if level == Telegraph::Clear => palette::DANGER_RED,
        TrapKind::DecoySheep { .. } => palette::SHADOW,
        // The skin's grey ears poke out on Clear; once revealed, a red eye.
        TrapKind::WolfInSheepSkin { .. } if phase == Phase::Active => palette::DANGER_RED,
        TrapKind::WolfInSheepSkin { .. } if level == Telegraph::Clear => palette::WOLF_GREY,
        TrapKind::WolfInSheepSkin { .. } => palette::SHEEP_WHITE,
        // The fake flag: lit like a real one when touched; before that a little too red
        // (Subtle) or plainly red (Clear).
        TrapKind::FakeCheckpoint {} if phase == Phase::Active => palette::AMBER,
        TrapKind::FakeCheckpoint {} if level == Telegraph::Clear => palette::DANGER_RED,
        TrapKind::FakeCheckpoint {} => Color::srgb(0.55, 0.22, 0.1),
        _ => return None,
    })
}
