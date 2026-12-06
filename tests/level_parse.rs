//! Every level file under `assets/levels/` must parse and be playable in shape.
//!
//! M1 has only the ASCII movement test level. M2 extends this to the `stage_XX.ron` files
//! (spawn point present, exactly one sheep).

use std::fs;
use std::path::Path;

use lynxwolf::level::{TEST_LEVEL, ascii};

#[test]
fn embedded_test_level_parses() {
    let level = ascii::parse(TEST_LEVEL).expect("test level should parse");
    assert!(!level.solids.is_empty(), "test level has no ground");
}

#[test]
fn every_ascii_level_file_parses() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/levels");
    let mut checked = 0;
    for entry in fs::read_dir(&dir).expect("assets/levels should exist") {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "txt") {
            let text = fs::read_to_string(&path).unwrap();
            let level = ascii::parse(&text)
                .unwrap_or_else(|err| panic!("{} failed to parse: {err}", path.display()));
            // The spawn tile must have ground somewhere below it, or the wolf falls forever.
            let (col, row) = level.spawn;
            let has_floor = level
                .solids
                .iter()
                .any(|run| run.row < row && (run.col..run.col + run.len).contains(&col));
            assert!(has_floor, "{}: no ground under the spawn", path.display());
            checked += 1;
        }
    }
    assert!(checked > 0, "no level files found in {}", dir.display());
}
