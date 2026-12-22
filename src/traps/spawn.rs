//! Spawning every trap kind: its size, start position, components, and placeholder art.

use bevy::prelude::*;
use bevy::sprite::Anchor;

use super::behaviors::{self, FakeGround, HiddenSpike, SPIKE_HEIGHT, TelegraphMark};
use super::cycles::Beat;
use super::droppers::{FallDistance, FloorY};
use super::kinds::{FakeGroundPhase, SpikePhase, TrapKind};
use super::lures::FlagNotch;
use super::mech::{Hazard, Mech};
use super::timeline::Cycle;
use super::{Trap, TrapPlacement};
use crate::config::{TILE_SIZE, palette};
use crate::level::StageEntity;
use crate::physics::{Carrier, Position, Solid};

/// Size of a sheep look-alike (same as the real sheep).
const SHEEP_LIKE: Vec2 = Vec2::new(12.0, 10.0);
/// Fangs are half a tile tall, hanging from the top of their tile.
const FANG_HEIGHT: f32 = 8.0;
/// Logs are half a tile thick, flush with the top of their tile.
const LOG_HEIGHT: f32 = 8.0;
/// Iron gate color: darker than stone so it reads as a separate object.
const IRON: Color = Color::srgb(0.22, 0.23, 0.27);

/// The parts every trap entity has.
pub(super) fn base(placement: TrapPlacement, home: Vec2, size: Vec2, z: f32) -> impl Bundle {
    (
        Name::new(format!("Trap: {}", placement.kind.id())),
        StageEntity,
        trap(placement, home, size),
        Position(home),
        Transform::from_translation(home.extend(z)),
        Visibility::default(),
    )
}

/// A child sprite that shows (part of) a trap's telegraph.
pub(super) fn mark(color: Color, size: Vec2, at: Vec2) -> impl Bundle {
    (
        TelegraphMark,
        Sprite::from_color(color, size),
        Transform::from_translation(at.extend(0.5)),
    )
}

