//! Trap art: swaps each trap's placeholder rectangle for a drawn image.
//!
//! The trap plugin keeps driving size, visibility and tint, so the images work with it
//! instead of replacing it: sized traps repeat their tile along `custom_size`, and the
//! parts the trap plugin tints (fangs, ghost blocks, sheep look-alikes) are drawn light.

use bevy::prelude::*;
use bevy::sprite::SpriteImageMode;

use super::Art;
use crate::traps::Trap;
use crate::traps::kinds::TrapKind;

/// What a raised gate hangs from. Like a crate's rope it is short: the rest is in the dark.
const CHAIN: &str = "traps/chain";
const CHAIN_HEIGHT: f32 = 12.0;
/// Below the gate's own layer, so that the chain is behind the ground where a gate hangs
/// under a ceiling.
const CHAIN_Z: f32 = -2.4;

/// Every trap image this module draws, for the startup check and the tests.
pub const KEYS: [&str; 10] = [
    "traps/spike",
    "traps/fangs",
    "traps/crate",
    "traps/gate",
    CHAIN,
    "traps/ghost",
    "traps/log",
    "traps/bale",
    "traps/swinglog",
    "traps/mud",
];

pub fn plugin(app: &mut App) {
    app.add_systems(Update, (dress_traps, hang_gates));
}

/// How a trap is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    /// Repeat the image across the trap's width (and height, if `tall`).
    Tiled {
        key: &'static str,
        tall: bool,
        /// The trap plugin sets this sprite's color; leave it alone.
        tinted: bool,
    },
    /// A sheep look-alike: the sheep's standing frame at its own size. It never blinks,
    /// which is the decoy's tell (`docs/GAME_DESIGN.md`, sheep tricks).
    SheepDouble,
    /// Drawn elsewhere (fake ground in `terrain.rs`) or kept as shapes.
    Placeholder,
}

/// The look of each trap kind.
pub fn look(kind: &TrapKind) -> Look {
    let tiled = |key, tall, tinted| Look::Tiled { key, tall, tinted };
    match kind {
        TrapKind::HiddenSpike { .. } => tiled("traps/spike", false, false),
        TrapKind::CeilingFangs { .. } => tiled("traps/fangs", false, true),
        TrapKind::FallingCrate { .. } => tiled("traps/crate", true, false),
        TrapKind::IronGate { .. } => tiled("traps/gate", true, false),
        TrapKind::GhostBlocks { .. } => tiled("traps/ghost", false, true),
        TrapKind::TrollPlatform { .. } => tiled("traps/log", false, false),
        TrapKind::BounceBale { .. } => tiled("traps/bale", true, false),
        TrapKind::Pendulum { .. } => tiled("traps/swinglog", false, false),
        TrapKind::MudTide { .. } => tiled("traps/mud", true, false),
        TrapKind::DecoySheep { .. } | TrapKind::WolfInSheepSkin { .. } => Look::SheepDouble,
        _ => Look::Placeholder,
    }
}

fn dress_traps(art: Res<Art>, mut traps: Query<(&Trap, &mut Sprite), Added<Trap>>) {
    for (trap, mut sprite) in &mut traps {
        match look(&trap.kind) {
            Look::Tiled { key, tall, tinted } => {
                let Some(image) = art.get(key) else {
                    continue;
                };
                sprite.image = image;
                if !tinted {
                    sprite.color = Color::WHITE;
                }
                sprite.image_mode = SpriteImageMode::Tiled {
                    tile_x: true,
                    tile_y: tall,
                    stretch_value: 1.0,
                };
            }
            Look::SheepDouble => {
                if let Some(image) = art.get("sheep/idle_0") {
                    sprite.image = image;
                    sprite.custom_size = None;
                }
            }
            Look::Placeholder => {}
        }
    }
}

/// Without its chains a gate in the open sky hangs from nothing.
fn hang_gates(mut commands: Commands, art: Res<Art>, traps: Query<(Entity, &Trap), Added<Trap>>) {
    let Some(image) = art.get(CHAIN) else {
        return;
    };
    for (gate, trap) in &traps {
        if !matches!(trap.kind, TrapKind::IronGate { .. }) {
            continue;
        }
        commands.entity(gate).with_child((
            Sprite {
                image: image.clone(),
                custom_size: Some(Vec2::new(trap.size.x, CHAIN_HEIGHT)),
                image_mode: SpriteImageMode::Tiled {
                    tile_x: true,
                    tile_y: false,
                    stretch_value: 1.0,
                },
                ..default()
            },
            Transform::from_xyz(0.0, (trap.size.y + CHAIN_HEIGHT) / 2.0, CHAIN_Z),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_drawn_key_is_listed() {
        let kinds = [
            "HiddenSpike()",
            "CeilingFangs()",
            "FallingCrate()",
            "IronGate()",
            "GhostBlocks()",
            "TrollPlatform()",
            "BounceBale()",
            "Pendulum()",
            "MudTide()",
        ];
        for id in kinds {
            let kind: TrapKind = ron::from_str(id).unwrap();
            match look(&kind) {
                Look::Tiled { key, .. } => assert!(KEYS.contains(&key), "{id}: {key}"),
                other => panic!("{id} should be tiled, got {other:?}"),
            }
        }
    }
}
