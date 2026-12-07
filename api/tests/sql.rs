//! Runs the real migration and queries on SQLite, which is what D1 is built on.
#![cfg(not(target_arch = "wasm32"))]

use lynxwolf_api::rules::{ScoreRow, TOP_N, ranks_above};
use lynxwolf_api::sql::{
    MIGRATION_0001, MIGRATION_0002, POST_GATE, PRUNE_STAGE, TOP_SCORES, UPSERT_SCORE,
};
use rusqlite::{Connection, params};

fn db() -> Connection {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch(MIGRATION_0001).unwrap();
    conn.execute_batch(MIGRATION_0002).unwrap();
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
    conn.execute_batch(MIGRATION_0002).unwrap();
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

/// `(recent, banned)` as the Worker reads them.
fn gate(conn: &Connection, since: i64, nick: &str) -> (u32, u32) {
    conn.query_row(POST_GATE, params![since, nick], |row| {
        Ok((row.get(0)?, row.get(1)?))
    })
    .unwrap()
}

#[test]
fn gate_counts_recent_writes_and_reads_the_ban_list() {
    let conn = db();
    post(&conn, 1, "OLD", 1, 9_000, 1_000);
    post(&conn, 1, "NEW", 1, 9_000, 61_000);
    post(&conn, 2, "NEWER", 1, 9_000, 62_000);
    assert_eq!(gate(&conn, 60_000, "LYNX"), (2, 0));
    conn.execute(
        "INSERT INTO banned (nickname, created_at) VALUES ('CHEAT', 5)",
        [],
    )
    .unwrap();
    assert_eq!(gate(&conn, 60_000, "CHEAT"), (2, 1));
}

#[test]
fn gate_count_uses_the_index() {
    let conn = db();
    let plan: Vec<String> = conn
        .prepare(&format!("EXPLAIN QUERY PLAN {POST_GATE}"))
        .unwrap()
        .query_map(params![0, "LYNX"], |row| row.get::<_, String>(3))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert!(
        plan.iter().any(|step| step.contains("scores_recent")),
        "{plan:?}"
    );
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
