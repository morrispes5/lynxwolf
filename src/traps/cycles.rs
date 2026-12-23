//! Traps on a timer: the flame jet, the ghost blocks, and the wind gust.

use bevy::prelude::*;

use super::Trap;
use super::behaviors::TelegraphMark;
use super::kinds::{Telegraph, TrapKind};
use super::mech::{Hazard, MarkOnly, MarkParts, Mech, sync_solid};
use super::timeline::{Cycle, cycle, ghost};
use crate::coats::{ActiveSkill, Skill};
use crate::config::palette;
use crate::physics::aabb::Aabb;
use crate::physics::{Body, Position, Push, Solid};
use crate::player::Player;

/// Height of the flame nozzle when the jet is off, in px.
const NOZZLE_PX: f32 = 3.0;
/// Width of the wind zone streaks' travel, as a fraction of the zone width per second.
const STREAK_SPEED: f32 = 0.9;

/// Where a flame jet or a gust is in its cycle, for whoever draws it.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Beat(pub Cycle);

type Timed<'a> = (
    Entity,
    &'a Trap,
    &'a mut Mech,
    &'a mut Visibility,
    Option<&'a mut Hazard>,
    Option<&'a mut Sprite>,
    Has<Solid>,
    Option<&'a Children>,
    Option<&'a mut Beat>,
);
type WolfPush<'a> = (&'a Position, &'a Body, &'a mut Push);

pub fn update_cycles(
    mut commands: Commands,
    time: Res<Time>,
    mut wolves: Query<WolfPush<'_>, (With<Player>, Without<Trap>)>,
    mut traps: Query<Timed<'_>, Without<TelegraphMark>>,
    mut marks: Query<MarkParts<'_>, MarkOnly>,
    skill: Option<Res<ActiveSkill>>,
) {
    let dt = time.delta_secs();
    // Steady (M17): the wind blows, but it does not move the wolf.
    let steady = skill.is_some_and(|s| s.0 == Some(Skill::Steady));
    for (entity, trap, mut mech, mut vis, hazard, sprite, solid, kids, beat) in &mut traps {
        let level = trap.shown_telegraph();
        let area = Aabb::new(trap.home, trap.size / 2.0);
        match trap.kind {
            TrapKind::FlameJet {
                period_s,
                on_s,
                telegraph_s,
                offset_s,
                ..
            } => {
                mech.clock += dt;
                let phase = cycle(mech.clock, period_s, on_s, telegraph_s, offset_s);
                if let Some(mut beat) = beat {
                    beat.set_if_neq(Beat(phase));
                }
                if let Some(mut hazard) = hazard {
                    hazard.on = phase == Cycle::On;
                }
                for child in kids.into_iter().flatten() {
                    if let Ok((_, _, mut flame)) = marks.get_mut(*child) {
                        let (height, color) = flame_look(phase, level, trap.size.y);
                        flame
                            .reborrow()
                            .map_unchanged(|s| &mut s.custom_size)
                            .set_if_neq(Some(Vec2::new(trap.size.x, height)));
                        flame.map_unchanged(|s| &mut s.color).set_if_neq(color);
                    }
                }
            }
            TrapKind::GhostBlocks {
                period_s,
                solid_s,
                flicker_s,
                offset_s,
            } => {
                mech.clock += dt;
                let (on, flicker) = ghost(mech.clock, period_s, solid_s, flicker_s, offset_s);
                // Never appear inside the wolf: wait until it has moved out.
                let blocked = wolves
                    .iter()
                    .any(|(p, b, _)| Aabb::new(p.0, b.half).overlaps(&area));
                let wanted = on && (solid || !blocked);
                sync_solid(&mut commands, entity, solid, wanted, trap.size / 2.0);
                let blink = flicker && (mech.clock * 12.0) as i32 % 2 == 0;
                // Gone blocks leave a faint outline on Clear, nothing on Subtle.
                let alpha = match (wanted, level) {
                    (true, _) if blink => 0.0,
                    (true, _) => 1.0,
                    (false, Telegraph::Clear) => 0.15,
                    (false, _) => 0.0,
                };
                vis.set_if_neq(if alpha > 0.0 {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
                if let Some(sprite) = sprite {
                    sprite
                        .map_unchanged(|s| &mut s.color)
                        .set_if_neq(palette::GHOST.with_alpha(alpha));
                }
            }
            TrapKind::WindGust {
                period_s,
                on_s,
                telegraph_s,
                force,
                offset_s,
                ..
            } => {
                mech.clock += dt;
                let phase = cycle(mech.clock, period_s, on_s, telegraph_s, offset_s);
                if let Some(mut beat) = beat {
                    beat.set_if_neq(Beat(phase));
                }
                if phase == Cycle::On && !steady {
                    for (p, b, mut push) in &mut wolves {
                        if Aabb::new(p.0, b.half).overlaps(&area) {
                            push.0.x += force;
                        }
                    }
                }
                let alpha = match (phase, level) {
                    (Cycle::On, _) => 0.7,
                    (Cycle::Warn, Telegraph::Clear) => 0.45,
                    (Cycle::Warn, _) => 0.25,
                    (Cycle::Off, _) => 0.0,
                };
                let dir = force.signum();
                for (i, child) in kids.into_iter().flatten().enumerate() {
                    if let Ok((tf, mut mark_vis, streak)) = marks.get_mut(*child) {
                        // Streaks drift across the zone in the wind's direction.
                        let lane = (mech.clock * STREAK_SPEED + i as f32 * 0.37).fract();
                        let x = (lane - 0.5) * trap.size.x * dir;
                        tf.map_unchanged(|t| &mut t.translation.x)
                            .set_if_neq(x.round());
                        streak
                            .map_unchanged(|s| &mut s.color)
                            .set_if_neq(palette::SHEEP_WHITE.with_alpha(alpha));
                        mark_vis.set_if_neq(if alpha > 0.0 {
                            Visibility::Inherited
                        } else {
                            Visibility::Hidden
                        });
                    }
                }
            }
            _ => {}
        }
    }
}

/// Flame height and color for a phase. Off shows only the nozzle; the warning is a heat
/// shimmer (fainter on Subtle); on is a full red column.
fn flame_look(phase: Cycle, level: Telegraph, height: f32) -> (f32, Color) {
    match phase {
        Cycle::Off => (NOZZLE_PX, palette::SHADOW),
        Cycle::Warn => {
            let alpha = if level == Telegraph::Clear { 0.4 } else { 0.18 };
            (height, palette::AMBER.with_alpha(alpha))
        }
        Cycle::On => (height, palette::DANGER_RED),
    }
}
