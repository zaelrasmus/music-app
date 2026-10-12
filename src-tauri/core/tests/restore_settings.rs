//! Putting the saved settings back at startup, and saving the storage ones.
//!
//! Restoring used to be the frontend's job: it read its own store and pushed
//! every value at launch. The core does it now, so any shell starts from the
//! same place -- and restoring must not itself rewrite what it restores.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use music_core::audio_cache::AudioCache;
use music_core::download_dir::{self, CacheDir, DownloadDir};
use music_core::paths::AppPaths;
use music_core::player::{
    self, PlayerCommand, PlayerEvents, PlayerProgress, PlayerStatus, QueueState, RepeatMode,
};
use music_core::preferences::Preferences;
use music_core::restore;
use music_core::settings::{self, Setting, Settings};
use sqlx::SqlitePool;

#[derive(Clone, Default)]
struct Recorder(Arc<Mutex<Vec<PlayerStatus>>>, Arc<Mutex<Vec<PlayerProgress>>>);

impl PlayerEvents for Recorder {
    fn state(&self, status: PlayerStatus) {
        self.0.lock().unwrap().push(status);
    }
    fn progress(&self, progress: PlayerProgress) {
        self.1.lock().unwrap().push(progress);
    }
    fn error(&self, _message: String) {}
    fn caching(&self, _track_id: i64, _title: Option<String>) {}
    fn queue(&self, _queue: QueueState) {}
    fn ended(&self) {}
}

