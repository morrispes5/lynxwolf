//! `docs/SOURCE_MAP.md`: every Rust file with the first sentence of its opening comment.

use std::fmt::Write;
use std::path::Path;

use crate::{check, root};

const FOLDERS: [&str; 6] = [
    "src",
    "api/src",
    "tests",
    "api/tests",
    "examples",
    "android/src",
];

/// Every `.rs` file under `dir`, sorted, as paths from the root.
fn files(dir: &Path, out: &mut Vec<String>) {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            let parts: Vec<_> = path.strip_prefix(root()).unwrap().iter().collect();
            let parts: Vec<_> = parts.iter().map(|p| p.to_string_lossy()).collect();
            out.push(parts.join("/"));
        }
    }
}

/// Every Rust file of the project, as a path from the root.
pub fn all_files() -> Vec<String> {
    let mut out = Vec::new();
    for folder in FOLDERS {
        files(&root().join(folder), &mut out);
    }
    out
}

/// The first sentence of the `//!` comment a file opens with.
fn summary(text: &str) -> Option<String> {
    let words: Vec<&str> = text
        .lines()
        .map_while(|l| l.strip_prefix("//!"))
        .map(str::trim)
        .take_while(|l| !l.is_empty())
        .collect();
    let text = words.join(" ");
    let end = text.find(". ").map_or(text.len(), |at| at + 1);
    (!text.is_empty()).then(|| text[..end].trim_end_matches(['.', ':']).to_owned())
}

#[test]
fn every_file_says_what_it_is_for_and_the_map_lists_it() {
    let mut out = String::from(
        "# Lynxwolf: Source map\n\nWritten by `tests/docs/map.rs`: every Rust file and the first sentence of its opening\ncomment. Do not edit it by hand: change the comment in the file, then run\n`WRITE_DOCS=1 cargo test --test docs`.\n",
    );
    let mut silent = Vec::new();
    for folder in FOLDERS {
        let mut found = Vec::new();
        files(&root().join(folder), &mut found);
        let _ = writeln!(out, "\n## {folder}\n\n| File | What it is for |\n|---|---|");
        for file in found {
            let text = std::fs::read_to_string(root().join(&file)).unwrap();
            match summary(&text) {
                Some(what) => {
                    let what = what.replace('|', "\\|");
                    let _ = writeln!(out, "| `{file}` | {what} |");
                }
                None => silent.push(file),
            }
        }
    }
    assert!(
        silent.is_empty(),
        "start these with a `//!` line that says what they are for: {silent:?}"
    );
    check("docs/SOURCE_MAP.md", &out);
}

#[test]
fn a_summary_is_the_first_sentence() {
    let text = "//! Two lines\n//! of it. And more.\n//!\n//! Later.\nuse x;";
    assert_eq!(summary(text).as_deref(), Some("Two lines of it"));
    assert_eq!(summary("use x;"), None);
}
