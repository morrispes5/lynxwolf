//! One behavior system per trap kind, plus shared reset and telegraph systems.

use bevy::prelude::*;

use super::Trap;
use super::kinds::{
    FakeGroundPhase, ResetRule, SpikePhase, Telegraph, TrapKind, step_fake_ground, step_spike,
};
use crate::coats::{ActiveSkill, Skill};
use crate::config::{TILE_SIZE, palette};
use crate::death::{DeathCause, PlayerDied};
use crate::level::ActiveStage;
use crate::physics::aabb::{Aabb, Contacts};
use crate::physics::{Body, Position, Solid};
use crate::player::Player;
use crate::run::Records;

/// Runtime phase of a fake ground trap.
#[derive(Component, Clone, Copy, Debug)]
pub struct FakeGround(pub FakeGroundPhase);

/// Runtime phase of a hidden spike trap.
#[derive(Component, Clone, Copy, Debug)]
pub struct HiddenSpike(pub SpikePhase);

/// The visual hint of a trap that lives in a child sprite (for example, a spike's shadow).
#[derive(Component, Debug)]
pub struct TelegraphMark;

/// What the fake ground needs to know about the wolf: where it is and whether it is grounded.
type WolfFeet<'a> = (&'a Position, &'a Body, &'a Contacts);
/// The wolf, kept apart from trap entities so traps can move their own `Position`.
type WolfNotTrap = (With<Player>, Without<Trap>);
/// Everything a death reset may touch on a trap.
type TrapReset<'a> = (
    Entity,
    &'a mut Trap,
    &'a mut Position,
    Option<&'a mut FakeGround>,
    Option<&'a mut HiddenSpike>,
);

/// Spike height in px when fully out.
pub const SPIKE_HEIGHT: f32 = 8.0;
/// How far above the spike's floor the trigger zone reaches, in px.
const SPIKE_TRIGGER_HEIGHT: f32 = TILE_SIZE * 2.0;
/// Fall speed of crumbled turf, for the visual drop only.
const FALL_GRAVITY: f32 = 620.0;

pub fn update_fake_ground(
    mut commands: Commands,
    time: Res<Time>,
    wolves: Query<WolfFeet<'_>, WolfNotTrap>,
    mut traps: Query<(Entity, &Trap, &mut FakeGround, &mut Position)>,
    skill: Option<Res<ActiveSkill>>,
) {
    let dt = time.delta_secs();
    // Light Step (M17): dark turf holds the wolf, as if no one stood on it.
    let light = skill.is_some_and(|s| s.0 == Some(Skill::LightStep));
    for (entity, trap, mut ground, mut pos) in &mut traps {
        let TrapKind::FakeGround { hold_s, respawn_s } = trap.kind else {
            continue;
        };
        let top = Aabb::new(trap.home, trap.size / 2.0);
        let stood_on = !light
            && wolves.iter().any(|(p, b, c)| {
                c.floor && ground.0.is_solid() && Aabb::new(p.0, b.half).is_standing_on(&top)
            });
        let before = ground.0;
        ground.0 = step_fake_ground(before, stood_on, dt, hold_s, respawn_s);

        match (before.is_solid(), ground.0.is_solid()) {
            (true, false) => {
                commands.entity(entity).remove::<Solid>();
            }
            (false, true) => {
                pos.0 = trap.home;
                commands.entity(entity).insert(Solid {
                    half: trap.size / 2.0,
                });
            }
            _ => {}
        }

        pos.0 = match ground.0 {
            // Shakes by one pixel while holding: the "it is about to go" hint.
            FakeGroundPhase::Holding(t) => {
                let shake = if (t * 30.0) as i32 % 2 == 0 {
                    1.0
                } else {
                    -1.0
                };
                trap.home + Vec2::new(shake, 0.0)
            }
            FakeGroundPhase::Fallen(t) => trap.home - Vec2::new(0.0, 0.5 * FALL_GRAVITY * t * t),
            FakeGroundPhase::Intact => trap.home,
        };
    }
}

pub fn update_spikes(
    time: Res<Time>,
    wolves: Query<&Position, WolfNotTrap>,
    mut traps: Query<(&Trap, &mut HiddenSpike, &mut Position, &mut Sprite)>,
) {
    let dt = time.delta_secs();
    for (trap, mut spike, mut pos, sprite) in &mut traps {
        let TrapKind::HiddenSpike {
            trigger_px,
            pop_time_s,
        } = trap.kind
        else {
            continue;
        };
        let floor = trap.home.y - SPIKE_HEIGHT / 2.0;
        let half_w = trap.size.x / 2.0 + trigger_px;
        let in_zone = wolves.iter().any(|w| {
            (w.0.x - trap.home.x).abs() <= half_w
                && w.0.y >= floor
                && w.0.y <= floor + SPIKE_TRIGGER_HEIGHT
        });
        spike.0 = step_spike(spike.0, in_zone, dt, pop_time_s);

        let height = SPIKE_HEIGHT * spike.0.extension();
        pos.0 = Vec2::new(trap.home.x, floor + height / 2.0);
        // Written only when it differs, here and in the other trap systems: a sprite marked
        // changed is given a new material by the renderer.
        sprite
            .map_unchanged(|s| &mut s.custom_size)
            .set_if_neq(Some(Vec2::new(trap.size.x, height)));
    }
}

