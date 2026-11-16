use tauri::State;

use music_core::db::Db;
use music_core::search::{ArtistGroup, Direction, Sort, TagFilter, TagMode};
use music_core::tracks::Track;

/// `exclude_tag_ids` and `untagged` may be left out: nothing excluded, not Untagged.
#[allow(clippy::too_many_arguments)]
#[tauri::command]
pub async fn query_library(
    db: State<'_, Db>,
    search: Option<String>,
    tag_ids: Vec<i64>,
    mode: Option<TagMode>,
    sort: Option<Sort>,
    direction: Option<Direction>,
    exclude_tag_ids: Option<Vec<i64>>,
    untagged: Option<bool>,
) -> Result<Vec<Track>, String> {
    let filter = TagFilter {
        include: tag_ids,
        exclude: exclude_tag_ids.unwrap_or_default(),
        untagged: untagged.unwrap_or(false),
        mode: mode.unwrap_or_default(),
    };
    music_core::search::query_filtered(&db.pool, search.as_deref(), &filter, sort, direction).await
}

#[tauri::command]
pub async fn group_tracks_by_artist(db: State<'_, Db>) -> Result<Vec<ArtistGroup>, String> {
    music_core::search::group_by_artist(&db.pool).await
}
