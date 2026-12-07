//! SQL the Worker runs on D1. Kept apart from the glue so native tests can run the same
//! statements on SQLite (`tests/sql.rs`).

/// The schema, for tests. Production applies it with `wrangler d1 migrations apply`.
pub const MIGRATION_0001: &str = include_str!("../migrations/0001_scores.sql");
/// The ban list and the index behind the write limit.
pub const MIGRATION_0002: &str = include_str!("../migrations/0002_moderation.sql");

/// What `POST /score` checks before writing, in one round trip: how many scores were stored
/// since `?1` (unix ms), and whether the nickname `?2` is banned (0 or 1).
pub const POST_GATE: &str = "\
SELECT
    (SELECT COUNT(*) FROM scores WHERE created_at > ?1) AS recent,
    EXISTS (SELECT 1 FROM banned WHERE nickname = ?2) AS banned";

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
