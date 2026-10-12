use tauri::State;

use music_core::covers::CoverStore;
use music_core::db::Db;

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
