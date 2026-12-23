//! Daily quests and the streak (M13, ROADMAP section 11): what a quest is, how it moves
//! forward, and how the streak counts days. Pure data and functions, so every rule is
//! unit tested without a Bevy app. The plugin in `mod.rs` feeds it the game's messages.

use bevy::prelude::Resource;
use serde::{Deserialize, Serialize};

use crate::run::format_time;
use crate::sheep::CatchMethod;

/// How many quests a day gives.
pub const QUESTS_PER_DAY: usize = 3;

/// The most days a clock can step back just by changing time zone (UTC-12 to UTC+14 is
/// more than one day of the calendar). Within this the book stays on its day.
const ZONE_STEP_BACK_DAYS: i64 = 2;

/// True when `today` is `day` itself, or so little before it that the player flew west
/// (or the app started to use the phone's time zone).
fn still_on(day: i64, today: i64) -> bool {
    (0..=ZONE_STEP_BACK_DAYS).contains(&day.saturating_sub(today))
}

/// What a quest asks for. Every kind is read from messages the game already sends
/// (`StageCleared`, `PlayerDied`, `SecretFound`), so quests add no gameplay code.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuestKind {
    /// Clear any `count` stages (the same stage twice counts twice).
    ClearAny { count: u32 },
    /// Clear one named stage.
    ClearStage { stage: u32 },
    /// Clear any stage with no deaths in that attempt.
    Flawless,
    /// Clear `stage` in under `ms` of game time.
    Speed { stage: u32, ms: u32 },
    /// Catch a sheep this way, on any stage.
    Catch { method: CatchMethod },
    /// Find a scrapbook page not found before.
    Secret,
    /// Die `count` times on real stages. It is a troll game: the traps are the point.
    Trolled { count: u32 },
}

/// Quest families: a day never gives two quests of the same family.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Family {
    Clear,
    Flawless,
    Speed,
    Catch,
    Secret,
    Trolled,
}

impl QuestKind {
    pub fn family(&self) -> Family {
        match self {
            QuestKind::ClearAny { .. } | QuestKind::ClearStage { .. } => Family::Clear,
            QuestKind::Flawless => Family::Flawless,
            QuestKind::Speed { .. } => Family::Speed,
            QuestKind::Catch { .. } => Family::Catch,
            QuestKind::Secret => Family::Secret,
            QuestKind::Trolled { .. } => Family::Trolled,
        }
    }

    /// How many steps finish the quest.
    pub fn goal(&self) -> u32 {
        match self {
            QuestKind::ClearAny { count } | QuestKind::Trolled { count } => (*count).max(1),
            _ => 1,
        }
    }

    /// The quest as one line of the bitmap font (capitals, digits, `. , ! : ' - /`).
    pub fn text(&self) -> String {
        match self {
            QuestKind::ClearAny { count } => format!("CLEAR {count} STAGES"),
            QuestKind::ClearStage { stage } => format!("CLEAR STAGE {stage}"),
            QuestKind::Flawless => "CLEAR A STAGE WITH NO DEATHS".to_owned(),
            QuestKind::Speed { stage, ms } => {
                format!("CLEAR STAGE {stage} UNDER {}", short_time(*ms))
            }
            QuestKind::Catch { method } => catch_text(*method).to_owned(),
            QuestKind::Secret => "FIND A NEW SECRET PAGE".to_owned(),
            QuestKind::Trolled { count } => format!("GET TROLLED {count} TIMES"),
        }
    }
}

/// `M:SS`, the board's time without the hundredths.
fn short_time(ms: u32) -> String {
    let full = format_time(ms);
    full.split('.').next().unwrap_or(&full).to_owned()
}

fn catch_text(method: CatchMethod) -> &'static str {
    match method {
        CatchMethod::Cornered => "CORNER A RUNNING SHEEP",
        CatchMethod::Stomped => "STOMP A WOLF IN DISGUISE",
        CatchMethod::Caged => "DROP A CAGE ON A SHEEP",
        CatchMethod::Lured => "LURE A SHEEP WITH A BELL",
        CatchMethod::Crushed => "DROP A CRATE ON A SHEEP",
    }
}

/// One of today's quests and how far it got.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Quest {
    pub kind: QuestKind,
    pub progress: u32,
}

impl Quest {
    pub fn new(kind: QuestKind) -> Self {
        Self { kind, progress: 0 }
    }

    pub fn done(&self) -> bool {
        self.progress >= self.kind.goal()
    }

    /// Adds `steps`; true when this made the quest done.
    fn advance(&mut self, steps: u32) -> bool {
        if self.done() || steps == 0 {
            return false;
        }
        self.progress = self.progress.saturating_add(steps).min(self.kind.goal());
        self.done()
    }
}