/// Spawns one trap from its placement.
pub fn spawn_trap(commands: &mut Commands, placement: TrapPlacement) {
    let width_px = placement.width as f32 * TILE_SIZE;
    let left = placement.first_tile.x - TILE_SIZE / 2.0;
    let bottom = placement.first_tile.y - TILE_SIZE / 2.0;
    let center_x = left + width_px / 2.0;
    let tall = placement.kind.height_tiles() as f32 * TILE_SIZE;
    let mech = Mech::start(&placement.kind);

    match placement.kind {
        TrapKind::Pendulum { .. } | TrapKind::MudTide { .. } => {
            super::swings::spawn(commands, placement);
        }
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
        TrapKind::FallingCrate { .. } => {
            let size = Vec2::new(width_px, TILE_SIZE);
            let home = Vec2::new(center_x, placement.first_tile.y);
            commands.spawn((
                base(placement, home, size, 2.0),
                mech,
                Hazard {
                    half: size / 2.0,
                    on: false,
                },
                Solid { half: size / 2.0 },
                FallDistance(bottom - placement.floor_y),
                FloorY(placement.floor_y),
                Sprite::from_color(palette::WOOD, size),
                children![mark(
                    palette::SHADOW,
                    Vec2::new(2.0, 10.0),
                    Vec2::new(0.0, 13.0)
                )],
            ));
        }
        TrapKind::CeilingFangs { .. } => {
            let size = Vec2::new(width_px, FANG_HEIGHT);
            let home = Vec2::new(center_x, bottom + TILE_SIZE - FANG_HEIGHT / 2.0);
            commands.spawn((
                base(placement, home, size, 2.0),
                mech,
                Hazard {
                    half: size / 2.0,
                    on: false,
                },
                FallDistance(home.y - FANG_HEIGHT / 2.0 - placement.floor_y),
                FloorY(placement.floor_y),
                Sprite::from_color(palette::STONE, size),
                children![mark(palette::GHOST, Vec2::splat(2.0), Vec2::ZERO)],
            ));
        }
        TrapKind::IronGate { .. } => {
            let size = Vec2::new(width_px, tall);
            // Raised: its bottom edge one gate-height above the floor.
            let home = Vec2::new(center_x, bottom + tall * 1.5);
            commands.spawn((
                base(placement, home, size, 2.0),
                mech,
                Hazard {
                    half: size / 2.0,
                    on: false,
                },
                FallDistance(tall),
                FloorY(bottom),
                Sprite::from_color(IRON, size),
                children![mark(palette::SHADOW, Vec2::new(width_px, 2.0), Vec2::ZERO)],
            ));
        }
        TrapKind::FlameJet { .. } => {
            let size = Vec2::new(width_px, tall);
            let home = Vec2::new(center_x, bottom + tall / 2.0);
            commands.spawn((
                base(placement, home, size, 2.0),
                mech,
                Beat(Cycle::Off),
                Hazard {
                    half: size / 2.0,
                    on: false,
                },
                children![(
                    TelegraphMark,
                    Sprite::from_color(palette::SHADOW, Vec2::new(width_px, 3.0)),
                    Anchor::BOTTOM_CENTER,
                    Transform::from_xyz(0.0, -tall / 2.0, 0.5),
                )],
            ));
        }
        TrapKind::GhostBlocks { .. } => {
            let size = Vec2::new(width_px, TILE_SIZE);
            let home = Vec2::new(center_x, placement.first_tile.y);
            commands.spawn((
                base(placement, home, size, 1.0),
                mech,
                Solid { half: size / 2.0 },
                Sprite::from_color(palette::GHOST, size),
            ));
        }
        TrapKind::WindGust { .. } => {
            let size = Vec2::new(width_px, tall);
            let home = Vec2::new(center_x, bottom + tall / 2.0);
            let streak = Vec2::new(12.0, 1.0);
            commands.spawn((
                base(placement, home, size, 3.0),
                mech,
                Beat(Cycle::Off),
                children![
                    mark(palette::SHEEP_WHITE, streak, Vec2::new(0.0, -tall * 0.3)),
                    mark(palette::SHEEP_WHITE, streak, Vec2::new(0.0, 0.0)),
                    mark(palette::SHEEP_WHITE, streak, Vec2::new(0.0, tall * 0.3)),
                ],
            ));
        }
        TrapKind::FogInverter { .. } => {
            let size = Vec2::new(width_px, tall);
            let home = Vec2::new(center_x, bottom + tall / 2.0);
            // In front of the wolf: fog hides what is inside it.
            commands.spawn((
                base(placement, home, size, 12.0),
                mech,
                Sprite::from_color(palette::FOG, size),
            ));
        }
        TrapKind::TrollPlatform { .. } => {
            let size = Vec2::new(width_px, LOG_HEIGHT);
            let home = Vec2::new(center_x, bottom + TILE_SIZE - LOG_HEIGHT / 2.0);
            commands.spawn((
                base(placement, home, size, 1.0),
                mech,
                Solid { half: size / 2.0 },
                Carrier::default(),
                Sprite::from_color(palette::WOOD, size),
                children![mark(
                    palette::SHADOW,
                    Vec2::new(2.0, LOG_HEIGHT - 2.0),
                    Vec2::ZERO
                )],
            ));
        }
        TrapKind::BounceBale { .. } => {
            let size = Vec2::new(width_px, TILE_SIZE);
            let home = Vec2::new(center_x, placement.first_tile.y);
            let spring = Vec2::new(width_px - 4.0, 1.0);
            commands.spawn((
                base(placement, home, size, 1.0),
                mech,
                Solid { half: size / 2.0 },
                Sprite::from_color(palette::HAY, size),
                children![
                    mark(palette::SHADOW, spring, Vec2::new(0.0, 3.0)),
                    mark(palette::SHADOW, spring, Vec2::new(0.0, -3.0)),
                ],
            ));
        }
        TrapKind::FakeCheckpoint {} => {
            let size = Vec2::new(TILE_SIZE, TILE_SIZE * 2.0);
            let home = Vec2::new(placement.first_tile.x, bottom + size.y / 2.0);
            commands.spawn((
                base(placement, home, size, 1.0),
                mech,
                Sprite::from_color(Color::NONE, size),
                children![
                    (
                        Sprite::from_color(palette::WOLF_GREY, Vec2::new(2.0, size.y)),
                        Transform::from_xyz(-3.0, 0.0, 0.0),
                    ),
                    mark(
                        palette::DANGER_RED,
                        Vec2::new(8.0, 6.0),
                        Vec2::new(2.0, size.y / 2.0 - 4.0)
                    ),
                    // A notch cut into the flag's free edge: the Clear hint by shape, for
                    // players who cannot tell its red from a real flag's amber.
                    (
                        FlagNotch,
                        Sprite::from_color(palette::SHADOW, Vec2::new(3.0, 2.0)),
                        Transform::from_xyz(4.5, size.y / 2.0 - 4.0, 0.6),
                        Visibility::Hidden,
                    ),
                ],
            ));
        }
        TrapKind::DecoySheep { .. } => {
            let home = Vec2::new(placement.first_tile.x, bottom + SHEEP_LIKE.y / 2.0);
            commands.spawn((
                base(placement, home, SHEEP_LIKE, 5.0),
                mech,
                Sprite::from_color(palette::SHEEP_WHITE, SHEEP_LIKE),
                // The flat shadow (Subtle) or a seam (Clear) along its bottom.
                children![mark(
                    palette::SHADOW,
                    Vec2::new(SHEEP_LIKE.x, 1.0),
                    Vec2::new(0.0, -SHEEP_LIKE.y / 2.0 + 0.5)
                )],
            ));
        }
        TrapKind::WolfInSheepSkin { .. } => {
            let home = Vec2::new(placement.first_tile.x, bottom + SHEEP_LIKE.y / 2.0);
            commands.spawn((
                base(placement, home, SHEEP_LIKE, 5.0),
                mech,
                Sprite::from_color(palette::SHEEP_WHITE, SHEEP_LIKE),
                // Grey ear (Clear), then a red eye once it shows its teeth.
                children![mark(
                    palette::SHEEP_WHITE,
                    Vec2::splat(2.0),
                    Vec2::new(3.0, 2.0)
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
        clear_sight: false,
    }
}
