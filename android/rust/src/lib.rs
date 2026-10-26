//! The Android app's bridge to music-core, exported to Kotlin through UniFFI.
//!
//! A thin adapter: every function forwards to the same domain functions the
//! Tauri shell calls, with no domain logic of its own. For now it carries
//! native init, every core event (`events`), the player group (`player`), the
//! library group (`library`: folders, tracks, tags, search), the playlists
//! group (`playlists`: playlists and provider collections), the discover
//! group (`discover`: provider search, saving results, radio), the
//! downloads group (`downloads`: the download queue, its folders and the
//! audio cache) and the app-wide group (`app`: cover folder and playlist
//! covers, settings, decoder status) and the transfer group (`transfer`:
//! exporting and importing the library as a file). Lyrics, loudness,
//! waveform and inference wait for later (odd/tasks/android-app.md D1).

use std::fmt;
use std::path::PathBuf;
use std::sync::Arc;

use music_core::player::{PlayerCommand, PlayerHandle};

mod app;
mod discover;
mod downloads;
mod events;
mod library;
mod native_init;
mod player;
mod playlists;
mod transfer;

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
    cache_dir: music_core::download_dir::CacheDir,
    /// Set once the saved cache limit and folders are back in place.
    restored: music_core::restore::StorageRestored,
    preferences: music_core::preferences::Preferences,
    /// The download queue; its worker holds a clone.
    downloads: music_core::downloads::Downloads,
    audio_cache: music_core::audio_cache::AudioCache,
    scan_lock: music_core::scanner::ScanLock,
    covers: music_core::covers::CoverStore,
    /// Where the core announces everything outside the player.
    events: music_core::events::Events,
    player: PlayerHandle,
    /// Autoplay, wrapped around the player's events.
    radio: music_core::autoplay::Radio,
}

