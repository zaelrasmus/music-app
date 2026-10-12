use tauri::State;

use crate::db::Db;
use crate::paths::AppPaths;

#[tauri::command]
pub async fn track_waveform(
    db: State<'_, Db>,
    paths: State<'_, AppPaths>,
    track_id: i64,
) -> Result<Option<Vec<u8>>, String> {
    crate::waveform::track_waveform(&db.pool, &paths, track_id).await
}
