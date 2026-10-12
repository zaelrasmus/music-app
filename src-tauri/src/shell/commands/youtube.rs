use tauri::State;

use crate::db::Db;
use crate::paths::AppPaths;
use crate::providers::Provider;
use crate::youtube::{Artist, SearchResult};

#[tauri::command]
pub async fn search_provider(
    paths: State<'_, AppPaths>,
    provider: Provider,
    query: String,
    limit: Option<u32>,
) -> Result<Vec<SearchResult>, String> {
    crate::youtube::search_provider(&paths, provider, query, limit).await
}

#[tauri::command]
pub async fn track_artists(
    paths: State<'_, AppPaths>,
    db: State<'_, Db>,
    url: String,
) -> Result<Vec<Artist>, String> {
    crate::youtube::track_artists(&paths, &db.pool, url).await
}

#[tauri::command]
pub async fn save_remote_track(db: State<'_, Db>, result: SearchResult) -> Result<i64, String> {
    crate::youtube::save_remote_track(&db.pool, result).await
}

#[tauri::command]
pub async fn save_remote_tracks(
    db: State<'_, Db>,
    results: Vec<SearchResult>,
) -> Result<Vec<i64>, String> {
    crate::youtube::save_remote_tracks(&db.pool, results).await
}

#[tauri::command]
pub async fn search_yt_music(
    paths: State<'_, AppPaths>,
    query: String,
    limit: Option<u32>,
) -> Result<Vec<SearchResult>, String> {
    crate::youtube::search_yt_music(&paths, query, limit).await
}
