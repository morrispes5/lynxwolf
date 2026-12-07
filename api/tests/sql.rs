//! Runs the real migration and queries on SQLite, which is what D1 is built on.
#![cfg(not(target_arch = "wasm32"))]

use lynxwolf_api::rules::{ScoreRow, TOP_N, ranks_above};
use lynxwolf_api::sql::{MIGRATION_0001, TOP_SCORES, UPSERT_SCORE};
use rusqlite::{Connection, params};

fn db() -> Connection {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch(MIGRATION_0001).unwrap();
    conn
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
    let conn = db();
    conn.execute_batch(MIGRATION_0001).unwrap();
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
    let bad_stage = conn.execute(UPSERT_SCORE, params![11, "LYNX", 0, 5_000, 1]);
    let bad_nick = conn.execute(UPSERT_SCORE, params![1, "AB", 0, 5_000, 1]);
    assert!(bad_stage.is_err());
    assert!(bad_nick.is_err());
}

#[test]
fn top_query_uses_the_rank_index() {
    let conn = db();
    let plan: String = conn
        .query_row(
            &format!("EXPLAIN QUERY PLAN {TOP_SCORES}"),
            params![1, TOP_N],
            |row| row.get(3),
        )
        .unwrap();
    assert!(plan.contains("scores_rank"), "plan was: {plan}");
}
