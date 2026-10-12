use tauri::State;

use music_core::db::Db;
use music_core::infer::{FolderGroup, TrackEdit, TrackProposal};

#[tauri::command]
pub async fn untagged_folders(db: State<'_, Db>) -> Result<Vec<FolderGroup>, String> {
    music_core::infer::group_untagged(&db.pool).await
}

#[tauri::command]
pub async fn folder_proposals(
    db: State<'_, Db>,
    folder: String,
) -> Result<Vec<TrackProposal>, String> {
    music_core::infer::proposals_in(&db.pool, &folder).await
}

#[tauri::command]
pub async fn apply_track_details(
    db: State<'_, Db>,
    edits: Vec<TrackEdit>,
) -> Result<usize, String> {
    music_core::infer::write_details(&db.pool, &edits).await
}
