//! The listening history: one row per play (migration 0031).
//!
//! Written by the player at the moment a play counts (30 s, or the end) and
//! nowhere else, in the same transaction that bumps `tracks.last_played` and
//! `tracks.play_count`, so the log and the counts can never disagree about
//! whether a play happened.
//!
//! Where a play came from is only what the core can tell. The queue knows its
//! context by a display name, which is not an identity, so the caller of
//! `play_queue` says what it is playing ([`PlaySource`]); the core itself
//! knows a track queued by hand and the autoplay station it started. Anything
//! else is `unknown` rather than a guess from the name.

use serde::{Deserialize, Serialize};
use sqlx::{FromRow, Row, SqlitePool};

use crate::tracks::Track;

/// What the caller of `play_queue` says it is playing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum PlaySource {
    Library,
    /// The id, because names are not unique.
    Playlist { id: i64 },
    /// Search results, or a collection opened from them. The provider is the
    /// track's own `source`, so it is not repeated here.
    Search,
    /// An autoplay station. Set by the core when it starts one.
    Radio,
}

/// Where a logged play came from, as stored in `plays.source`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "lowercase")]
pub enum PlayKind {
    Library,
    Playlist,
    Search,
    Radio,
    /// Queued by hand ("Play next", "Add to queue"): the context playing
    /// around it says nothing about where it was picked.
    Queue,
    Unknown,
}

impl PlayKind {
    fn as_str(self) -> &'static str {
        match self {
            PlayKind::Library => "library",
            PlayKind::Playlist => "playlist",
            PlayKind::Search => "search",
            PlayKind::Radio => "radio",
            PlayKind::Queue => "queue",
            PlayKind::Unknown => "unknown",
        }
    }

    /// The migration's CHECK refuses anything else, so a stranger here is a
    /// row written by something that bypassed it; it reads as unknown.
    fn parse(text: &str) -> Self {
        match text {
            "library" => PlayKind::Library,
            "playlist" => PlayKind::Playlist,
            "search" => PlayKind::Search,
            "radio" => PlayKind::Radio,
            "queue" => PlayKind::Queue,
            _ => PlayKind::Unknown,
        }
    }
}

/// What one play records besides the track and the time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayedFrom {
    pub kind: PlayKind,
    pub playlist_id: Option<i64>,
    pub context_name: Option<String>,
}

impl PlayedFrom {
    /// `queued` is a track from the manual queue, which wins over the context:
    /// it plays inside a playlist without coming from it.
    pub fn of(source: Option<PlaySource>, queued: bool, context_name: Option<&str>) -> Self {
        if queued {
            return Self { kind: PlayKind::Queue, playlist_id: None, context_name: None };
        }
        let (kind, playlist_id) = match source {
            Some(PlaySource::Library) => (PlayKind::Library, None),
            Some(PlaySource::Playlist { id }) => (PlayKind::Playlist, Some(id)),
            Some(PlaySource::Search) => (PlayKind::Search, None),
            Some(PlaySource::Radio) => (PlayKind::Radio, None),
            None => (PlayKind::Unknown, None),
        };
        Self { kind, playlist_id, context_name: context_name.map(str::to_owned) }
    }
}

/// One row of the history, with its track.
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct Play {
    /// Also the page cursor: pass the last one shown as `before`.
    pub id: i64,
    /// Unix seconds.
    pub played_at: i64,
    pub source: PlayKind,
    /// `None` once the playlist is deleted; `source` stays `playlist`.
    pub playlist_id: Option<i64>,
    /// The queue's "Next from ..." name when it played.
    pub context_name: Option<String>,
    pub track: Track,
}

/// Logs a play of `track_id` and counts it on the track, as one write.
///
/// A playlist id that no longer exists is dropped rather than failing the
/// insert: the play happened, and losing it (and the count with it) to a
/// playlist deleted mid-song would be the wrong trade.
pub async fn record(pool: &SqlitePool, track_id: i64, from: &PlayedFrom) -> Result<(), String> {
    let mut tx = pool.begin().await.map_err(|e| e.to_string())?;

    let played_at: i64 = sqlx::query_scalar(
        "INSERT INTO plays (track_id, played_at, source, playlist_id, context_name)
         VALUES (?, unixepoch(), ?, (SELECT id FROM playlists WHERE id = ?), ?)
         RETURNING played_at",
    )
    .bind(track_id)
    .bind(from.kind.as_str())
    .bind(from.playlist_id)
    .bind(from.context_name.as_deref())
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| e.to_string())?;

    // The same second as the log row, so "last played" and the newest play
    // never differ by a clock tick between two statements.
    sqlx::query("UPDATE tracks SET last_played = ?, play_count = play_count + 1 WHERE id = ?")
        .bind(played_at)
        .bind(track_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;

    tx.commit().await.map_err(|e| e.to_string())
}

/// Plays newest first, `limit` at a time, older than `before` when given: the
/// `(played_at, id)` of the last play the caller holds.
///
/// A cursor rather than an offset: plays keep arriving while the page is open,
/// and an offset would then repeat rows at every page boundary. The pair
/// itself rather than the play's id, so a row gone since the page was read
/// (its track deleted) still marks where the next page starts. `source` keeps
/// one kind only; `matching` keeps plays whose title or artist contains it
/// (ASCII case folded, as SQLite's `lower` does).
pub async fn plays(
    pool: &SqlitePool,
    limit: u32,
    before: Option<(i64, i64)>,
    source: Option<PlayKind>,
    matching: Option<&str>,
) -> Result<Vec<Play>, String> {
    let limit = limit.clamp(1, 500);
    let matching = matching.map(str::trim).filter(|text| !text.is_empty());
    let (before_at, before_id) = before.unzip();

    let rows = sqlx::query(
        "SELECT p.id AS play_id, p.played_at, p.source AS play_source, p.playlist_id,
                p.context_name,
                t.id, t.source, t.title, t.artist, t.album, t.duration_secs, t.state,
                t.cover_key, t.in_library, t.remote_thumbnail_url, t.date_added,
                t.last_played, t.play_count
           FROM plays p
           JOIN tracks t ON t.id = p.track_id
          WHERE (?1 IS NULL OR (p.played_at, p.id) < (?1, ?2))
            AND (?3 IS NULL OR p.source = ?3)
            AND (?4 IS NULL OR instr(lower(t.title), lower(?4)) > 0
                            OR instr(lower(coalesce(t.artist, '')), lower(?4)) > 0)
          ORDER BY p.played_at DESC, p.id DESC
          LIMIT ?5",
    )
    .bind(before_at)
    .bind(before_id)
    .bind(source.map(PlayKind::as_str))
    .bind(matching)
    .bind(limit)
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())?;

    rows.iter()
        .map(|row| {
            Ok(Play {
                id: row.get("play_id"),
                played_at: row.get("played_at"),
                source: PlayKind::parse(row.get("play_source")),
                playlist_id: row.get("playlist_id"),
                context_name: row.get("context_name"),
                track: Track::from_row(row).map_err(|e| e.to_string())?,
            })
        })
        .collect()
}

/// Empties the log, returning how many plays it held.
///
/// The log only: `last_played` and `play_count` are what the library sorts
/// by and what the Details tab counts, not a history to forget.
pub async fn clear(pool: &SqlitePool) -> Result<u64, String> {
    sqlx::query("DELETE FROM plays")
        .execute(pool)
        .await
        .map(|done| done.rows_affected())
        .map_err(|e| e.to_string())
}
