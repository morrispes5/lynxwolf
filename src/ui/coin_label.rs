//! The purse in the corner of the HUD, with how many of the stage's coins are taken (M18),
//! and a note under it, on the first coin ever, that says what coins are for.

use bevy::prelude::*;
use bevy::sprite::Anchor;

use super::font::COIN;
use super::hud::{HudRoot, set_text};
use super::text::PixelText;
use crate::config::palette;
use crate::level::{ActiveStage, LevelLibrary};
use crate::shop::{CoinTaken, Purse};

#[derive(Component, Debug)]
pub(super) struct CoinsLabel;

/// The note about coins, removed when its timer ends.
#[derive(Component, Debug)]
pub(super) struct CoinNote(Timer);

/// What the note says.
const NOTE: &str = "SPEND COINS IN THE SHOP: HATS, TRAILS";
const NOTE_S: f32 = 4.5;

/// Whether the coin just taken is the first this save ever took. The purse may not have
/// banked it yet, so one taken coin still counts as none. No save field is needed.
fn first_coin(purse: &Purse) -> bool {
    purse.taken.values().map(|t| t.len()).sum::<usize>() <= 1
}

/// Shows the note under the coin count, once.
pub(super) fn coin_note(
    mut commands: Commands,
    time: Res<Time>,
    mut taken: MessageReader<CoinTaken>,
    purse: Option<Res<Purse>>,
    labels: Query<(&Transform, &ChildOf), With<CoinsLabel>>,
    mut notes: Query<(Entity, &mut CoinNote)>,
    mut said: Local<bool>,
) {
    for (entity, mut note) in &mut notes {
        if note.0.tick(time.delta()).is_finished() {
            commands.entity(entity).despawn();
        }
    }
    let counted = taken.read().filter(|c| c.counted).count() > 0;
    if !counted || *said || !purse.is_some_and(|p| first_coin(&p)) {
        return;
    }
    let Some((label, hud)) = labels.iter().next() else {
        return;
    };
    *said = true;
    commands.entity(hud.parent()).with_child((
        Name::new("Coin note"),
        CoinNote(Timer::from_seconds(NOTE_S, TimerMode::Once)),
        PixelText::new(NOTE, 1, palette::SHEEP_WHITE),
        Anchor::TOP_LEFT,
        Transform::from_translation(label.translation - Vec3::new(0.0, 10.0, 0.0)),
    ));
}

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
    fn only_the_first_coin_of_a_save_gets_the_note() {
        let mut purse = Purse::default();
        assert!(first_coin(&purse));
        purse.take(1, (10, 12));
        assert!(first_coin(&purse), "banked before the note looked");
        purse.take(1, (11, 12));
        assert!(!first_coin(&purse));
        assert!(NOTE.chars().all(crate::ui::font::has_glyph));
    }

    #[test]
    fn a_stage_without_coins_shows_only_the_purse() {
        assert_eq!(coins_text(7, 0, 0), format!("{COIN} 7"));
        assert_eq!(coins_text(7, 3, 12), format!("{COIN} 7  HERE 3/12"));
    }
}
