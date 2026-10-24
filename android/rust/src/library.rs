//! The library group (odd/tasks/android-app.md T7): one method per desktop
//! command in `src-tauri/src/shell/commands/{library,tracks,tags,search}.rs`,
//! each calling the same `music_core` function with the same arguments, and
//! records that copy the core's return types field by field.
//!
//! Files are read by path, as on desktop (D6): the app registers the shared
//! music folder (`/storage/emulated/0/Music`) once `READ_MEDIA_AUDIO` is
//! granted, and the scanner, the tag reader and ffmpeg open what is in it.
//!
//! Every method blocks the calling thread on the core's runtime, so Kotlin
//! calls them off the main thread. A scan's progress and finish arrive as
//! `AppEvent`s on the listener, as on desktop.

use std::future::Future;

use music_core::{library, providers, scanner, search, tags, tracks, youtube};

use crate::{failed, Core, FfiError};

fn block_on<T>(future: impl Future<Output = Result<T, String>>) -> Result<T, FfiError> {
    music_core::runtime::handle().block_on(future).map_err(failed)
}

// --- records -----------------------------------------------------------------

/// `music_core::library::LibraryFolder`.
#[derive(uniffi::Record)]
pub struct LibraryFolder {
    pub id: i64,
    pub path: String,
    /// Unix seconds.
    pub added_at: i64,
}

impl From<library::LibraryFolder> for LibraryFolder {
    fn from(f: library::LibraryFolder) -> Self {
        Self {
            id: f.id,
            path: f.path,
            added_at: f.added_at,
        }
    }
}

/// `music_core::tracks::Track`.
#[derive(uniffi::Record)]
pub struct Track {
    pub id: i64,
    /// "local", "youtube" or "soundcloud".
    pub source: String,
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub duration_secs: Option<i64>,
    pub state: String,
    pub cover_key: Option<String>,
    pub remote_thumbnail_url: Option<String>,
    pub in_library: bool,
}

impl From<tracks::Track> for Track {
    fn from(t: tracks::Track) -> Self {
        Self {
            id: t.id,
            source: t.source,
            title: t.title,
            artist: t.artist,
            album: t.album,
            duration_secs: t.duration_secs,
            state: t.state,
            cover_key: t.cover_key,
            remote_thumbnail_url: t.remote_thumbnail_url,
            in_library: t.in_library,
        }
    }
}

fn track_list(tracks: Vec<tracks::Track>) -> Vec<Track> {
    tracks.into_iter().map(Into::into).collect()
}

/// `music_core::youtube::Artist`: one credited artist.
#[derive(uniffi::Record)]
pub struct Artist {
    pub name: String,
    pub url: Option<String>,
}

impl From<youtube::Artist> for Artist {
    fn from(a: youtube::Artist) -> Self {
        Self { name: a.name, url: a.url }
    }
}

/// `music_core::tracks::ArtistLink`.
#[derive(uniffi::Record)]
pub struct ArtistLink {
    pub provider: Option<String>,
    pub name: Option<String>,
    pub url: Option<String>,
    pub artists: Vec<Artist>,
    pub track_url: Option<String>,
}

impl From<tracks::ArtistLink> for ArtistLink {
    fn from(l: tracks::ArtistLink) -> Self {
        Self {
            provider: l.provider,
            name: l.name,
            url: l.url,
            artists: l.artists.into_iter().map(Into::into).collect(),
            track_url: l.track_url,
        }
    }
}

/// `music_core::tracks::FileTags`: what the file's own tags say.
#[derive(uniffi::Record)]
pub struct FileTags {
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
}

impl From<tracks::FileTags> for FileTags {
    fn from(t: tracks::FileTags) -> Self {
        Self {
            title: t.title,
            artist: t.artist,
            album: t.album,
        }
    }
}

/// `music_core::scanner::ScanSummary`.
#[derive(uniffi::Record)]
pub struct ScanSummary {
    pub scanned: u64,
    pub added: u64,
    pub updated: u64,
    pub unchanged: u64,
    pub marked_missing: u64,
    pub errors: u64,
    pub skipped_files: Vec<String>,
    pub skipped_folders: Vec<String>,
    pub covers_removed: u64,
}

impl From<scanner::ScanSummary> for ScanSummary {
    fn from(s: scanner::ScanSummary) -> Self {
        Self {
            scanned: s.scanned,
            added: s.added,
            updated: s.updated,
            unchanged: s.unchanged,
            marked_missing: s.marked_missing,
            errors: s.errors,
            skipped_files: s.skipped_files,
            skipped_folders: s.skipped_folders,
            covers_removed: s.covers_removed as u64,
        }
    }
}

/// `music_core::providers::Provider`.
#[derive(uniffi::Enum)]
pub enum Provider {
    YouTube,
    SoundCloud,
}

