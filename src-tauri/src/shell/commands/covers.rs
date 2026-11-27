use tauri::State;

use music_core::covers::CoverStore;
use music_core::db::Db;
use music_core::events::Events;
use music_core::paths::AppPaths;

#[tauri::command]
pub fn cover_dir(covers: State<'_, CoverStore>) -> String {
    music_core::covers::cover_dir(&covers)
}

#[tauri::command]
pub async fn set_playlist_cover(
    db: State<'_, Db>,
    covers: State<'_, CoverStore>,
    playlist_id: i64,
    path: String,
) -> Result<(), String> {
    music_core::covers::set_playlist_cover(&db.pool, &covers, playlist_id, path).await
}

#[tauri::command]
pub async fn clear_playlist_cover(db: State<'_, Db>, playlist_id: i64) -> Result<(), String> {
    music_core::covers::clear_playlist_cover(&db.pool, playlist_id).await
}

/// The new key when a saved track's stored cover was replaced by a larger one.
#[tauri::command]
pub async fn upgrade_track_cover(
    paths: State<'_, AppPaths>,
    events: State<'_, Events>,
    db: State<'_, Db>,
    covers: State<'_, CoverStore>,
    track_id: i64,
) -> Result<Option<String>, String> {
    Ok(music_core::covers::upgrade_for_track(
        (*paths).clone(),
        (*events).clone(),
        db.pool.clone(),
        (*covers).clone(),
        track_id,
    )
    .await)
}
