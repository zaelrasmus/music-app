use std::path::Path;

use tauri::State;

use music_core::covers::CoverStore;
use music_core::db::Db;
use music_core::transfer::{ExportSummary, ImportSummary};

#[tauri::command]
pub async fn export_library(
    db: State<'_, Db>,
    covers: State<'_, CoverStore>,
    path: String,
) -> Result<ExportSummary, String> {
    music_core::transfer::export_library(&db.pool, &covers, Path::new(&path)).await
}

#[tauri::command]
pub async fn export_playlist(
    db: State<'_, Db>,
    covers: State<'_, CoverStore>,
    playlist_id: i64,
    path: String,
) -> Result<ExportSummary, String> {
    music_core::transfer::export_playlist(&db.pool, &covers, playlist_id, Path::new(&path)).await
}

#[tauri::command]
pub async fn import_library_file(
    db: State<'_, Db>,
    covers: State<'_, CoverStore>,
    path: String,
) -> Result<ImportSummary, String> {
    music_core::transfer::import_file(&db.pool, &covers, Path::new(&path)).await
}
