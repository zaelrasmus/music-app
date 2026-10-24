//! The playlists group (odd/tasks/android-app.md T8): one method per desktop
//! command in `src-tauri/src/shell/commands/{playlists,collections}.rs`, each
//! calling the same `music_core` function with the same arguments, and
//! records that copy the core's return types field by field. Tracks reuse the
//! library group's records (`crate::library`), since the core type is the same.
//!
//! Collections (a provider's playlists and artists) are browsed, not stored:
//! searching and expanding them run yt-dlp, as on desktop.
//!
//! Every method blocks the calling thread on the core's runtime, so Kotlin
//! calls them off the main thread.

use std::future::Future;

use music_core::{collections, playlists, providers, youtube};

use crate::library::{Artist, Direction, Provider, Sort, TagMode, Track};
use crate::{failed, Core, FfiError};

fn block_on<T>(future: impl Future<Output = Result<T, String>>) -> Result<T, FfiError> {
    music_core::runtime::handle().block_on(future).map_err(failed)
}

// --- records -----------------------------------------------------------------

/// `music_core::playlists::Playlist`.
#[derive(uniffi::Record)]
pub struct Playlist {
    pub id: i64,
    pub name: String,
    pub cover_key: Option<String>,
    /// Unix seconds.
    pub created_at: i64,
    pub track_count: i64,
    /// The provider an imported playlist came from; `None` if made by hand.
    pub source: Option<String>,
    pub source_url: Option<String>,
    /// Non-empty makes it an artist collection.
    pub artist_rules: Vec<ArtistRule>,
}

impl From<playlists::Playlist> for Playlist {
    fn from(p: playlists::Playlist) -> Self {
        Self {
            id: p.id,
            name: p.name,
            cover_key: p.cover_key,
            created_at: p.created_at,
            track_count: p.track_count,
            source: p.source,
            source_url: p.source_url,
            artist_rules: p.artist_rules.into_iter().map(Into::into).collect(),
        }
    }
}

/// `music_core::playlists::ArtistRule`.
#[derive(uniffi::Record)]
pub struct ArtistRule {
    pub artist_key: String,
    pub label: String,
    pub avatar_url: Option<String>,
}

impl From<playlists::ArtistRule> for ArtistRule {
    fn from(r: playlists::ArtistRule) -> Self {
        Self {
            artist_key: r.artist_key,
            label: r.label,
            avatar_url: r.avatar_url,
        }
    }
}

/// `music_core::playlists::LibraryArtist`.
#[derive(uniffi::Record)]
pub struct LibraryArtist {
    pub artist_key: String,
    pub name: String,
    pub track_count: i64,
    pub source: Option<String>,
}

impl From<playlists::LibraryArtist> for LibraryArtist {
    fn from(a: playlists::LibraryArtist) -> Self {
        Self {
            artist_key: a.artist_key,
            name: a.name,
            track_count: a.track_count,
            source: a.source,
        }
    }
}

/// `music_core::playlists::PlaylistDetail`: the playlist and its tracks, in order.
#[derive(uniffi::Record)]
pub struct PlaylistDetail {
    pub playlist: Playlist,
    pub tracks: Vec<Track>,
}

impl From<playlists::PlaylistDetail> for PlaylistDetail {
    fn from(d: playlists::PlaylistDetail) -> Self {
        Self {
            playlist: d.playlist.into(),
            tracks: d.tracks.into_iter().map(Into::into).collect(),
        }
    }
}

/// `music_core::playlists::AddOutcome`.
#[derive(uniffi::Record)]
pub struct AddOutcome {
    pub added: u64,
    /// Already present, so left alone.
    pub skipped: u64,
}

impl From<playlists::AddOutcome> for AddOutcome {
    fn from(o: playlists::AddOutcome) -> Self {
        Self {
            added: o.added as u64,
            skipped: o.skipped as u64,
        }
    }
}

/// `music_core::playlists::PlaylistSort`.
#[derive(uniffi::Enum)]
pub enum PlaylistSort {
    LastPlayed,
    MostPlayed,
    Name,
    DateCreated,
}

impl From<PlaylistSort> for playlists::PlaylistSort {
    fn from(s: PlaylistSort) -> Self {
        match s {
            PlaylistSort::LastPlayed => Self::LastPlayed,
            PlaylistSort::MostPlayed => Self::MostPlayed,
            PlaylistSort::Name => Self::Name,
            PlaylistSort::DateCreated => Self::DateCreated,
        }
    }
}

impl From<providers::Provider> for Provider {
    fn from(p: providers::Provider) -> Self {
        match p {
            providers::Provider::YouTube => Self::YouTube,
            providers::Provider::SoundCloud => Self::SoundCloud,
        }
    }
}

