use tauri::State;

use music_core::paths::AppPaths;
use music_core::sidecar::DecoderStatus;

// A `Result` that never fails: Tauri only lets an async command borrow managed
// state if it returns one. The webview sees the same value either way.
#[tauri::command]
pub async fn decoder_status(paths: State<'_, AppPaths>) -> Result<DecoderStatus, String> {
    Ok(music_core::sidecar::decoder_status(&paths))
}
