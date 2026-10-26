//! Moving a library between devices as a file.
//!
//! An export is a zip holding `manifest.json` and the playlist covers the user
//! picked, under `covers/`. It carries *identity*, not audio: a YouTube or
//! SoundCloud track is fully described by its provider, id and page, and
//! playback already resolves a stream from those on demand, so the receiving
//! device needs nothing else to play it.
//!
//! Database ids never appear in the file. Track 42 here is some other track, or
//! nothing, on the other device, so tracks are referenced as `source:remote_id`
//! and playlists by their `sync_id` (migration 0028).
//!
//! Local files are left out and counted. A path into this machine's music
//! folder means nothing anywhere else, and carrying the audio would turn a
//! file measured in kilobytes into one measured in gigabytes.

use std::collections::{HashMap, HashSet};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqlitePool};

use crate::covers::CoverStore;
use crate::providers::Provider;

/// What `manifest.json` says it is, so an unrelated JSON file in a zip is
/// refused by name rather than half-imported.
pub const FORMAT: &str = "music-app-export";

/// Bumped when a change would make an older app misread a newer file. An
/// older app refuses a newer version rather than guess at it.
pub const VERSION: u32 = 1;

const MANIFEST: &str = "manifest.json";

/// Far above any real library -- a few hundred bytes a track -- and far below
/// what would hurt to hold in memory. A file claiming more is not one of ours.
const MAX_MANIFEST_BYTES: u64 = 64 * 1024 * 1024;

/// What an export wrote, for the UI to report.
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct ExportSummary {
    pub tracks: usize,
    pub playlists: usize,
    /// Local files left out, because v1 carries remote tracks only.
    pub skipped_local: usize,
}