#[uniffi::export]
impl Core {
    /// Opens (or creates) the database under `data_dir`, starts the player and
    /// puts back its saved settings and the last session's track.
    ///
    /// `default_download_dir` is where downloads go until the listener picks
    /// a folder; `None` keeps the core's own default inside `data_dir`, which
    /// no other app can see on Android (T10a).
    ///
    /// `quickjs` is the QuickJS binary yt-dlp should solve YouTube's
    /// challenges with; how yt-dlp is told is the core's business (T15a).
    ///
    /// Blocks: called once, at startup, from a thread the runtime does not own.
    #[uniffi::constructor]
    pub fn new(
        data_dir: String,
        ffmpeg: Option<String>,
        yt_dlp: Option<String>,
        quickjs: Option<String>,
        default_download_dir: Option<String>,
        listener: Arc<dyn Listener>,
    ) -> Result<Arc<Self>, FfiError> {
        let rt = music_core::runtime::handle();
        let data_dir = PathBuf::from(data_dir);
        let ffmpeg = ffmpeg.map(PathBuf::from);
        let yt_dlp = yt_dlp.map(PathBuf::from);
        let db = rt
            .block_on(music_core::db::init(&data_dir))
            .map_err(|e| failed(e))?;
        let pool = db.pool.clone();
        let preferences = rt.block_on(music_core::preferences::Preferences::load(pool.clone()));
        let settings = preferences.get();
        // The same tools the player is given, for everything else that runs
        // them (collections, search, stations, downloads, covers): nothing on
        // Android is where `sidecar::resolve` would search (T8a).
        let mut paths = music_core::paths::AppPaths::new(data_dir.clone())
            .with_tool_paths(ffmpeg.clone(), yt_dlp);
        if let Some(dir) = default_download_dir {
            paths = paths.with_default_download_dir(PathBuf::from(dir));
        }
        if let Some(quickjs) = quickjs {
            paths = paths.with_js_runtime(music_core::sidecar::JsRuntime::QuickJs(PathBuf::from(
                quickjs,
            )));
        }
        // The player's yt-dlp carries the same JS runtime as everything else's.
        let yt_dlp = music_core::sidecar::YtDlp::resolve(&paths).ok();
        // Empty until the saved choices are restored below; until then
        // `resolve` answers with the default. Handles: the commands change
        // them and the download worker reads them, so both see one choice.
        let download_dir = music_core::download_dir::DownloadDir::default();
        let cache_dir = music_core::download_dir::CacheDir::default();
        let events: music_core::events::Events = Arc::new(events::Sink(listener.clone()));
        // The download queue, and below its one worker; the player's caching
        // notices revise the same snapshot.
        let (downloads, doorbell) = music_core::downloads::Downloads::new(events.clone());
        // Disposable copies of streamed audio, one instance shared by the
        // player and the cache commands. The core's default folder, under
        // `data_dir` (app-private storage on Android), as on desktop.
        let audio_cache = music_core::audio_cache::AudioCache::new(
            music_core::download_dir::default_cache_dir(&paths),
        );
        // Same place as the desktop's: referenced by id from the database.
        let covers = music_core::covers::CoverStore::new(data_dir.join("covers"));
        // Drains the queue one track at a time for as long as the app runs.
        // The lock is the worker's alone, as on desktop.
        music_core::downloads::spawn_worker(
            downloads.clone(),
            music_core::download::Downloader {
                paths: paths.clone(),
                lock: music_core::download::DownloadLock::new(),
                chosen: download_dir.clone(),
                events: events.clone(),
                pool: pool.clone(),
                covers: covers.clone(),
            },
            doorbell,
        );
        // Reclaims covers nothing points at any more, once, in the background,
        // as on desktop. Safe at startup because nothing fetches a cover yet:
        // the only writers are keeping a track and finishing a download, both
        // of which need a listener. The count is not reported, as on desktop;
        // the scan's own sweep reports in its summary.
        {
            let (pool, covers) = (pool.clone(), covers.clone());
            music_core::runtime::spawn(async move {
                let _ = music_core::scanner::sweep_covers(&pool, &covers).await;
            });
        }
        // As the desktop's composition root: autoplay sits in front of what
        // the player reports to, takes its stations from the providers and
        // announces its status through `events`.
        let radio = music_core::autoplay::Radio::new(
            Arc::new(music_core::autoplay::Providers {
                paths: paths.clone(),
                pool: pool.clone(),
            }),
            preferences.clone(),
            Some(events.clone()),
        );
        // Inside the runtime: the coordinator spawns its task from here.
        let player = rt.block_on(async {
            music_core::player::spawn_with_preferences(
                radio.wrap(events::Bridge {
                    listener: listener.clone(),
                    downloads: downloads.clone(),
                }),
                pool.clone(),
                ffmpeg.clone(),
                yt_dlp.clone(),
                Some(audio_cache.clone()),
                music_core::device_watch::ActiveOutput::default(),
                preferences.clone(),
            )
        });
        radio.attach(player.clone());
        // As the desktop's composition root does, right after the spawn and
        // before Kotlin holds the handle, so nothing it sends can be
        // overtaken. Only fails if the coordinator is already gone; the
        // desktop logs and carries on, and here the log is the error event.
        if let Err(e) = music_core::restore::player(&player, &settings) {
            listener.on_error(format!("could not restore the player settings: {e}"));
        }
        // The saved cache limit and folders, in the background as on desktop;
        // the folder commands wait for it.
        let restored = music_core::restore::StorageRestored::default();
        {
            let (paths, pool, preferences) = (paths.clone(), pool.clone(), preferences.clone());
            let (download_dir, cache_dir, audio_cache, restored) = (
                download_dir.clone(),
                cache_dir.clone(),
                audio_cache.clone(),
                restored.clone(),
            );
            music_core::runtime::spawn(async move {
                music_core::restore::storage(
                    &paths,
                    &pool,
                    &preferences,
                    &download_dir,
                    &cache_dir,
                    &audio_cache,
                    &restored,
                )
                .await;
            });
        }
        Ok(Arc::new(Self {
            pool,
            paths,
            download_dir,
            cache_dir,
            restored,
            preferences,
            downloads,
            audio_cache,
            scan_lock: music_core::scanner::ScanLock::new(),
            covers,
            events,
            player,
            radio,
        }))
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
