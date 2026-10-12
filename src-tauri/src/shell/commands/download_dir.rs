use tauri::State;

use music_core::audio_cache::AudioCache;
use music_core::db::Db;
use music_core::download_dir::{CacheDir, CacheMove, DownloadDir, FolderReport, MoveReport};
use music_core::paths::AppPaths;
use music_core::preferences::Preferences;
use music_core::restore::StorageRestored;

#[tauri::command]
pub async fn download_folder(
    paths: State<'_, AppPaths>,
    chosen: State<'_, DownloadDir>,
    restored: State<'_, StorageRestored>,
) -> Result<FolderReport, String> {
    restored.wait().await;
    music_core::download_dir::download_folder(&paths, &chosen).await
}

#[tauri::command]
pub async fn set_download_folder(
    paths: State<'_, AppPaths>,
    db: State<'_, Db>,
    chosen: State<'_, DownloadDir>,
    preferences: State<'_, Preferences>,
    path: Option<String>,
    restored: State<'_, StorageRestored>,
) -> Result<FolderReport, String> {
    restored.wait().await;
    music_core::download_dir::set_download_folder(&paths, &db.pool, &chosen, &preferences, path).await
}

#[tauri::command]
pub async fn move_downloads(
    paths: State<'_, AppPaths>,
    db: State<'_, Db>,
    chosen: State<'_, DownloadDir>,
    restored: State<'_, StorageRestored>,
) -> Result<MoveReport, String> {
    restored.wait().await;
    music_core::download_dir::move_downloads(&paths, &db.pool, &chosen).await
}

#[tauri::command]
pub async fn cache_folder(
    paths: State<'_, AppPaths>,
    cache: State<'_, AudioCache>,
    restored: State<'_, StorageRestored>,
) -> Result<FolderReport, String> {
    restored.wait().await;
    music_core::download_dir::cache_folder(&paths, &cache).await
}

#[tauri::command]
pub async fn set_cache_folder(
    paths: State<'_, AppPaths>,
    db: State<'_, Db>,
    chosen: State<'_, CacheDir>,
    cache: State<'_, AudioCache>,
    preferences: State<'_, Preferences>,
    path: Option<String>,
    restored: State<'_, StorageRestored>,
) -> Result<CacheMove, String> {
    restored.wait().await;
    music_core::download_dir::set_cache_folder(&paths, &db.pool, &chosen, &cache, &preferences, path)
        .await
}
