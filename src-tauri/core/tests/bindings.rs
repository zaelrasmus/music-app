//! The committed TypeScript contract must match what the core exports today.
//!
//! The frontend reads `src/lib/bindings/` instead of declaring the shapes by
//! hand, so a Rust type that changes without regenerating them would drift
//! silently. Run with `UPDATE_BINDINGS=1` to regenerate after an intended
//! change.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

fn committed_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src/lib/bindings")
}

/// Every `.ts` file in `dir` except `events.ts`, which the app crate owns,
/// with line endings normalised -- git may check them out as CRLF.
fn read_bindings(dir: &Path) -> BTreeMap<String, String> {
    let Ok(entries) = fs::read_dir(dir) else {
        return BTreeMap::new();
    };
    entries
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "ts"))
        .filter(|path| path.file_name().is_some_and(|name| name != "events.ts"))
        .map(|path| {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            let text = fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
            (name, text)
        })
        .collect()
}

#[test]
fn committed_bindings_match_the_core() {
    let committed = committed_dir();

    if std::env::var("UPDATE_BINDINGS").is_ok_and(|value| value == "1") {
        // Stale files of types that no longer exist must go too.
        for name in read_bindings(&committed).keys() {
            fs::remove_file(committed.join(name)).unwrap();
        }
        fs::create_dir_all(&committed).unwrap();
        music_core::contract::export_bindings(&committed).unwrap();
        music_core::artist_page::export_bindings(&committed).unwrap();
        return;
    }

    let fresh = std::env::temp_dir().join(format!("music-core-bindings-{}", std::process::id()));
    let _ = fs::remove_dir_all(&fresh);
    fs::create_dir_all(&fresh).unwrap();
    music_core::contract::export_bindings(&fresh).unwrap();
    music_core::artist_page::export_bindings(&fresh).unwrap();
    let expected = read_bindings(&fresh);
    let _ = fs::remove_dir_all(&fresh);

    let actual = read_bindings(&committed);
    let hint = "src/lib/bindings is stale; rerun with UPDATE_BINDINGS=1 \
                (cargo test -p music-core --test bindings) and commit the result";

    assert_eq!(
        expected.keys().collect::<Vec<_>>(),
        actual.keys().collect::<Vec<_>>(),
        "binding files differ: {hint}"
    );
    for (name, text) in &expected {
        assert_eq!(Some(text), actual.get(name), "{name} differs: {hint}");
    }
}
