//! Embeds every `assets/levels/*.ron` and `assets/cutscenes/*.ron` file into the binary,
//! sorted by name.
//!
//! Levels and cutscenes stay plain data files: adding `stage_02.ron` needs no Rust change.
//! Embedding (rather than fetching at runtime) keeps the web build to a single request and
//! lets tests reach the same list the game uses.

use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

fn main() {
    let manifest = env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR");
    let out_dir = env::var("OUT_DIR").expect("cargo sets OUT_DIR");
    embed(
        &Path::new(&manifest).join("assets/levels"),
        "Every level file",
        "LEVEL_FILES",
        &Path::new(&out_dir).join("levels.rs"),
    );
    embed(
        &Path::new(&manifest).join("assets/cutscenes"),
        "Every cutscene script",
        "CUTSCENE_FILES",
        &Path::new(&out_dir).join("cutscenes.rs"),
    );
}

/// Writes `const_name`, a list of (file name, contents) for every `.ron` file in `dir`.
fn embed(dir: &Path, what: &str, const_name: &str, dest: &Path) {
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut files: Vec<_> = fs::read_dir(dir)
        .unwrap_or_else(|_| panic!("{} must exist", dir.display()))
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| path.extension().is_some_and(|ext| ext == "ron"))
        .collect();
    files.sort();

    let mut out = format!(
        "/// {what} as (file name, contents), sorted by file name.\n\
         pub const {const_name}: &[(&str, &str)] = &[\n",
    );
    for path in &files {
        println!("cargo:rerun-if-changed={}", path.display());
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .expect("file names are UTF-8");
        writeln!(
            out,
            "    ({name:?}, include_str!({:?})),",
            path.display().to_string()
        )
        .expect("writing to a String cannot fail");
    }
    out.push_str("];\n");
    fs::write(dest, out).expect("can write to OUT_DIR");
}
