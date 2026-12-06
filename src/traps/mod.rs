//! `TrapPlugin`: data-driven traps. Each trap has a trigger, a behavior, and a reset rule
//! (`docs/ARCHITECTURE.md` section 6). Levels place them; this plugin runs them.

pub mod behaviors;
pub mod kinds;

use bevy::prelude::*;

use crate::config::{TILE_SIZE, palette};
use crate::level::StageEntity;
use crate::physics::{PhysicsSet, Position, Solid};
use behaviors::{
    FakeGround, HiddenSpike, SPIKE_HEIGHT, kill_on_spikes, reset_traps_on_death, show_telegraphs,
    update_fake_ground, update_spikes,
};
use kinds::{FakeGroundPhase, ResetRule, SpikePhase, Telegraph, TrapKind};

/// A placed trap. Runtime phase lives in a per-kind component (`FakeGround`, `HiddenSpike`).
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
}

/// Registers trap behavior systems.
pub struct TrapPlugin;

impl Plugin for TrapPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            (update_fake_ground, update_spikes).in_set(PhysicsSet::Control),
        )
        .add_systems(FixedUpdate, kill_on_spikes.in_set(PhysicsSet::Interact))
        .add_systems(
            FixedUpdate,
            reset_traps_on_death.in_set(PhysicsSet::Resolve),
        )
        .add_systems(Update, show_telegraphs);
    }
}

/// Spawns one trap from its placement.
pub fn spawn_trap(commands: &mut Commands, placement: TrapPlacement) {
    let width_px = placement.width as f32 * TILE_SIZE;
    let left = placement.first_tile.x - TILE_SIZE / 2.0;
    let bottom = placement.first_tile.y - TILE_SIZE / 2.0;

    match placement.kind {
        TrapKind::FakeGround { .. } => {
            let size = Vec2::new(width_px, TILE_SIZE);
            let home = Vec2::new(left + width_px / 2.0, placement.first_tile.y);
            commands.spawn((
                Name::new("Trap: fake_ground"),
                StageEntity,
                trap(placement, home, size),
                FakeGround(FakeGroundPhase::Intact),
                Solid { half: size / 2.0 },
                Position(home),
                Sprite::from_color(palette::STONE, size),
                Transform::from_translation(home.extend(0.0)),
            ));
        }
        TrapKind::HiddenSpike { .. } => {
            // The spike grows up from the floor of its tile.
            let size = Vec2::new(width_px, SPIKE_HEIGHT);
            let home = Vec2::new(left + width_px / 2.0, bottom + SPIKE_HEIGHT / 2.0);
            commands.spawn((
                Name::new("Trap: hidden_spike"),
                StageEntity,
                trap(placement, home, size),
                HiddenSpike(SpikePhase::Hidden),
                Position(home),
                Sprite::from_color(palette::DANGER_RED, Vec2::new(width_px, 0.0)),
                Transform::from_translation(home.extend(2.0)),
                children![(
                    behaviors::TelegraphMark,
                    Sprite::from_color(palette::SHADOW, Vec2::new(width_px, 2.0)),
                    // The shadow sits on the floor line, under the hidden spike.
                    Transform::from_xyz(0.0, -SPIKE_HEIGHT / 2.0 + 1.0, -0.5),
                )],
            ));
        }
    }
}

fn trap(placement: TrapPlacement, home: Vec2, size: Vec2) -> Trap {
    Trap {
        kind: placement.kind,
        telegraph: placement.telegraph,
        reset: placement.reset,
        deaths_caused: 0,
        home,
        size,
    }
}
