//! Hazards that move on a clock (M15): the swinging log and the rising bog.
//!
//! Both are pure functions of the trap clock ([`swing_angle`], [`tide`]), so a reset only
//! puts [`Mech`] back to its start, like the other timed traps.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::kinds::{Telegraph, TrapKind};
use super::mech::{Hazard, MarkOnly, MarkParts, Mech};
use super::spawn::{base, mark};
use super::{Trap, TrapPlacement};
use crate::config::{TILE_SIZE, palette};
use crate::physics::Position;

/// The swinging log's drawn size, in px.
pub const LOG_SIZE: Vec2 = Vec2::new(16.0, 10.0);
/// Its lethal box is a little smaller than the drawing, so a graze that looks like a miss
/// is a miss.
const LOG_HURT: Vec2 = Vec2::new(14.0, 8.0);
/// The mud is never drawn lower than this, so a sunk bog still reads as a bog.
const MUD_FLOOR_PX: f32 = 2.0;
/// Mud below this height is harmless: a wolf can wade through a sunk bog.
const MUD_SAFE_PX: f32 = 3.0;
/// Dark bog brown. Only its top line is danger red, and only while it can kill.
const MUD: Color = Color::srgb(0.24, 0.19, 0.14);
const BUBBLES: usize = 3;

/// Angle from straight down at clock `t`, in radians: a smooth swing between `-angle_deg`
/// and `+angle_deg`, starting in the middle and moving right.
pub fn swing_angle(t: f32, period_s: f32, angle_deg: f32, offset_s: f32) -> f32 {
    if period_s <= 0.0 {
        return 0.0;
    }
    let phase = ((t + offset_s) / period_s).rem_euclid(1.0);
    angle_deg.to_radians() * (phase * TAU).sin()
}

/// Where the log's middle is, relative to the rope's anchor, for a rope of `length_px`.
pub fn swing_point(angle: f32, length_px: f32) -> Vec2 {
    Vec2::new(angle.sin(), -angle.cos()) * length_px
}

/// The bog at clock `t`: `(level, bubbling)`, with `level` from 0 (sunk) to 1 (full).
/// Each cycle is low, then `warn_s` of bubbles, then rising, high for `high_s`, and sinking
/// at its end, so a stage (re)starts with the bog down.
pub fn tide(
    t: f32,
    period_s: f32,
    rise_s: f32,
    high_s: f32,
    warn_s: f32,
    offset_s: f32,
) -> (f32, bool) {
    if period_s <= 0.0 {
        return (0.0, false);
    }
    let c = (t + offset_s).rem_euclid(period_s);
    let rise = rise_s.max(0.001);
    let up_from = (period_s - 2.0 * rise - high_s).max(0.0);
    let warn_from = (up_from - warn_s).max(0.0);
    let level = if c < up_from {
        0.0
    } else if c < up_from + rise {
        (c - up_from) / rise
    } else if c < up_from + rise + high_s {
        1.0
    } else {
        (1.0 - (c - up_from - rise - high_s) / rise).clamp(0.0, 1.0)
    };
    (level, c >= warn_from && c < up_from)
}

