use tauri::State;

use crate::db::Db;
use crate::downloads::{Activity, Downloads};

// A `Result` that never fails, where one is returned for nothing: Tauri only
// lets an async command borrow managed state if it returns one.

#[tauri::command]
pub async fn download_activity(downloads: State<'_, Downloads>) -> Result<Activity, String> {
    Ok(downloads.snapshot())
}

#[tauri::command]
pub async fn download_track(
    db: State<'_, Db>,
    downloads: State<'_, Downloads>,
    track_id: i64,
) -> Result<(), String> {
    crate::downloads::download_track(&db.pool, &downloads, track_id).await
}

#[tauri::command]
pub async fn download_playlist(
    db: State<'_, Db>,
    downloads: State<'_, Downloads>,
    playlist_id: i64,
) -> Result<usize, String> {
    crate::downloads::download_playlist(&db.pool, &downloads, playlist_id).await
}

#[tauri::command]
pub async fn cancel_download(downloads: State<'_, Downloads>, job_id: u64) -> Result<(), String> {
    crate::downloads::cancel_download(&downloads, job_id);
    Ok(())
}

#[tauri::command]
pub async fn clear_finished_downloads(downloads: State<'_, Downloads>) -> Result<(), String> {
    crate::downloads::clear_finished_downloads(&downloads);
    Ok(())
}