impl Recorder {
    async fn wait_for_states(&self, count: usize) -> PlayerStatus {
        for _ in 0..500 {
            if let Some(last) = {
                let states = self.0.lock().unwrap();
                (states.len() >= count).then(|| states.last().cloned()).flatten()
            } {
                return last;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("expected {count} state emissions");
    }
}

/// A data directory, its database, and the folder the tests can choose.
async fn base(name: &str) -> (PathBuf, SqlitePool) {
    let dir = std::env::temp_dir().join(format!("music-app-restore-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("data")).unwrap();
    std::fs::create_dir_all(dir.join("chosen")).unwrap();
    let pool = music_core::db::init(&dir.join("data")).await.unwrap().pool;
    (dir, pool)
}

async fn rows(pool: &SqlitePool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM settings")
        .fetch_one(pool)
        .await
        .unwrap()
}

fn ffmpeg() -> Option<PathBuf> {
    music_core::sidecar::staged_for_tests(music_core::sidecar::Tool::Ffmpeg)
}

#[tokio::test]
async fn the_player_comes_back_the_way_it_was_left() {
    let (_dir, pool) = base("player").await;
    for setting in [
        Setting::Volume(0.35),
        Setting::Muted(true),
        Setting::Repeat(RepeatMode::One),
        Setting::Shuffle(true),
        Setting::VolumeCeilingDb(-6.0),
        Setting::NormalizeLoudness(true),
        Setting::TargetLufs(-18.0),
        Setting::Gapless(false),
        Setting::TrimSilence(false),
    ] {
        settings::save(&pool, setting).await.unwrap();
    }
    let saved_rows = rows(&pool).await;

    let preferences = Preferences::load(pool.clone()).await;
    let recorder = Recorder::default();
    let handle = player::spawn_with_preferences(
        recorder.clone(),
        pool.clone(),
        ffmpeg(),
        None,
        None,
        Default::default(),
        preferences.clone(),
    );

    let sent = restore::player(&handle, &preferences.get()).unwrap();
    let status = recorder.wait_for_states(sent).await;

    assert_eq!(status.volume, 0.35);
    assert!(status.muted, "muted is restored after the volume, which unmutes");
    assert_eq!(status.repeat, RepeatMode::One);
    assert!(status.shuffle);
    assert_eq!(status.volume_ceiling_db, -6.0);
    assert!(status.normalize);
    assert_eq!(status.target_lufs, -18.0);
    assert!(!status.gapless);
    assert!(!status.trim_silence);

    preferences.flush().await;
    assert_eq!(settings::load(&pool).await, preferences.get());
    assert_eq!(rows(&pool).await, saved_rows, "restoring rewrote nothing");
}

#[test]
fn only_a_complete_equaliser_curve_is_restored() {
    let bands = restore::BAND_COUNT;
    let with = |gains: Option<Vec<f64>>| Settings {
        equalizer_gains: gains,
        ..Settings::default()
    };

    assert_eq!(restore::equalizer_curve(&with(None)), None, "the engine starts flat");
    assert_eq!(
        restore::equalizer_curve(&with(Some(vec![1.0; bands - 1]))),
        None,
        "a curve for a different band layout would be applied to the wrong bands"
    );
    assert_eq!(
        restore::equalizer_curve(&with(Some(vec![2.5; bands]))),
        Some(vec![2.5_f32; bands])
    );
}

#[tokio::test]
async fn a_chosen_download_folder_is_saved_and_a_rejected_one_is_not() {
    let (dir, pool) = base("download-folder").await;
    let paths = AppPaths::new(dir.join("data"));
    let chosen = DownloadDir::default();
    let preferences = Preferences::load(pool.clone()).await;
    let folder = dir.join("chosen").to_string_lossy().into_owned();

    download_dir::set_download_folder(&paths, &pool, &chosen, &preferences, Some(folder.clone()))
        .await
        .unwrap();
    preferences.flush().await;
    assert_eq!(settings::load(&pool).await.download_folder.as_deref(), Some(folder.as_str()));

    let missing = dir.join("not-there").to_string_lossy().into_owned();
    assert!(download_dir::set_download_folder(&paths, &pool, &chosen, &preferences, Some(missing))
        .await
        .is_err());
    preferences.flush().await;
    assert_eq!(
        settings::load(&pool).await.download_folder.as_deref(),
        Some(folder.as_str()),
        "a rejected folder does not replace the saved choice"
    );
}

#[tokio::test]
async fn a_chosen_cache_folder_is_saved() {
    let (dir, pool) = base("cache-folder").await;
    let paths = AppPaths::new(dir.join("data"));
    let cache = AudioCache::new(dir.join("data").join("cache").join("audio"));
    let preferences = Preferences::load(pool.clone()).await;
    let folder = dir.join("chosen").to_string_lossy().into_owned();

    download_dir::set_cache_folder(
        &paths,
        &pool,
        &CacheDir::default(),
        &cache,
        &preferences,
        Some(folder.clone()),
    )
    .await
    .unwrap();
    preferences.flush().await;
    assert_eq!(settings::load(&pool).await.cache_folder.as_deref(), Some(folder.as_str()));
}

#[tokio::test]
async fn the_cache_limit_is_saved_as_the_cache_accepted_it() {
    let (dir, pool) = base("cache-limit").await;
    let cache = AudioCache::new(dir.join("data").join("cache").join("audio"));
    let preferences = Preferences::load(pool.clone()).await;

    let stats = music_core::audio_cache::set_audio_cache_limit(&cache, &preferences, 1);
    preferences.flush().await;

    assert!(stats.limit_bytes > 1, "the cache has a floor");
    assert_eq!(settings::load(&pool).await.audio_cache_limit_bytes, stats.limit_bytes);
}

#[tokio::test]
async fn storage_is_restored_and_a_missing_folder_falls_back_without_forgetting_it() {
    let (dir, pool) = base("storage").await;
    let paths = AppPaths::new(dir.join("data"));
    let gone = dir.join("unplugged-drive").to_string_lossy().into_owned();
    let cached_in = dir.join("chosen").to_string_lossy().into_owned();
    settings::save(&pool, Setting::DownloadFolder(Some(gone.clone()))).await.unwrap();
    settings::save(&pool, Setting::CacheFolder(Some(cached_in.clone()))).await.unwrap();
    settings::save(&pool, Setting::AudioCacheLimitBytes(512 * 1024 * 1024)).await.unwrap();

    let preferences = Preferences::load(pool.clone()).await;
    let downloads = DownloadDir::default();
    let cache_dir = CacheDir::default();
    let cache = AudioCache::new(dir.join("data").join("cache").join("audio"));

    let restored = restore::StorageRestored::default();
    restore::storage(&paths, &pool, &preferences, &downloads, &cache_dir, &cache, &restored).await;
    preferences.flush().await;

    assert_eq!(downloads.get(), None, "a folder that is not there falls back to the default");
    assert!(cache_dir.get().is_some(), "the chosen cache folder is in use");
    assert_eq!(cache.limit(), 512 * 1024 * 1024);

    let saved = settings::load(&pool).await;
    assert_eq!(
        saved.download_folder.as_deref(),
        Some(gone.as_str()),
        "kept, so it is used again once the drive is back"
    );
    assert_eq!(saved.cache_folder.as_deref(), Some(cached_in.as_str()));
}

#[tokio::test]
async fn folder_questions_wait_until_the_saved_folders_are_back() {
    let (dir, pool) = base("gate").await;
    let paths = AppPaths::new(dir.join("data"));
    let preferences = Preferences::load(pool.clone()).await;
    let restored = restore::StorageRestored::default();

    // Not yet: a question answered now would get the default folder and
    // report it as if the saved one were gone.
    let early = tokio::time::timeout(Duration::from_millis(50), restored.wait()).await;
    assert!(early.is_err(), "waited for nothing");

    // Marked even though the saved folder cannot be used: the answer is final.
    settings::save(&pool, Setting::DownloadFolder(Some("Z:/not-there".into()))).await.unwrap();
    restore::storage(
        &paths,
        &pool,
        &preferences,
        &DownloadDir::default(),
        &CacheDir::default(),
        &AudioCache::new(dir.join("data").join("cache").join("audio")),
        &restored,
    )
    .await;

    tokio::time::timeout(Duration::from_secs(1), restored.wait())
        .await
        .expect("answered once the restore finished");
    // And for every later question, not just the first.
    tokio::time::timeout(Duration::from_secs(1), restored.clone().wait())
        .await
        .expect("still answered");
}

#[tokio::test]
async fn the_last_track_comes_back_where_it_was_left() {
    let (_dir, pool) = base("resume").await;
    // Long enough that the resume rule keeps the position rather than
    // starting over: ten minutes in, with plenty left.
    let track: i64 = sqlx::query_scalar(
        "INSERT INTO tracks (source, title, local_path, duration_secs, state)          VALUES ('local', 'Long mix', 'Z:/long-mix.wav', 3600, 'present') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    settings::save(
        &pool,
        Setting::Resume(Some(settings::Resume { track_id: track, position_secs: 600.0 })),
    )
    .await
    .unwrap();
    let saved_rows = rows(&pool).await;

    let preferences = Preferences::load(pool.clone()).await;
    let recorder = Recorder::default();
    let handle = player::spawn_with_preferences(
        recorder.clone(),
        pool.clone(),
        ffmpeg(),
        None,
        None,
        Default::default(),
        preferences.clone(),
    );

    let sent = restore::player(&handle, &preferences.get()).unwrap();
    let status = recorder.wait_for_states(sent).await;

    assert_eq!(status.track_id, Some(track));
    assert_eq!(status.state, music_core::player::PlaybackState::Stopped, "ready, not playing");

    // A shell that starts listening only now still learns where the track
    // was left, not just which track it is.
    let ticks = recorder.1.lock().unwrap().len();
    handle.send(PlayerCommand::RequestPlayerState).unwrap();
    recorder.wait_for_states(sent + 1).await;
    for _ in 0..100 {
        if recorder.1.lock().unwrap().len() > ticks {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let tick = {
        let progress = recorder.1.lock().unwrap();
        assert!(progress.len() > ticks, "asking for the state also reports the position");
        progress.last().cloned().unwrap()
    };
    assert_eq!(tick.track_id, Some(track));
    assert_eq!(tick.position_secs, 600.0);

    preferences.flush().await;
    assert_eq!(rows(&pool).await, saved_rows, "putting it back did not rewrite it");
    assert_eq!(
        settings::load(&pool).await.resume,
        Some(settings::Resume { track_id: track, position_secs: 600.0 })
    );
}
