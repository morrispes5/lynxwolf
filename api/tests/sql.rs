//! Runs the real migration and queries on SQLite, which is what D1 is built on.
#![cfg(not(target_arch = "wasm32"))]

use std::fs;
use std::path::Path;

use lynxwolf_api::rules::{STAGE_COUNT, ScoreRow, TOP_N, ranks_above};
use lynxwolf_api::sql::{
    FORGET_OLD_QUOTA, IS_BANNED, MIGRATION_0001, MIGRATION_0002, MIGRATION_0003, PRUNE_STAGE,
    RESERVE_WRITE, TOP_SCORES, UPSERT_SCORE,
};
use rusqlite::{Connection, params};

/// Every file in `migrations/`, in the order wrangler applies them (by name). Read from
/// disk, so a new migration is played here without a code change.
fn migrations() -> Vec<(String, String)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("migrations");
    let mut files: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|ext| ext == "sql"))
        .collect();
    files.sort();
    files
        .into_iter()
        .map(|p| {
            let name = p.file_name().unwrap().to_string_lossy().into_owned();
            (name, fs::read_to_string(&p).unwrap())
        })
        .collect()
}

fn db() -> Connection {
    let conn = Connection::open_in_memory().unwrap();
    for (name, sql) in migrations() {
        conn.execute_batch(&sql)
            .unwrap_or_else(|err| panic!("{name}: {err}"));
    }
    conn
}

#[test]
fn the_embedded_migrations_are_the_first_files() {
    let files = migrations();
    let embedded = [MIGRATION_0001, MIGRATION_0002, MIGRATION_0003];
    for (i, sql) in embedded.iter().enumerate() {
        assert_eq!(files[i].1, *sql, "{}", files[i].0);
    }
}

fn post(conn: &Connection, stage: u32, nick: &str, deaths: u32, time_ms: u32, at: i64) {
    conn.execute(UPSERT_SCORE, params![stage, nick, deaths, time_ms, at])
        .unwrap();
}

fn top(conn: &Connection, stage: u32) -> Vec<ScoreRow> {
    let mut stmt = conn.prepare(TOP_SCORES).unwrap();
    stmt.query_map(params![stage, TOP_N], |row| {
        Ok(ScoreRow {
            nickname: row.get(0)?,
            deaths: row.get(1)?,
            time_ms: row.get(2)?,
        })
    })
    .unwrap()
    .map(Result::unwrap)
    .collect()
}

fn names(rows: &[ScoreRow]) -> Vec<&str> {
    rows.iter().map(|r| r.nickname.as_str()).collect()
}

#[test]
fn migration_can_run_twice() {
    let conn = Connection::open_in_memory().unwrap();
    for sql in [MIGRATION_0001, MIGRATION_0002, MIGRATION_0003] {
        conn.execute_batch(sql).unwrap();
    }
    conn.execute_batch(MIGRATION_0001).unwrap();
    conn.execute_batch(MIGRATION_0002).unwrap();
    conn.execute_batch(MIGRATION_0003).unwrap();
}

#[test]
fn board_orders_by_deaths_then_time_then_first_post() {
    let conn = db();
    post(&conn, 1, "FAST", 5, 10_000, 1);
    post(&conn, 1, "CAREFUL", 0, 90_000, 2);
    post(&conn, 1, "TIE-LATE", 2, 30_000, 4);
    post(&conn, 1, "TIE-EARLY", 2, 30_000, 3);
    post(&conn, 2, "OTHER", 0, 5_000, 1);

    let rows = top(&conn, 1);
    assert_eq!(names(&rows), ["CAREFUL", "TIE-EARLY", "TIE-LATE", "FAST"]);
    for pair in rows.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        assert!(!ranks_above((b.deaths, b.time_ms), (a.deaths, a.time_ms)));
    }
}

#[test]
fn a_nickname_keeps_only_its_best_run() {
    let conn = db();
    post(&conn, 3, "LYNX", 4, 40_000, 1);
    post(&conn, 3, "LYNX", 6, 20_000, 2); // more deaths: worse, ignored
    post(&conn, 3, "LYNX", 4, 50_000, 3); // same deaths, slower: ignored
    assert_eq!(top(&conn, 3)[0].deaths, 4);
    assert_eq!(top(&conn, 3)[0].time_ms, 40_000);

    post(&conn, 3, "LYNX", 4, 35_000, 4); // faster: kept
    post(&conn, 3, "LYNX", 1, 99_000, 5); // fewer deaths: kept
    let rows = top(&conn, 3);
    assert_eq!(rows.len(), 1);
    assert_eq!((rows[0].deaths, rows[0].time_ms), (1, 99_000));
}

#[test]
fn board_returns_at_most_top_n() {
    let conn = db();
    for i in 0..15 {
        post(&conn, 5, &format!("WOLF{i:02}"), i, 10_000, i64::from(i));
    }
    let rows = top(&conn, 5);
    assert_eq!(rows.len(), TOP_N as usize);
    assert_eq!(rows[0].nickname, "WOLF00");
}

#[test]
fn schema_refuses_rows_the_rules_would_refuse() {
    let conn = db();
    let bad_stage = conn.execute(UPSERT_SCORE, params![0, "LYNX", 0, 5_000, 1]);
    let bad_nick = conn.execute(UPSERT_SCORE, params![1, "AB", 0, 5_000, 1]);
    assert!(bad_stage.is_err());
    assert!(bad_nick.is_err());
}

#[test]
fn top_query_uses_the_rank_index() {
    let conn = db();
    let plan = plan(&conn, TOP_SCORES, params![1, TOP_N]);
    assert!(
        plan.iter().any(|step| step.contains("scores_rank")),
        "{plan:?}"
    );
    assert!(
        !plan.iter().any(|step| step.contains("TEMP B-TREE")),
        "sorted by the index, not in memory: {plan:?}"
    );
}

