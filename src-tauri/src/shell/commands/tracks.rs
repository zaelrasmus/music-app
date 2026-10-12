use tauri::State;

use crate::covers::CoverStore;
use crate::db::Db;
use crate::events::Events;
use crate::paths::AppPaths;
use crate::scanner::{ScanLock, ScanSummary};
use crate::tracks::{ArtistLink, FileTags, Track};

#[tauri::command]
pub async fn artist_link(db: State<'_, Db>, track_id: i64) -> Result<ArtistLink, String> {
    crate::tracks::artist_link_for(&db.pool, track_id).await
}

#[tauri::command]
pub async fn list_tracks(db: State<'_, Db>) -> Result<Vec<Track>, String> {
    crate::tracks::list_tracks(&db.pool).await
}

#[tauri::command]
pub async fn track_details(db: State<'_, Db>, track_id: i64) -> Result<Option<Track>, String> {
    crate::tracks::track_details(&db.pool, track_id).await
}

#[tauri::command]
pub async fn recently_played(db: State<'_, Db>, limit: Option<u32>) -> Result<Vec<Track>, String> {
    crate::tracks::recently_played(&db.pool, limit).await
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
    crate::tracks::set_in_library(&paths, &events, &db.pool, &covers, track_id, in_library).await
}

#[tauri::command]
pub async fn rescan_library(
    events: State<'_, Events>,
    db: State<'_, Db>,
    lock: State<'_, ScanLock>,
    covers: State<'_, CoverStore>,
) -> Result<Option<ScanSummary>, String> {
    crate::tracks::rescan_library(&events, &db.pool, &lock, &covers).await
}

#[tauri::command]
pub async fn track_file_tags(db: State<'_, Db>, track_id: i64) -> Result<Option<FileTags>, String> {
    crate::tracks::track_file_tags(&db.pool, track_id).await
}

#[tauri::command]
pub async fn update_track_metadata(
    db: State<'_, Db>,
    track_id: i64,
    title: String,
    artist: Option<String>,
    album: Option<String>,
) -> Result<(), String> {
    crate::tracks::update_track_metadata(&db.pool, track_id, title, artist, album).await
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
    crate::tracks::set_many_in_library(&paths, &events, &db.pool, &covers, track_ids, in_library)
        .await
}

#[tauri::command]
pub async fn filed_remote_ids(
    db: State<'_, Db>,
    provider: crate::providers::Provider,
    remote_ids: Vec<String>,
) -> Result<Vec<String>, String> {
    crate::tracks::filed_remote_ids(&db.pool, provider, remote_ids).await
}

#[tauri::command]
pub async fn set_many_artists(
    db: State<'_, Db>,
    track_ids: Vec<i64>,
    artist: Option<String>,
) -> Result<usize, String> {
    crate::tracks::set_many_artists(&db.pool, track_ids, artist).await
}
