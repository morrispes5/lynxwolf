//! The documents must talk about this repository: every file they name in backticks, and
//! every file they link to, exists. A renamed or removed file fails here until the docs
//! follow. What the game holds (stages, prices and so on) is checked in `facts.rs`.

use std::path::PathBuf;

use crate::root;

/// A word in backticks that starts with one of these is a path from the root.
const FOLDERS: [&str; 9] = [
    "src/",
    "tests/",
    "examples/",
    "assets/",
    "docs/",
    "api/",
    "android/",
    ".github/",
    "web/",
];

fn documents() -> Vec<PathBuf> {
    let root = root();
    let mut all = vec![
        root.join("CLAUDE.md"),
        root.join("README.md"),
        root.join("assets/CREDITS.md"),
    ];
    let docs = std::fs::read_dir(root.join("docs")).unwrap();
    all.extend(
        docs.map(|f| f.unwrap().path())
            .filter(|p| p.extension().is_some_and(|e| e == "md")),
    );
    all
}

/// The path this word names, if it names one: no spaces, no placeholders.
fn named(word: &str) -> Option<&str> {
    let plain = |c: char| c.is_ascii_alphanumeric() || "/._-".contains(c);
    // `file.rs:12` and `file.rs::item` name the file.
    let path = word.split(':').next()?;
    let known = FOLDERS.iter().any(|f| path.starts_with(f));
    (known && path.chars().all(plain) && !path.contains("XX")).then_some(path)
}

/// Text between backticks, line by line, outside code blocks.
fn quoted(text: &str) -> Vec<(usize, &str)> {
    let mut out = Vec::new();
    let mut code = false;
    for (n, line) in text.lines().enumerate() {
        if line.trim_start().starts_with("```") {
            code = !code;
        } else if !code {
            out.extend(line.split('`').skip(1).step_by(2).map(|w| (n + 1, w)));
        }
    }
    out
}

/// Targets of Markdown links to files in the repository.
fn links(text: &str) -> Vec<(usize, &str)> {
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        for rest in line.split("](").skip(1) {
            let target = rest.split([')', '#', ' ']).next().unwrap_or("");
            if !target.is_empty() && !target.contains(':') {
                out.push((n + 1, target));
            }
        }
    }
    out
}

/// Every Rust file, and the lines of its comments with the code taken out.
fn comments() -> Vec<(PathBuf, String)> {
    let comment = |line: &str| line.trim_start().starts_with("//");
    crate::map::all_files()
        .into_iter()
        .map(|file| {
            let path = root().join(file);
            let text = std::fs::read_to_string(&path).unwrap();
            let lines: Vec<&str> = text
                .lines()
                .map(|l| if comment(l) { l } else { "" })
                .collect();
            (path, lines.join("\n"))
        })
        .collect()
}

#[test]
fn every_file_a_comment_names_exists() {
    let mut missing = Vec::new();
    for (file, text) in comments() {
        let name = file.strip_prefix(root()).unwrap().display().to_string();
        for (line, word) in quoted(&text) {
            if let Some(path) = named(word)
                && !root().join(path).exists()
            {
                missing.push(format!("{name}:{line} names {path}"));
            }
        }
    }
    assert!(missing.is_empty(), "\n{}", missing.join("\n"));
}

#[test]
fn every_file_the_docs_name_exists() {
    let mut missing = Vec::new();
    for doc in documents() {
        let text = std::fs::read_to_string(&doc).unwrap();
        let name = doc.strip_prefix(root()).unwrap().display().to_string();
        for (line, word) in quoted(&text) {
            if let Some(path) = named(word)
                && !root().join(path).exists()
            {
                missing.push(format!("{name}:{line} names {path}"));
            }
        }
        for (line, target) in links(&text) {
            if !doc.parent().unwrap().join(target).exists() {
                missing.push(format!("{name}:{line} links to {target}"));
            }
        }
    }
    assert!(missing.is_empty(), "\n{}", missing.join("\n"));
}

#[test]
fn only_real_paths_count() {
    assert_eq!(named("src/save.rs:12"), Some("src/save.rs"));
    assert_eq!(named("assets/levels/stage_XX.ron"), None);
    assert_eq!(named("cargo run"), None);
    assert_eq!(named("assets/levels/*.ron"), None);
}
