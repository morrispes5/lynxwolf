//! Embeds every `assets/levels/*.ron` file into the binary, sorted by name.
//!
//! Levels stay plain data files: adding `stage_02.ron` needs no Rust change. Embedding (rather
//! than fetching at runtime) keeps the web build to a single request and lets tests reach
//! the same list the game uses.

use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

fn main() {
    let manifest = env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR");
    let levels_dir = Path::new(&manifest).join("assets/levels");
    println!("cargo:rerun-if-changed={}", levels_dir.display());

    let mut files: Vec<_> = fs::read_dir(&levels_dir)
        .expect("assets/levels must exist")
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| path.extension().is_some_and(|ext| ext == "ron"))
        .collect();
    files.sort();

    let mut out = String::from(
        "/// Every level file as (file name, contents), sorted by file name.\n\
         pub const LEVEL_FILES: &[(&str, &str)] = &[\n",
    );
    for path in &files {
        println!("cargo:rerun-if-changed={}", path.display());
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .expect("level file names are UTF-8");
        writeln!(
            out,
            "    ({name:?}, include_str!({:?})),",
            path.display().to_string()
        )
        .expect("writing to a String cannot fail");
    }
    out.push_str("];\n");

    let dest = Path::new(&env::var("OUT_DIR").expect("cargo sets OUT_DIR")).join("levels.rs");
    fs::write(dest, out).expect("can write to OUT_DIR");
}
