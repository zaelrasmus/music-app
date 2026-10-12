use tauri::State;

use music_core::db::Db;

#[tauri::command]
pub async fn delete_download(db: State<'_, Db>, track_id: i64) -> Result<(), String> {
    music_core::download::delete_download(&db.pool, track_id).await
}
