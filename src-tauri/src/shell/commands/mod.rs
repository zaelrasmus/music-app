//! The webview's entry points into the core.
//!
//! Each command here pulls what it needs out of Tauri's managed state and hands
//! it to the domain function that does the work. The SQL, the validation and the
//! orchestration stay with the domain, so a different shell can call the same
//! functions without a Tauri app to extract them from.

pub mod artist_page;
pub mod audio_cache;
pub mod collections;
pub mod covers;
pub mod download;
pub mod download_dir;
pub mod downloads;
pub mod eq_presets;
pub mod infer;
pub mod library;
pub mod loudness;
pub mod lyrics;
pub mod player;
pub mod playlists;
pub mod providers;
pub mod radio;
pub mod search;
pub mod settings;
pub mod sidecar;
pub mod tags;
pub mod tracks;
pub mod transfer;
pub mod updater;
pub mod visualizer;
pub mod waveform;
pub mod youtube;
