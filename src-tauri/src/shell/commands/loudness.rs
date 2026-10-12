use tauri::State;

use crate::audio_cache::AudioCache;
use crate::db::Db;
use crate::paths::AppPaths;

#[tauri::command]
pub async fn measure_track(
    paths: State<'_, AppPaths>,
    db: State<'_, Db>,
    cache: State<'_, AudioCache>,
    track_id: i64,
) -> Result<Option<f32>, String> {
    crate::loudness::measure_track(&paths, &db.pool, &cache, track_id).await
}

#[tauri::command]
pub async fn measured_track_ids(db: State<'_, Db>) -> Result<Vec<i64>, String> {
    crate::loudness::measured_track_ids(&db.pool).await
}
