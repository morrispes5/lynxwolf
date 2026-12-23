//! What a raised iron gate hangs from: chains in the open, a slot in the ceiling indoors.

use bevy::prelude::*;
use bevy::sprite::SpriteImageMode;

use super::Art;
use crate::config::TILE_SIZE;
use crate::level::Ground;
use crate::physics::{Position, Solid};
use crate::traps::Trap;
use crate::traps::kinds::TrapKind;

/// Like a crate's rope the chain is short: the rest is in the dark.
pub(super) const CHAIN: &str = "traps/chain";
const CHAIN_HEIGHT: f32 = 12.0;
/// Below the gate's own layer, so that the ground hides what is behind it.
const BEHIND: f32 = -2.4;
/// How far bars reach up into their slot, hidden by the ceiling. The gate is drawn between
/// two ticks, so an end right at the ceiling's edge would show gaps while it falls.
const IN_SLOT: f32 = TILE_SIZE / 2.0;

/// The bars of a gate in a slot, drawn up to this height in the world and no further: the
/// rest of a tall gate would stand in the room above like a second trap.
#[derive(Component, Debug)]
pub(super) struct Bars(f32);

/// Where the bars of a raised gate end when it is up in a ceiling, and on which layer.
fn slot(gate: &Trap, ground: impl Iterator<Item = (Vec2, Vec2)>) -> Option<(f32, f32)> {
    let bottom = gate.home.y - gate.size.y / 2.0;
    let under = ground
        .filter(|(at, half)| (at.x - gate.home.x).abs() < half.x)
        .map(|(at, half)| at.y - half.y)
        .filter(|under| (bottom..bottom + gate.size.y).contains(under))
        .min_by(f32::total_cmp)?;
    Some(if under < bottom + TILE_SIZE {
        // All of it is in the ceiling: its lower end shows in front, a grate in the stones.
        (bottom + TILE_SIZE, 0.0)
    } else {
        (under + IN_SLOT, BEHIND)
    })
}

/// The height of the bars and their middle, seen from the middle of the gate at `at`.
fn bars(at: f32, tall: f32, end: f32) -> (f32, f32) {
    let bottom = at - tall / 2.0;
    let height = (end.min(at + tall / 2.0) - bottom).max(0.0);
    (height, bottom + height / 2.0 - at)
}

type GroundOnly = (With<Ground>, Without<Trap>);

pub(super) fn hang_gates(
    mut commands: Commands,
    art: Res<Art>,
    ground: Query<(&Position, &Solid), GroundOnly>,
    mut gates: Query<(Entity, &Trap, &mut Sprite), Added<Trap>>,
) {
    let Some(chain) = art.get(CHAIN) else {
        return;
    };
    for (gate, trap, mut sprite) in &mut gates {
        if !matches!(trap.kind, TrapKind::IronGate { .. }) {
            continue;
        }
        let ceiling = slot(trap, ground.iter().map(|(at, solid)| (at.0, solid.half)));
        if let Some((end, layer)) = ceiling {
            let (height, middle) = bars(trap.home.y, trap.size.y, end);
            let mut drawn = sprite.clone();
            drawn.custom_size = Some(Vec2::new(trap.size.x, height));
            // The gate keeps an empty sprite of its own, as the ground does (`terrain.rs`).
            sprite.custom_size = Some(Vec2::ZERO);
            commands.entity(gate).with_child((
                Bars(end),
                drawn,
                Transform::from_xyz(0.0, middle, layer),
            ));
        } else {
            commands.entity(gate).with_child((
                Sprite {
                    image: chain.clone(),
                    custom_size: Some(Vec2::new(trap.size.x, CHAIN_HEIGHT)),
                    image_mode: SpriteImageMode::Tiled {
                        tile_x: true,
                        tile_y: false,
                        stretch_value: 1.0,
                    },
                    ..default()
                },
                Transform::from_xyz(0.0, (trap.size.y + CHAIN_HEIGHT) / 2.0, BEHIND),
            ));
        }
    }
}

/// Lets the bars slide out of their slot as the gate falls.
pub(super) fn slide_bars(
    gates: Query<(&Trap, &Position)>,
    mut drawn: Query<(&Bars, &ChildOf, &mut Sprite, &mut Transform)>,
) {
    for (Bars(end), gate, mut sprite, mut at) in &mut drawn {
        let Ok((trap, pos)) = gates.get(gate.parent()) else {
            continue;
        };
        let (height, middle) = bars(pos.0.y, trap.size.y, *end);
        let size = Some(Vec2::new(trap.size.x, height));
        if sprite.custom_size != size {
            sprite.custom_size = size;
            at.translation.y = middle;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::traps::kinds::{ResetRule, Telegraph};

    fn gate() -> Trap {
        Trap {
            kind: ron::from_str("IronGate()").unwrap(),
            home: Vec2::new(100.0, 72.0),
            size: Vec2::new(16.0, 48.0),
            telegraph: Telegraph::Subtle,
            reset: ResetRule::default(),
            deaths_caused: 0,
            clear_sight: false,
        }
    }

    #[test]
    fn a_gate_under_a_ceiling_ends_in_it() {
        let run = |y: f32| (Vec2::new(90.0, y), Vec2::new(40.0, 8.0));
        let slot_in = |runs: &[(Vec2, Vec2)]| slot(&gate(), runs.iter().copied());
        // The gate is raised from 48 to 96.
        assert_eq!(slot_in(&[run(200.0)]), None);
        assert_eq!(slot_in(&[run(88.0), run(72.0)]), Some((72.0, BEHIND)));
        assert_eq!(slot_in(&[run(56.0), run(72.0)]), Some((64.0, 0.0)));
        let beside = (Vec2::new(300.0, 80.0), Vec2::new(40.0, 8.0));
        assert_eq!(slot_in(&[beside]), None);
    }

    #[test]
    fn bars_grow_out_of_the_slot() {
        // Raised: 24 px show, their middle below the gate's.
        assert_eq!(bars(72.0, 48.0, 72.0), (24.0, -12.0));
        assert_eq!(bars(60.0, 48.0, 72.0), (36.0, -6.0));
        assert_eq!(bars(24.0, 48.0, 72.0), (48.0, 0.0));
    }
}