impl From<Provider> for providers::Provider {
    fn from(p: Provider) -> Self {
        match p {
            Provider::YouTube => Self::YouTube,
            Provider::SoundCloud => Self::SoundCloud,
        }
    }
}

/// `music_core::tags::Tag`.
#[derive(uniffi::Record)]
pub struct Tag {
    pub id: i64,
    pub name: String,
    pub track_count: i64,
    pub color: Option<String>,
}

impl From<tags::Tag> for Tag {
    fn from(t: tags::Tag) -> Self {
        Self {
            id: t.id,
            name: t.name,
            track_count: t.track_count,
            color: t.color,
        }
    }
}

/// `music_core::tags::TrackTag`: one tag on one track.
#[derive(uniffi::Record)]
pub struct TrackTag {
    pub track_id: i64,
    pub tag_id: i64,
    pub name: String,
    pub color: Option<String>,
}

impl From<tags::TrackTag> for TrackTag {
    fn from(t: tags::TrackTag) -> Self {
        Self {
            track_id: t.track_id,
            tag_id: t.tag_id,
            name: t.name,
            color: t.color,
        }
    }
}

/// `music_core::search::TagMode`.
#[derive(uniffi::Enum)]
pub enum TagMode {
    All,
    Any,
}

impl From<TagMode> for search::TagMode {
    fn from(m: TagMode) -> Self {
        match m {
            TagMode::All => Self::All,
            TagMode::Any => Self::Any,
        }
    }
}

/// `music_core::search::Sort`.
#[derive(uniffi::Enum)]
pub enum Sort {
    Auto,
    Title,
    Artist,
    DateAdded,
    DateUploaded,
    Duration,
    LastPlayed,
    PlayCount,
    Custom,
}

impl From<Sort> for search::Sort {
    fn from(s: Sort) -> Self {
        match s {
            Sort::Auto => Self::Auto,
            Sort::Title => Self::Title,
            Sort::Artist => Self::Artist,
            Sort::DateAdded => Self::DateAdded,
            Sort::DateUploaded => Self::DateUploaded,
            Sort::Duration => Self::Duration,
            Sort::LastPlayed => Self::LastPlayed,
            Sort::PlayCount => Self::PlayCount,
            Sort::Custom => Self::Custom,
        }
    }
}

/// `music_core::search::Direction`.
#[derive(uniffi::Enum)]
pub enum Direction {
    Asc,
    Desc,
}

impl From<Direction> for search::Direction {
    fn from(d: Direction) -> Self {
        match d {
            Direction::Asc => Self::Asc,
            Direction::Desc => Self::Desc,
        }
    }
}

/// `music_core::search::ArtistGroup`.
#[derive(uniffi::Record)]
pub struct ArtistGroup {
    pub artist: String,
    pub tracks: Vec<Track>,
}

impl From<search::ArtistGroup> for ArtistGroup {
    fn from(g: search::ArtistGroup) -> Self {
        Self {
            artist: g.artist,
            tracks: track_list(g.tracks),
        }
    }
}

#[uniffi::export]
impl Core {
    // --- library folders (commands/library.rs) --------------------------------

    /// Registers a folder by path. Refused, with the core's message, if it is
    /// already registered, nested in or around one, or holds the downloads.
    pub fn add_library_folder(&self, path: String) -> Result<LibraryFolder, FfiError> {
        block_on(library::add_folder(
            &self.pool,
            &self.paths,
            &self.download_dir,
            path,
        ))
        .map(Into::into)
    }

    pub fn list_library_folders(&self) -> Result<Vec<LibraryFolder>, FfiError> {
        block_on(library::list_folders(&self.pool))
            .map(|folders| folders.into_iter().map(Into::into).collect())
    }

    /// Detaches the folder's tracks and marks them missing; deletes nothing.
    pub fn remove_library_folder(&self, id: i64) -> Result<(), FfiError> {
        block_on(library::remove_folder(&self.pool, id))
    }

    // --- tracks (commands/tracks.rs) ------------------------------------------

    /// What opening a track's artist should lead to.
    pub fn artist_link(&self, track_id: i64) -> Result<ArtistLink, FfiError> {
        block_on(tracks::artist_link_for(&self.pool, track_id)).map(Into::into)
    }

    /// Every track kept in the library.
    pub fn list_tracks(&self) -> Result<Vec<Track>, FfiError> {
        block_on(tracks::list_tracks(&self.pool)).map(track_list)
    }

    pub fn track_details(&self, track_id: i64) -> Result<Option<Track>, FfiError> {
        block_on(tracks::track_details(&self.pool, track_id)).map(|t| t.map(Into::into))
    }

    /// Newest first; `None` takes the core's default limit.
    pub fn recently_played(&self, limit: Option<u32>) -> Result<Vec<Track>, FfiError> {
        block_on(tracks::recently_played(&self.pool, limit)).map(track_list)
    }

