use tauri::State;

use music_core::db::Db;
use music_core::paths::AppPaths;
use music_core::radio::Station;

#[tauri::command]
pub async fn station_for(
    paths: State<'_, AppPaths>,
    db: State<'_, Db>,
    track_id: i64,
    exclude: Vec<i64>,
) -> Result<Station, String> {
    music_core::radio::station_for(&paths, &db.pool, track_id, exclude).await
}
