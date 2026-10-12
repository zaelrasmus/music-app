use tauri::State;

use crate::updater::{Status, Updater};

// A `Result` that never fails: Tauri only lets an async command borrow managed
// state if it returns one. The webview sees the same value either way.
#[tauri::command]
pub async fn yt_dlp_status(updater: State<'_, Updater>) -> Result<Status, String> {
    Ok(crate::updater::yt_dlp_status(&updater).await)
}

#[tauri::command]
pub async fn update_yt_dlp(updater: State<'_, Updater>) -> Result<Status, String> {
    crate::updater::update_yt_dlp(&updater).await
}
