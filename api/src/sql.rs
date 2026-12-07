//! SQL the Worker runs on D1. Kept apart from the glue so native tests can run the same
//! statements on SQLite (`tests/sql.rs`).

/// The schema, for tests. Production applies it with `wrangler d1 migrations apply`.
pub const MIGRATION_0001: &str = include_str!("../migrations/0001_scores.sql");

/// Stores a run, keeping only the best run per nickname and stage.
///
/// Binds: `?1` stage, `?2` nickname, `?3` deaths, `?4` time_ms, `?5` created_at (unix ms).
/// A worse or equal run leaves the row as it is, so its `created_at` keeps the first claim
/// on a tie. The `WHERE` mirrors [`crate::rules::ranks_above`].
pub const UPSERT_SCORE: &str = "\
INSERT INTO scores (stage, nickname, deaths, time_ms, created_at)
VALUES (?1, ?2, ?3, ?4, ?5)
ON CONFLICT (stage, nickname) DO UPDATE SET
    deaths = excluded.deaths,
    time_ms = excluded.time_ms,
    created_at = excluded.created_at
WHERE excluded.deaths < scores.deaths
   OR (excluded.deaths = scores.deaths AND excluded.time_ms < scores.time_ms)";

/// The best [`crate::rules::TOP_N`] runs of a stage. Binds: `?1` stage, `?2` limit.
pub const TOP_SCORES: &str = "\
SELECT nickname, deaths, time_ms FROM scores
WHERE stage = ?1
ORDER BY deaths ASC, time_ms ASC, created_at ASC
LIMIT ?2";
