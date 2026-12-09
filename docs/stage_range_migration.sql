-- Template migration for the first stage after stage 10 (docs/LEVELS.md, "Add a stage").
-- Copy it to api/migrations/0004_stage_range.sql (the next free number); CI applies it to
-- D1 on the next deploy from main, before the Worker that takes the new stage.
--
-- 0001 limits `scores.stage` to 1..10 with a CHECK, and SQLite cannot change a CHECK in
-- place, so the table is rebuilt without the upper bound. The Worker's `validate` keeps
-- the real range (`STAGE_COUNT`), so later stages need no migration at all.
-- Every row, id and index survives (api/tests/sql.rs plays it on a filled table).
CREATE TABLE scores_new (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    stage INTEGER NOT NULL CHECK (stage >= 1),
    nickname TEXT NOT NULL CHECK (length(nickname) BETWEEN 3 AND 10),
    deaths INTEGER NOT NULL CHECK (deaths >= 0),
    time_ms INTEGER NOT NULL CHECK (time_ms > 0),
    created_at INTEGER NOT NULL,
    UNIQUE (stage, nickname)
);
INSERT INTO scores_new (id, stage, nickname, deaths, time_ms, created_at)
    SELECT id, stage, nickname, deaths, time_ms, created_at FROM scores;
DROP TABLE scores;
ALTER TABLE scores_new RENAME TO scores;
CREATE INDEX IF NOT EXISTS scores_rank ON scores (stage, deaths, time_ms, created_at);
