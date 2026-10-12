use tauri::State;

use crate::db::Db;
use crate::tags::{Tag, TrackTag};

#[tauri::command]
pub async fn assign_tag(db: State<'_, Db>, track_id: i64, name: String) -> Result<Tag, String> {
    crate::tags::assign(&db.pool, track_id, &name).await
}

#[tauri::command]
pub async fn remove_tag_from_track(
    db: State<'_, Db>,
    track_id: i64,
    tag_id: i64,
) -> Result<(), String> {
    crate::tags::remove_from_track(&db.pool, track_id, tag_id).await
}

#[tauri::command]
pub async fn list_tags(db: State<'_, Db>) -> Result<Vec<Tag>, String> {
    crate::tags::list(&db.pool).await
}

#[tauri::command]
pub async fn list_track_tags(db: State<'_, Db>) -> Result<Vec<TrackTag>, String> {
    crate::tags::list_track_tags(&db.pool).await
}

#[tauri::command]
pub async fn rename_tag(db: State<'_, Db>, tag_id: i64, name: String) -> Result<Tag, String> {
    crate::tags::rename(&db.pool, tag_id, &name).await
}

#[tauri::command]
pub async fn set_tag_color(
    db: State<'_, Db>,
    tag_id: i64,
    color: Option<String>,
) -> Result<Tag, String> {
    crate::tags::set_color(&db.pool, tag_id, color.as_deref()).await
}

#[tauri::command]
pub fn list_tag_colors() -> Vec<String> {
    crate::tags::colors()
}

#[tauri::command]
pub async fn delete_tag(db: State<'_, Db>, tag_id: i64) -> Result<(), String> {
    crate::tags::delete(&db.pool, tag_id).await
}
