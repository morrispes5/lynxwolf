//! What a valid score is, how scores rank, and which pages may call the API.
//!
//! Plain functions with no Workers or Bevy types, so the Worker, the game client and the
//! native tests all share one definition.
//!
//! These checks keep out typos, nonsense and the obvious bad nicknames. They are not
//! anti-cheat: the game runs in the player's browser, so anyone can post any score that
//! passes them. What limits the damage is in the Worker: one row per nickname and stage,
//! [`KEEP_PER_STAGE`] rows per stage, [`WRITES_PER_MINUTE`], and the ban list.

use serde::{Deserialize, Serialize};

/// Stages that have a board: one per `stage_XX.ron` (tests/level_parse.rs checks it).
pub const STAGE_COUNT: u32 = 30;
/// Nickname length, in characters, after trimming.
pub const NICKNAME_MIN: usize = 3;
pub const NICKNAME_MAX: usize = 10;
/// Upper bound on deaths in one clear. Far above any real run; it only stops overflow junk.
pub const MAX_DEATHS: u32 = 99_999;
/// No stage can be cleared in under a second, so a smaller time is a broken client.
pub const MIN_TIME_MS: u32 = 1_000;
/// One day. Pausing stops the game clock, so a real run is far below this.
pub const MAX_TIME_MS: u32 = 86_400_000;
/// Rows returned by `GET /scores`.
pub const TOP_N: u32 = 10;
/// Largest `POST /score` body the Worker reads. A valid body is under 100 bytes.
pub const MAX_BODY_BYTES: usize = 512;
/// Rows kept per stage. Only the top 10 is shown; the rest are a margin for removals.
/// Older and worse rows past this are deleted, so spam cannot grow the database.
pub const KEEP_PER_STAGE: u32 = 100;
/// Score posts admitted per minute across the whole board (counted in the `write_quota`
/// table). A backstop for the per-address rate limiter, in case that binding is missing or
/// bypassed. A post writes at most about 8 D1 rows (quota 1, a new score with its 2 indexes
/// 3, pruning one row with its indexes 3, an old quota row 1), so 8 posts a minute stay under
/// the free cap of 100,000 rows written a day (8 x 1,440 x 8 = 92,160). The per-row count is
/// an estimate; check `rows_written` in the D1 dashboard after launch.
pub const WRITES_PER_MINUTE: u32 = 8;

/// Body of `POST /score`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Submission {
    pub stage: u32,
    pub nickname: String,
    /// Deaths in the attempt that cleared the stage (not the lifetime count).
    pub deaths: u32,
    /// Game time of that attempt, pauses excluded.
    pub time_ms: u32,
}

/// One row of a stage board, best first.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ScoreRow {
    pub nickname: String,
    pub deaths: u32,
    pub time_ms: u32,
}

/// Body of `GET /scores?stage=n`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Board {
    pub stage: u32,
    pub scores: Vec<ScoreRow>,
}

/// Why a request was refused. The message is sent back to the client as-is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rejection {
    Stage,
    NicknameLength,
    NicknameChars,
    /// The word filter in [`crate::names`] refused it.
    NicknameBlocked,
    Deaths,
    Time,
}

impl Rejection {
    /// Short English reason, safe to show to the player.
    pub fn message(self) -> &'static str {
        match self {
            Rejection::Stage => "no such stage",
            Rejection::NicknameLength => "nickname must be 3 to 10 characters",
            Rejection::NicknameChars => "nickname may use A-Z, 0-9 and '-' only",
            Rejection::NicknameBlocked => "pick another nickname",
            Rejection::Deaths => "deaths out of range",
            Rejection::Time => "time out of range",
        }
    }
}