// --- the file ------------------------------------------------------------

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) struct Manifest {
    pub format: String,
    pub version: u32,
    pub exported_at: i64,
    pub scope: Scope,
    pub tracks: Vec<TrackEntry>,
    pub playlists: Vec<PlaylistEntry>,
    pub skipped_local: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Scope {
    Library,
    Playlist,
}

/// One remote track. Field names follow the `tracks` columns they came from.
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub(crate) struct TrackEntry {
    pub source: String,
    pub remote_id: String,
    pub remote_url: String,
    /// The display copy, as the user left it after editing.
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub duration_secs: Option<i64>,
    pub remote_uploader: Option<String>,
    pub remote_title: Option<String>,
    pub remote_thumbnail_url: Option<String>,
    pub remote_channel_url: Option<String>,
    /// The JSON array exactly as `tracks.remote_artists` stores it.
    pub remote_artists: Option<String>,
    pub uploaded_at: Option<i64>,
    pub in_library: bool,
    pub date_added: i64,
}

impl TrackEntry {
    pub fn reference(&self) -> String {
        reference(&self.source, &self.remote_id)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct PlaylistEntry {
    pub sync_id: String,
    pub name: String,
    pub created_at: i64,
    /// The entry in the zip holding the cover, e.g. `covers/ab12....jpg`.
    pub cover: Option<String>,
    pub source: Option<String>,
    pub source_url: Option<String>,
    pub rules: Vec<RuleEntry>,
    /// The stored order, first to last. Positions are not written: the array
    /// order is the order, and an import numbers it densely from 0.
    pub order: Vec<OrderEntry>,
    /// Tracks the user removed from a rule's matches.
    pub excluded: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub(crate) struct RuleEntry {
    pub artist_key: String,
    pub label: String,
    pub avatar_url: Option<String>,
    pub added_at: i64,
}

/// One `playlist_tracks` row.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct OrderEntry {
    /// `source:remote_id`.
    pub track: String,
    /// Where a rule's match sits, not a hand-added member. See 0018.
    pub by_rule: bool,
    pub added_at: i64,
}

fn reference(source: &str, remote_id: &str) -> String {
    format!("{source}:{remote_id}")
}

// --- export --------------------------------------------------------------

/// Writes every playlist and every remote track in the library to `path`.
///
/// Also carries tracks that are in a playlist without being in the library --
/// an imported playlist's tracks are exactly that -- because a playlist that
/// arrives missing half its rows is not the playlist that left.
pub async fn export_library(
    pool: &SqlitePool,
    covers: &CoverStore,
    path: &Path,
) -> Result<ExportSummary, String> {
    let playlist_ids: Vec<i64> = sqlx::query_scalar("SELECT id FROM playlists ORDER BY id")
        .fetch_all(pool)
        .await
        .map_err(|e| e.to_string())?;

    let mut track_ids: Vec<i64> =
        sqlx::query_scalar("SELECT id FROM tracks WHERE in_library = 1 ORDER BY id")
            .fetch_all(pool)
            .await
            .map_err(|e| e.to_string())?;

    for id in &playlist_ids {
        track_ids.extend(playlist_track_ids(pool, *id).await?);
    }

    export(pool, covers, path, Scope::Library, &playlist_ids, track_ids).await
}

/// Writes one playlist and the tracks it holds to `path`.
pub async fn export_playlist(
    pool: &SqlitePool,
    covers: &CoverStore,
    playlist_id: i64,
    path: &Path,
) -> Result<ExportSummary, String> {
    let exists: Option<i64> = sqlx::query_scalar("SELECT id FROM playlists WHERE id = ?")
        .bind(playlist_id)
        .fetch_optional(pool)
        .await
        .map_err(|e| e.to_string())?;
    if exists.is_none() {
        return Err("That playlist no longer exists.".to_string());
    }

    let track_ids = playlist_track_ids(pool, playlist_id).await?;
    export(pool, covers, path, Scope::Playlist, &[playlist_id], track_ids).await
}

/// Every track a playlist refers to: its stored rows of both kinds, its
/// exclusions, and what its rules match right now.
///
/// The rule matches matter on their own. A track matched by a rule but never
/// dragged has no row at all, and the rule can only find it on the other
/// device if the track is there, in the library, to be found.
async fn playlist_track_ids(pool: &SqlitePool, playlist_id: i64) -> Result<Vec<i64>, String> {
    let mut ids: Vec<i64> = sqlx::query_scalar(
        "SELECT track_id FROM playlist_tracks WHERE playlist_id = ?
         UNION
         SELECT track_id FROM playlist_excluded_tracks WHERE playlist_id = ?",
    )
    .bind(playlist_id)
    .bind(playlist_id)
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())?;

    let members =
        crate::playlists::playlist_tracks(pool, playlist_id, None, None, None, None, None).await?;
    ids.extend(members.into_iter().map(|track| track.id));
    Ok(ids)
}

async fn export(
    pool: &SqlitePool,
    covers: &CoverStore,
    path: &Path,
    scope: Scope,
    playlist_ids: &[i64],
    track_ids: Vec<i64>,
) -> Result<ExportSummary, String> {
    // Ordered and unique, so the same library always writes the same file.
    let mut seen = HashSet::new();
    let track_ids: Vec<i64> = track_ids.into_iter().filter(|id| seen.insert(*id)).collect();

    let mut tracks = Vec::new();
    let mut references: HashMap<i64, String> = HashMap::new();
    let mut skipped_local = 0;

    for id in track_ids {
        let entry: Option<TrackEntry> = sqlx::query_as(
            "SELECT source, remote_id, remote_url, title, artist, album, duration_secs,
                    remote_uploader, remote_title, remote_thumbnail_url, remote_channel_url,
                    remote_artists, uploaded_at, in_library = 1 AS in_library, date_added
             FROM tracks
             WHERE id = ? AND source <> 'local'
               AND remote_id IS NOT NULL AND remote_url IS NOT NULL",
        )
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(|e| e.to_string())?;

        match entry {
            Some(entry) => {
                references.insert(id, entry.reference());
                tracks.push(entry);
            }
            None => skipped_local += 1,
        }
    }

    let mut playlists = Vec::new();
    let mut cover_files: Vec<(String, PathBuf)> = Vec::new();

    for id in playlist_ids {
        let (sync_id, name, created_at, cover_key, source, source_url): (
            String,
            String,
            i64,
            Option<String>,
            Option<String>,
            Option<String>,
        ) = sqlx::query_as(
            "SELECT sync_id, name, created_at, cover_key, source, source_url
             FROM playlists WHERE id = ?",
        )
        .bind(id)
        .fetch_one(pool)
        .await
        .map_err(|e| e.to_string())?;

        let rules: Vec<RuleEntry> = sqlx::query_as(
            "SELECT artist_key, label, avatar_url, added_at FROM playlist_artist_rules
             WHERE playlist_id = ? ORDER BY added_at, artist_key",
        )
        .bind(id)
        .fetch_all(pool)
        .await
        .map_err(|e| e.to_string())?;

        let rows: Vec<(i64, bool, i64)> = sqlx::query_as(
            "SELECT track_id, by_rule = 1, added_at FROM playlist_tracks
             WHERE playlist_id = ? ORDER BY position",
        )
        .bind(id)
        .fetch_all(pool)
        .await
        .map_err(|e| e.to_string())?;

        // A local track's row is dropped, not kept as a hole: positions are
        // renumbered on import, so the rest keep their relative order.
        let order = rows
            .into_iter()
            .filter_map(|(track_id, by_rule, added_at)| {
                references.get(&track_id).map(|track| OrderEntry {
                    track: track.clone(),
                    by_rule,
                    added_at,
                })
            })
            .collect();

        let excluded_ids: Vec<i64> = sqlx::query_scalar(
            "SELECT track_id FROM playlist_excluded_tracks WHERE playlist_id = ?
             ORDER BY excluded_at, track_id",
        )
        .bind(id)
        .fetch_all(pool)
        .await
        .map_err(|e| e.to_string())?;
        let excluded = excluded_ids
            .iter()
            .filter_map(|track_id| references.get(track_id).cloned())
            .collect();

        // A cover whose file has gone missing is dropped rather than failing
        // the export: the playlist falls back to generated art, which is what
        // it already shows here.
        let cover = cover_key.and_then(|key| {
            let file = covers.path(&key);
            file.is_file().then(|| {
                let entry = format!("covers/{key}");
                cover_files.push((entry.clone(), file));
                entry
            })
        });

        playlists.push(PlaylistEntry {
            sync_id,
            name,
            created_at,
            cover,
            source,
            source_url,
            rules,
            order,
            excluded,
        });
    }

    let exported_at: i64 = sqlx::query_scalar("SELECT unixepoch()")
        .fetch_one(pool)
        .await
        .map_err(|e| e.to_string())?;

    let summary = ExportSummary {
        tracks: tracks.len(),
        playlists: playlists.len(),
        skipped_local,
    };

    let manifest = Manifest {
        format: FORMAT.to_string(),
        version: VERSION,
        exported_at,
        scope,
        tracks,
        playlists,
        skipped_local,
    };

    let path = path.to_path_buf();
    crate::runtime::spawn_blocking(move || write_archive(&path, &manifest, &cover_files))
        .await
        .map_err(|e| e.to_string())??;

    Ok(summary)
}

/// Writes the zip beside `path` and renames it into place, so a failure part
/// way leaves no half-written file that looks like an export.
fn write_archive(
    path: &Path,
    manifest: &Manifest,
    cover_files: &[(String, PathBuf)],
) -> Result<(), String> {
    let json = serde_json::to_vec_pretty(manifest).map_err(|e| e.to_string())?;

    let mut temp = path.as_os_str().to_owned();
    temp.push(".part");
    let temp = PathBuf::from(temp);

    let written = (|| -> Result<(), String> {
        let file = std::fs::File::create(&temp)
            .map_err(|e| format!("Could not create the export file: {e}"))?;
        let mut zip = zip::ZipWriter::new(file);

        let deflated = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        // Covers are JPEGs already; deflating them again costs time and saves
        // nothing.
        let stored = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);

        zip.start_file(MANIFEST, deflated).map_err(|e| e.to_string())?;
        zip.write_all(&json).map_err(|e| e.to_string())?;

        let mut written = HashSet::new();
        for (entry, file) in cover_files {
            // Two playlists can share a cover: the key is a hash of the image.
            if !written.insert(entry) {
                continue;
            }
            let bytes = std::fs::read(file).map_err(|e| e.to_string())?;
            zip.start_file(entry.as_str(), stored).map_err(|e| e.to_string())?;
            zip.write_all(&bytes).map_err(|e| e.to_string())?;
        }

        zip.finish().map_err(|e| e.to_string())?;
        Ok(())
    })();

    if let Err(e) = written {
        let _ = std::fs::remove_file(&temp);
        return Err(e);
    }

    std::fs::rename(&temp, path).map_err(|e| {
        let _ = std::fs::remove_file(&temp);
        format!("Could not save the export file: {e}")
    })
}

/// Reads and checks `manifest.json`. Shared with import.
pub(crate) fn read_manifest<R: Read + std::io::Seek>(
    zip: &mut zip::ZipArchive<R>,
) -> Result<Manifest, String> {
    let entry = zip.by_name(MANIFEST).map_err(|e| match e {
        zip::result::ZipError::FileNotFound => "That file is not a music-app export.".to_string(),
        other => format!("That export is damaged: {other}"),
    })?;

    let mut json = Vec::new();
    entry
        .take(MAX_MANIFEST_BYTES + 1)
        .read_to_end(&mut json)
        .map_err(|e| format!("That export is damaged: {e}"))?;
    if json.len() as u64 > MAX_MANIFEST_BYTES {
        return Err("That export is too large to be one of ours.".to_string());
    }

    // The two fields every version will keep, read first, so a newer file is
    // refused for its version rather than for whatever field it added.
    #[derive(Deserialize)]
    struct Header {
        format: String,
        version: u32,
    }
    let header: Header = serde_json::from_slice(&json)
        .map_err(|_| "That file is not a music-app export.".to_string())?;
    if header.format != FORMAT {
        return Err("That file is not a music-app export.".to_string());
    }
    if header.version > VERSION {
        return Err(
            "That export was made by a newer version of the app. Update this one to import it."
                .to_string(),
        );
    }

    serde_json::from_slice(&json).map_err(|e| format!("That export is damaged: {e}"))
}

// --- import --------------------------------------------------------------

/// What an import did, for the UI to report.
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct ImportSummary {
    pub tracks_added: usize,
    pub tracks_updated: usize,
    pub playlists_created: usize,
    pub playlists_replaced: usize,
    /// Local files the exporting device left out, so the UI can say the file
    /// is not the whole library.
    pub skipped_local: usize,
}

/// What happens to a playlist here whose `sync_id` the file also carries.
///
/// One choice today. Merging, or keeping both as a second copy, are the
/// obvious next ones, and they change only what is done with a match -- the
/// file and the matching stay as they are.
#[derive(Debug, Clone, Copy)]
enum OnMatch {
    /// The file's playlist takes the row's place: name, cover, order, rules
    /// and exclusions. The row id and its play history stay.
    Replace,
}

/// Same ceiling `CoverStore::store` enforces. Reading one byte past it is how
/// a larger entry is noticed without holding all of it.
const MAX_COVER_BYTES: u64 = 64 * 1024 * 1024;

/// Merges an export into this library.
///
/// Never deletes: tracks are upserted by `(source, remote_id)`, a track is
/// only ever added to the library and never taken out, and a playlist is
/// replaced only by the one with its own `sync_id`. Everything is checked
/// before anything is written, and the writes are one transaction, so a file
/// that is refused leaves the library exactly as it was.
pub async fn import_file(
    pool: &SqlitePool,
    covers: &CoverStore,
    path: &Path,
) -> Result<ImportSummary, String> {
    import(pool, covers, path, OnMatch::Replace).await
}

async fn import(
    pool: &SqlitePool,
    covers: &CoverStore,
    path: &Path,
    on_match: OnMatch,
) -> Result<ImportSummary, String> {
    let path = path.to_path_buf();
    let store = covers.clone();
    let (manifest, cover_keys) =
        crate::runtime::spawn_blocking(move || read_archive(&path, &store))
            .await
            .map_err(|e| e.to_string())??;

    let mut summary = ImportSummary {
        tracks_added: 0,
        tracks_updated: 0,
        playlists_created: 0,
        playlists_replaced: 0,
        skipped_local: manifest.skipped_local,
    };

    let mut tx = pool.begin().await.map_err(|e| e.to_string())?;

    let mut ids: HashMap<String, i64> = HashMap::new();
    for track in &manifest.tracks {
        let (id, added) = upsert_track(&mut tx, track).await?;
        if added {
            summary.tracks_added += 1;
        } else {
            summary.tracks_updated += 1;
        }
        ids.insert(track.reference(), id);
    }

    for playlist in &manifest.playlists {
        let cover_key = playlist
            .cover
            .as_ref()
            .and_then(|entry| cover_keys.get(entry).cloned());

        let existing: Option<i64> = sqlx::query_scalar("SELECT id FROM playlists WHERE sync_id = ?")
            .bind(&playlist.sync_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;

        let id = match (existing, on_match) {
            (Some(id), OnMatch::Replace) => {
                replace_playlist(&mut tx, id, playlist, cover_key.as_deref()).await?;
                summary.playlists_replaced += 1;
                id
            }
            (None, _) => {
                let id = sqlx::query_scalar(
                    "INSERT INTO playlists (sync_id, name, created_at, cover_key, source, source_url)
                     VALUES (?, ?, ?, ?, ?, ?) RETURNING id",
                )
                .bind(&playlist.sync_id)
                .bind(playlist.name.trim())
                .bind(playlist.created_at)
                .bind(cover_key.as_deref())
                .bind(&playlist.source)
                .bind(&playlist.source_url)
                .fetch_one(&mut *tx)
                .await
                .map_err(|e| e.to_string())?;
                summary.playlists_created += 1;
                id
            }
        };

        fill_playlist(&mut tx, id, playlist, &ids).await?;
    }

    tx.commit().await.map_err(|e| e.to_string())?;
    Ok(summary)
}

/// Opens, reads and checks the file, and stores the covers it carries.
///
/// Covers are stored before the database is touched, so a later failure can
/// leave an unreferenced image in the store. That is harmless: the next
/// sweep (`scanner::sweep_covers`) removes it.
fn read_archive(
    path: &Path,
    covers: &CoverStore,
) -> Result<(Manifest, HashMap<String, String>), String> {
    let file =
        std::fs::File::open(path).map_err(|e| format!("Could not open that file: {e}"))?;
    let mut zip = zip::ZipArchive::new(std::io::BufReader::new(file))
        .map_err(|_| "That file is not a music-app export.".to_string())?;

    let mut manifest = read_manifest(&mut zip)?;
    drop_unsafe_links(&mut manifest);
    validate(&manifest)?;

    // Read by the exact name the manifest gives, never by walking the
    // archive: an entry name is never turned into a path here, so no name in
    // the file can reach anywhere on disk.
    let mut keys: HashMap<String, String> = HashMap::new();
    for entry in manifest.playlists.iter().filter_map(|p| p.cover.as_ref()) {
        if keys.contains_key(entry) {
            continue;
        }
        let file = zip
            .by_name(entry)
            .map_err(|_| damaged("a playlist cover is missing"))?;
        let mut bytes = Vec::new();
        file.take(MAX_COVER_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| format!("That export is damaged: {e}"))?;
        let key = covers
            .store(&bytes)
            .map_err(|_| damaged("a playlist cover is not a usable image"))?;
        keys.insert(entry.clone(), key);
    }

    Ok((manifest, keys))
}

fn damaged(what: &str) -> String {
    format!("That export is damaged: {what}.")
}

fn https_or_none(url: &Option<String>) -> bool {
    url.as_deref().is_none_or(|url| url.starts_with("https://"))
}

/// Clears every optional link that is not https.
///
/// Dropped rather than refused: a thumbnail, a channel page or an avatar is
/// decoration the app re-learns from the provider, and an old row with an
/// `http://` thumbnail must not make a whole library unimportable. The
/// thumbnail is handed to ffmpeg as an input URL, and ffmpeg reads far more
/// than the web -- `file:` and the like would turn a cover fetch into a read
/// of this machine -- so anything else never reaches it.
fn drop_unsafe_links(manifest: &mut Manifest) {
    let keep = |url: &mut Option<String>| {
        if !https_or_none(url) {
            *url = None;
        }
    };
    for track in &mut manifest.tracks {
        keep(&mut track.remote_thumbnail_url);
        keep(&mut track.remote_channel_url);
    }
    for playlist in &mut manifest.playlists {
        for rule in &mut playlist.rules {
            keep(&mut rule.avatar_url);
        }
    }
}

/// Everything the database would otherwise refuse halfway through, and
/// everything that would later be handed to yt-dlp, checked up front.
fn validate(manifest: &Manifest) -> Result<(), String> {
    let mut tracks = HashSet::new();
    for track in &manifest.tracks {
        let provider = Provider::from_source(&track.source)
            .ok_or_else(|| damaged("a track names a source this app does not know"))?;
        // These are concatenated into yt-dlp arguments on playback, which is
        // the reason the provider checks exist at all.
        if !provider.accepts_id(&track.remote_id) {
            return Err(damaged("a track has an invalid id"));
        }
        if !provider.accepts_url(&track.remote_url) {
            return Err(damaged("a track has an invalid link"));
        }
        // Already cleared by `drop_unsafe_links`; kept as the guard for any
        // other caller.
        if !https_or_none(&track.remote_thumbnail_url)
            || !https_or_none(&track.remote_channel_url)
        {
            return Err(damaged("a track has an invalid link"));
        }
        if let Some(json) = &track.remote_artists {
            if !serde_json::from_str::<serde_json::Value>(json).is_ok_and(|v| v.is_array()) {
                return Err(damaged("a track has an invalid artist list"));
            }
        }
        if !tracks.insert(track.reference()) {
            return Err(damaged("a track appears twice"));
        }
    }

    let mut sync_ids = HashSet::new();
    for playlist in &manifest.playlists {
        let sync_id = &playlist.sync_id;
        if sync_id.is_empty()
            || sync_id.len() > 64
            || !sync_id.chars().all(|c| c.is_ascii_alphanumeric())
        {
            return Err(damaged("a playlist has an invalid id"));
        }
        if !sync_ids.insert(sync_id.as_str()) {
            return Err(damaged("a playlist appears twice"));
        }
        if playlist.name.trim().is_empty() {
            return Err(damaged("a playlist has no name"));
        }

        // The same rule `playlists::import_playlist` holds a provider
        // playlist to: a known provider, and a link on its own site.
        let provider = match &playlist.source {
            None => None,
            Some(source) => Some(
                Provider::from_source(source)
                    .ok_or_else(|| damaged("a playlist names a source this app does not know"))?,
            ),
        };
        if let Some(url) = &playlist.source_url {
            if !provider.is_some_and(|provider| provider.accepts_url(url)) {
                return Err(damaged("a playlist has an invalid link"));
            }
        }

        let mut keys = HashSet::new();
        for rule in &playlist.rules {
            let key = crate::playlists::artist_key_of(&rule.artist_key);
            if key.is_empty() || !keys.insert(key) || !https_or_none(&rule.avatar_url) {
                return Err(damaged("a playlist has an invalid artist rule"));
            }
        }

        let mut ordered = HashSet::new();
        for row in &playlist.order {
            if !tracks.contains(&row.track) {
                return Err(damaged("a playlist refers to a track that is not in it"));
            }
            if !ordered.insert(row.track.as_str()) {
                return Err(damaged("a playlist lists a track twice"));
            }
        }

        let mut excluded = HashSet::new();
        for track in &playlist.excluded {
            if !tracks.contains(track) {
                return Err(damaged("a playlist refers to a track that is not in it"));
            }
            if !excluded.insert(track.as_str()) {
                return Err(damaged("a playlist lists a track twice"));
            }
        }
    }

    Ok(())
}

/// Inserts or updates one track, returning its id and whether it is new.
///
/// The file wins on what the user sees -- title, artist, album and the link --
/// because the point is to land the library as it was left. Provider metadata
/// is filled in, never blanked by a NULL. `in_library` only ever goes up: an
/// import adds to a library and never takes from it. When it does go up the
/// file's `date_added` comes with it, so the track sits where it sat; a track
/// already filed here keeps its own date.
async fn upsert_track(
    tx: &mut sqlx::SqliteConnection,
    track: &TrackEntry,
) -> Result<(i64, bool), String> {
    let existing: Option<i64> =
        sqlx::query_scalar("SELECT id FROM tracks WHERE source = ? AND remote_id = ?")
            .bind(&track.source)
            .bind(&track.remote_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;

    let Some(id) = existing else {
        let id = sqlx::query_scalar(
            "INSERT INTO tracks (
                 source, remote_id, remote_url, title, artist, album, duration_secs, state,
                 remote_uploader, remote_title, remote_thumbnail_url, remote_channel_url,
                 remote_artists, uploaded_at, in_library, date_added
             )
             VALUES (?, ?, ?, ?, ?, ?, ?, 'saved', ?, ?, ?, ?, ?, ?, ?, ?)
             RETURNING id",
        )
        .bind(&track.source)
        .bind(&track.remote_id)
        .bind(&track.remote_url)
        .bind(&track.title)
        .bind(&track.artist)
        .bind(&track.album)
        .bind(track.duration_secs)
        .bind(&track.remote_uploader)
        .bind(&track.remote_title)
        .bind(&track.remote_thumbnail_url)
        .bind(&track.remote_channel_url)
        .bind(&track.remote_artists)
        .bind(track.uploaded_at)
        .bind(track.in_library)
        .bind(track.date_added)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;
        return Ok((id, true));
    };

    // Every right-hand side reads the row as it was before this statement,
    // so the `date_added` test sees the old `in_library`.
    sqlx::query(
        "UPDATE tracks SET
             title = ?1, artist = ?2, album = ?3, remote_url = ?4,
             duration_secs = COALESCE(?5, duration_secs),
             remote_uploader = COALESCE(?6, remote_uploader),
             remote_title = COALESCE(?7, remote_title),
             remote_thumbnail_url = COALESCE(?8, remote_thumbnail_url),
             remote_channel_url = COALESCE(?9, remote_channel_url),
             remote_artists = COALESCE(?10, remote_artists),
             uploaded_at = COALESCE(?11, uploaded_at),
             date_added = CASE WHEN in_library = 0 AND ?12 THEN ?13 ELSE date_added END,
             in_library = MAX(in_library, ?12)
         WHERE id = ?14",
    )
    .bind(&track.title)
    .bind(&track.artist)
    .bind(&track.album)
    .bind(&track.remote_url)
    .bind(track.duration_secs)
    .bind(&track.remote_uploader)
    .bind(&track.remote_title)
    .bind(&track.remote_thumbnail_url)
    .bind(&track.remote_channel_url)
    .bind(&track.remote_artists)
    .bind(track.uploaded_at)
    .bind(track.in_library)
    .bind(track.date_added)
    .bind(id)
    .execute(&mut *tx)
    .await
    .map_err(|e| e.to_string())?;

    Ok((id, false))
}

/// Overwrites a playlist with the file's copy, emptied for `fill_playlist`.
async fn replace_playlist(
    tx: &mut sqlx::SqliteConnection,
    id: i64,
    playlist: &PlaylistEntry,
    cover_key: Option<&str>,
) -> Result<(), String> {
    sqlx::query(
        "UPDATE playlists
         SET name = ?, created_at = ?, cover_key = ?, source = ?, source_url = ?
         WHERE id = ?",
    )
    .bind(playlist.name.trim())
    .bind(playlist.created_at)
    .bind(cover_key)
    .bind(&playlist.source)
    .bind(&playlist.source_url)
    .bind(id)
    .execute(&mut *tx)
    .await
    .map_err(|e| e.to_string())?;

    for table in [
        "playlist_tracks",
        "playlist_artist_rules",
        "playlist_excluded_tracks",
    ] {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "DELETE FROM {table} WHERE playlist_id = ?"
        )))
        .bind(id)
        .execute(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;
    }

    Ok(())
}

