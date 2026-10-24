//! The Android app's bridge to music-core, exported to Kotlin through UniFFI.
//!
//! A thin adapter: every function forwards to the same domain functions the
//! Tauri shell calls, with no domain logic of its own. For now it carries the
//! surface the Phase 0 spike proved (init, a folder of local files, a YouTube
//! track), every core event (`events`) and the player group (`player`);
//! odd/tasks/android-app.md T7-T11 widen it group by group.

use std::fmt;
use std::path::PathBuf;
use std::sync::Arc;

use music_core::player::{PlayerCommand, PlayerHandle};

mod events;
mod native_init;
mod player;

use events::Listener;

uniffi::setup_scaffolding!();

/// Every core error is a string already; one variant carries it across.
#[derive(Debug, uniffi::Error)]
#[uniffi(flat_error)]
pub enum FfiError {
    Failed(String),
}

impl fmt::Display for FfiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FfiError::Failed(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for FfiError {}

fn failed(e: impl fmt::Display) -> FfiError {
    FfiError::Failed(e.to_string())
}

#[derive(uniffi::Record)]
pub struct TrackInfo {
    pub id: i64,
    pub title: String,
    pub artist: Option<String>,
    pub duration_secs: Option<i64>,
}

/// One lyrics row a provider offered (`music_core::lyrics::Candidate`).
#[derive(uniffi::Record)]
pub struct LyricsCandidate {
    pub id: i64,
    pub provider: String,
    pub title: String,
    pub artist: String,
    pub duration_secs: Option<f64>,
    pub synced: bool,
}

#[derive(uniffi::Object)]
pub struct Core {
    pool: sqlx::SqlitePool,
    paths: music_core::paths::AppPaths,
    download_dir: music_core::download_dir::DownloadDir,
    scan_lock: music_core::scanner::ScanLock,
    covers: music_core::covers::CoverStore,
    /// Where the core announces everything outside the player.
    events: music_core::events::Events,
    player: PlayerHandle,
}

#[uniffi::export]
impl Core {
    /// Opens (or creates) the database under `data_dir`, starts the player and
    /// puts back its saved settings and the last session's track.
    ///
    /// Blocks: called once, at startup, from a thread the runtime does not own.
    #[uniffi::constructor]
    pub fn new(
        data_dir: String,
        ffmpeg: Option<String>,
        yt_dlp: Option<String>,
        listener: Arc<dyn Listener>,
    ) -> Result<Arc<Self>, FfiError> {
        let rt = music_core::runtime::handle();
        let data_dir = PathBuf::from(data_dir);
        let db = rt
            .block_on(music_core::db::init(&data_dir))
            .map_err(|e| failed(e))?;
        let pool = db.pool.clone();
        let preferences = rt.block_on(music_core::preferences::Preferences::load(pool.clone()));
        let settings = preferences.get();
        let events: music_core::events::Events = Arc::new(events::Sink(listener.clone()));
        // The download panel's snapshot, revised by the player's caching
        // notices. Its worker (and the doorbell dropped here) come with the
        // downloads bridge, T10; nothing can enqueue before then.
        let (downloads, _doorbell) = music_core::downloads::Downloads::new(events.clone());
        // Inside the runtime: the coordinator spawns its task from here.
        let player = rt.block_on(async {
            music_core::player::spawn_with_preferences(
                events::Bridge { listener: listener.clone(), downloads },
                pool.clone(),
                ffmpeg.map(PathBuf::from),
                yt_dlp.map(PathBuf::from),
                None,
                music_core::device_watch::ActiveOutput::default(),
                preferences,
            )
        });
        // As the desktop's composition root does, right after the spawn and
        // before Kotlin holds the handle, so nothing it sends can be
        // overtaken. Only fails if the coordinator is already gone; the
        // desktop logs and carries on, and here the log is the error event.
        if let Err(e) = music_core::restore::player(&player, &settings) {
            listener.on_error(format!("could not restore the player settings: {e}"));
        }
        // Same place as the desktop's: referenced by id from the database.
        let covers = music_core::covers::CoverStore::new(data_dir.join("covers"));
        Ok(Arc::new(Self {
            pool,
            paths: music_core::paths::AppPaths::new(data_dir),
            download_dir: music_core::download_dir::DownloadDir::default(),
            scan_lock: music_core::scanner::ScanLock::new(),
            covers,
            events,
            player,
        }))
    }

    /// Saves a YouTube video id as a playable track and returns its id.
    ///
    /// 0.6: the smallest way to get a YouTube track into the database without
    /// a real search, using the same `save_remote_track` a search result
    /// would go through. Metadata beyond the id/URL is left for the resolve
    /// that `play` triggers to fill in (see `stream_urls::remember_credits`
    /// etc. -- unreachable from here, `stream_urls` is a private module).
    /// `duration_secs` stands in for the one a search result carries; nothing
    /// else fills it in, and resuming mid-track needs it (T6). Replaced by the
    /// real search in T9.
    pub fn add_youtube_track(
        &self,
        video_id: String,
        duration_secs: Option<f64>,
    ) -> Result<i64, FfiError> {
        let url = format!("https://www.youtube.com/watch?v={video_id}");
        let result = music_core::youtube::SearchResult {
            provider: music_core::providers::Provider::YouTube,
            remote_id: video_id,
            remote_url: url,
            title: "YouTube track".to_string(),
            channel: None,
            duration_secs,
            view_count: None,
            thumbnail_url: None,
            channel_url: None,
            uploaded_at: None,
            is_live: false,
            artists: Vec::new(),
            collaboration: false,
        };
        music_core::runtime::handle()
            .block_on(music_core::youtube::save_remote_track(&self.pool, result))
            .map_err(failed)
    }

    /// Registers a folder. Already-registered is not an error.
    pub fn add_folder(&self, path: String) -> Result<(), FfiError> {
        let result = music_core::runtime::handle().block_on(music_core::library::add_folder(
            &self.pool,
            &self.paths,
            &self.download_dir,
            path,
        ));
        match result {
            Ok(_) => Ok(()),
            Err(e) if e.contains("already") => Ok(()),
            Err(e) => Err(failed(e)),
        }
    }

    /// Scans every registered folder; returns how many audio files it saw.
    /// Same function as the desktop's `rescan_library` command: progress and
    /// the finish arrive as `AppEvent`s.
    pub fn scan(&self) -> Result<u64, FfiError> {
        let summary = music_core::runtime::handle()
            .block_on(music_core::tracks::rescan_library(
                &self.events,
                &self.pool,
                &self.scan_lock,
                &self.covers,
            ))
            .map_err(failed)?;
        Ok(summary.map(|s| s.scanned).unwrap_or(0))
    }

    pub fn tracks(&self) -> Result<Vec<TrackInfo>, FfiError> {
        let tracks = music_core::runtime::handle()
            .block_on(music_core::tracks::list_tracks(&self.pool))
            .map_err(failed)?;
        Ok(tracks
            .into_iter()
            .map(|t| TrackInfo {
                id: t.id,
                title: t.title,
                artist: t.artist,
                duration_secs: t.duration_secs,
            })
            .collect())
    }

    /// What lrclib and NetEase offer for a track; `query` replaces its tags.
    /// Same function as the desktop's `search_lyrics` command.
    pub fn search_lyrics(
        &self,
        track_id: i64,
        query: Option<String>,
    ) -> Result<Vec<LyricsCandidate>, FfiError> {
        let candidates = music_core::runtime::handle()
            .block_on(music_core::lyrics::search(&self.pool, track_id, query))
            .map_err(failed)?;
        Ok(candidates
            .into_iter()
            .map(|c| LyricsCandidate {
                id: c.id,
                provider: c.provider.to_string(),
                title: c.title,
                artist: c.artist,
                duration_secs: c.duration_secs,
                synced: c.synced,
            })
            .collect())
    }
}

impl Core {
    fn send(&self, command: PlayerCommand) -> Result<(), FfiError> {
        self.player.send(command).map_err(failed)
    }
}

/// Proves a call returns into Kotlin before anything heavier is tried (0.3).
#[uniffi::export]
pub fn core_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}
