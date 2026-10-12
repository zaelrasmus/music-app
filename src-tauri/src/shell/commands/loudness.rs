use tauri::State;

use music_core::audio_cache::AudioCache;
use music_core::db::Db;
use music_core::paths::AppPaths;

#[tauri::command]
pub async fn measure_track(
    paths: State<'_, AppPaths>,
    db: State<'_, Db>,
    cache: State<'_, AudioCache>,
    track_id: i64,
) -> Result<Option<f32>, String> {
    music_core::loudness::measure_track(&paths, &db.pool, &cache, track_id).await
}

#[tauri::command]
pub async fn measured_track_ids(db: State<'_, Db>) -> Result<Vec<i64>, String> {
    music_core::loudness::measured_track_ids(&db.pool).await
}
