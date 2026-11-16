use tauri::State;

use music_core::db::Db;
use music_core::tags::{Tag, TrackTag};

#[tauri::command]
pub async fn assign_tag(db: State<'_, Db>, track_id: i64, name: String) -> Result<Tag, String> {
    music_core::tags::assign(&db.pool, track_id, &name).await
}

/// A tag with no track yet; a name already taken returns that tag.
#[tauri::command]
pub async fn create_tag(db: State<'_, Db>, name: String) -> Result<Tag, String> {
    music_core::tags::create(&db.pool, &name).await
}

#[tauri::command]
pub async fn remove_tag_from_track(
    db: State<'_, Db>,
    track_id: i64,
    tag_id: i64,
) -> Result<(), String> {
    music_core::tags::remove_from_track(&db.pool, track_id, tag_id).await
}

#[tauri::command]
pub async fn list_tags(db: State<'_, Db>) -> Result<Vec<Tag>, String> {
    music_core::tags::list(&db.pool).await
}

#[tauri::command]
pub async fn list_track_tags(db: State<'_, Db>) -> Result<Vec<TrackTag>, String> {
    music_core::tags::list_track_tags(&db.pool).await
}

#[tauri::command]
pub async fn rename_tag(db: State<'_, Db>, tag_id: i64, name: String) -> Result<Tag, String> {
    music_core::tags::rename(&db.pool, tag_id, &name).await
}

#[tauri::command]
pub async fn set_tag_color(
    db: State<'_, Db>,
    tag_id: i64,
    color: Option<String>,
) -> Result<Tag, String> {
    music_core::tags::set_color(&db.pool, tag_id, color.as_deref()).await
}

#[tauri::command]
pub fn list_tag_colors() -> Vec<String> {
    music_core::tags::colors()
}

#[tauri::command]
pub async fn delete_tag(db: State<'_, Db>, tag_id: i64) -> Result<(), String> {
    music_core::tags::delete(&db.pool, tag_id).await
}