/// Spawns a swinging log or a bog.
pub(super) fn spawn(commands: &mut Commands, placement: TrapPlacement) {
    let width_px = placement.width as f32 * TILE_SIZE;
    let left = placement.first_tile.x - TILE_SIZE / 2.0;
    let bottom = placement.first_tile.y - TILE_SIZE / 2.0;
    let mech = Mech::start(&placement.kind);
    match placement.kind {
        TrapKind::Pendulum { length, .. } => {
            let anchor = Vec2::new(placement.first_tile.x, bottom + TILE_SIZE);
            let length_px = length.max(1) as f32 * TILE_SIZE;
            let at = anchor + swing_point(0.0, length_px);
            let marker = Vec2::splat(2.0);
            // `base` puts the trap at its anchor; the log itself starts straight below it.
            commands
                .spawn(base(placement, anchor, LOG_SIZE, 2.0))
                .insert((
                    Position(at),
                    Transform::from_translation(at.extend(2.0)),
                    mech,
                    Hazard {
                        half: LOG_HURT / 2.0,
                        on: true,
                    },
                    Sprite::from_color(palette::WOOD, LOG_SIZE),
                    children![
                        mark(palette::STONE, Vec2::new(1.0, length_px), Vec2::ZERO),
                        mark(palette::DANGER_RED, marker, Vec2::ZERO),
                        mark(palette::DANGER_RED, marker, Vec2::ZERO),
                    ],
                ));
        }
        TrapKind::MudTide { .. } => {
            let tall = placement.kind.height_tiles() as f32 * TILE_SIZE;
            let size = Vec2::new(width_px, tall);
            let home = Vec2::new(left + width_px / 2.0, bottom + tall / 2.0);
            let floor = Vec2::new(home.x, bottom + MUD_FLOOR_PX / 2.0);
            commands
                .spawn(base(placement, home, size, 1.5))
                .insert((
                    Position(floor),
                    Transform::from_translation(floor.extend(1.5)),
                    mech,
                    Hazard {
                        half: Vec2::new(width_px / 2.0, 0.0),
                        on: false,
                    },
                    Sprite::from_color(MUD, Vec2::new(width_px, MUD_FLOOR_PX)),
                ))
                .with_children(|kids| {
                    kids.spawn(mark(
                        palette::DANGER_RED,
                        Vec2::new(width_px, 1.0),
                        Vec2::ZERO,
                    ));
                    for _ in 0..BUBBLES {
                        kids.spawn(mark(palette::FOG, Vec2::splat(2.0), Vec2::ZERO));
                    }
                });
        }
        _ => {}
    }
}

type Swinger<'a> = (
    &'a Trap,
    &'a mut Mech,
    &'a mut Position,
    &'a mut Hazard,
    &'a mut Sprite,
    &'a Children,
);

