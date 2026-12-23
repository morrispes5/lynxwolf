//! `QuestPlugin` (M13): three daily quests and a streak, kept in the save. No account and
//! no server: the day comes from the player's own clock and the quests are rolled from it,
//! so every player gets a fresh set each day without a backend (ROADMAP section 11).
//!
//! Quests only listen to messages the game already sends; they never change gameplay.

pub mod clock;
pub mod data;
pub mod kind;
pub mod quips;
pub mod reward;
pub mod roll;

use bevy::prelude::*;
use bevy::window::WindowFocused;

use crate::audio::{Cue, Sfx};
use crate::cutscene::SecretFound;
use crate::death::PlayerDied;
use crate::flow::is_unlocked;
use crate::level::LevelLibrary;
use crate::run::{Records, StageRun};
use crate::save::Progress;
use crate::settings::{Settings, WolfSkin};
use crate::sheep::{CatchMethod, StageCleared};
use crate::shop::{CoinTaken, Purse};
pub use data::{ClearInfo, Quest, QuestBook, QuestEvent, act_of};
pub use kind::{Family, QuestKind};
pub use roll::{QuestContext, roll};

/// Today's day number. Read from the clock now and then, unless `frozen` (tests).
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Today {
    pub day: i64,
    pub frozen: bool,
}

impl Today {
    /// A fixed day that the clock does not move (tests).
    pub fn fixed(day: i64) -> Self {
        Self { day, frozen: true }
    }
}

/// A quest just finished: the toast shows it.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuestDone(pub QuestKind);

/// The streak reached a length that pays: the purse takes the coins, the toast says so.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct StreakPaid {
    pub days: u32,
    pub coins: u32,
}

/// How often the clock is read again, so a game left open past midnight gets new quests.
/// It is read at once when the game gets the focus back: the timer does not run on while a
/// phone sleeps.
const CLOCK_EVERY_S: f32 = 30.0;

pub struct QuestPlugin;

impl Plugin for QuestPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<QuestBook>()
            .insert_resource(Today {
                day: clock::today(),
                frozen: false,
            })
            .add_message::<QuestDone>()
            .add_message::<StreakPaid>()
            .add_message::<CoinTaken>()
            .add_message::<Sfx>()
            .add_message::<StageCleared>()
            .add_message::<PlayerDied>()
            .add_message::<SecretFound>()
            .add_message::<WindowFocused>()
            // PreUpdate: the menus drawn in Update already see today's quests on the first frame.
            .add_systems(PreUpdate, (read_clock, roll_if_stale).chain())
            // After the run tracker stopped the attempt, so its deaths and time are final.
            .add_systems(FixedPostUpdate, track);
    }
}

fn read_clock(
    time: Res<Time<Real>>,
    mut focus: MessageReader<WindowFocused>,
    mut today: ResMut<Today>,
    mut wait: Local<f32>,
) {
    let returned = focus.read().any(|f| f.focused);
    if today.frozen {
        return;
    }
    *wait -= time.delta_secs();
    if *wait > 0.0 && !returned {
        return;
    }
    *wait = CLOCK_EVERY_S;
    let day = clock::today();
    if today.day != day {
        today.day = day;
    }
}

/// What the player can do now, for the roll.
pub fn context(
    library: &LevelLibrary,
    progress: &Progress,
    records: &Records,
    purse: &Purse,
) -> QuestContext {
    let mut ctx = QuestContext {
        coats: progress
            .coats
            .iter()
            .copied()
            .filter(|c| *c != WolfSkin::Grey)
            .collect(),
        ..QuestContext::default()
    };
    for stage in library.stages() {
        if !is_unlocked(&stage, progress) {
            continue;
        }
        ctx.open_stages.push(stage.id);
        let Some(entry) = library.0.get(stage.index) else {
            continue;
        };
        let data = &entry.level.data;
        ctx.cleared += u32::from(progress.cleared.contains(&stage.id));
        let coins = entry.level.coins().count();
        let taken = purse.count_taken(stage.id, entry.level.coins());
        ctx.coins_left += u32::try_from(coins.saturating_sub(taken)).unwrap_or(0);
        if data.secret.is_some() && !progress.secrets.contains(&stage.id) {
            ctx.unfound_secrets.push(stage.id);
        }
        // Cornering is how most stages end anyway; it makes a dull quest.
        ctx.catches.extend(
            data.catch_methods()
                .into_iter()
                .filter(|m| *m != CatchMethod::Cornered),
        );
        if let Some(best) = records.best_runs.get(&stage.id) {
            ctx.best_ms.insert(stage.id, best.time_ms);
            // A death costs time, so a best run with one surely has time left to win.
            if best.deaths > 0 {
                ctx.beatable_ms.insert(stage.id, best.time_ms);
            }
        }
    }
    ctx
}

fn roll_if_stale(
    today: Res<Today>,
    library: Res<LevelLibrary>,
    progress: Res<Progress>,
    (records, purse): (Option<Res<Records>>, Option<Res<Purse>>),
    mut book: ResMut<QuestBook>,
) {
    if !book.stale(today.day) {
        return;
    }
    let no_records = Records::default();
    let records = records.as_deref().unwrap_or(&no_records);
    let no_purse = Purse::default();
    let purse = purse.as_deref().unwrap_or(&no_purse);
    let quests = roll(today.day, &context(&library, &progress, records, purse));
    // A roll alone is not worth a save write: the same day and progress roll the same
    // quests again. The book is written with the next real change (a death, a clear).
    book.bypass_change_detection().start_day(today.day, quests);
}

/// Feeds clears, deaths, new pages and new coins on real stages to the quests.
fn track(
    mut cleared: MessageReader<StageCleared>,
    mut died: MessageReader<PlayerDied>,
    (mut secrets, mut coins): (MessageReader<SecretFound>, MessageReader<CoinTaken>),
    (run, settings): (Res<StageRun>, Option<Res<Settings>>),
    today: Res<Today>,
    mut book: ResMut<QuestBook>,
    (mut done, mut paid, mut sfx): (
        MessageWriter<QuestDone>,
        MessageWriter<StreakPaid>,
        MessageWriter<Sfx>,
    ),
) {
    let mut events = Vec::new();
    for clear in cleared.read().filter(|c| c.counted) {
        events.push(QuestEvent::Cleared(ClearInfo {
            stage: clear.stage,
            how: clear.how,
            deaths: run.deaths,
            ms: run.time_ms(),
            coat: settings.as_ref().map_or(WolfSkin::Grey, |s| s.skin),
        }));
    }
    let deaths = died.read().count();
    if run.counted {
        events.extend(std::iter::repeat_n(QuestEvent::Died, deaths));
    }
    events.extend(
        secrets
            .read()
            .filter(|s| s.counted)
            .map(|_| QuestEvent::SecretFound),
    );
    events.extend(coins.read().filter(|c| c.counted).map(|_| QuestEvent::Coin));
    if events.is_empty() {
        return;
    }
    // Work on a copy and write back only on a real change, so the save is not marked
    // changed on every death (the change-detection rule in docs/HANDOFF.md).
    let mut next = book.clone();
    let mut finished = Vec::new();
    for event in events {
        finished.extend(next.apply(event, today.day));
    }
    if next != *book {
        if let Some((days, coins)) = next.reward_since(&book) {
            paid.write(StreakPaid { days, coins });
        }
        *book = next;
    }
    for kind in finished {
        done.write(QuestDone(kind));
        sfx.write(Sfx(Cue::MenuPick));
    }
}

#[cfg(test)]
mod kind_tests;
#[cfg(test)]
mod tests;
