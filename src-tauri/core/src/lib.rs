//! The music player's core: library, playback, queue, downloads, providers.
//!
//! UI-agnostic on purpose, and a separate package so the compiler holds that
//! line -- nothing here may depend on Tauri. Shells (the Tauri webview app
//! today, a Kotlin or native desktop one later) are adapters: they hold this
//! crate's handles, translate their own requests into calls on it, and turn
//! its ports (`events`) into whatever traffic their UI understands.

pub mod artist_page;
pub mod audio_cache;
pub mod collections;
pub mod contract;
pub mod covers;
pub mod db;
pub mod device_watch;
pub mod download_dir;
pub mod radio;
mod placeholder_art;
pub mod download;
pub mod downloads;
#[cfg(test)]
mod ytmusic_probe;
mod engine;
pub mod events;
mod ytmusic;
mod equalizer;
#[cfg(test)]
mod eq_bench;
pub mod eq_presets;
pub mod media_controls;
mod netease;
pub mod now_playing;
pub mod paths;
pub mod history;
pub mod library;
pub mod loudness;
mod lrclib;
pub mod infer;
pub mod lyrics;
mod loudness_sample;
#[cfg(test)]
mod loudness_window;
mod playable;
pub mod playlists;
pub mod player;
pub mod preferences;
pub mod autoplay;
pub mod providers;
mod queue;
pub mod restore;
pub mod runtime;
pub mod scanner;
pub mod search;
pub mod settings;
pub mod sidecar;
mod soundcloud;
mod stream_urls;
pub mod tags;
mod transcode;
pub mod tracks;
pub mod transfer;
pub mod updater;
pub mod visualizer;
pub mod waveform;
pub mod youtube;
