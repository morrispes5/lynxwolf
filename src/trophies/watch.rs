//! Says when a trophy is won in play. What the save already holds when the game starts is
//! taken as known, so only new ones are announced.

use std::collections::BTreeSet;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::Book;
use crate::death::DeathCounter;
use crate::level::LevelLibrary;
use crate::quests::QuestBook;
use crate::run::Records;
use crate::save::Progress;
use crate::shop::Purse;

/// A trophy was just won: its index in [`super::TROPHIES`].
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrophyWon(pub usize);

/// The saved resources a [`Book`] is made of.
#[derive(SystemParam)]
pub struct Saved<'w> {
    levels: Res<'w, LevelLibrary>,
    progress: Res<'w, Progress>,
    deaths: Res<'w, DeathCounter>,
    records: Res<'w, Records>,
    quests: Res<'w, QuestBook>,
    purse: Res<'w, Purse>,
}

impl Saved<'_> {
    pub fn book(&self) -> Book<'_> {
        Book {
            levels: &self.levels,
            progress: &self.progress,
            deaths: &self.deaths,
            records: &self.records,
            quests: &self.quests,
            purse: &self.purse,
        }
    }

    fn changed(&self) -> bool {
        self.progress.is_changed()
            || self.deaths.is_changed()
            || self.records.is_changed()
            || self.quests.is_changed()
            || self.purse.is_changed()
    }
}

#[derive(Default, Resource)]
pub(crate) struct Known(Option<BTreeSet<usize>>);

pub fn plugin(app: &mut App) {
    // Init only what is missing: the save's own values are never replaced.
    app.init_resource::<Known>()
        .init_resource::<DeathCounter>()
        .init_resource::<Records>()
        .init_resource::<QuestBook>()
        .init_resource::<Purse>()
        .add_message::<TrophyWon>()
        .add_systems(Update, watch);
}

/// `known` only grows, so a trophy is announced once.
fn watch(saved: Saved, mut known: ResMut<Known>, mut won: MessageWriter<TrophyWon>) {
    if known.0.is_some() && !saved.changed() {
        return;
    }
    let now = saved.book().scores();
    let now = now.iter().enumerate().filter(|(_, s)| s.won());
    match known.0.as_mut() {
        None => known.0 = Some(now.map(|(i, _)| i).collect()),
        Some(known) => {
            for (i, _) in now {
                if known.insert(i) {
                    won.write(TrophyWon(i));
                }
            }
        }
    }
}
