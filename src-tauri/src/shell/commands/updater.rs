use tauri::State;

use music_core::updater::{Status, Updater};

// A `Result` that never fails: Tauri only lets an async command borrow managed
// state if it returns one. The webview sees the same value either way.
#[tauri::command]
pub async fn yt_dlp_status(updater: State<'_, Updater>) -> Result<Status, String> {
    Ok(music_core::updater::yt_dlp_status(&updater).await)
}

#[tauri::command]
pub async fn update_yt_dlp(updater: State<'_, Updater>) -> Result<Status, String> {
    music_core::updater::update_yt_dlp(&updater).await
}
