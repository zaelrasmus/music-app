use tauri::State;

use crate::db::Db;

#[tauri::command]
pub async fn delete_download(db: State<'_, Db>, track_id: i64) -> Result<(), String> {
    crate::download::delete_download(&db.pool, track_id).await
}