/// Trims and upper-cases a nickname, then checks it.
///
/// The game's bitmap font only has capitals, digits and a few marks, so the board stores
/// what the font can draw: `A-Z`, `0-9` and `-`, with at least one letter or digit.
/// Words caught by [`crate::names::is_blocked`] are refused.
pub fn normalize_nickname(raw: &str) -> Result<String, Rejection> {
    let nick = raw.trim().to_ascii_uppercase();
    let len = nick.chars().count();
    if !(NICKNAME_MIN..=NICKNAME_MAX).contains(&len) {
        return Err(Rejection::NicknameLength);
    }
    let allowed = |c: char| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-';
    if !nick.chars().all(allowed) || !nick.chars().any(|c| c.is_ascii_alphanumeric()) {
        return Err(Rejection::NicknameChars);
    }
    if crate::names::is_blocked(&nick) {
        return Err(Rejection::NicknameBlocked);
    }
    Ok(nick)
}

/// Checks a stage number.
pub fn check_stage(stage: u32) -> Result<u32, Rejection> {
    if (1..=STAGE_COUNT).contains(&stage) {
        Ok(stage)
    } else {
        Err(Rejection::Stage)
    }
}

/// Reads `stage` from a URL query value such as `"3"`.
pub fn parse_stage(value: Option<&str>) -> Result<u32, Rejection> {
    let stage = value
        .and_then(|v| v.trim().parse::<u32>().ok())
        .ok_or(Rejection::Stage)?;
    check_stage(stage)
}

/// Checks a submission and returns it with the nickname normalized.
pub fn validate(sub: Submission) -> Result<Submission, Rejection> {
    let stage = check_stage(sub.stage)?;
    let nickname = normalize_nickname(&sub.nickname)?;
    if sub.deaths > MAX_DEATHS {
        return Err(Rejection::Deaths);
    }
    if !(MIN_TIME_MS..=MAX_TIME_MS).contains(&sub.time_ms) {
        return Err(Rejection::Time);
    }
    Ok(Submission {
        stage,
        nickname,
        deaths: sub.deaths,
        time_ms: sub.time_ms,
    })
}

/// Why a `POST /score` body is refused before it is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BodyRefusal {
    /// No usable `Content-Length` (for example a chunked upload). Browsers always send one
    /// for a string body, so only odd clients hit this.
    LengthRequired,
    /// Declared larger than [`MAX_BODY_BYTES`].
    TooLarge,
}

/// Checks the `Content-Length` header before the body is read, so an oversized or
/// open-ended upload is refused without buffering it.
pub fn check_content_length(header: Option<&str>) -> Result<usize, BodyRefusal> {
    let len = header
        .and_then(|v| v.trim().parse::<usize>().ok())
        .ok_or(BodyRefusal::LengthRequired)?;
    if len > MAX_BODY_BYTES {
        Err(BodyRefusal::TooLarge)
    } else {
        Ok(len)
    }
}

/// True when run `a` ranks above run `b`: fewer deaths first, then the faster time.
///
/// The SQL in `sql.rs` orders the same way; a test checks that they agree.
pub fn ranks_above(a: (u32, u32), b: (u32, u32)) -> bool {
    a < b
}

/// Pages allowed to call the API from a browser: production, branch previews, and a local
/// `trunk serve`.
///
/// CORS only limits other websites. It does not stop scripts, so it is not a security
/// boundary; the rate limit and [`validate`] are.
pub fn allowed_origin(origin: &str) -> bool {
    const PROD: &str = "https://lynxwolf.pages.dev";
    const LOCAL: [&str; 2] = ["http://127.0.0.1:8080", "http://localhost:8080"];
    if origin == PROD || LOCAL.contains(&origin) {
        return true;
    }
    // Preview deploys: https://<branch-alias>.lynxwolf.pages.dev
    origin
        .strip_prefix("https://")
        .and_then(|host| host.strip_suffix(".lynxwolf.pages.dev"))
        .is_some_and(|label| {
            !label.is_empty()
                && label
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        })
}

#[cfg(test)]
#[path = "rules_tests.rs"]
mod tests;