/// The steps of `EXPLAIN QUERY PLAN` for `sql`.
fn plan(conn: &Connection, sql: &str, binds: impl rusqlite::Params) -> Vec<String> {
    conn.prepare(&format!("EXPLAIN QUERY PLAN {sql}"))
        .unwrap()
        .query_map(binds, |row| row.get::<_, String>(3))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

fn ban(conn: &Connection, nick: &str) {
    conn.execute(
        "INSERT INTO banned (nickname, created_at) VALUES (?1, 0)",
        params![nick],
    )
    .unwrap();
}

/// What the Worker gets back from [`RESERVE_WRITE`]: the count, or nothing when full.
fn reserve(conn: &Connection, minute: i64, limit: u32) -> Option<u32> {
    conn.query_row(RESERVE_WRITE, params![minute, limit], |row| row.get(0))
        .ok()
}

#[test]
fn the_quota_counts_admissions_not_score_rows() {
    let conn = db();
    // Review finding: improving one score again and again kept one row, so a count over
    // score rows let every post through. The quota counts each admission.
    assert_eq!(reserve(&conn, 100, 3), Some(1));
    post(&conn, 1, "LYNX", 9, 9_000, 1);
    assert_eq!(reserve(&conn, 100, 3), Some(2));
    post(&conn, 1, "LYNX", 8, 9_000, 2);
    assert_eq!(reserve(&conn, 100, 3), Some(3));
    post(&conn, 1, "LYNX", 7, 9_000, 3);
    assert_eq!(reserve(&conn, 100, 3), None, "the minute is full");
    assert_eq!(top(&conn, 1).len(), 1, "one row, three admissions");
    // A full minute stays full (no write), and the next minute starts over.
    assert_eq!(reserve(&conn, 100, 3), None);
    assert_eq!(reserve(&conn, 101, 3), Some(1));
}

#[test]
fn old_quota_minutes_are_forgotten() {
    let conn = db();
    for minute in [10, 11, 12] {
        reserve(&conn, minute, 5);
    }
    conn.execute(FORGET_OLD_QUOTA, params![12]).unwrap();
    let left: i64 = conn
        .query_row("SELECT COUNT(*) FROM write_quota", [], |row| row.get(0))
        .unwrap();
    assert_eq!(left, 1);
}

#[test]
fn a_banned_nickname_writes_nothing_and_is_not_shown() {
    let conn = db();
    post(&conn, 1, "GOOD", 3, 9_000, 1);
    post(&conn, 1, "CHEAT", 0, 1_000, 2);
    ban(&conn, "CHEAT");
    let banned: u32 = conn
        .query_row(IS_BANNED, params!["CHEAT"], |row| row.get(0))
        .unwrap();
    assert_eq!(banned, 1);
    // A row written before the ban landed is hidden from the board...
    assert_eq!(names(&top(&conn, 1)), ["GOOD"]);
    // ...and the write itself refuses a banned name, even with a better run.
    post(&conn, 2, "CHEAT", 0, 1_000, 3);
    assert!(top(&conn, 2).is_empty());
}

#[test]
fn prune_keeps_only_the_best_rows_of_that_stage() {
    let conn = db();
    for (i, nick) in ["E", "D", "C", "B", "A"].iter().enumerate() {
        let deaths = i as u32;
        post(
            &conn,
            1,
            &format!("{nick}{nick}{nick}"),
            deaths,
            9_000,
            i as i64,
        );
    }
    post(&conn, 2, "OTHER", 50, 9_000, 9);
    conn.execute(PRUNE_STAGE, params![1, 3]).unwrap();
    assert_eq!(names(&top(&conn, 1)), ["EEE", "DDD", "CCC"]);
    assert_eq!(
        names(&top(&conn, 2)),
        ["OTHER"],
        "other stages are untouched"
    );
}

/// The database takes a score for every stage the Worker takes. Fails when `STAGE_COUNT`
/// is raised past 10 without the stage-range migration (docs/LEVELS.md, "Add a stage").
#[test]
fn the_schema_takes_every_stage() {
    let conn = db();
    conn.execute(UPSERT_SCORE, params![STAGE_COUNT, "LYNX", 0, 5_000, 1])
        .unwrap_or_else(|err| {
            panic!(
                "stage {STAGE_COUNT} is refused ({err}): copy docs/stage_range_migration.sql \
                 into api/migrations/"
            )
        });
}

/// The template in docs/ rebuilds a filled table: every row stays, a later stage fits, a
/// stage 0 is still refused, and the board still reads the rank index.
#[test]
fn the_stage_range_migration_keeps_every_score() {
    let conn = db();
    post(&conn, 1, "LYNX", 2, 9_000, 1);
    post(&conn, 1, "WOLF", 0, 12_000, 2);
    post(&conn, 10, "OWL", 1, 30_000, 3);
    let before = (top(&conn, 1), top(&conn, 10));
    let template = include_str!("../../docs/stage_range_migration.sql");
    conn.execute_batch(template).unwrap();
    assert_eq!((top(&conn, 1), top(&conn, 10)), before);
    post(&conn, 11, "LYNX", 0, 5_000, 4);
    assert_eq!(names(&top(&conn, 11)), ["LYNX"]);
    assert!(
        conn.execute(UPSERT_SCORE, params![0, "LYNX", 0, 5_000, 5])
            .is_err()
    );
    let plan = plan(&conn, TOP_SCORES, params![11, TOP_N]);
    assert!(
        plan.iter().any(|step| step.contains("scores_rank")),
        "{plan:?}"
    );
}
