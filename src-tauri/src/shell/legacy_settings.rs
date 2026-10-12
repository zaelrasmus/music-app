//! One-time hand-over of domain settings from the frontend's old store.
//!
//! The frontend kept its preferences in `settings.json` through
//! tauri-plugin-store (`new LazyStore("settings.json")`). The core owns the
//! domain ones now, so at startup their values are copied into its `settings`
//! table -- once ever; [`music_core::settings::import_legacy`] keeps the marker.
//!
//! The file is only read. The frontend still uses it until it switches to the
//! core, so nothing here sets, saves or closes the store.

use tauri::{AppHandle, Runtime};
use tauri_plugin_store::StoreExt;

use music_core::db::Db;

/// The path the frontend's `LazyStore` was given. Both sides hand it to the
/// plugin, which resolves it against the app data directory.
const STORE: &str = "settings.json";

/// Imports the old store's entries into the core, if there are any.
///
/// Never fails: every problem is logged and startup carries on with whatever
/// the core already holds. A missing or empty store imports nothing and leaves
/// the marker unset, so values the frontend writes before it switches over are
/// still picked up on a later launch -- and an unreadable file, which the plugin
/// also reports as empty, is not mistaken for "nothing to import" forever.
pub fn import<R: Runtime>(app: &AppHandle<R>, db: &Db) {
    let path = match tauri_plugin_store::resolve_store_path(app, STORE) {
        Ok(path) => path,
        Err(e) => {
            eprintln!("legacy settings: could not resolve {STORE}: {e}");
            return;
        }
    };
    // Checked first because opening a store that does not exist registers an
    // empty one, which the plugin then writes out on exit.
    if !path.exists() {
        eprintln!("legacy settings: no {} to import", path.display());
        return;
    }

    // `store` returns the instance the frontend will share, loaded with the
    // same defaults a bare `LazyStore` asks for.
    let entries = match app.store(STORE) {
        Ok(store) => store.entries(),
        Err(e) => {
            eprintln!("legacy settings: could not open {}: {e}", path.display());
            return;
        }
    };
    if entries.is_empty() {
        eprintln!("legacy settings: {} holds nothing to import", path.display());
        return;
    }

    match tauri::async_runtime::block_on(music_core::settings::import_legacy(&db.pool, entries)) {
        Ok(report) => eprintln!("legacy settings: {report:?}"),
        Err(e) => eprintln!("legacy settings: {e}"),
    }
}
