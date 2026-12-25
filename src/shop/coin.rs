//! Coins in a stage (`o` in the level grid). Touching one banks it at once, so a death right
//! after does not lose it. A coin taken on an earlier visit is drawn faded and pays nothing.

use bevy::prelude::*;

use super::purse::{CoinTile, Purse};
use crate::audio::{Cue, Sfx};
use crate::config::palette;
use crate::level::{ActiveStage, StageEntity};
use crate::physics::aabb::Aabb;
use crate::physics::{Body, Position};
use crate::player::Player;
use crate::run::StageRun;

/// The coin's box: a little larger than it is drawn, so a near miss still counts.
pub const COIN_HALF: Vec2 = Vec2::new(6.0, 7.0);
/// Coins sit with the objects, in front of the ground.
const COIN_Z: f32 = 0.6;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Coin {
    pub tile: CoinTile,
}

/// Sent when the wolf takes a coin.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct CoinTaken {
    pub stage: u32,
    pub tile: CoinTile,
    /// Where it was, for the art's sparkle.
    pub at: Vec2,
    /// False on dev levels: the coin goes away but pays nothing.
    pub counted: bool,
}

/// Spawns the coin of `tile` centered on `at`.
pub fn spawn_coin(commands: &mut Commands, at: Vec2, tile: CoinTile) {
    commands.spawn((
        Name::new("Coin"),
        StageEntity,
        Coin { tile },
        Position(at),
        Sprite::from_color(palette::AMBER, Vec2::splat(8.0)),
        Transform::from_translation(at.extend(COIN_Z)),
    ));
}

/// True when `coin` was taken before on a counted stage.
pub fn spent(coin: &Coin, stage: &ActiveStage, purse: &Purse) -> bool {
    stage.counted && purse.has_taken(stage.id, coin.tile)
}

pub(super) fn take_coins(
    mut commands: Commands,
    wolves: Query<(&Position, &Body), With<Player>>,
    coins: Query<(Entity, &Position, &Coin)>,
    (stage, purse): (Res<ActiveStage>, Res<Purse>),
    mut run: ResMut<StageRun>,
    mut taken: MessageWriter<CoinTaken>,
    mut sfx: MessageWriter<Sfx>,
) {
    let Some(wolf) = wolves.iter().next().map(|(p, b)| Aabb::new(p.0, b.half)) else {
        return;
    };
    for (entity, pos, coin) in &coins {
        if !wolf.overlaps(&Aabb::new(pos.0, COIN_HALF)) {
            continue;
        }
        run.touched_coin = true;
        if spent(coin, &stage, &purse) {
            continue;
        }
        commands.entity(entity).despawn();
        taken.write(CoinTaken {
            stage: stage.id,
            tile: coin.tile,
            at: pos.0,
            counted: stage.counted,
        });
        sfx.write(Sfx(Cue::Coin));
    }
}

/// Puts taken coins into the purse, and so into the save.
pub(super) fn bank_coins(mut taken: MessageReader<CoinTaken>, mut purse: ResMut<Purse>) {
    for coin in taken.read().filter(|c| c.counted) {
        purse.take(coin.stage, coin.tile);
    }
}