pub fn kill_on_spikes(
    wolves: Query<(&Position, &Body), With<Player>>,
    spikes: Query<(Entity, &Trap, &HiddenSpike, &Position)>,
    mut deaths: MessageWriter<PlayerDied>,
) {
    for (wolf_pos, wolf_body) in &wolves {
        let wolf = Aabb::new(wolf_pos.0, wolf_body.half);
        let hit = spikes.iter().find(|(_, trap, spike, pos)| {
            let height = SPIKE_HEIGHT * spike.0.extension();
            spike.0.is_lethal()
                && wolf.overlaps(&Aabb::new(pos.0, Vec2::new(trap.size.x, height) / 2.0))
        });
        // At most one death per tick, even when touching two spikes.
        if let Some((entity, ..)) = hit {
            deaths.write(PlayerDied {
                cause: DeathCause::Trap(entity),
            });
        }
    }
}

pub fn reset_traps_on_death(
    mut commands: Commands,
    mut deaths: MessageReader<PlayerDied>,
    mut traps: Query<TrapReset<'_>>,
    stage: Res<ActiveStage>,
    mut records: ResMut<Records>,
) {
    let causes: Vec<DeathCause> = deaths.read().map(|d| d.cause).collect();
    if causes.is_empty() {
        return;
    }
    for (entity, mut trap, mut pos, ground, spike) in &mut traps {
        // A fall counts as this trap's kill when the wolf last stood on it and it dropped.
        // Moving, vanishing, and launching floors also count the falls they cause.
        let dropped = ground.as_ref().is_some_and(|g| !g.0.is_solid())
            || matches!(
                trap.kind,
                TrapKind::TrollPlatform { .. }
                    | TrapKind::GhostBlocks { .. }
                    | TrapKind::BounceBale { .. }
            );
        let kills = causes
            .iter()
            .filter(|c| match c {
                DeathCause::Trap(e) => *e == entity,
                DeathCause::Fell { last_ground } => dropped && *last_ground == Some(entity),
                DeathCause::Bitten => false,
            })
            .count() as u32;
        if kills > 0 {
            trap.deaths_caused = trap.deaths_caused.saturating_add(kills);
            if stage.counted {
                records.feats.trap_kill(stage.id, &trap, kills);
            }
        }
        if trap.reset != ResetRule::OnDeath {
            continue;
        }
        pos.0 = trap.home;
        if let Some(mut ground) = ground {
            if !ground.0.is_solid() {
                commands.entity(entity).insert(Solid {
                    half: trap.size / 2.0,
                });
            }
            ground.0 = FakeGroundPhase::Intact;
        }
        if let Some(mut spike) = spike {
            spike.0 = SpikePhase::Hidden;
        }
    }
}

/// Brightness factor for fake ground at a telegraph strength: darker than real ground.
/// Subtle is a near-match on purpose. The art plugin tints its tiles with this too.
pub fn fake_ground_shade(level: Telegraph) -> f32 {
    match level {
        Telegraph::None => 1.0,
        Telegraph::Subtle => 0.88,
        Telegraph::Clear => 0.65,
    }
}

/// Draws each trap's hint at its current strength. Runs when a trap's death count changes.
pub fn show_telegraphs(
    mut traps: Query<(&Trap, &mut Sprite, Option<&Children>), Changed<Trap>>,
    mut marks: Query<&mut Sprite, (With<TelegraphMark>, Without<Trap>)>,
) {
    for (trap, mut sprite, children) in &mut traps {
        let level = trap.shown_telegraph();
        match trap.kind {
            TrapKind::FakeGround { .. } => {
                let darken = fake_ground_shade(level);
                let base = palette::STONE.to_srgba();
                sprite.color =
                    Color::srgb(base.red * darken, base.green * darken, base.blue * darken);
            }
            TrapKind::HiddenSpike { .. } => {
                let mark_color = match level {
                    Telegraph::None => Color::NONE,
                    Telegraph::Subtle => palette::SHADOW,
                    // Clear: the red tips show through the grass.
                    Telegraph::Clear => palette::DANGER_RED,
                };
                for child in children.into_iter().flatten() {
                    if let Ok(mut mark) = marks.get_mut(*child) {
                        mark.color = mark_color;
                    }
                }
            }
            // The newer kinds draw their hints every frame in their own systems.
            _ => {}
        }
    }
}