/// Writes a playlist's order, rules and exclusions from the file.
///
/// `ids` holds every track the file carries; `validate` has already made sure
/// each reference is one of them.
async fn fill_playlist(
    tx: &mut sqlx::SqliteConnection,
    id: i64,
    playlist: &PlaylistEntry,
    ids: &HashMap<String, i64>,
) -> Result<(), String> {
    for (position, row) in playlist.order.iter().enumerate() {
        sqlx::query(
            "INSERT INTO playlist_tracks (playlist_id, track_id, position, by_rule, added_at)
             VALUES (?, ?, ?, ?, ?)",
        )
        .bind(id)
        .bind(ids[&row.track])
        .bind(position as i64)
        .bind(row.by_rule)
        .bind(row.added_at)
        .execute(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;
    }

    for rule in &playlist.rules {
        sqlx::query(
            "INSERT INTO playlist_artist_rules (playlist_id, artist_key, label, avatar_url, added_at)
             VALUES (?, ?, ?, ?, ?)",
        )
        .bind(id)
        .bind(crate::playlists::artist_key_of(&rule.artist_key))
        .bind(&rule.label)
        .bind(&rule.avatar_url)
        .bind(rule.added_at)
        .execute(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;
    }

    for track in &playlist.excluded {
        sqlx::query("INSERT INTO playlist_excluded_tracks (playlist_id, track_id) VALUES (?, ?)")
            .bind(id)
            .bind(ids[track])
            .execute(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;
    }

    Ok(())
}
