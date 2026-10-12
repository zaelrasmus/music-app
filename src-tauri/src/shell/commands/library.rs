use tauri::State;

use music_core::db::Db;
use music_core::download_dir::DownloadDir;
use music_core::library::LibraryFolder;
use music_core::paths::AppPaths;

#[tauri::command]
pub async fn add_library_folder(
    paths: State<'_, AppPaths>,
    path: String,
    db: State<'_, Db>,
    chosen: State<'_, DownloadDir>,
) -> Result<LibraryFolder, String> {
    music_core::library::add_folder(&db.pool, &paths, &chosen, path).await
}

#[tauri::command]
pub async fn list_library_folders(db: State<'_, Db>) -> Result<Vec<LibraryFolder>, String> {
    music_core::library::list_folders(&db.pool).await
}

#[tauri::command]
pub async fn remove_library_folder(id: i64, db: State<'_, Db>) -> Result<(), String> {
    music_core::library::remove_folder(&db.pool, id).await
}