    pub fn set_in_library(&self, track_id: i64, in_library: bool) -> Result<(), FfiError> {
        block_on(tracks::set_in_library(
            &self.paths,
            &self.events,
            &self.pool,
            &self.covers,
            track_id,
            in_library,
        ))
    }

    /// Scans every registered folder. `None` when a scan was already running.
    pub fn rescan_library(&self) -> Result<Option<ScanSummary>, FfiError> {
        block_on(tracks::rescan_library(
            &self.events,
            &self.pool,
            &self.scan_lock,
            &self.covers,
        ))
        .map(|summary| summary.map(Into::into))
    }

    /// The file's own tags, for showing next to an edit or reverting to it.
    pub fn track_file_tags(&self, track_id: i64) -> Result<Option<FileTags>, FfiError> {
        block_on(tracks::track_file_tags(&self.pool, track_id)).map(|t| t.map(Into::into))
    }

    /// The editable title/artist/album. Written to the library, not the file.
    pub fn update_track_metadata(
        &self,
        track_id: i64,
        title: String,
        artist: Option<String>,
        album: Option<String>,
    ) -> Result<(), FfiError> {
        block_on(tracks::update_track_metadata(
            &self.pool, track_id, title, artist, album,
        ))
    }

    /// Returns how many tracks changed.
    pub fn set_many_in_library(
        &self,
        track_ids: Vec<i64>,
        in_library: bool,
    ) -> Result<u64, FfiError> {
        block_on(tracks::set_many_in_library(
            &self.paths,
            &self.events,
            &self.pool,
            &self.covers,
            track_ids,
            in_library,
        ))
        .map(|n| n as u64)
    }

    /// Which of these provider ids are already kept in the library.
    pub fn filed_remote_ids(
        &self,
        provider: Provider,
        remote_ids: Vec<String>,
    ) -> Result<Vec<String>, FfiError> {
        block_on(tracks::filed_remote_ids(
            &self.pool,
            provider.into(),
            remote_ids,
        ))
    }

    /// Returns how many tracks changed. `None` means "unknown artist".
    pub fn set_many_artists(
        &self,
        track_ids: Vec<i64>,
        artist: Option<String>,
    ) -> Result<u64, FfiError> {
        block_on(tracks::set_many_artists(&self.pool, track_ids, artist)).map(|n| n as u64)
    }

    // --- tags (commands/tags.rs) ----------------------------------------------

    /// Puts a tag on a track, creating the tag if the name is new.
    pub fn assign_tag(&self, track_id: i64, name: String) -> Result<Tag, FfiError> {
        block_on(tags::assign(&self.pool, track_id, &name)).map(Into::into)
    }

    pub fn remove_tag_from_track(&self, track_id: i64, tag_id: i64) -> Result<(), FfiError> {
        block_on(tags::remove_from_track(&self.pool, track_id, tag_id))
    }

    pub fn list_tags(&self) -> Result<Vec<Tag>, FfiError> {
        block_on(tags::list(&self.pool)).map(|tags| tags.into_iter().map(Into::into).collect())
    }

    /// Every tag on every track, in one list.
    pub fn list_track_tags(&self) -> Result<Vec<TrackTag>, FfiError> {
        block_on(tags::list_track_tags(&self.pool))
            .map(|tags| tags.into_iter().map(Into::into).collect())
    }

    pub fn rename_tag(&self, tag_id: i64, name: String) -> Result<Tag, FfiError> {
        block_on(tags::rename(&self.pool, tag_id, &name)).map(Into::into)
    }

    /// A name from [`Core::list_tag_colors`]; `None` lets the UI pick.
    pub fn set_tag_color(&self, tag_id: i64, color: Option<String>) -> Result<Tag, FfiError> {
        block_on(tags::set_color(&self.pool, tag_id, color.as_deref())).map(Into::into)
    }

    pub fn list_tag_colors(&self) -> Vec<String> {
        tags::colors()
    }

    pub fn delete_tag(&self, tag_id: i64) -> Result<(), FfiError> {
        block_on(tags::delete(&self.pool, tag_id))
    }

    // --- search (commands/search.rs) ------------------------------------------

    /// The library filtered by text and tags; `None` takes the core's defaults.
    pub fn query_library(
        &self,
        search: Option<String>,
        tag_ids: Vec<i64>,
        mode: Option<TagMode>,
        sort: Option<Sort>,
        direction: Option<Direction>,
    ) -> Result<Vec<Track>, FfiError> {
        block_on(search::query(
            &self.pool,
            search.as_deref(),
            &tag_ids,
            mode.map(Into::into),
            sort.map(Into::into),
            direction.map(Into::into),
        ))
        .map(track_list)
    }

    pub fn group_tracks_by_artist(&self) -> Result<Vec<ArtistGroup>, FfiError> {
        block_on(search::group_by_artist(&self.pool))
            .map(|groups| groups.into_iter().map(Into::into).collect())
    }
}
