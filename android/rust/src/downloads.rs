//! The downloads group (odd/tasks/android-app.md T10): one method per desktop
//! command in `src-tauri/src/shell/commands/{downloads,download,download_dir,
//! audio_cache}.rs`. Each calls the same `music_core` function with the same
//! arguments; records copy the core's types field by field. Download jobs
//! reuse the event bridge's records (`crate::events::DownloadJob` and
//! friends), since `AppEvent::DownloadActivity` carries the same snapshot.
//!
//! The queue's worker, the audio cache and the folder restore are wired in
//! `Core::new`, as in the desktop's composition root. As there, the folder
//! commands wait for that restore first, so they never answer with (or get
//! undone by) a folder the restore is about to replace.
//!
//! Every method that touches the database or the disk blocks the calling
//! thread on the core's runtime, so Kotlin calls them off the main thread.

use std::future::Future;

use music_core::{audio_cache, download, download_dir, downloads};

use crate::events::{CachingTrack, DownloadGroup, DownloadJob};
use crate::{failed, Core, FfiError};

fn block_on<T>(future: impl Future<Output = Result<T, String>>) -> Result<T, FfiError> {
    music_core::runtime::handle().block_on(future).map_err(failed)
}

// --- records -----------------------------------------------------------------

/// `downloads::Activity`: the download panel's snapshot, the same one
/// `AppEvent::DownloadActivity` announces on every change.
#[derive(uniffi::Record)]
pub struct DownloadSnapshot {
    pub jobs: Vec<DownloadJob>,
    pub groups: Vec<DownloadGroup>,
    pub caching: Vec<CachingTrack>,
}

impl From<downloads::Activity> for DownloadSnapshot {
    fn from(a: downloads::Activity) -> Self {
        Self {
            jobs: a.jobs.into_iter().map(Into::into).collect(),
            groups: a.groups.into_iter().map(Into::into).collect(),
            caching: a.caching.into_iter().map(Into::into).collect(),
        }
    }
}

/// `download_dir::FolderReport`.
#[derive(uniffi::Record)]
pub struct FolderReport {
    pub path: String,
    pub is_default: bool,
    /// `None` when the folder could not be read.
    pub used_bytes: Option<u64>,
    pub file_count: u64,
    /// `None` when the platform will not say (the core asks Windows only).
    pub free_bytes: Option<u64>,
}

impl From<download_dir::FolderReport> for FolderReport {
    fn from(r: download_dir::FolderReport) -> Self {
        Self {
            path: r.path,
            is_default: r.is_default,
            used_bytes: r.used_bytes,
            file_count: r.file_count,
            free_bytes: r.free_bytes,
        }
    }
}

/// `download_dir::MoveReport`.
#[derive(uniffi::Record)]
pub struct MoveReport {
    pub moved: u64,
    pub skipped: u64,
    pub failed: u64,
    pub problems: Vec<String>,
}

impl From<download_dir::MoveReport> for MoveReport {
    fn from(r: download_dir::MoveReport) -> Self {
        Self {
            moved: r.moved,
            skipped: r.skipped,
            failed: r.failed,
            problems: r.problems,
        }
    }
}

/// `download_dir::CacheMove`.
#[derive(uniffi::Record)]
pub struct CacheMove {
    pub folder: FolderReport,
    pub moved: u64,
    pub dropped: u64,
}

impl From<download_dir::CacheMove> for CacheMove {
    fn from(m: download_dir::CacheMove) -> Self {
        Self {
            folder: m.folder.into(),
            moved: m.moved,
            dropped: m.dropped,
        }
    }
}

/// `audio_cache::CacheStats`.
#[derive(uniffi::Record)]
pub struct CacheStats {
    pub used_bytes: u64,
    pub limit_bytes: u64,
}

impl From<audio_cache::CacheStats> for CacheStats {
    fn from(s: audio_cache::CacheStats) -> Self {
        Self {
            used_bytes: s.used_bytes,
            limit_bytes: s.limit_bytes,
        }
    }
}

#[uniffi::export]
impl Core {
    // --- downloads (commands/downloads.rs) ------------------------------------

