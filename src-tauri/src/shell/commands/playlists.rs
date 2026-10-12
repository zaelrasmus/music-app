use tauri::State;

use crate::covers::CoverStore;
use crate::db::Db;
use crate::events::Events;
use crate::paths::AppPaths;
use crate::playlists::{AddOutcome, LibraryArtist, Playlist, PlaylistDetail, PlaylistSort};
use crate::search::{Direction, Sort, TagMode};

#[tauri::command]
pub async fn create_playlist(db: State<'_, Db>, name: String) -> Result<Playlist, String> {
    crate::playlists::create_playlist(&db.pool, name).await
}

#[tauri::command]
pub async fn import_playlist(
    db: State<'_, Db>,
    name: String,
    source: crate::providers::Provider,
    source_url: String,
    track_ids: Vec<i64>,
) -> Result<Playlist, String> {
    crate::playlists::import_playlist(&db.pool, name, source, source_url, track_ids).await
}

#[tauri::command]
pub async fn rename_playlist(
    db: State<'_, Db>,
    playlist_id: i64,
    name: String,
) -> Result<(), String> {
    crate::playlists::rename_playlist(&db.pool, playlist_id, name).await
}

#[tauri::command]
pub async fn delete_playlist(db: State<'_, Db>, playlist_id: i64) -> Result<(), String> {
    crate::playlists::delete_playlist(&db.pool, playlist_id).await
}

#[tauri::command]
pub async fn list_playlists(
    db: State<'_, Db>,
    sort: Option<PlaylistSort>,
    direction: Option<crate::search::Direction>,
) -> Result<Vec<Playlist>, String> {
    crate::playlists::list_playlists(&db.pool, sort, direction).await
}

#[tauri::command]
pub async fn get_playlist(
    db: State<'_, Db>,
    playlist_id: i64,
    search: Option<String>,
    tag_ids: Option<Vec<i64>>,
    mode: Option<TagMode>,
    sort: Option<Sort>,
    direction: Option<Direction>,
) -> Result<PlaylistDetail, String> {
    crate::playlists::get_playlist(&db.pool, playlist_id, search, tag_ids, mode, sort, direction)
        .await
}

#[tauri::command]
pub async fn add_tracks_to_playlist(
    db: State<'_, Db>,
    playlist_id: i64,
    track_ids: Vec<i64>,
) -> Result<AddOutcome, String> {
    crate::playlists::add_tracks(&db.pool, playlist_id, track_ids).await
}

#[tauri::command]
pub async fn remove_track_from_playlist(
    db: State<'_, Db>,
    playlist_id: i64,
    track_id: i64,
) -> Result<(), String> {
    crate::playlists::remove_track_from_playlist(&db.pool, playlist_id, track_id).await
}

#[tauri::command]
pub async fn reorder_playlist_track(
    db: State<'_, Db>,
    playlist_id: i64,
    track_id: i64,
    new_position: i64,
) -> Result<(), String> {
    crate::playlists::reorder_playlist_track(&db.pool, playlist_id, track_id, new_position).await
}

#[tauri::command]
pub async fn list_library_artists(db: State<'_, Db>) -> Result<Vec<LibraryArtist>, String> {
    crate::playlists::list_library_artists(&db.pool).await
}

#[tauri::command]
pub async fn add_playlist_artist_rule(
    paths: State<'_, AppPaths>,
    db: State<'_, Db>,
    playlist_id: i64,
    label: String,
) -> Result<Playlist, String> {
    crate::playlists::add_playlist_artist_rule(&paths, &db.pool, playlist_id, label).await
}

#[tauri::command]
pub async fn remove_playlist_artist_rule(
    db: State<'_, Db>,
    playlist_id: i64,
    artist_key: String,
) -> Result<Playlist, String> {
    crate::playlists::remove_playlist_artist_rule(&db.pool, playlist_id, artist_key).await
}

#[tauri::command]
pub async fn add_playlist_to_library(
    paths: State<'_, AppPaths>,
    events: State<'_, Events>,
    db: State<'_, Db>,
    covers: State<'_, CoverStore>,
    playlist_id: i64,
) -> Result<usize, String> {
    crate::playlists::add_playlist_to_library(&paths, &events, &db.pool, &covers, playlist_id)
        .await
}

#[tauri::command]
pub async fn mark_playlist_played(db: State<'_, Db>, playlist_id: i64) -> Result<(), String> {
    crate::playlists::mark_playlist_played(&db.pool, playlist_id).await
}
