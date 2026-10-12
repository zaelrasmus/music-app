use tauri::State;

use crate::db::Db;
use crate::paths::AppPaths;
use crate::radio::Station;

#[tauri::command]
pub async fn station_for(
    paths: State<'_, AppPaths>,
    db: State<'_, Db>,
    track_id: i64,
    exclude: Vec<i64>,
) -> Result<Station, String> {
    crate::radio::station_for(&paths, &db.pool, track_id, exclude).await
}
