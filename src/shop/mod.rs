//! `ShopPlugin` (M18): coins found in the stages, the purse they go into, and what they buy.
//!
//! Coins are in-game only; there is no way to pay with money. Everything sold changes looks
//! or sound and nothing else ([`goods`]), so the leaderboard stays fair and coats (M17) are
//! still won by play. The SHOP screen's logic is in `crate::flow::shop`, its drawing in
//! `crate::ui::shop_view`, what the wolf wears in `crate::art::gear`.

use bevy::prelude::*;

use crate::audio::Sfx;
use crate::physics::PhysicsSet;
use crate::quests::{QuestDone, StreakPaid};
use crate::save::Progress;

pub mod coin;
pub mod goods;
pub mod purse;

pub use coin::{COIN_HALF, Coin, CoinTaken, spawn_coin};
pub use goods::{Gear, Good, Trail};
pub use purse::{PAY_CLEAR, PAY_PAGE, PAY_QUEST, Purse};

/// Registers the purse, the coins in the stages and what pays into the purse.
pub struct ShopPlugin;

impl Plugin for ShopPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Purse>()
            .add_message::<CoinTaken>()
            .add_message::<QuestDone>()
            .add_message::<StreakPaid>()
            .add_message::<Sfx>()
            .add_systems(FixedUpdate, coin::take_coins.in_set(PhysicsSet::Interact))
            .add_systems(Update, (coin::bank_coins, pay_progress, pay_quests));
    }
}

/// Pays for each stage cleared and page found once. It compares what is paid with what is
/// done, so an old save is paid for its clears the first time it loads.
fn pay_progress(progress: Option<Res<Progress>>, mut purse: ResMut<Purse>) {
    let Some(progress) = progress.filter(|p| p.is_changed()) else {
        return;
    };
    // Borrowing the purse mutably marks it changed, and a changed purse is saved.
    if purse.owes(&progress) {
        purse.settle(&progress);
    }
}

fn pay_quests(
    mut done: MessageReader<QuestDone>,
    mut streaks: MessageReader<StreakPaid>,
    mut purse: ResMut<Purse>,
) {
    let quests = done.read().count() as u32;
    let coins = quests * PAY_QUEST + streaks.read().map(|s| s.coins).sum::<u32>();
    if coins > 0 {
        purse.earn(coins);
    }
}