/// `music_core::providers::SearchKind`.
#[derive(uniffi::Enum)]
pub enum SearchKind {
    Track,
    Playlist,
    /// A channel on YouTube, a user on SoundCloud.
    Artist,
}

impl From<SearchKind> for providers::SearchKind {
    fn from(k: SearchKind) -> Self {
        match k {
            SearchKind::Track => Self::Track,
            SearchKind::Playlist => Self::Playlist,
            SearchKind::Artist => Self::Artist,
        }
    }
}

impl From<providers::SearchKind> for SearchKind {
    fn from(k: providers::SearchKind) -> Self {
        match k {
            providers::SearchKind::Track => Self::Track,
            providers::SearchKind::Playlist => Self::Playlist,
            providers::SearchKind::Artist => Self::Artist,
        }
    }
}

/// `music_core::collections::Collection`: a provider's playlist or artist.
#[derive(uniffi::Record)]
pub struct Collection {
    pub provider: Provider,
    pub kind: SearchKind,
    /// What expanding, playing and importing all go through.
    pub url: String,
    pub title: String,
    pub uploader: Option<String>,
    pub item_count: Option<u64>,
    pub follower_count: Option<u64>,
    pub thumbnail_url: Option<String>,
}

impl From<collections::Collection> for Collection {
    fn from(c: collections::Collection) -> Self {
        Self {
            provider: c.provider.into(),
            kind: c.kind.into(),
            url: c.url,
            title: c.title,
            uploader: c.uploader,
            item_count: c.item_count,
            follower_count: c.follower_count,
            thumbnail_url: c.thumbnail_url,
        }
    }
}

/// `music_core::youtube::SearchResult`: one provider track, not yet saved.
#[derive(uniffi::Record)]
pub struct SearchResult {
    pub provider: Provider,
    pub remote_id: String,
    pub remote_url: String,
    pub title: String,
    pub channel: Option<String>,
    pub duration_secs: Option<f64>,
    pub view_count: Option<u64>,
    pub thumbnail_url: Option<String>,
    pub channel_url: Option<String>,
    pub is_live: bool,
    pub artists: Vec<Artist>,
    pub collaboration: bool,
    /// Unix seconds, when the provider says.
    pub uploaded_at: Option<i64>,
}

impl From<youtube::SearchResult> for SearchResult {
    fn from(r: youtube::SearchResult) -> Self {
        Self {
            provider: r.provider.into(),
            remote_id: r.remote_id,
            remote_url: r.remote_url,
            title: r.title,
            channel: r.channel,
            duration_secs: r.duration_secs,
            view_count: r.view_count,
            thumbnail_url: r.thumbnail_url,
            channel_url: r.channel_url,
            is_live: r.is_live,
            artists: r.artists.into_iter().map(Into::into).collect(),
            collaboration: r.collaboration,
            uploaded_at: r.uploaded_at,
        }
    }
}

/// `music_core::collections::Expansion`: a collection's page and its tracks.
#[derive(uniffi::Record)]
pub struct Expansion {
    pub collection: Collection,
    pub tracks: Vec<SearchResult>,
}

impl From<collections::Expansion> for Expansion {
    fn from(e: collections::Expansion) -> Self {
        Self {
            collection: e.collection.into(),
            tracks: e.tracks.into_iter().map(Into::into).collect(),
        }
    }
}

#[uniffi::export]
impl Core {
    // --- playlists (commands/playlists.rs) ------------------------------------

    pub fn create_playlist(&self, name: String) -> Result<Playlist, FfiError> {
        block_on(playlists::create_playlist(&self.pool, name)).map(Into::into)
    }

    /// A playlist from a provider's, remembering where it came from. The
    /// tracks are already saved rows; they are not filed in the library.
    pub fn import_playlist(
        &self,
        name: String,
        source: Provider,
        source_url: String,
        track_ids: Vec<i64>,
    ) -> Result<Playlist, FfiError> {
        block_on(playlists::import_playlist(
            &self.pool,
            name,
            source.into(),
            source_url,
            track_ids,
        ))
        .map(Into::into)
    }

    pub fn rename_playlist(&self, playlist_id: i64, name: String) -> Result<(), FfiError> {
        block_on(playlists::rename_playlist(&self.pool, playlist_id, name))
    }

    /// Deletes the playlist, not its tracks.
    pub fn delete_playlist(&self, playlist_id: i64) -> Result<(), FfiError> {
        block_on(playlists::delete_playlist(&self.pool, playlist_id))
    }

