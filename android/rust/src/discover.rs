//! The discover group (odd/tasks/android-app.md T9): one method per desktop
//! command in `src-tauri/src/shell/commands/{providers,youtube,radio}.rs`,
//! plus the two radio commands the desktop registers from `settings.rs`
//! (`set_autoplay_radio`, `radio_status`). Each calls the same `music_core`
//! function with the same arguments; records copy the core's types field by
//! field. Search results and credited artists reuse the playlists and library
//! groups' records (`crate::playlists::SearchResult`, `crate::library::Artist`),
//! since the core types are the same.
//!
//! Searching, crediting and building a station run yt-dlp (YouTube Music
//! search also asks music.youtube.com directly), as on desktop. The radio
//! itself is wired in `Core::new`, around the player's events.
//!
//! Every method that touches the database or the network blocks the calling
//! thread on the core's runtime, so Kotlin calls them off the main thread.

use std::future::Future;

use music_core::{autoplay, providers, radio, youtube};

use crate::library::{Artist, Provider};
use crate::playlists::{SearchKind, SearchResult};
use crate::{failed, Core, FfiError};

fn block_on<T>(future: impl Future<Output = Result<T, String>>) -> Result<T, FfiError> {
    music_core::runtime::handle().block_on(future).map_err(failed)
}

// --- records -----------------------------------------------------------------

/// `music_core::providers::ProviderInfo`: one entry in the provider picker.
#[derive(uniffi::Record)]
pub struct ProviderInfo {
    pub id: Provider,
    pub name: String,
    /// What this provider can be searched for.
    pub kinds: Vec<SearchKind>,
}

impl From<providers::ProviderInfo> for ProviderInfo {
    fn from(p: providers::ProviderInfo) -> Self {
        Self {
            id: p.id.into(),
            name: p.name.to_string(),
            kinds: p.kinds.iter().copied().map(Into::into).collect(),
        }
    }
}

/// `music_core::radio::Station`: a batch of recommendations, already saved.
#[derive(uniffi::Record)]
pub struct Station {
    /// Rows in the database, in the order to play them.
    pub track_ids: Vec<i64>,
    /// What the station was built around.
    pub seeded_by: String,
}

impl From<radio::Station> for Station {
    fn from(s: radio::Station) -> Self {
        Self {
            track_ids: s.track_ids,
            seeded_by: s.seeded_by,
        }
    }
}

/// `music_core::autoplay::RadioStatus`: what autoplay is doing right now.
/// The same fields arrive as `AppEvent::RadioStatus` whenever it changes.
#[derive(uniffi::Record)]
pub struct RadioStatus {
    /// A station is being fetched right now.
    pub busy: bool,
    pub seeded_by: Option<String>,
    pub notice: Option<String>,
}

impl From<autoplay::RadioStatus> for RadioStatus {
    fn from(s: autoplay::RadioStatus) -> Self {
        Self {
            busy: s.busy,
            seeded_by: s.seeded_by,
            notice: s.notice,
        }
    }
}

// The way back, for saving: a result goes out with a search and returns as
// the user's choice, as it round-trips through the desktop's webview. The
// core checks its id and URL again on the way in.

impl From<Artist> for youtube::Artist {
    fn from(a: Artist) -> Self {
        Self { name: a.name, url: a.url }
    }
}

impl From<SearchResult> for youtube::SearchResult {
    fn from(r: SearchResult) -> Self {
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
            // Not carried to Kotlin (`playlists::SearchResult`), and nothing
            // on the way in reads it: it only marks a desktop search row.
            preview: false,
            uploaded_at: r.uploaded_at,
        }
    }
}

fn results(found: Vec<youtube::SearchResult>) -> Vec<SearchResult> {
    found.into_iter().map(Into::into).collect()
}

#[uniffi::export]
impl Core {
    // --- providers (commands/providers.rs) ------------------------------------

    /// The providers the app can search, and what each can be searched for.
    pub fn list_providers(&self) -> Vec<ProviderInfo> {
        providers::catalogue().into_iter().map(Into::into).collect()
    }

    // --- youtube (commands/youtube.rs) ----------------------------------------

    /// Tracks from one provider matching `query`; `None` takes the core's
    /// default limit.
    pub fn search_provider(
        &self,
        provider: Provider,
        query: String,
        limit: Option<u32>,
    ) -> Result<Vec<SearchResult>, FfiError> {
        block_on(youtube::search_provider(&self.paths, provider.into(), query, limit)).map(results)
    }

    /// The YouTube Music catalogue, or a plain YouTube search when it does
    /// not answer.
    pub fn search_yt_music(
        &self,
        query: String,
        limit: Option<u32>,
    ) -> Result<Vec<SearchResult>, FfiError> {
        block_on(youtube::search_yt_music(&self.paths, query, limit)).map(results)
    }

    /// Saves a chosen result as a playable track (not filed in the library)
    /// and returns its id; the same result twice returns the same row.
    pub fn save_remote_track(&self, result: SearchResult) -> Result<i64, FfiError> {
        block_on(youtube::save_remote_track(&self.pool, result.into()))
    }

    /// Saves many results in one transaction; ids in the order given.
    pub fn save_remote_tracks(&self, results: Vec<SearchResult>) -> Result<Vec<i64>, FfiError> {
        block_on(youtube::save_remote_tracks(
            &self.pool,
            results.into_iter().map(Into::into).collect(),
        ))
    }

    /// Everyone credited on one YouTube track (a full extraction, seconds).
    pub fn track_artists(&self, url: String) -> Result<Vec<Artist>, FfiError> {
        block_on(youtube::track_artists(&self.paths, &self.pool, url))
            .map(|artists| artists.into_iter().map(Into::into).collect())
    }

    // --- radio (commands/radio.rs, and settings.rs's two radio commands) ------

    /// Recommendations after `track_id`, saved as rows and left out of
    /// `exclude`. Does not queue anything.
    pub fn station_for(&self, track_id: i64, exclude: Vec<i64>) -> Result<Station, FfiError> {
        block_on(radio::station_for(&self.paths, &self.pool, track_id, exclude)).map(Into::into)
    }

    /// Turns autoplay on or off, and saves the choice.
    pub fn set_autoplay_radio(&self, enabled: bool) {
        self.radio.set_enabled(enabled);
    }

    pub fn radio_status(&self) -> RadioStatus {
        self.radio.status().into()
    }
}
