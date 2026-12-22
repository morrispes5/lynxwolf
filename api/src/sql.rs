//! SQL the Worker runs on D1. Kept apart from the glue so native tests can run the same
//! statements on SQLite (`api/tests/sql.rs`).

/// The schema, for tests. Production applies it with `wrangler d1 migrations apply`.
pub const MIGRATION_0001: &str = include_str!("../migrations/0001_scores.sql");
/// The ban list.
pub const MIGRATION_0002: &str = include_str!("../migrations/0002_moderation.sql");
/// The write quota table.
pub const MIGRATION_0003: &str = include_str!("../migrations/0003_write_quota.sql");

/// 1 when the nickname `?1` is banned, else 0. Read first only to answer `403`; the write
/// itself checks the ban again in [`UPSERT_SCORE`], so a ban that lands in between holds.
pub const IS_BANNED: &str = "\
SELECT EXISTS (SELECT 1 FROM banned WHERE nickname = ?1) AS banned";

/// Takes one write from the quota of minute `?1` (unix minutes), allowing at most `?2` per
/// minute. Returns the row (`used`) when a write was granted and no row when the minute is
/// full. One statement, so concurrent posts cannot both take the last slot.
pub const RESERVE_WRITE: &str = "\
INSERT INTO write_quota (minute, used) VALUES (?1, 1)
ON CONFLICT (minute) DO UPDATE SET used = used + 1 WHERE used < ?2
RETURNING used";

/// Deletes quota rows of minutes before `?1`.
pub const FORGET_OLD_QUOTA: &str = "DELETE FROM write_quota WHERE minute < ?1";

/// Stores a run, keeping only the best run per nickname and stage. A banned nickname writes
/// nothing (checked in the same statement as the write).
///
/// Binds: `?1` stage, `?2` nickname, `?3` deaths, `?4` time_ms, `?5` created_at (unix ms).
/// A worse or equal run leaves the row as it is, so its `created_at` keeps the first claim
/// on a tie. The `WHERE` of the update mirrors [`crate::rules::ranks_above`]. (SQLite needs
/// the `WHERE` on the `SELECT` to read `ON CONFLICT` as the upsert clause.)
pub const UPSERT_SCORE: &str = "\
INSERT INTO scores (stage, nickname, deaths, time_ms, created_at)
SELECT ?1, ?2, ?3, ?4, ?5
WHERE NOT EXISTS (SELECT 1 FROM banned WHERE nickname = ?2)
ON CONFLICT (stage, nickname) DO UPDATE SET
    deaths = excluded.deaths,
    time_ms = excluded.time_ms,
    created_at = excluded.created_at
WHERE excluded.deaths < scores.deaths
   OR (excluded.deaths = scores.deaths AND excluded.time_ms < scores.time_ms)";

/// The best [`crate::rules::TOP_N`] runs of a stage, banned nicknames left out (a ban also
/// deletes their rows; this covers a row written while the ban was being made).
/// Binds: `?1` stage, `?2` limit.
pub const TOP_SCORES: &str = "\
SELECT nickname, deaths, time_ms FROM scores
WHERE stage = ?1 AND nickname NOT IN (SELECT nickname FROM banned)
ORDER BY deaths ASC, time_ms ASC, created_at ASC
LIMIT ?2";

/// Deletes the rows of stage `?1` below the best `?2` (see [`crate::rules::KEEP_PER_STAGE`]).
/// Same order as [`TOP_SCORES`], so the rows shown are never the ones deleted.
pub const PRUNE_STAGE: &str = "\
DELETE FROM scores
WHERE stage = ?1 AND id NOT IN (
    SELECT id FROM scores
    WHERE stage = ?1
    ORDER BY deaths ASC, time_ms ASC, created_at ASC
    LIMIT ?2
)";