/// A clear, as the quests need it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClearInfo {
    pub stage: u32,
    pub how: CatchMethod,
    /// Deaths in the attempt that ended with this clear.
    pub deaths: u32,
    /// Game time of that attempt.
    pub ms: u32,
}

/// Something that happened in play.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuestEvent {
    Cleared(ClearInfo),
    Died,
    SecretFound,
}

/// Today's quests and the streak. Saved (save version 9).
#[derive(Resource, Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct QuestBook {
    /// Day number the quests were rolled for (days since 1970, local time on the web).
    pub day: Option<i64>,
    pub quests: Vec<Quest>,
    /// Days in a row with at least one quest done, ending on `last_streak_day`.
    pub streak: u32,
    pub best_streak: u32,
    pub last_streak_day: Option<i64>,
    /// Days with every quest done.
    pub perfect_days: u32,
    /// Quests done over all days.
    pub done_total: u32,
}

impl QuestBook {
    /// Replaces the quests with a new day's. Progress on the old ones is dropped.
    pub fn start_day(&mut self, day: i64, quests: Vec<Quest>) {
        self.day = Some(day);
        self.quests = quests;
    }

    /// True when no quest has moved and there is no streak or history: such a book is
    /// rolled again from the day, so the save leaves it out.
    pub fn is_blank(&self) -> bool {
        self.quests.iter().all(|q| q.progress == 0)
            && self.streak == 0
            && self.best_streak == 0
            && self.last_streak_day.is_none()
            && self.perfect_days == 0
            && self.done_total == 0
    }

    /// True when the quests are not for `day` and must be rolled again. A clock that steps
    /// back a little keeps them: rolled again, they would drop their progress and then be
    /// there to do a second time. A clock set back further (a wrong date put right) rolls.
    pub fn stale(&self, day: i64) -> bool {
        !self.day.is_some_and(|book| still_on(book, day))
    }

    /// The streak as it stands on `today`: a day missed in between breaks it.
    pub fn streak_on(&self, today: i64) -> u32 {
        match self.last_streak_day {
            Some(last) if last + 1 == today || still_on(last, today) => self.streak,
            _ => 0,
        }
    }

    pub fn all_done(&self) -> bool {
        !self.quests.is_empty() && self.quests.iter().all(Quest::done)
    }

    /// Applies `event` on `today`. Returns the quests that it finished, for the toast.
    pub fn apply(&mut self, event: QuestEvent, today: i64) -> Vec<QuestKind> {
        if self.stale(today) {
            // Quests from another day: the plugin rolls new ones first, so this only
            // happens in a test or across midnight; nothing counts until then.
            return Vec::new();
        }
        let was_all_done = self.all_done();
        let mut finished = Vec::new();
        for quest in &mut self.quests {
            if quest.advance(steps(quest.kind, event)) {
                finished.push(quest.kind);
            }
        }
        if !finished.is_empty() {
            self.done_total = self.done_total.saturating_add(finished.len() as u32);
            // The day of the quests, which is ahead of `today` after a step back.
            self.count_day(self.day.unwrap_or(today));
            if !was_all_done && self.all_done() {
                self.perfect_days = self.perfect_days.saturating_add(1);
            }
        }
        finished
    }

    /// The first quest done on a day extends the streak (or starts a new one).
    fn count_day(&mut self, today: i64) {
        self.streak = match self.last_streak_day {
            Some(last) if last == today => return,
            Some(last) if last + 1 == today => self.streak.saturating_add(1),
            _ => 1,
        };
        self.last_streak_day = Some(today);
        self.best_streak = self.best_streak.max(self.streak);
    }
}

/// How many steps `event` gives a quest of `kind`.
fn steps(kind: QuestKind, event: QuestEvent) -> u32 {
    match (kind, event) {
        (QuestKind::ClearAny { .. }, QuestEvent::Cleared(_)) => 1,
        (QuestKind::ClearStage { stage }, QuestEvent::Cleared(c)) => u32::from(c.stage == stage),
        (QuestKind::Flawless, QuestEvent::Cleared(c)) => u32::from(c.deaths == 0),
        (QuestKind::Speed { stage, ms }, QuestEvent::Cleared(c)) => {
            u32::from(c.stage == stage && c.ms < ms)
        }
        (QuestKind::Catch { method }, QuestEvent::Cleared(c)) => u32::from(c.how == method),
        (QuestKind::Secret, QuestEvent::SecretFound) => 1,
        (QuestKind::Trolled { .. }, QuestEvent::Died) => 1,
        _ => 0,
    }
}
