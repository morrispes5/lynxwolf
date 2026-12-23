//! Runs the input check of the moderation workflow (`leaderboard-admin.yml`) with bash and
//! reads the SQL it would send, without any Cloudflare call.
#![cfg(all(unix, not(target_arch = "wasm32")))]

use std::fs;
use std::path::Path;
use std::process::Command;

/// The script of the workflow's first `run: |` step.
fn script() -> String {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows/leaderboard-admin.yml");
    let yaml = fs::read_to_string(path).unwrap();
    let (_, after) = yaml.split_once("run: |\n").unwrap();
    after
        .lines()
        .take_while(|line| line.is_empty() || line.starts_with("          "))
        .map(|line| line.get(10..).unwrap_or_default())
        .collect::<Vec<_>>()
        .join("\n")
}

/// The SQL for these inputs, or `None` when the workflow refuses them.
fn sql(case: &str, action: &str, nickname: &str, stage: &str) -> Option<String> {
    let temp = std::env::temp_dir().join(format!("lynxwolf-admin-{}-{case}", std::process::id()));
    fs::create_dir_all(&temp).unwrap();
    let status = Command::new("bash")
        .args(["-c", &script()])
        .env("ACTION", action)
        .env("NICKNAME", nickname)
        .env("STAGE", stage)
        .env("RUNNER_TEMP", &temp)
        .output()
        .unwrap()
        .status;
    let out = status
        .success()
        .then(|| fs::read_to_string(temp.join("moderate.sql")).unwrap());
    fs::remove_dir_all(&temp).unwrap();
    out
}

#[test]
fn remove_hits_the_named_stage_only() {
    assert_eq!(
        sql("one", "remove", " lynx ", " 12 ").as_deref(),
        Some("DELETE FROM scores WHERE nickname = 'LYNX' AND stage = 12")
    );
    assert_eq!(
        sql("all", "remove", "LYNX", "ALL").as_deref(),
        Some("DELETE FROM scores WHERE nickname = 'LYNX'")
    );
}

/// `1 2` was read as stage 12: the space was squeezed out instead of being refused.
#[test]
fn inputs_that_could_mean_something_else_are_refused() {
    for (i, (nickname, stage)) in [
        ("LYNX", "1 2"),
        ("LYNX", "1;2"),
        ("RED FOX", "all"),
        ("X' OR 1=1--", "all"),
        ("LYNX\nFOX", "all"),
    ]
    .into_iter()
    .enumerate()
    {
        let case = format!("bad{i}");
        assert_eq!(
            sql(&case, "remove", nickname, stage),
            None,
            "{nickname:?} {stage:?}"
        );
    }
}