/// Moves every log and bog along its clock, with its rope, marks and bubbles.
pub fn update_swings(
    time: Res<Time>,
    mut traps: Query<Swinger<'_>>,
    mut marks: Query<MarkParts<'_>, MarkOnly>,
) {
    let dt = time.delta_secs();
    for (trap, mut mech, mut pos, mut hazard, sprite, kids) in &mut traps {
        let level = trap.shown_telegraph();
        match trap.kind {
            TrapKind::Pendulum {
                length,
                period_s,
                angle_deg,
                offset_s,
            } => {
                mech.clock += dt;
                let length_px = length.max(1) as f32 * TILE_SIZE;
                let angle = swing_angle(mech.clock, period_s, angle_deg, offset_s);
                pos.0 = trap.home + swing_point(angle, length_px);
                let widest = angle_deg.to_radians();
                let ends = [
                    trap.home + swing_point(-widest, length_px) - pos.0,
                    trap.home + swing_point(widest, length_px) - pos.0,
                ];
                for (i, child) in kids.iter().enumerate() {
                    let Ok((mut tf, mut vis, _)) = marks.get_mut(child) else {
                        continue;
                    };
                    if i == 0 {
                        // The rope runs from the log back up to the anchor.
                        let back = -swing_point(angle, length_px) / 2.0;
                        let turn = Quat::from_rotation_z(angle);
                        tf.set_if_neq(Transform {
                            translation: back.extend(-0.1),
                            rotation: turn,
                            ..*tf
                        });
                    } else {
                        let end = ends[(i - 1) % 2].extend(0.5);
                        tf.map_unchanged(|t| &mut t.translation).set_if_neq(end);
                        vis.set_if_neq(if level == Telegraph::Clear {
                            Visibility::Inherited
                        } else {
                            Visibility::Hidden
                        });
                    }
                }
            }
            TrapKind::MudTide {
                period_s,
                rise_s,
                high_s,
                telegraph_s,
                offset_s,
                ..
            } => {
                mech.clock += dt;
                let (rise, bubbling) =
                    tide(mech.clock, period_s, rise_s, high_s, telegraph_s, offset_s);
                let bottom = trap.home.y - trap.size.y / 2.0;
                let depth = (rise * trap.size.y).max(MUD_FLOOR_PX);
                pos.0 = Vec2::new(trap.home.x, bottom + depth / 2.0);
                sprite
                    .map_unchanged(|s| &mut s.custom_size)
                    .set_if_neq(Some(Vec2::new(trap.size.x, depth)));
                hazard.on = depth > MUD_SAFE_PX;
                hazard.half = Vec2::new(trap.size.x / 2.0, (depth - MUD_SAFE_PX).max(0.0) / 2.0);
                for (i, child) in kids.iter().enumerate() {
                    let Ok((tf, mut vis, look)) = marks.get_mut(child) else {
                        continue;
                    };
                    if i == 0 {
                        // On the mud's top row. Half over its edge, the line fell between two
                        // rows of pixels and some bogs had none.
                        let top = Vec2::new(0.0, depth / 2.0 - 0.5).extend(0.5);
                        tf.map_unchanged(|t| &mut t.translation).set_if_neq(top);
                        vis.set_if_neq(if hazard.on {
                            Visibility::Inherited
                        } else {
                            Visibility::Hidden
                        });
                        continue;
                    }
                    // Bubbles pop up along the surface while it is about to rise.
                    let lane = (i as f32 + 0.5) / BUBBLES as f32 - 0.5;
                    let hop = (mech.clock * 3.0 + i as f32 * 0.37).fract() * 6.0;
                    let at = Vec2::new(lane * trap.size.x, depth / 2.0 + hop).extend(0.6);
                    tf.map_unchanged(|t| &mut t.translation).set_if_neq(at);
                    let alpha = match (bubbling, level) {
                        (false, _) => 0.0,
                        (true, Telegraph::Clear) => 0.9,
                        (true, _) => 0.45,
                    };
                    look.map_unchanged(|s| &mut s.color)
                        .set_if_neq(palette::SHEEP_WHITE.with_alpha(alpha));
                    vis.set_if_neq(if alpha > 0.0 {
                        Visibility::Inherited
                    } else {
                        Visibility::Hidden
                    });
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_log_swings_between_its_widest_angles() {
        let (period, angle) = (2.0, 60.0);
        assert!(swing_angle(0.0, period, angle, 0.0).abs() < 1e-6);
        assert!((swing_angle(0.5, period, angle, 0.0) - angle.to_radians()).abs() < 1e-4);
        assert!((swing_angle(1.5, period, angle, 0.0) + angle.to_radians()).abs() < 1e-4);
        // An offset runs the swing earlier.
        let late = swing_angle(0.5, period, angle, 0.0);
        assert!((swing_angle(0.0, period, angle, 0.5) - late).abs() < 1e-6);
        for i in 0..200 {
            let a = swing_angle(i as f32 * 0.037, period, angle, 0.0);
            assert!(a.abs() <= angle.to_radians() + 1e-4);
        }
    }

    #[test]
    fn the_log_hangs_straight_down_at_rest() {
        let p = swing_point(0.0, 48.0);
        assert!(p.x.abs() < 1e-4 && (p.y + 48.0).abs() < 1e-4);
        let right = swing_point(30f32.to_radians(), 48.0);
        assert!(right.x > 0.0 && right.y < 0.0);
    }

    #[test]
    fn the_bog_bubbles_rises_holds_and_sinks() {
        // Period 4: low until 1.4 (bubbles from 0.8), rising to 1.9, high to 3.5, sinking.
        let t = |c| tide(c, 4.0, 0.5, 1.6, 0.6, 0.0);
        assert_eq!(t(0.0), (0.0, false));
        assert_eq!(t(1.0), (0.0, true));
        let (mid, bubbling) = t(1.65);
        assert!((mid - 0.5).abs() < 1e-4 && !bubbling);
        assert_eq!(t(2.5), (1.0, false));
        let (sinking, _) = t(3.75);
        assert!((sinking - 0.5).abs() < 1e-4);
        assert!(t(3.999).0 < 0.01);
        assert_eq!(t(4.0), (0.0, false));
    }

    #[test]
    fn a_bog_with_no_period_stays_down() {
        assert_eq!(tide(3.0, 0.0, 0.5, 1.0, 0.6, 0.0), (0.0, false));
        assert_eq!(swing_angle(3.0, 0.0, 50.0, 0.0), 0.0);
    }
}
