//! Keeps the documents true. Two of them are written from the game itself, `docs/FACTS.md`
//! and `docs/SOURCE_MAP.md`, and every file the others name must exist.
//!
//! When a test here says a file is out of date: `WRITE_DOCS=1 cargo test --test docs`, read
//! the diff, and commit it with the change that caused it.

mod facts;
mod links;
mod map;

use std::path::{Path, PathBuf};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// Compares a written document with what it should say now, or writes it.
fn check(document: &str, now: &str) {
    let path: PathBuf = root().join(document);
    if std::env::var_os("WRITE_DOCS").is_some() {
        std::fs::write(&path, now).unwrap();
    }
    // A checkout on Windows may have changed the line ends.
    let kept = std::fs::read_to_string(&path)
        .unwrap_or_default()
        .replace('\r', "");
    let kept_lines = kept.lines().chain(std::iter::repeat("(nothing)"));
    let changed = now.lines().zip(kept_lines).find(|(a, b)| a != b);
    assert!(
        now == kept,
        "{document} is out of date. First difference (now, before): {changed:?}\n\
         Run: WRITE_DOCS=1 cargo test --test docs"
    );
}
