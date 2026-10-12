use tauri::State;

use music_core::audio_cache::{AudioCache, CacheStats};
use music_core::db::Db;
use music_core::preferences::Preferences;

// A `Result` that never fails, here and below: Tauri only lets an async
// command borrow managed state if it returns one.

/// How much disk the cache is using, and its ceiling.
#[tauri::command]
pub async fn audio_cache_stats(cache: State<'_, AudioCache>) -> Result<CacheStats, String> {
    Ok(cache.stats())
}

#[tauri::command]
pub async fn set_audio_cache_limit(
    limit_bytes: u64,
    cache: State<'_, AudioCache>,
    preferences: State<'_, Preferences>,
) -> Result<CacheStats, String> {
    Ok(music_core::audio_cache::set_audio_cache_limit(&cache, &preferences, limit_bytes))
}

#[tauri::command]
pub async fn clear_audio_cache(cache: State<'_, AudioCache>) -> Result<CacheStats, String> {
    Ok(music_core::audio_cache::clear_audio_cache(&cache))
}

#[tauri::command]
pub async fn cached_track_ids(
    db: State<'_, Db>,
    cache: State<'_, AudioCache>,
) -> Result<Vec<i64>, String> {
    music_core::audio_cache::cached_track_ids(&db.pool, &cache).await
}
