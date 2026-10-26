//! The library transfer group (odd/tasks/library-transfer.md T5): one method
//! per desktop command in `src-tauri/src/shell/commands/transfer.rs`. Each
//! calls the same `music_core::transfer` function with the same arguments;
//! records copy the core's summaries field by field, destructured so a new
//! core field fails the build here rather than going missing.
//!
//! The core reads and writes plain paths. Kotlin passes files in its own
//! cache folder and copies them to and from the document the user picked.
//!
//! Every method blocks the calling thread on the core's runtime (database
//! and disk), so Kotlin calls them off the main thread.

use std::future::Future;
use std::path::Path;

use music_core::transfer;

use crate::{failed, Core, FfiError};

fn block_on<T>(future: impl Future<Output = Result<T, String>>) -> Result<T, FfiError> {
    music_core::runtime::handle().block_on(future).map_err(failed)
}

// --- records -----------------------------------------------------------------

/// `transfer::ExportSummary`: what went into the file.
#[derive(uniffi::Record)]
pub struct ExportSummary {
    pub tracks: u64,
    pub playlists: u64,
    /// Local files left out, because v1 carries remote tracks only.
    pub skipped_local: u64,
}

impl From<transfer::ExportSummary> for ExportSummary {
    fn from(s: transfer::ExportSummary) -> Self {
        let transfer::ExportSummary {
            tracks,
            playlists,
            skipped_local,
        } = s;
        Self {
            tracks: tracks as u64,
            playlists: playlists as u64,
            skipped_local: skipped_local as u64,
        }
    }
}

/// `transfer::ImportSummary`: what an import added and replaced.
#[derive(uniffi::Record)]
pub struct ImportSummary {
    pub tracks_added: u64,
    pub tracks_updated: u64,
    pub playlists_created: u64,
    pub playlists_replaced: u64,
    /// Local files the exporting device left out.
    pub skipped_local: u64,
}

impl From<transfer::ImportSummary> for ImportSummary {
    fn from(s: transfer::ImportSummary) -> Self {
        let transfer::ImportSummary {
            tracks_added,
            tracks_updated,
            playlists_created,
            playlists_replaced,
            skipped_local,
        } = s;
        Self {
            tracks_added: tracks_added as u64,
            tracks_updated: tracks_updated as u64,
            playlists_created: playlists_created as u64,
            playlists_replaced: playlists_replaced as u64,
            skipped_local: skipped_local as u64,
        }
    }
}

#[uniffi::export]
impl Core {
    /// Writes the whole library (remote tracks and every playlist) to `path`.
    pub fn export_library(&self, path: String) -> Result<ExportSummary, FfiError> {
        block_on(transfer::export_library(
            &self.pool,
            &self.covers,
            Path::new(&path),
        ))
        .map(Into::into)
    }

    /// Writes one playlist and its tracks to `path`.
    pub fn export_playlist(&self, playlist_id: i64, path: String) -> Result<ExportSummary, FfiError> {
        block_on(transfer::export_playlist(
            &self.pool,
            &self.covers,
            playlist_id,
            Path::new(&path),
        ))
        .map(Into::into)
    }

    /// Merges the export at `path` into the library; a playlist with the same
    /// sync id is replaced. A rejected file changes nothing.
    pub fn import_library_file(&self, path: String) -> Result<ImportSummary, FfiError> {
        block_on(transfer::import_file(
            &self.pool,
            &self.covers,
            Path::new(&path),
        ))
        .map(Into::into)
    }
}
