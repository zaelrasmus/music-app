//! The Tauri shell: everything that turns the core's reports into webview
//! traffic.
//!
//! The core says *what happened* through ports such as [`music_core::events`] and
//! [`music_core::player::PlayerEvents`]; this layer decides *how the window hears
//! about it*. Kept in its own directory so the boundary is a place you can
//! point at, and so `tests/architecture.rs` -- which scans the top-level
//! modules only -- treats it as the adapter layer it is.

pub mod commands;
pub mod data_override;
// Only a development build keeps its data apart; see the module.
#[cfg(debug_assertions)]
pub mod dev_data;
pub mod events;
pub mod legacy_settings;
pub mod visualizer;