    /// `None` takes the core's defaults (last played, descending).
    pub fn list_playlists(
        &self,
        sort: Option<PlaylistSort>,
        direction: Option<Direction>,
    ) -> Result<Vec<Playlist>, FfiError> {
        block_on(playlists::list_playlists(
            &self.pool,
            sort.map(Into::into),
            direction.map(Into::into),
        ))
        .map(|playlists| playlists.into_iter().map(Into::into).collect())
    }

    /// The playlist and its tracks, optionally narrowed by text and tags.
    pub fn get_playlist(
        &self,
        playlist_id: i64,
        search: Option<String>,
        tag_ids: Option<Vec<i64>>,
        mode: Option<TagMode>,
        sort: Option<Sort>,
        direction: Option<Direction>,
    ) -> Result<PlaylistDetail, FfiError> {
        block_on(playlists::get_playlist(
            &self.pool,
            playlist_id,
            search,
            tag_ids,
            mode.map(Into::into),
            sort.map(Into::into),
            direction.map(Into::into),
        ))
        .map(Into::into)
    }

    pub fn add_tracks_to_playlist(
        &self,
        playlist_id: i64,
        track_ids: Vec<i64>,
    ) -> Result<AddOutcome, FfiError> {
        block_on(playlists::add_tracks(&self.pool, playlist_id, track_ids)).map(Into::into)
    }

    pub fn remove_track_from_playlist(
        &self,
        playlist_id: i64,
        track_id: i64,
    ) -> Result<(), FfiError> {
        block_on(playlists::remove_track_from_playlist(
            &self.pool,
            playlist_id,
            track_id,
        ))
    }

    /// Moves a track to `new_position`, shifting everything between.
    pub fn reorder_playlist_track(
        &self,
        playlist_id: i64,
        track_id: i64,
        new_position: i64,
    ) -> Result<(), FfiError> {
        block_on(playlists::reorder_playlist_track(
            &self.pool,
            playlist_id,
            track_id,
            new_position,
        ))
    }

    /// Every artist in the library, for the artist-rule picker.
    pub fn list_library_artists(&self) -> Result<Vec<LibraryArtist>, FfiError> {
        block_on(playlists::list_library_artists(&self.pool))
            .map(|artists| artists.into_iter().map(Into::into).collect())
    }

    /// Makes the playlist fill itself from an artist's library tracks.
    pub fn add_playlist_artist_rule(
        &self,
        playlist_id: i64,
        label: String,
    ) -> Result<Playlist, FfiError> {
        block_on(playlists::add_playlist_artist_rule(
            &self.paths,
            &self.pool,
            playlist_id,
            label,
        ))
        .map(Into::into)
    }

    pub fn remove_playlist_artist_rule(
        &self,
        playlist_id: i64,
        artist_key: String,
    ) -> Result<Playlist, FfiError> {
        block_on(playlists::remove_playlist_artist_rule(
            &self.pool,
            playlist_id,
            artist_key,
        ))
        .map(Into::into)
    }

    /// Files every track of the playlist in the library; returns how many
    /// were newly filed.
    pub fn add_playlist_to_library(&self, playlist_id: i64) -> Result<u64, FfiError> {
        block_on(playlists::add_playlist_to_library(
            &self.paths,
            &self.events,
            &self.pool,
            &self.covers,
            playlist_id,
        ))
        .map(|n| n as u64)
    }

    /// Counts a play of the playlist itself (its sort order), not of its tracks.
    pub fn mark_playlist_played(&self, playlist_id: i64) -> Result<(), FfiError> {
        block_on(playlists::mark_playlist_played(&self.pool, playlist_id))
    }

    // --- collections (commands/collections.rs) --------------------------------

    /// A provider's playlists or artists matching `query`; empty where the
    /// provider cannot be searched that way.
    pub fn search_collections(
        &self,
        provider: Provider,
        kind: SearchKind,
        query: String,
    ) -> Result<Vec<Collection>, FfiError> {
        block_on(collections::search(
            &self.paths,
            provider.into(),
            kind.into(),
            query,
        ))
        .map(|found| found.into_iter().map(Into::into).collect())
    }

    /// The tracks behind a playlist, album or artist page, capped at
    /// [`Core::max_expanded_tracks`].
    pub fn expand_collection(
        &self,
        provider: Provider,
        kind: SearchKind,
        url: String,
    ) -> Result<Expansion, FfiError> {
        block_on(collections::expand_collection(
            &self.paths,
            provider.into(),
            kind.into(),
            url,
        ))
        .map(Into::into)
    }

    pub fn max_expanded_tracks(&self) -> u32 {
        collections::max_expanded_tracks()
    }
}
