use tauri::State;

use crate::audio_cache::AudioCache;
use crate::db::Db;
use crate::download_dir::{CacheDir, CacheMove, DownloadDir, FolderReport, MoveReport};
use crate::paths::AppPaths;

#[tauri::command]
pub async fn download_folder(
    paths: State<'_, AppPaths>,
    chosen: State<'_, DownloadDir>,
) -> Result<FolderReport, String> {
    crate::download_dir::download_folder(&paths, &chosen).await
}

#[tauri::command]
pub async fn set_download_folder(
    paths: State<'_, AppPaths>,
    db: State<'_, Db>,
    chosen: State<'_, DownloadDir>,
    path: Option<String>,
) -> Result<FolderReport, String> {
    crate::download_dir::set_download_folder(&paths, &db.pool, &chosen, path).await
}

#[tauri::command]
pub async fn move_downloads(
    paths: State<'_, AppPaths>,
    db: State<'_, Db>,
    chosen: State<'_, DownloadDir>,
) -> Result<MoveReport, String> {
    crate::download_dir::move_downloads(&paths, &db.pool, &chosen).await
}

#[tauri::command]
pub async fn cache_folder(
    paths: State<'_, AppPaths>,
    cache: State<'_, AudioCache>,
) -> Result<FolderReport, String> {
    crate::download_dir::cache_folder(&paths, &cache).await
}

#[tauri::command]
pub async fn set_cache_folder(
    paths: State<'_, AppPaths>,
    db: State<'_, Db>,
    chosen: State<'_, CacheDir>,
    cache: State<'_, AudioCache>,
    path: Option<String>,
) -> Result<CacheMove, String> {
    crate::download_dir::set_cache_folder(&paths, &db.pool, &chosen, &cache, path).await
}
