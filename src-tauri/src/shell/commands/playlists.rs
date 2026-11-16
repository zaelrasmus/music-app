use tauri::State;

use music_core::covers::CoverStore;
use music_core::db::Db;
use music_core::events::Events;
use music_core::paths::AppPaths;
use music_core::playlists::{AddOutcome, LibraryArtist, Playlist, PlaylistDetail, PlaylistSort};
use music_core::search::{Direction, Sort, TagMode};

#[tauri::command]
pub async fn create_playlist(db: State<'_, Db>, name: String) -> Result<Playlist, String> {
    music_core::playlists::create_playlist(&db.pool, name).await
}

#[tauri::command]
pub async fn import_playlist(
    db: State<'_, Db>,
    name: String,
    source: music_core::providers::Provider,
    source_url: String,
    track_ids: Vec<i64>,
) -> Result<Playlist, String> {
    music_core::playlists::import_playlist(&db.pool, name, source, source_url, track_ids).await
}

#[tauri::command]
pub async fn rename_playlist(
    db: State<'_, Db>,
    playlist_id: i64,
    name: String,
) -> Result<(), String> {
    music_core::playlists::rename_playlist(&db.pool, playlist_id, name).await
}

#[tauri::command]
pub async fn set_playlist_description(
    db: State<'_, Db>,
    playlist_id: i64,
    description: String,
) -> Result<(), String> {
    music_core::playlists::set_playlist_description(&db.pool, playlist_id, description).await
}

#[tauri::command]
pub async fn delete_playlist(db: State<'_, Db>, playlist_id: i64) -> Result<(), String> {
    music_core::playlists::delete_playlist(&db.pool, playlist_id).await
}

#[tauri::command]
pub async fn pin_playlist(db: State<'_, Db>, playlist_id: i64) -> Result<(), String> {
    music_core::playlists::pin_playlist(&db.pool, playlist_id).await
}

#[tauri::command]
pub async fn unpin_playlist(db: State<'_, Db>, playlist_id: i64) -> Result<(), String> {
    music_core::playlists::unpin_playlist(&db.pool, playlist_id).await
}

#[tauri::command]
pub async fn list_playlists(
    db: State<'_, Db>,
    sort: Option<PlaylistSort>,
    direction: Option<music_core::search::Direction>,
) -> Result<Vec<Playlist>, String> {
    music_core::playlists::list_playlists(&db.pool, sort, direction).await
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
    music_core::playlists::get_playlist(&db.pool, playlist_id, search, tag_ids, mode, sort, direction)
        .await
}

#[tauri::command]
pub async fn add_tracks_to_playlist(
    db: State<'_, Db>,
    playlist_id: i64,
    track_ids: Vec<i64>,
) -> Result<AddOutcome, String> {
    music_core::playlists::add_tracks(&db.pool, playlist_id, track_ids).await
}

#[tauri::command]
pub async fn remove_track_from_playlist(
    db: State<'_, Db>,
    playlist_id: i64,
    track_id: i64,
) -> Result<(), String> {
    music_core::playlists::remove_track_from_playlist(&db.pool, playlist_id, track_id).await
}

#[tauri::command]
pub async fn reorder_playlist_track(
    db: State<'_, Db>,
    playlist_id: i64,
    track_id: i64,
    new_position: i64,
) -> Result<(), String> {
    music_core::playlists::reorder_playlist_track(&db.pool, playlist_id, track_id, new_position).await
}

#[tauri::command]
pub async fn list_library_artists(db: State<'_, Db>) -> Result<Vec<LibraryArtist>, String> {
    music_core::playlists::list_library_artists(&db.pool).await
}

#[tauri::command]
pub async fn add_playlist_artist_rule(
    paths: State<'_, AppPaths>,
    db: State<'_, Db>,
    playlist_id: i64,
    label: String,
) -> Result<Playlist, String> {
    music_core::playlists::add_playlist_artist_rule(&paths, &db.pool, playlist_id, label).await
}

#[tauri::command]
pub async fn remove_playlist_artist_rule(
    db: State<'_, Db>,
    playlist_id: i64,
    artist_key: String,
) -> Result<Playlist, String> {
    music_core::playlists::remove_playlist_artist_rule(&db.pool, playlist_id, artist_key).await
}

#[tauri::command]
pub async fn add_playlist_to_library(
    paths: State<'_, AppPaths>,
    events: State<'_, Events>,
    db: State<'_, Db>,
    covers: State<'_, CoverStore>,
    playlist_id: i64,
) -> Result<usize, String> {
    music_core::playlists::add_playlist_to_library(&paths, &events, &db.pool, &covers, playlist_id)
        .await
}

#[tauri::command]
pub async fn mark_playlist_played(db: State<'_, Db>, playlist_id: i64) -> Result<(), String> {
    music_core::playlists::mark_playlist_played(&db.pool, playlist_id).await
}
