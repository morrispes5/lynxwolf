//! What a quest asks for: the kinds, their families and the line each shows.

use serde::{Deserialize, Serialize};

use crate::run::format_time;
use crate::settings::WolfSkin;
use crate::sheep::CatchMethod;

/// What a quest asks for. Every kind is read from messages the game already sends
/// (`StageCleared`, `PlayerDied`, `SecretFound`, `CoinTaken`), so quests add no gameplay code.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuestKind {
    /// Clear any `count` stages (the same stage twice counts twice).
    ClearAny { count: u32 },
    /// Clear one named stage.
    ClearStage { stage: u32 },
    /// Clear any stage of one act (acts count from 1).
    ClearAct { act: u32 },
    /// Clear any stage with no deaths in that attempt.
    Flawless,
    /// Clear `count` stages with no deaths, with no death in between.
    Chain { count: u32 },
    /// Clear `stage` in under `ms` of game time.
    Speed { stage: u32, ms: u32 },
    /// Clear `stage` in less than `ms`, the player's own best time when the quest was rolled.
    BeatBest { stage: u32, ms: u32 },
    /// Catch a sheep this way, on any stage.
    Catch { method: CatchMethod },
    /// Find a scrapbook page not found before.
    Secret,
    /// Die `count` times on real stages. It is a troll game: the traps are the point.
    Trolled { count: u32 },
    /// Take `count` coins never taken before.
    Coins { count: u32 },
    /// Clear any stage wearing this coat.
    Coat { coat: WolfSkin },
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
    Coins,
    Coat,
}

impl QuestKind {
    pub fn family(&self) -> Family {
        match self {
            QuestKind::ClearAny { .. }
            | QuestKind::ClearStage { .. }
            | QuestKind::ClearAct { .. } => Family::Clear,
            QuestKind::Flawless | QuestKind::Chain { .. } => Family::Flawless,
            QuestKind::Speed { .. } | QuestKind::BeatBest { .. } => Family::Speed,
            QuestKind::Catch { .. } => Family::Catch,
            QuestKind::Secret => Family::Secret,
            QuestKind::Trolled { .. } => Family::Trolled,
            QuestKind::Coins { .. } => Family::Coins,
            QuestKind::Coat { .. } => Family::Coat,
        }
    }

    /// How many steps finish the quest.
    pub fn goal(&self) -> u32 {
        match self {
            QuestKind::ClearAny { count }
            | QuestKind::Trolled { count }
            | QuestKind::Chain { count }
            | QuestKind::Coins { count } => (*count).max(1),
            _ => 1,
        }
    }

    /// The quest as one line of the bitmap font (capitals, digits, `. , ! : ' - /`).
    pub fn text(&self) -> String {
        match self {
            QuestKind::ClearAny { count } => format!("CLEAR {count} STAGES"),
            QuestKind::ClearStage { stage } => format!("CLEAR STAGE {stage}"),
            QuestKind::ClearAct { act } => format!("CLEAR A STAGE OF ACT {}", roman(*act)),
            QuestKind::Flawless => "CLEAR A STAGE WITH NO DEATHS".to_owned(),
            QuestKind::Chain { count } => format!("{count} DEATHLESS CLEARS IN A ROW"),
            QuestKind::Speed { stage, ms } => {
                format!("CLEAR STAGE {stage} UNDER {}", short_time(*ms))
            }
            QuestKind::BeatBest { stage, ms } => {
                format!("BEAT YOUR {} ON STAGE {stage}", format_time(*ms))
            }
            QuestKind::Catch { method } => catch_text(*method).to_owned(),
            QuestKind::Secret => "FIND A NEW SECRET PAGE".to_owned(),
            QuestKind::Trolled { count } => format!("GET TROLLED {count} TIMES"),
            QuestKind::Coins { count } => format!("COLLECT {count} NEW COINS"),
            QuestKind::Coat { coat } => format!("CLEAR A STAGE IN {} COAT", coat.label()),
        }
    }
}

/// An act's number as the stage select writes it.
fn roman(act: u32) -> String {
    match act {
        1 => "I".to_owned(),
        2 => "II".to_owned(),
        3 => "III".to_owned(),
        4 => "IV".to_owned(),
        n => n.to_string(),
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
