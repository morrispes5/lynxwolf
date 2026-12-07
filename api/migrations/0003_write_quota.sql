-- The global write limit counts admissions in its own table (M5 review fix). Counting score
-- rows undercounted: an improved score keeps one row, and pruning deletes new low rows.
-- One row per unix minute; old minutes are deleted as posts come in.
CREATE TABLE IF NOT EXISTS write_quota (
    minute INTEGER PRIMARY KEY,
    used INTEGER NOT NULL CHECK (used >= 0)
);

-- No longer used (it served the old count over score rows), and every index costs a written
-- row on each score write.
DROP INDEX IF EXISTS scores_recent;
