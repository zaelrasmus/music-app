//! Where the Svelte frontend is allowed to talk to the core.
//!
//! Every command and event goes through `src/lib/api/`: typed functions over
//! the generated bindings, and the one place that imports Tauri's `invoke` and
//! `listen`. Stores calling `invoke("some_name", { ... })` directly is how a
//! renamed command or a misspelled argument fails silently at runtime instead
//! of at build time -- and how a second shell ends up reverse-engineering what
//! the first one sends.
//!
//! The same ratchet as the Rust boundary was built with: a file outside the
//! API that still talks to Tauri directly must be on the list, and one that no
//! longer does must come off it.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Frontend files that still import `invoke` or `listen` themselves.
/// Shrinks; never grows.
const ALLOWED_DIRECT_IPC: &[&str] = &[
    "src/components/player-bar.svelte",
    "src/components/provider-search.svelte",
    "src/lib/ab-loop.svelte.ts",
    "src/lib/cache.svelte.ts",
    "src/lib/covers.svelte.ts",
    "src/lib/decoder.svelte.ts",
    "src/lib/details.svelte.ts",
    "src/lib/devices.svelte.ts",
    "src/lib/download-folder.svelte.ts",
    "src/lib/downloads.svelte.ts",
    "src/lib/equalizer.svelte.ts",
    "src/lib/history.svelte.ts",
    "src/lib/library-view.svelte.ts",
    "src/lib/library.svelte.ts",
    "src/lib/loudness.svelte.ts",
    "src/lib/lyrics.svelte.ts",
    "src/lib/metadata.svelte.ts",
    "src/lib/playlists.svelte.ts",
    "src/lib/provider-search.svelte.ts",
    "src/lib/radio.svelte.ts",
    "src/lib/settings.svelte.ts",
    "src/lib/sleep.svelte.ts",
    "src/lib/tags.svelte.ts",
    "src/lib/tracks.svelte.ts",
    "src/lib/waveform.svelte.ts",
    "src/lib/ytdlp.svelte.ts",
];

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Every `.ts` and `.svelte` file under `src/`, as `/`-separated paths
/// relative to the repository root. Generated bindings are left out: they
/// are types, not calls.
fn frontend_files() -> Vec<(String, String)> {
    fn walk(dir: &Path, root: &Path, out: &mut Vec<(String, String)>) {
        for entry in fs::read_dir(dir).expect("readable source directory") {
            let path = entry.expect("directory entry").path();
            if path.is_dir() {
                if path.file_name().is_some_and(|name| name == "bindings") {
                    continue;
                }
                walk(&path, root, out);
            } else if path
                .extension()
                .is_some_and(|ext| ext == "ts" || ext == "svelte")
            {
                let relative = path
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.push((relative, fs::read_to_string(&path).expect("UTF-8 source")));
            }
        }
    }
    let root = repo_root();
    let mut out = Vec::new();
    walk(&root.join("src"), &root, &mut out);
    out
}

/// An import of `invoke` or `listen` from Tauri's API.
fn imports_ipc(source: &str) -> bool {
    source.lines().map(str::trim).any(|line| {
        line.starts_with("import")
            && (line.contains("@tauri-apps/api/core") || line.contains("@tauri-apps/api/event"))
            && line
                .split(|c: char| !c.is_alphanumeric() && c != '_')
                .any(|word| word == "invoke" || word == "listen")
    })
}

/// The command names passed to `call(...)` / `call<T>(...)` as string literals.
fn called_commands(source: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = source;
    while let Some(at) = rest.find("call") {
        let preceded_by_word = rest[..at]
            .chars()
            .next_back()
            .is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '.');
        let mut tail = &rest[at + 4..];
        rest = tail;
        if preceded_by_word {
            continue;
        }
        // Skip a type argument, nesting included: `call<Array<Track>>(`.
        if tail.starts_with('<') {
            let mut depth = 0;
            let mut end = None;
            for (i, c) in tail.char_indices() {
                match c {
                    '<' => depth += 1,
                    '>' => {
                        depth -= 1;
                        if depth == 0 {
                            end = Some(i + 1);
                            break;
                        }
                    }
                    _ => {}
                }
            }
            let Some(end) = end else { continue };
            tail = &tail[end..];
        }
        let Some(after) = tail.strip_prefix('(') else { continue };
        let after = after.trim_start();
        let Some(after) = after.strip_prefix('"') else { continue };
        if let Some(close) = after.find('"') {
            found.push(after[..close].to_string());
        }
    }
    found
}

/// The commands the app registers, read from `generate_handler!` in lib.rs.
fn registered_commands() -> BTreeSet<String> {
    let lib = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/lib.rs"))
        .expect("lib.rs is readable");
    let start = lib.find("generate_handler![").expect("a generate_handler! block");
    let block = &lib[start..];
    let block = &block[..block.find("])").expect("the block closes")];
    block
        .lines()
        .skip(1)
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with("//"))
        .map(|line| line.trim_end_matches(',').rsplit("::").next().unwrap().to_string())
        .collect()
}

#[test]
fn only_the_api_module_talks_to_tauri_directly() {
    let allowed: BTreeSet<String> = ALLOWED_DIRECT_IPC.iter().map(|f| f.to_string()).collect();
    let direct: BTreeSet<String> = frontend_files()
        .into_iter()
        .filter(|(path, _)| !path.starts_with("src/lib/api/"))
        .filter(|(_, source)| imports_ipc(source))
        .map(|(path, _)| path)
        .collect();

    let new: Vec<_> = direct.difference(&allowed).collect();
    let stale: Vec<_> = allowed.difference(&direct).collect();
    assert!(new.is_empty(), "these call Tauri directly; go through src/lib/api instead: {new:?}");
    assert!(stale.is_empty(), "these no longer call Tauri directly; remove them from ALLOWED_DIRECT_IPC: {stale:?}");
}

#[test]
fn every_command_the_api_calls_is_registered() {
    let registered = registered_commands();
    let mut unknown = Vec::new();
    let mut called = 0;
    for (path, source) in frontend_files() {
        if !path.starts_with("src/lib/api/") {
            continue;
        }
        for command in called_commands(&source) {
            called += 1;
            if !registered.contains(&command) {
                unknown.push(format!("{path}: {command}"));
            }
        }
    }
    assert!(called > 0, "the scan found no calls at all, which means it is broken");
    assert!(unknown.is_empty(), "not in generate_handler!: {unknown:?}");
}

#[test]
fn the_scanners_see_what_they_are_meant_to() {
    assert!(imports_ipc(r#"import { invoke } from "@tauri-apps/api/core";"#));
    assert!(imports_ipc(r#"import { invoke, convertFileSrc } from "@tauri-apps/api/core";"#));
    assert!(imports_ipc(r#"  import { listen } from "@tauri-apps/api/event";"#));
    // Asset URLs and the window are this shell's own business, not commands.
    assert!(!imports_ipc(r#"import { convertFileSrc } from "@tauri-apps/api/core";"#));
    assert!(!imports_ipc(r#"import { getCurrentWindow } from "@tauri-apps/api/window";"#));

    assert_eq!(
        called_commands(r#"call("set_volume", { volume }); call<Array<Track>>( "list_tracks"); recall("no")"#),
        vec!["set_volume", "list_tracks"]
    );
    assert!(registered_commands().contains("set_volume"));
}
