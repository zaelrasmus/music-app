//! Where the line between the core and the Tauri shell sits.
//!
//! The core lives in its own package, `core/` (`music-core`), with no Tauri
//! dependency, so the compiler now enforces the boundary: a core module that
//! names Tauri simply does not build. A Kotlin or native desktop shell can
//! drive that crate the way the webview does today.
//!
//! What the compiler cannot stop is someone undoing the split itself -- adding
//! Tauri back to the core's manifest, or growing logic in the shell instead of
//! the core. These tests guard exactly that, and nothing else.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

fn manifest_dir() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn source_dir() -> PathBuf {
    manifest_dir().join("src")
}

/// Dependency lines and tables in a manifest that name a Tauri crate.
///
/// Line-based on purpose: catches `tauri = ...`, `tauri-plugin-x = ...` in any
/// dependency table, and `[dependencies.tauri...]`-style tables. Comments are
/// skipped, since explaining why Tauri is absent is legitimate.
fn tauri_dependencies(manifest: &str) -> Vec<String> {
    manifest
        .lines()
        .map(str::trim)
        .filter(|line| !line.starts_with('#'))
        .filter(|line| {
            let key = line.split('=').next().unwrap_or("").trim();
            let is_key = line.contains('=') && key.starts_with("tauri");
            let is_table = line.starts_with('[')
                && line.contains("dependencies.")
                && line
                    .split("dependencies.")
                    .nth(1)
                    .is_some_and(|rest| rest.trim_start_matches('"').starts_with("tauri"));
            is_key || is_table
        })
        .map(str::to_owned)
        .collect()
}

#[test]
fn the_core_does_not_depend_on_tauri() {
    let path = manifest_dir().join("core").join("Cargo.toml");
    let manifest = fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("cannot read {}: {err}", path.display()));
    let offenders = tauri_dependencies(&manifest);
    assert!(
        offenders.is_empty(),
        "the core must stay UI-agnostic; it depends on Tauri through: {offenders:?}"
    );
}

#[test]
fn the_tauri_dependency_check_sees_keys_and_tables() {
    assert_eq!(tauri_dependencies("tauri = \"2\"").len(), 1);
    assert_eq!(tauri_dependencies("  tauri-plugin-store = \"2\"").len(), 1);
    assert_eq!(tauri_dependencies("[target.'cfg(windows)'.dependencies.tauri]").len(), 1);
    assert!(tauri_dependencies("# tauri = \"2\"\nserde = \"1\"").is_empty());
}

fn rust_files(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir).expect("directory is readable") {
        let path = entry.expect("directory entry").path();
        if path.is_dir() {
            files.extend(rust_files(&path));
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            files.push(path);
        }
    }
    files
}

/// The shell extracts state and delegates; the query belongs to the domain.
///
/// A command that grew its own SQL would be logic a different shell could not
/// reach, which is the whole reason the commands were moved out here thin.
#[test]
fn the_shell_holds_no_sql() {
    let offenders: Vec<_> = rust_files(&source_dir().join("shell"))
        .into_iter()
        .filter(|path| {
            fs::read_to_string(path)
                .expect("source file is UTF-8")
                .contains("sqlx::query")
        })
        .map(|path| path.display().to_string())
        .collect();
    assert!(
        offenders.is_empty(),
        "these shell files run SQL; move it into the domain module: {offenders:?}"
    );
}

/// The app package is the composition root plus `shell/`, nothing more.
///
/// A new top-level module here would be domain code on the wrong side of the
/// boundary, out of reach of any other shell. It belongs in `core/`.
#[test]
fn the_app_crate_holds_only_the_shell() {
    let top_level: BTreeSet<String> = fs::read_dir(source_dir())
        .expect("src directory is readable")
        .map(|entry| entry.expect("directory entry").path())
        .filter(|path| path.is_file() && path.extension().is_some_and(|ext| ext == "rs"))
        .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    let expected: BTreeSet<String> = ["lib.rs", "main.rs"].map(String::from).into();
    assert_eq!(top_level, expected, "domain code belongs in core/");
}
