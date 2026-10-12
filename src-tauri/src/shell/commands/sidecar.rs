use tauri::State;

use crate::paths::AppPaths;
use crate::sidecar::DecoderStatus;

// A `Result` that never fails: Tauri only lets an async command borrow managed
// state if it returns one. The webview sees the same value either way.
#[tauri::command]
pub async fn decoder_status(paths: State<'_, AppPaths>) -> Result<DecoderStatus, String> {
    Ok(crate::sidecar::decoder_status(&paths))
}
