use tauri::State;

use crate::covers::CoverStore;
use crate::db::Db;

#[tauri::command]
pub fn cover_dir(covers: State<'_, CoverStore>) -> String {
    crate::covers::cover_dir(&covers)
}

#[tauri::command]
pub async fn set_playlist_cover(
    db: State<'_, Db>,
    covers: State<'_, CoverStore>,
    playlist_id: i64,
    path: String,
) -> Result<(), String> {
    crate::covers::set_playlist_cover(&db.pool, &covers, playlist_id, path).await
}

#[tauri::command]
pub async fn clear_playlist_cover(db: State<'_, Db>, playlist_id: i64) -> Result<(), String> {
    crate::covers::clear_playlist_cover(&db.pool, playlist_id).await
}
