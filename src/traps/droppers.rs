//! Traps that drop: the falling crate, the ceiling fangs, and the iron gate.

use bevy::prelude::*;

use super::Trap;
use super::behaviors::TelegraphMark;
use super::kinds::{Telegraph, TrapKind};
use super::mech::{Hazard, MarkOnly, MarkParts, Mech, WolfBox, WolfOnly, sync_solid, wolf_boxes};
use super::timeline::{DropRules, Phase, step_drop};
use crate::config::palette;
use crate::physics::aabb::Aabb;
use crate::physics::{Position, Solid};

/// Gravity for crates, px/s² (same as the world).
const CRATE_GRAVITY: f32 = 620.0;
/// Gates slam fast.
const GATE_SPEED: f32 = 420.0;
/// How fast the warning drip falls, px/s.
const DRIP_SPEED: f32 = 140.0;

/// How far a dropper falls, measured at spawn from the level layout.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct FallDistance(pub f32);

/// World y of the floor a dropper lands on.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct FloorY(pub f32);

/// The drop rules for a dropper kind, or `None` for other kinds.
pub fn drop_rules(kind: &TrapKind, distance: f32) -> Option<DropRules> {
    match *kind {
        TrapKind::FallingCrate { drop_delay_s, .. } => Some(DropRules {
            delay_s: drop_delay_s,
            gravity: Some(CRATE_GRAVITY),
            speed: 0.0,
            distance,
            hold_s: None,
        }),
        TrapKind::CeilingFangs {
            drip_s, drop_speed, ..
        } => Some(DropRules {
            delay_s: drip_s,
            gravity: None,
            speed: drop_speed,
            distance,
            hold_s: None,
        }),
        TrapKind::IronGate {
            slam_delay_s,
            reopen_s,
            ..
        } => Some(DropRules {
            delay_s: slam_delay_s,
            gravity: None,
            speed: GATE_SPEED,
            distance,
            hold_s: Some(reopen_s),
        }),
        _ => None,
    }
}

/// True when the wolf is in this dropper's trigger zone. `floor_y` is the floor it falls to:
/// a wolf on a lower floor of the stage does not set it off.
fn triggered(kind: &TrapKind, area: Aabb, floor_y: f32, wolves: &[Aabb]) -> bool {
    match *kind {
        TrapKind::FallingCrate { trigger_px, .. } | TrapKind::CeilingFangs { trigger_px, .. } => {
            // Anywhere under it, within reach sideways.
            wolves.iter().any(|w| {
                w.max().x > area.min().x - trigger_px
                    && w.min().x < area.max().x + trigger_px
                    && w.max().y <= area.min().y
                    && w.max().y > floor_y
            })
        }
        TrapKind::IronGate {
            trigger_px, height, ..
        } => {
            // Close to the gate's column, at floor level.
            let floor = area.min().y - height as f32 * crate::config::TILE_SIZE;
            wolves.iter().any(|w| {
                (w.center.x - area.center.x).abs() <= area.half.x + trigger_px
                    && w.min().y < area.min().y
                    && w.max().y > floor
            })
        }
        _ => false,
    }
}

type Dropper<'a> = (
    Entity,
    &'a Trap,
    &'a mut Mech,
    &'a mut Position,
    &'a mut Hazard,
    &'a mut Visibility,
    &'a mut Sprite,
    &'a FallDistance,
    &'a FloorY,
    Has<Solid>,
    Option<&'a Children>,
);

pub fn update_droppers(
    mut commands: Commands,
    time: Res<Time>,
    wolves: Query<WolfBox<'_>, WolfOnly>,
    mut traps: Query<Dropper<'_>, Without<TelegraphMark>>,
    mut marks: Query<MarkParts<'_>, MarkOnly>,
) {
    let dt = time.delta_secs();
    let wolves = wolf_boxes(&wolves);
    for (entity, trap, mut mech, mut pos, mut hazard, mut vis, sprite, fall, floor, solid, kids) in
        &mut traps
    {
        let Some(rules) = drop_rules(&trap.kind, fall.0) else {
            continue;
        };
        let home_box = Aabb::new(trap.home, trap.size / 2.0);
        let trigger = triggered(&trap.kind, home_box, floor.0, &wolves);
        mech.drop = step_drop(mech.drop, trigger, dt, &rules);
        let d = mech.drop;
        let level = trap.shown_telegraph();

        // Shake by one pixel while warning: every dropper gets at least this hint.
        let shake = if d.phase == Phase::Warning && (d.t * 30.0) as i32 % 2 == 0 {
            1.0
        } else {
            0.0
        };
        pos.0 = trap.home + Vec2::new(shake, -d.fallen);
        hazard.on = d.phase == Phase::Active;

        let (wanted_solid, visible) = match trap.kind {
            TrapKind::FallingCrate { .. } => (d.phase != Phase::Active, true),
            TrapKind::CeilingFangs { .. } => (false, d.phase != Phase::Holding),
            _ => (d.phase == Phase::Holding, true),
        };
        sync_solid(&mut commands, entity, solid, wanted_solid, trap.size / 2.0);
        vis.set_if_neq(if visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if let TrapKind::CeilingFangs { .. } = trap.kind {
            // Clear fangs show their red tips; subtle ones look like rock.
            let color = if level == Telegraph::Clear {
                palette::DANGER_RED
            } else {
                palette::STONE
            };
            sprite.map_unchanged(|s| &mut s.color).set_if_neq(color);
        }

        for child in kids.into_iter().flatten() {
            let Ok((mut tf, mut mark_vis, mark)) = marks.get_mut(*child) else {
                continue;
            };
            let show = match trap.kind {
                // The drip: falls from the fangs during the warning.
                TrapKind::CeilingFangs { .. } => {
                    let y = -trap.size.y / 2.0 - d.t * DRIP_SPEED;
                    tf.reborrow()
                        .map_unchanged(|t| &mut t.translation.y)
                        .set_if_neq(y);
                    d.phase == Phase::Warning
                }
                // The rope: always there on Clear, only while shaking on Subtle.
                TrapKind::FallingCrate { .. } => {
                    d.phase == Phase::Idle && level == Telegraph::Clear || d.phase == Phase::Warning
                }
                // The shadow on the floor under a raised gate.
                _ => {
                    let y = floor.0 + 1.0 - pos.0.y;
                    tf.reborrow()
                        .map_unchanged(|t| &mut t.translation.y)
                        .set_if_neq(y);
                    let color = if level == Telegraph::Clear {
                        palette::DANGER_RED
                    } else {
                        palette::SHADOW
                    };
                    mark.map_unchanged(|s| &mut s.color).set_if_neq(color);
                    (level == Telegraph::Clear && d.phase == Phase::Idle)
                        || d.phase == Phase::Warning
                }
            };
            mark_vis.set_if_neq(if show {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
    }
}
