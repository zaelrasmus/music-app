//! Which modules are allowed to know about Tauri.
//!
//! The core is being made UI-agnostic so a Kotlin or native desktop shell can
//! drive it the way the webview does today. Until the Tauri-free modules move
//! into their own crate -- where the compiler enforces the boundary -- this
//! test is the boundary.
//!
//! It is a ratchet in both directions. A module outside the list that starts
//! referencing Tauri fails, because that is new coupling. A module on the list
//! that no longer references Tauri also fails, because the list must shrink as
//! the decoupling lands; otherwise the allowance quietly outlives its reason.
//!
//! Only the top-level `src/*.rs` files are scanned. `src/shell/` is the Tauri
//! adapter layer -- it exists to know about Tauri, and turns the core's ports
//! into webview traffic -- so it is outside the scan on purpose. The port it
//! adapts, `src/events.rs`, gets a guard of its own below: a port that names
//! Tauri would carry the coupling straight back into every module that uses it.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// Modules that still reference Tauri. Shrinks; never grows.
///
/// `lib` is the composition root and stays here for good: it builds the Tauri
/// app and wires the adapters. Every other entry is a debt being paid down.
const ALLOWED: &[&str] = &[
    "audio_cache",
    "collections",
    "covers",
    "download",
    "download_dir",
    "downloads",
    "lib",
    "loudness",
    "lyrics",
    "player",
    "playlists",
    "radio",
    "sidecar",
    "tracks",
    "updater",
    "waveform",
    "youtube",
];

/// A reference outside a comment line. Doc and line comments mention Tauri
/// legitimately, and counting them would make the list impossible to empty.
fn references_tauri(source: &str) -> bool {
    source
        .lines()
        .map(str::trim_start)
        .filter(|line| !line.starts_with("//"))
        .any(|line| {
            line.contains("tauri::") || line.contains("tauri_plugin") || line.starts_with("use tauri")
        })
}

fn source_dir() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

fn coupled_modules() -> BTreeSet<String> {
    fs::read_dir(source_dir())
        .expect("src directory is readable")
        .map(|entry| entry.expect("directory entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .filter(|path| references_tauri(&fs::read_to_string(path).expect("source file is UTF-8")))
        .map(|path| path.file_stem().unwrap().to_string_lossy().into_owned())
        .collect()
}

#[test]
fn only_allowed_modules_reference_tauri() {
    let allowed: BTreeSet<String> = ALLOWED.iter().map(|m| m.to_string()).collect();
    let coupled = coupled_modules();

    let new_coupling: Vec<_> = coupled.difference(&allowed).collect();
    let stale_allowance: Vec<_> = allowed.difference(&coupled).collect();

    assert!(
        new_coupling.is_empty(),
        "these modules reference Tauri but are not in ALLOWED: {new_coupling:?}"
    );
    assert!(
        stale_allowance.is_empty(),
        "these modules no longer reference Tauri; remove them from ALLOWED: {stale_allowance:?}"
    );
}

/// The Tauri a domain module may still name: the command attribute, the
/// `State` its commands are handed, and the import of `State` itself.
///
/// That is the residue of being invoked by the webview, and it moves out with
/// the commands. Anything else -- an `AppHandle`, `Manager`, a `Runtime` -- is
/// the domain reaching back into the framework for something it should have
/// been given, and that is the coupling that keeps it from running under
/// another shell.
fn is_command_plumbing(line: &str) -> bool {
    if line.contains("#[tauri::command") || line.contains("State<") {
        return true;
    }
    let Some(imported) = line
        .strip_prefix("use tauri::")
        .and_then(|rest| rest.trim_end().strip_suffix(';'))
    else {
        return false;
    };
    imported
        .trim_start_matches('{')
        .trim_end_matches('}')
        .split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .all(|name| name == "State")
}

#[test]
fn domain_modules_touch_tauri_only_through_commands() {
    let mut offenders = Vec::new();
    for entry in fs::read_dir(source_dir()).expect("src directory is readable") {
        let path = entry.expect("directory entry").path();
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let module = path.file_stem().unwrap().to_string_lossy().into_owned();
        // The composition root builds the Tauri app; knowing it is its job.
        if module == "lib" {
            continue;
        }
        let source = fs::read_to_string(&path).expect("source file is UTF-8");
        for (index, line) in source.lines().enumerate() {
            let line = line.trim();
            if references_tauri(line) && !is_command_plumbing(line) {
                offenders.push(format!("{module}.rs:{}: {line}", index + 1));
            }
        }
    }
    assert!(
        offenders.is_empty(),
        "domain modules may only use #[tauri::command] and State<..>; take the \
         dependency explicitly instead of through the Tauri app:\n{}",
        offenders.join("\n")
    );
}

#[test]
fn command_plumbing_is_only_commands_and_state() {
    assert!(is_command_plumbing("#[tauri::command]"));
    assert!(is_command_plumbing("use tauri::State;"));
    assert!(is_command_plumbing("use tauri::{State};"));
    assert!(is_command_plumbing("db: tauri::State<'_, Db>,"));
    assert!(!is_command_plumbing("use tauri::{AppHandle, State};"));
    assert!(!is_command_plumbing("use tauri::Manager;"));
    assert!(!is_command_plumbing("app: tauri::AppHandle,"));
}

#[test]
fn comment_lines_do_not_count_as_coupling() {
    assert!(!references_tauri("//! Talks to tauri::AppHandle elsewhere.\nfn f() {}"));
    assert!(references_tauri("use tauri::State;"));
    assert!(references_tauri("    let _ = tauri::async_runtime::spawn(async {});"));
}

#[test]
fn the_event_port_stays_free_of_tauri() {
    let port = source_dir().join("events.rs");
    let source = fs::read_to_string(&port).expect("src/events.rs exists and is UTF-8");
    assert!(
        !references_tauri(&source),
        "src/events.rs is the core's event port; the Tauri side belongs in src/shell/"
    );
}

/// Every `.rs` file under `dir`, at any depth.
fn rust_files(dir: &Path) -> Vec<std::path::PathBuf> {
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
