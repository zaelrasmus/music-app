use tauri::State;

use crate::db::Db;
use crate::search::{ArtistGroup, Direction, Sort, TagMode};
use crate::tracks::Track;

#[tauri::command]
pub async fn query_library(
    db: State<'_, Db>,
    search: Option<String>,
    tag_ids: Vec<i64>,
    mode: Option<TagMode>,
    sort: Option<Sort>,
    direction: Option<Direction>,
) -> Result<Vec<Track>, String> {
    crate::search::query(&db.pool, search.as_deref(), &tag_ids, mode, sort, direction).await
}

#[tauri::command]
pub async fn group_tracks_by_artist(db: State<'_, Db>) -> Result<Vec<ArtistGroup>, String> {
    crate::search::group_by_artist(&db.pool).await
}
