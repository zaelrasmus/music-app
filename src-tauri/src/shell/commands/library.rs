use tauri::State;

use crate::db::Db;
use crate::download_dir::DownloadDir;
use crate::library::LibraryFolder;
use crate::paths::AppPaths;

#[tauri::command]
pub async fn add_library_folder(
    paths: State<'_, AppPaths>,
    path: String,
    db: State<'_, Db>,
    chosen: State<'_, DownloadDir>,
) -> Result<LibraryFolder, String> {
    crate::library::add_folder(&db.pool, &paths, &chosen, path).await
}

#[tauri::command]
pub async fn list_library_folders(db: State<'_, Db>) -> Result<Vec<LibraryFolder>, String> {
    crate::library::list_folders(&db.pool).await
}

#[tauri::command]
pub async fn remove_library_folder(id: i64, db: State<'_, Db>) -> Result<(), String> {
    crate::library::remove_folder(&db.pool, id).await
}
