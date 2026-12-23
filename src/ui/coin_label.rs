//! The purse in the corner of the HUD, with how many of the stage's coins are taken (M18).

use bevy::prelude::*;

use super::font::COIN;
use super::hud::{HudRoot, set_text};
use super::text::PixelText;
use crate::level::{ActiveStage, LevelLibrary};
use crate::shop::Purse;

#[derive(Component, Debug)]
pub(super) struct CoinsLabel;

/// The purse, and how many of this stage's coins are taken. "HERE", not "STAGE": "STAGE
/// 12/12" read as the number of the stage.
pub fn coins_text(coins: u32, taken: usize, here: usize) -> String {
    if here == 0 {
        return format!("{COIN} {coins}");
    }
    format!("{COIN} {coins}  HERE {taken}/{here}")
}

pub(super) fn update_coins(
    purse: Option<Res<Purse>>,
    stage: Res<ActiveStage>,
    library: Option<Res<LevelLibrary>>,
    mut labels: Query<&mut PixelText, With<CoinsLabel>>,
    added: Query<(), Added<HudRoot>>,
) {
    let (Some(purse), Some(library)) = (purse, library) else {
        return;
    };
    if !(purse.is_changed() || stage.is_changed() || !added.is_empty()) {
        return;
    }
    let here: Vec<_> = library
        .0
        .iter()
        .find(|e| stage.counted && e.level.data.id == stage.id)
        .map(|e| e.level.coins().collect())
        .unwrap_or_default();
    let taken = purse.count_taken(stage.id, here.iter().copied());
    for mut label in &mut labels {
        set_text(&mut label, coins_text(purse.coins, taken, here.len()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stage_without_coins_shows_only_the_purse() {
        assert_eq!(coins_text(7, 0, 0), format!("{COIN} 7"));
        assert_eq!(coins_text(7, 3, 12), format!("{COIN} 7  HERE 3/12"));
    }
}
