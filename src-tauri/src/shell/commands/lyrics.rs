use tauri::State;

use music_core::db::Db;
use music_core::lyrics::{Candidate, Lookup, TrackLyrics};

/// What can be shown right now, without asking anyone.
///
/// Deliberately separate from [`fetch_track_lyrics`]. This one reads a file
/// and a table and returns in milliseconds, so the panel can paint immediately
/// instead of opening onto a spinner that is usually unnecessary.
#[tauri::command]
pub async fn track_lyrics(db: State<'_, Db>, track_id: i64) -> Result<Option<TrackLyrics>, String> {
    music_core::lyrics::resolve(&db.pool, track_id).await
}

/// The slow half: ask a provider.
///
/// Called only when [`track_lyrics`] came back empty, which is what lets the
/// UI show "searching" for exactly as long as something is actually being
/// searched for.
#[tauri::command]
pub async fn fetch_track_lyrics(db: State<'_, Db>, track_id: i64) -> Result<Lookup, String> {
    music_core::lyrics::fetch(&db.pool, track_id).await
}

/// Ask again, on purpose, and show everything.
#[tauri::command]
pub async fn search_lyrics(
    db: State<'_, Db>,
    track_id: i64,
    query: Option<String>,
) -> Result<Vec<Candidate>, String> {
    music_core::lyrics::search(&db.pool, track_id, query).await
}

/// The user picked one.
#[tauri::command]
pub async fn pick_lyrics(
    db: State<'_, Db>,
    track_id: i64,
    lyrics_id: i64,
    provider: String,
) -> Result<Option<TrackLyrics>, String> {
    music_core::lyrics::pick(&db.pool, track_id, lyrics_id, &provider).await
}

#[tauri::command]
pub async fn set_lyrics_offset(
    db: State<'_, Db>,
    track_id: i64,
    offset_ms: i64,
) -> Result<i64, String> {
    music_core::lyrics::set_lyrics_offset(&db.pool, track_id, offset_ms).await
}
