-- Moderation and spam limits (M5 hardening).
-- Nicknames a moderator banned. A banned nickname cannot post; its scores were removed when
-- it was banned. Only the nickname is stored, like the scores table.
CREATE TABLE IF NOT EXISTS banned (
    nickname TEXT PRIMARY KEY CHECK (length(nickname) BETWEEN 3 AND 10),
    created_at INTEGER NOT NULL
);

-- Serves the "stored in the last minute" count behind the global write limit, so it reads
-- only the recent rows.
CREATE INDEX IF NOT EXISTS scores_recent ON scores (created_at);
