use tauri::State;

use music_core::db::Db;
use music_core::search::{ArtistGroup, Direction, Sort, TagMode};
use music_core::tracks::Track;

#[tauri::command]
pub async fn query_library(
    db: State<'_, Db>,
    search: Option<String>,
    tag_ids: Vec<i64>,
    mode: Option<TagMode>,
    sort: Option<Sort>,
    direction: Option<Direction>,
) -> Result<Vec<Track>, String> {
    music_core::search::query(&db.pool, search.as_deref(), &tag_ids, mode, sort, direction).await
}

#[tauri::command]
pub async fn group_tracks_by_artist(db: State<'_, Db>) -> Result<Vec<ArtistGroup>, String> {
    music_core::search::group_by_artist(&db.pool).await
}