    /// What is queued, running, finished or failed, and what is caching.
    pub fn download_activity(&self) -> DownloadSnapshot {
        self.downloads.snapshot().into()
    }

    /// Queues one saved provider track; the worker downloads it.
    pub fn download_track(&self, track_id: i64) -> Result<(), FfiError> {
        block_on(downloads::download_track(&self.pool, &self.downloads, track_id))
    }

    /// Queues everything in a playlist not already on the device, as one
    /// group; returns how many were queued.
    pub fn download_playlist(&self, playlist_id: i64) -> Result<u64, FfiError> {
        block_on(downloads::download_playlist(&self.pool, &self.downloads, playlist_id))
            .map(|queued| queued as u64)
    }

    /// Drops a job that has not started; a running one is left alone.
    pub fn cancel_download(&self, job_id: u64) {
        downloads::cancel_download(&self.downloads, job_id);
    }

    pub fn clear_finished_downloads(&self) {
        downloads::clear_finished_downloads(&self.downloads);
    }

    // --- download (commands/download.rs) --------------------------------------

    /// Deletes a downloaded file and returns the track to `saved`.
    pub fn delete_download(&self, track_id: i64) -> Result<(), FfiError> {
        block_on(download::delete_download(&self.pool, track_id))
    }

    // --- download_dir (commands/download_dir.rs) ------------------------------

    /// The folder downloads would land in now, measured.
    pub fn download_folder(&self) -> Result<FolderReport, FfiError> {
        block_on(async {
            self.restored.wait().await;
            download_dir::download_folder(&self.paths, &self.download_dir).await
        })
        .map(Into::into)
    }

    /// Chooses where downloads go from now on (`None`: the default), and saves
    /// the choice. Refused if the folder is, holds or sits in a library folder.
    /// Existing files stay where they are: see [`Core::move_downloads`].
    pub fn set_download_folder(&self, path: Option<String>) -> Result<FolderReport, FfiError> {
        block_on(async {
            self.restored.wait().await;
            download_dir::set_download_folder(
                &self.paths,
                &self.pool,
                &self.download_dir,
                &self.preferences,
                path,
            )
            .await
        })
        .map(Into::into)
    }

    /// Moves every downloaded file into the folder now in use.
    pub fn move_downloads(&self) -> Result<MoveReport, FfiError> {
        block_on(async {
            self.restored.wait().await;
            download_dir::move_downloads(&self.paths, &self.pool, &self.download_dir).await
        })
        .map(Into::into)
    }

    /// The folder the streaming cache is using, measured.
    pub fn cache_folder(&self) -> Result<FolderReport, FfiError> {
        block_on(async {
            self.restored.wait().await;
            download_dir::cache_folder(&self.paths, &self.audio_cache).await
        })
        .map(Into::into)
    }

    /// Chooses where cached audio is kept (`None`: the default) and moves what
    /// is already cached there.
    pub fn set_cache_folder(&self, path: Option<String>) -> Result<CacheMove, FfiError> {
        block_on(async {
            self.restored.wait().await;
            download_dir::set_cache_folder(
                &self.paths,
                &self.pool,
                &self.cache_dir,
                &self.audio_cache,
                &self.preferences,
                path,
            )
            .await
        })
        .map(Into::into)
    }

    // --- audio_cache (commands/audio_cache.rs) --------------------------------

    /// How much disk the cache is using, and its ceiling.
    pub fn audio_cache_stats(&self) -> CacheStats {
        self.audio_cache.stats().into()
    }

    /// Changes the ceiling (the core keeps a floor) and saves what it accepted.
    pub fn set_audio_cache_limit(&self, limit_bytes: u64) -> CacheStats {
        audio_cache::set_audio_cache_limit(&self.audio_cache, &self.preferences, limit_bytes).into()
    }

    /// Empties the cache now.
    pub fn clear_audio_cache(&self) -> CacheStats {
        audio_cache::clear_audio_cache(&self.audio_cache).into()
    }

    /// Which saved tracks currently have a cached copy.
    pub fn cached_track_ids(&self) -> Result<Vec<i64>, FfiError> {
        block_on(audio_cache::cached_track_ids(&self.pool, &self.audio_cache))
    }
}
