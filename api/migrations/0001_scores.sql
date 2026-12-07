-- Leaderboard scores: one row per nickname per stage, holding that nickname's best run.
-- Apply with `wrangler d1 migrations apply lynxwolf` (see docs/DEPLOYMENT.md).
-- Only a nickname and a score are stored (PRD section 8). No IP address, no account.
CREATE TABLE IF NOT EXISTS scores (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    stage INTEGER NOT NULL CHECK (stage BETWEEN 1 AND 10),
    nickname TEXT NOT NULL CHECK (length(nickname) BETWEEN 3 AND 10),
    deaths INTEGER NOT NULL CHECK (deaths >= 0),
    time_ms INTEGER NOT NULL CHECK (time_ms > 0),
    -- Unix time in milliseconds when this best run was posted. Breaks exact ties: first wins.
    created_at INTEGER NOT NULL,
    UNIQUE (stage, nickname)
);

-- Serves the top-10 query without a table scan, which keeps D1 "rows read" low.
CREATE INDEX IF NOT EXISTS scores_rank ON scores (stage, deaths, time_ms, created_at);
