use tauri::State;

use music_core::db::Db;
use music_core::paths::AppPaths;

#[tauri::command]
pub async fn track_waveform(
    db: State<'_, Db>,
    paths: State<'_, AppPaths>,
    track_id: i64,
) -> Result<Option<Vec<u8>>, String> {
    music_core::waveform::track_waveform(&db.pool, &paths, track_id).await
}
