//! The webview's entry points into the core.
//!
//! Each command here pulls what it needs out of Tauri's managed state and hands
//! it to the domain function that does the work. The SQL, the validation and the
//! orchestration stay with the domain, so a different shell can call the same
//! functions without a Tauri app to extract them from.

pub mod collections;
pub mod infer;
pub mod library;
pub mod playlists;
pub mod providers;
pub mod search;
pub mod tags;
pub mod tracks;
