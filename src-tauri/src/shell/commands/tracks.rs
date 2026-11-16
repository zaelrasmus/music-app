use tauri::State;

use music_core::covers::CoverStore;
use music_core::db::Db;
use music_core::events::Events;
use music_core::history::{Play, PlayKind};
use music_core::paths::AppPaths;
use music_core::scanner::{ScanLock, ScanSummary};
use music_core::tracks::{ArtistLink, FileTags, Track};

#[tauri::command]
pub async fn artist_link(db: State<'_, Db>, track_id: i64) -> Result<ArtistLink, String> {
    music_core::tracks::artist_link_for(&db.pool, track_id).await
}

#[tauri::command]
pub async fn list_tracks(db: State<'_, Db>) -> Result<Vec<Track>, String> {
    music_core::tracks::list_tracks(&db.pool).await
}

#[tauri::command]
pub async fn track_details(db: State<'_, Db>, track_id: i64) -> Result<Option<Track>, String> {
    music_core::tracks::track_details(&db.pool, track_id).await
}

#[tauri::command]
pub async fn recently_played(db: State<'_, Db>, limit: Option<u32>) -> Result<Vec<Track>, String> {
    music_core::tracks::recently_played(&db.pool, limit).await
}

/// `before_played_at` and `before_id` are the last play the page holds, both
/// or neither.
#[tauri::command]
pub async fn play_history(
    db: State<'_, Db>,
    limit: u32,
    before_played_at: Option<i64>,
    before_id: Option<i64>,
    source: Option<PlayKind>,
    matching: Option<String>,
) -> Result<Vec<Play>, String> {
    let before = before_played_at.zip(before_id);
    music_core::history::plays(&db.pool, limit, before, source, matching.as_deref()).await
}

#[tauri::command]
pub async fn clear_play_history(db: State<'_, Db>) -> Result<u64, String> {
    music_core::history::clear(&db.pool).await
}

#[tauri::command]
pub async fn set_in_library(
    paths: State<'_, AppPaths>,
    events: State<'_, Events>,
    db: State<'_, Db>,
    covers: State<'_, CoverStore>,
    track_id: i64,
    in_library: bool,
) -> Result<(), String> {
    music_core::tracks::set_in_library(&paths, &events, &db.pool, &covers, track_id, in_library).await
}

#[tauri::command]
pub async fn rescan_library(
    events: State<'_, Events>,
    db: State<'_, Db>,
    lock: State<'_, ScanLock>,
    covers: State<'_, CoverStore>,
) -> Result<Option<ScanSummary>, String> {
    music_core::tracks::rescan_library(&events, &db.pool, &lock, &covers).await
}

#[tauri::command]
pub async fn track_file_tags(db: State<'_, Db>, track_id: i64) -> Result<Option<FileTags>, String> {
    music_core::tracks::track_file_tags(&db.pool, track_id).await
}

#[tauri::command]
pub async fn update_track_metadata(
    db: State<'_, Db>,
    track_id: i64,
    title: String,
    artist: Option<String>,
    album: Option<String>,
) -> Result<(), String> {
    music_core::tracks::update_track_metadata(&db.pool, track_id, title, artist, album).await
}

#[tauri::command]
pub async fn set_many_in_library(
    paths: State<'_, AppPaths>,
    events: State<'_, Events>,
    db: State<'_, Db>,
    covers: State<'_, CoverStore>,
    track_ids: Vec<i64>,
    in_library: bool,
) -> Result<usize, String> {
    music_core::tracks::set_many_in_library(&paths, &events, &db.pool, &covers, track_ids, in_library)
        .await
}

#[tauri::command]
pub async fn filed_remote_ids(
    db: State<'_, Db>,
    provider: music_core::providers::Provider,
    remote_ids: Vec<String>,
) -> Result<Vec<String>, String> {
    music_core::tracks::filed_remote_ids(&db.pool, provider, remote_ids).await
}

#[tauri::command]
pub async fn set_many_artists(
    db: State<'_, Db>,
    track_ids: Vec<i64>,
    artist: Option<String>,
) -> Result<usize, String> {
    music_core::tracks::set_many_artists(&db.pool, track_ids, artist).await
}
