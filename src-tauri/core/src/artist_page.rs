//! An artist's page, as tabs: Overview, Songs, Releases, Videos, Playlists.
//!
//! [`crate::collections`] opens an artist as one flat list of up to 200
//! uploads in whatever order yt-dlp produced them. That is the right answer to
//! "play this channel" and the wrong one to "what has this person made": the
//! popular songs, the albums and the newest track are all in there somewhere,
//! and nothing says which is which. Every provider knows more than that, each
//! in its own way, and this module asks each one the questions it can answer.
//!
//! # Three catalogues, not two providers
//!
//! [`Provider`] has two values and this has three, because a YouTube channel
//! can be read two entirely different ways. YouTube Music knows an *artist*:
//! top songs with play counts and the album each is on, albums and singles
//! with years, videos. Plain YouTube knows a *channel*: uploads with view
//! counts, the playlists its owner made, and sometimes a Releases tab. The
//! same `youtube.com/channel/UC…` URL can be either -- measured, browsing
//! Bonobo's ordinary channel id in YouTube Music answers with the merged
//! artist page -- so [`artist_source`] asks YouTube Music first, and the
//! answer decides which questions every tab asks afterwards.
//!
//! # One command per tab
//!
//! Each tab is fetched by its own function so the page can load them lazily
//! and in parallel, and so one that fails takes only itself down. They share
//! work through a small in-process memo ([`Memo`]): the overview and the tabs
//! need the same first pages, asked for at the same moment, and paying for an
//! artist page or a yt-dlp extraction twice to answer one screen would make
//! the slowest provider slower still. Nothing here is stored beyond that --
//! like everything in `collections`, an artist page is view state.
//!
//! # What each tab costs (measured on Bonobo, November 2026)
//!
//! - YouTube Music: one `youtubei/v1/browse` call for the artist (~0.6 s)
//!   answers the whole overview; Songs is one more for its "see all"
//!   playlist (100 songs a page, then a continuation); Releases one more per
//!   kind (Albums, Singles & EPs), in parallel.
//! - SoundCloud: one `/resolve` for the user, then one `api-v2` request per
//!   tab (`toptracks`, `tracks`, `albums`, `playlists_without_albums`), each
//!   a few hundred milliseconds, paged by `next_href`.
//! - YouTube channel: one yt-dlp `--flat-playlist` process per tab
//!   (`/videos`, `/releases`, `/playlists`), ~2.7 s each before any entry is
//!   read. The three run in parallel, and none of them can page: the
//!   existing cap of [`MAX_EXPANDED`](crate::collections::max_expanded_tracks)
//!   applies.

use std::future::Future;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tokio::sync::OnceCell;

use crate::collections::{Collection, Expansion};
use crate::paths::AppPaths;
use crate::providers::{Provider, SearchKind};
use crate::youtube::SearchResult;

// --- the contract --------------------------------------------------------

/// Which catalogue an artist page reads.
///
/// Not a [`Provider`]: YouTube Music and a plain YouTube channel are the same
/// provider -- the same video ids, the same streams, the same `tracks.source`
/// -- and two different sets of answers. See the module docs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ts_rs::TS)]
pub enum ArtistSource {
    #[serde(rename = "youtubeMusic")]
    YouTubeMusic,
    #[serde(rename = "soundcloud")]
    SoundCloud,
    #[serde(rename = "youtube")]
    YouTube,
}

impl ArtistSource {
    /// The provider every track found here belongs to.
    pub fn provider(self) -> Provider {
        match self {
            ArtistSource::YouTubeMusic | ArtistSource::YouTube => Provider::YouTube,
            ArtistSource::SoundCloud => Provider::SoundCloud,
        }
    }
}

/// One tab of the page.
///
/// The labels are the page's business: Songs reads "Tracks" on SoundCloud and
/// "Uploads" on a YouTube channel, and Releases reads "Albums" on SoundCloud.
/// What the tab *holds* is the same everywhere, which is what this names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "lowercase")]
pub enum ArtistTab {
    Overview,
    Songs,
    Releases,
    Videos,
    Playlists,
}

/// A tab this artist has, and how much is behind it when the provider says.
#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct ArtistTabInfo {
    pub tab: ArtistTab,
    /// Never guessed. YouTube Music reports no counts at all, and a number
    /// read off a first page would undercount everything that pages.
    pub count: Option<u64>,
}

/// A track on an artist page, with the release it is on when that is known.
///
/// Flattened rather than a new field on [`SearchResult`], deliberately: the
/// serialized shape *is* a `SearchResult` with one more key, so anything that
/// plays or saves a search row takes one of these unchanged (the extra key is
/// ignored on the way back in), while `SearchResult` itself -- which other
/// shells construct field by field -- stays exactly as it was.
#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct CatalogTrack {
    #[serde(flatten)]
    pub track: SearchResult,
    pub release: Option<TrackRelease>,
}

impl CatalogTrack {
    /// A track the provider placed on no release, or did not say.
    pub fn loose(track: SearchResult) -> Self {
        Self { track, release: None }
    }
}

/// The release a track is on: enough to name it, group by it and open it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct TrackRelease {
    /// What [`open_release`] takes: a `MPREb_…` browse id on YouTube Music,
    /// the set's page on SoundCloud.
    pub id: String,
    pub title: String,
    /// Filled from the artist's release list when the row itself does not
    /// say, which on YouTube Music it never does.
    pub year: Option<i32>,
}

/// An album, single, EP or playlist, as a card.
#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct Release {
    pub source: ArtistSource,
    /// What [`open_release`] takes. A `MPREb_…` browse id on YouTube Music;
    /// the set's or the playlist's page on SoundCloud and YouTube.
    pub id: String,
    /// The provider's own page, for "Open on …". Not necessarily something
    /// expanding accepts: a YouTube Music album lives on music.youtube.com.
    pub url: Option<String>,
    pub title: String,
    pub kind: ReleaseKind,
    pub year: Option<i32>,
    /// When it came out, in unix seconds, where the provider dates releases
    /// to the day. Only SoundCloud does.
    pub released_at: Option<i64>,
    pub thumbnail_url: Option<String>,
    /// How many tracks, when the provider says. Never guessed.
    pub track_count: Option<u64>,
}

/// What a release is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ts_rs::TS)]
#[serde(rename_all = "lowercase")]
pub enum ReleaseKind {
    Album,
    Single,
    Ep,
    Playlist,
    /// A release whose kind the provider does not say. A YouTube channel's
    /// Releases tab lists albums and singles alike, titled and nothing else.
    Other,
}

/// The Songs (Tracks, Uploads) tab, or one more page of it.
#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct ArtistTracks {
    pub source: ArtistSource,
    pub tracks: Vec<CatalogTrack>,
    /// The sort this list already arrives in, if it is one of them.
    ///
    /// SoundCloud's tracks and a channel's uploads come newest first.
    /// YouTube Music's song list is in its own "top" order, which mixes plays
    /// with recency and is none of the five, so `None`.
    pub order: Option<SongSort>,
    /// Every sort, each saying whether this provider can give it and why not.
    /// The page sorts the loaded list itself; this is what it may offer.
    pub sorts: Vec<SortOption>,
    /// Passed back to the same command for the next page. `None` when there
    /// is no more, or when the provider cannot page (see `capped`).
    pub continuation: Option<String>,
    /// Whether the list stopped at the cap with more upstream and no way to
    /// page -- a YouTube channel's uploads through yt-dlp.
    pub capped: bool,
}

/// A grid tab: releases or playlists, or one more page of them.
#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct ArtistReleases {
    pub source: ArtistSource,
    /// Newest first where the provider dates them; in the provider's own
    /// order where it does not.
    pub releases: Vec<Release>,
    pub continuation: Option<String>,
}

/// The five ways the Songs tab can be ordered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "lowercase")]
pub enum SongSort {
    Popular,
    Newest,
    Oldest,
    /// A–Z.
    Title,
    /// Grouped under each release, newest release first.
    Release,
}

/// What a sort actually orders by, which differs by provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub enum SortBasis {
    Plays,
    Views,
    /// To the second, as the provider recorded the upload.
    UploadDate,
    /// From YouTube's "3 weeks ago", via yt-dlp's `approximate_date`: right
    /// to the day for recent uploads and coarser the older they get.
    ApproximateUploadDate,
    /// The year of the release a song is on. YouTube Music dates nothing
    /// more finely, so songs from one album tie.
    ReleaseYear,
    Title,
    Release,
}

/// One entry of the sort menu.
#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct SortOption {
    pub sort: SongSort,
    pub basis: SortBasis,
    pub available: bool,
    /// Why not, in a sentence the menu can show, when `available` is false.
    pub reason: Option<String>,
}

/// The Overview tab: the header and a compact summary of every other tab.
#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct ArtistOverview {
    pub source: ArtistSource,
    /// The header: name, picture, followers or subscribers, and the URL
    /// every tab command takes.
    pub artist: Collection,
    /// YouTube Music's "monthly audience", which is a different number from
    /// subscribers and the more telling one.
    pub monthly_audience: Option<u64>,
    /// The tabs this artist has, Overview first. A tab with nothing in it is
    /// left out rather than shown empty.
    pub tabs: Vec<ArtistTabInfo>,
    /// The first few popular songs, most played first (most viewed uploads
    /// on a YouTube channel).
    pub popular: Vec<CatalogTrack>,
    /// The newest track (SoundCloud) or upload (YouTube).
    pub latest_track: Option<CatalogTrack>,
    /// The newest release (YouTube Music).
    pub latest_release: Option<Release>,
    pub releases: Vec<Release>,
    pub playlists: Vec<Release>,
    pub videos: Vec<CatalogTrack>,
    /// "Fans might also like", where the provider offers it (YouTube Music).
    pub related: Vec<Collection>,
    /// The sections that could not be loaded. The rest of the overview is
    /// still good, which is the point of reporting these instead of failing.
    pub errors: Vec<SectionError>,
}

/// A section of the overview that failed, and why.
#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct SectionError {
    pub tab: ArtistTab,
    pub message: String,
}

/// Writes this module's boundary types into `dir`, the way
/// [`crate::contract::export_bindings`] writes everyone else's.
///
/// Its own function only until these roots join the list in `contract.rs`,
/// where they belong; `tests/bindings.rs` calls both so the committed
/// bindings stay checked either way.
pub fn export_bindings(dir: &std::path::Path) -> std::io::Result<()> {
    use ts_rs::{Config, TS};

    let cfg = Config::new().with_large_int("number").with_out_dir(dir);
    macro_rules! export {
        ($($ty:ty),* $(,)?) => {
            $(<$ty as TS>::export_all(&cfg).map_err(std::io::Error::other)?;)*
        };
    }
    export!(ArtistSource, ArtistOverview, ArtistTracks, ArtistReleases, SongSort);
    Ok(())
}

/// How many entries of each section the overview carries.
const OVERVIEW_ROWS: usize = 10;

// --- entry points ----------------------------------------------------------

/// Which catalogue `url` is read from.
///
/// SoundCloud is SoundCloud. A YouTube URL naming a channel id is offered to
/// YouTube Music first and is an artist there if the page it answers with has
/// songs or releases on it; anything else -- a `@handle`, a channel YouTube
/// Music knows only as a channel, YouTube Music not answering -- is read as a
/// plain channel. The YouTube Music page is memoized, so the overview asked
/// for straight afterwards costs nothing more.
pub async fn artist_source(provider: Provider, url: &str) -> Result<ArtistSource, String> {
    let music = provider == Provider::YouTube && is_music_channel_url(url);
    if !provider.accepts_url(url) && !music {
        return Err(format!(
            "That does not look like a {} link.",
            provider.display_name()
        ));
    }

    if provider == Provider::SoundCloud {
        return Ok(ArtistSource::SoundCloud);
    }

    let Some(channel_id) = channel_id(url) else {
        return Ok(ArtistSource::YouTube);
    };
    match ytm_artist(&channel_id).await {
        Ok(page) if page.is_artist() => Ok(ArtistSource::YouTubeMusic),
        _ => Ok(ArtistSource::YouTube),
    }
}

/// The Overview tab, for a URL whose source [`artist_source`] decided.
pub async fn artist_overview(
    paths: &AppPaths,
    source: ArtistSource,
    url: &str,
) -> Result<ArtistOverview, String> {
    match source {
        ArtistSource::YouTubeMusic => ytm_overview(&music_channel(url)?).await,
        ArtistSource::SoundCloud => sc_overview(&soundcloud_artist(url)?).await,
        ArtistSource::YouTube => yt_overview(paths, &youtube_channel(url)?).await,
    }
}

/// The Songs tab, or the page after `continuation`.
pub async fn artist_songs(
    paths: &AppPaths,
    source: ArtistSource,
    url: &str,
    continuation: Option<String>,
) -> Result<ArtistTracks, String> {
    match source {
        ArtistSource::YouTubeMusic => ytm_songs(&music_channel(url)?, continuation).await,
        ArtistSource::SoundCloud => sc_songs(&soundcloud_artist(url)?, continuation).await,
        ArtistSource::YouTube => {
            refuse_paging(continuation)?;
            yt_songs(paths, &youtube_channel(url)?).await
        }
    }
}

/// The Releases (Albums) tab, or the page after `continuation`.
pub async fn artist_releases(
    paths: &AppPaths,
    source: ArtistSource,
    url: &str,
    continuation: Option<String>,
) -> Result<ArtistReleases, String> {
    match source {
        ArtistSource::YouTubeMusic => {
            refuse_paging(continuation)?;
            let releases = ytm_discography(&music_channel(url)?).await?;
            Ok(ArtistReleases {
                source,
                releases: releases.as_ref().clone(),
                continuation: None,
            })
        }
        ArtistSource::SoundCloud => {
            sc_sets(&soundcloud_artist(url)?, SetsTab::Albums, continuation).await
        }
        ArtistSource::YouTube => {
            refuse_paging(continuation)?;
            let tab = yt_tab(paths, &youtube_channel(url)?, ChannelTab::Releases).await?;
            Ok(ArtistReleases {
                source,
                releases: tab.items.clone(),
                continuation: None,
            })
        }
    }
}

/// The Videos tab. YouTube Music only: on a YouTube channel every upload is
/// a video and the Uploads tab already lists them, and SoundCloud has none.
pub async fn artist_videos(
    source: ArtistSource,
    url: &str,
    continuation: Option<String>,
) -> Result<ArtistTracks, String> {
    match source {
        ArtistSource::YouTubeMusic => ytm_videos(&music_channel(url)?, continuation).await,
        _ => Err(no_such_tab(source, "videos")),
    }
}

/// The Playlists tab. SoundCloud and YouTube channels; YouTube Music's
/// artist page has none of its own.
pub async fn artist_playlists(
    paths: &AppPaths,
    source: ArtistSource,
    url: &str,
    continuation: Option<String>,
) -> Result<ArtistReleases, String> {
    match source {
        ArtistSource::SoundCloud => {
            sc_sets(&soundcloud_artist(url)?, SetsTab::Playlists, continuation).await
        }
        ArtistSource::YouTube => {
            refuse_paging(continuation)?;
            let tab = yt_tab(paths, &youtube_channel(url)?, ChannelTab::Playlists).await?;
            Ok(ArtistReleases {
                source,
                releases: tab.items.clone(),
                continuation: None,
            })
        }
        ArtistSource::YouTubeMusic => Err(no_such_tab(source, "playlists")),
    }
}

/// Opens a release or playlist card as a collection and its tracks.
///
/// The same [`Expansion`] `expand_collection` returns, so the page that
/// already shows an opened playlist shows this too. SoundCloud sets and
/// YouTube playlists go through exactly that; a YouTube Music album is read
/// from its own page, which carries play counts and the album's own name,
/// and comes back with a `youtube.com/playlist` URL that expanding,
/// importing and saving all accept.
pub async fn open_release(
    paths: &AppPaths,
    source: ArtistSource,
    id: String,
) -> Result<Expansion, String> {
    match source {
        ArtistSource::YouTubeMusic => {
            if !is_album_id(&id) {
                return Err("That is not a YouTube Music album.".to_string());
            }
            let album = crate::ytmusic::album(&id).await?;
            Ok(album.into_expansion())
        }
        ArtistSource::SoundCloud | ArtistSource::YouTube => {
            crate::collections::expand_collection(paths, source.provider(), SearchKind::Playlist, id)
                .await
        }
    }
}

fn refuse_paging(continuation: Option<String>) -> Result<(), String> {
    match continuation {
        None => Ok(()),
        Some(_) => Err("There is no next page to load here.".to_string()),
    }
}

fn no_such_tab(source: ArtistSource, tab: &str) -> String {
    let name = match source {
        ArtistSource::YouTubeMusic => "YouTube Music",
        ArtistSource::SoundCloud => "SoundCloud",
        ArtistSource::YouTube => "A YouTube channel",
    };
    format!("{name} has no {tab} tab for an artist.")
}

// --- YouTube Music -------------------------------------------------------

/// The artist page, once per channel for a few minutes. Every YouTube Music
/// tab starts here: it holds the "see all" browse ids the tabs follow.
static YTM_ARTISTS: Memo<Arc<crate::ytmusic::ArtistPage>> = Memo::new();
/// Every release, newest first: the Releases tab, and the years songs sort by.
static YTM_DISCOGRAPHY: Memo<Arc<Vec<Release>>> = Memo::new();

async fn ytm_artist(channel_id: &str) -> Result<Arc<crate::ytmusic::ArtistPage>, String> {
    let id = channel_id.to_string();
    YTM_ARTISTS
        .get(channel_id, || async move {
            crate::ytmusic::artist(&id).await.map(Arc::new)
        })
        .await
}

async fn ytm_overview(channel_id: &str) -> Result<ArtistOverview, String> {
    let page = ytm_artist(channel_id).await?;

    // The shelves already carry their years, so the overview needs no second
    // request to date its songs.
    let mut releases: Vec<Release> = page.albums.iter().chain(&page.singles).cloned().collect();
    newest_first(&mut releases);
    let mut popular: Vec<CatalogTrack> = page.top_songs.clone();
    fill_years(&mut popular, &releases);
    // Most played first. The shelf is YouTube Music's own top order, which
    // puts a week-old single above the song with a hundred times its plays.
    sort_by_plays(&mut popular);
    popular.truncate(OVERVIEW_ROWS);

    let mut tabs = vec![tab(ArtistTab::Overview)];
    if !page.top_songs.is_empty() {
        tabs.push(tab(ArtistTab::Songs));
    }
    if !releases.is_empty() {
        tabs.push(tab(ArtistTab::Releases));
    }
    if !page.videos.is_empty() {
        tabs.push(tab(ArtistTab::Videos));
    }

    Ok(ArtistOverview {
        source: ArtistSource::YouTubeMusic,
        artist: page.collection(channel_id),
        monthly_audience: page.monthly_audience,
        tabs,
        popular,
        latest_track: None,
        latest_release: releases.first().cloned(),
        releases: releases.into_iter().take(OVERVIEW_ROWS).collect(),
        playlists: Vec::new(),
        videos: page.videos.iter().take(OVERVIEW_ROWS).cloned().collect(),
        related: page.related.clone(),
        errors: Vec::new(),
    })
}

async fn ytm_discography(channel_id: &str) -> Result<Arc<Vec<Release>>, String> {
    let id = channel_id.to_string();
    YTM_DISCOGRAPHY
        .get(channel_id, || async move {
            let page = ytm_artist(&id).await?;
            let (albums, singles) = tokio::join!(
                crate::ytmusic::releases_or_shelf(
                    page.albums_browse.as_ref(),
                    &page.albums,
                    ReleaseKind::Album,
                ),
                crate::ytmusic::releases_or_shelf(
                    page.singles_browse.as_ref(),
                    &page.singles,
                    ReleaseKind::Single,
                ),
            );
            let mut releases = albums?;
            releases.extend(singles?);
            newest_first(&mut releases);
            Ok(Arc::new(releases))
        })
        .await
}

async fn ytm_songs(channel_id: &str, continuation: Option<String>) -> Result<ArtistTracks, String> {
    let page = ytm_artist(channel_id).await?;

    let listing = async {
        match (&continuation, &page.songs_browse) {
            (Some(token), _) => crate::ytmusic::continue_listing(token).await,
            (None, Some(browse)) => crate::ytmusic::listing(browse).await,
            // No "see all": the shelf is every song there is.
            (None, None) => Ok((page.top_songs.clone(), None)),
        }
    };
    // In parallel, and allowed to fail: the years are what Newest, Oldest and
    // By release sort on, and a list without them is still a list.
    let (listing, discography) = tokio::join!(listing, ytm_discography(channel_id));
    let (mut tracks, next) = listing?;

    if let Ok(releases) = &discography {
        fill_years(&mut tracks, releases);
    }

    Ok(ArtistTracks {
        source: ArtistSource::YouTubeMusic,
        sorts: sorts(ArtistSource::YouTubeMusic, &tracks, discography.is_ok()),
        tracks,
        order: None,
        continuation: next,
        capped: false,
    })
}

async fn ytm_videos(channel_id: &str, continuation: Option<String>) -> Result<ArtistTracks, String> {
    let page = ytm_artist(channel_id).await?;

    let (tracks, next) = match (&continuation, &page.videos_browse) {
        (Some(token), _) => crate::ytmusic::continue_listing(token).await?,
        (None, Some(browse)) => crate::ytmusic::listing(browse).await?,
        (None, None) => (page.videos.clone(), None),
    };

    Ok(ArtistTracks {
        source: ArtistSource::YouTubeMusic,
        sorts: sorts(ArtistSource::YouTubeMusic, &tracks, false),
        tracks,
        order: None,
        continuation: next,
        capped: false,
    })
}

// --- SoundCloud ------------------------------------------------------------

/// The user behind an artist URL, once per URL for a few minutes. Every
/// SoundCloud tab needs its numeric id, and only `/resolve` knows it.
static SC_USERS: Memo<Arc<crate::soundcloud::User>> = Memo::new();
/// First pages, shared by the overview and the tab that shows them in full.
static SC_TRACKS: Memo<Arc<(Vec<CatalogTrack>, Option<String>)>> = Memo::new();
static SC_SETS: Memo<Arc<crate::soundcloud::SetsPage>> = Memo::new();

/// The two grids SoundCloud has for a user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SetsTab {
    Albums,
    Playlists,
}

impl SetsTab {
    fn endpoint(self) -> &'static str {
        match self {
            SetsTab::Albums => "albums",
            // `playlists` would list the albums a second time.
            SetsTab::Playlists => "playlists_without_albums",
        }
    }
}

async fn sc_user(url: &str) -> Result<Arc<crate::soundcloud::User>, String> {
    let owned = url.to_string();
    SC_USERS
        .get(url, || async move { crate::soundcloud::user(&owned).await.map(Arc::new) })
        .await
}

async fn sc_first_tracks(user_id: u64) -> Result<Arc<(Vec<CatalogTrack>, Option<String>)>, String> {
    SC_TRACKS
        .get(&user_id.to_string(), || async move {
            let path = format!("users/{user_id}/tracks");
            crate::soundcloud::track_page(&path, None).await.map(Arc::new)
        })
        .await
}

async fn sc_first_sets(user_id: u64, tab: SetsTab) -> Result<Arc<crate::soundcloud::SetsPage>, String> {
    let key = format!("{user_id}/{}", tab.endpoint());
    SC_SETS
        .get(&key, || async move {
            let path = format!("users/{user_id}/{}", tab.endpoint());
            crate::soundcloud::sets_page(&path, None, tab == SetsTab::Albums)
                .await
                .map(Arc::new)
        })
        .await
}

async fn sc_overview(url: &str) -> Result<ArtistOverview, String> {
    let user = sc_user(url).await?;
    let id = user.id;

    let top_path = format!("users/{id}/toptracks");
    let (top, tracks, albums, playlists) = tokio::join!(
        crate::soundcloud::track_page(&top_path, None),
        sc_first_tracks(id),
        sc_first_sets(id, SetsTab::Albums),
        sc_first_sets(id, SetsTab::Playlists),
    );

    let mut errors = Vec::new();
    let mut popular = match top {
        Ok((tracks, _)) => tracks,
        Err(message) => {
            errors.push(SectionError { tab: ArtistTab::Songs, message });
            Vec::new()
        }
    };
    if let Ok(albums) = &albums {
        albums.place(&mut popular);
    }
    sort_by_plays(&mut popular);
    popular.truncate(OVERVIEW_ROWS);

    let latest_track = match &tracks {
        Ok(page) => page.0.first().cloned(),
        Err(message) => {
            // Reported once: the popular list is the same tab.
            if errors.is_empty() {
                errors.push(SectionError { tab: ArtistTab::Songs, message: message.clone() });
            }
            None
        }
    };

    let mut tabs = vec![tab(ArtistTab::Overview)];
    if user.track_count != Some(0) {
        tabs.push(ArtistTabInfo { tab: ArtistTab::Songs, count: user.track_count });
    }
    let releases = sets_section(&albums, ArtistTab::Releases, &mut tabs, &mut errors);
    let playlists = sets_section(&playlists, ArtistTab::Playlists, &mut tabs, &mut errors);

    Ok(ArtistOverview {
        source: ArtistSource::SoundCloud,
        artist: user.collection.clone(),
        monthly_audience: None,
        tabs,
        popular,
        latest_track,
        latest_release: releases.first().cloned(),
        releases,
        playlists,
        videos: Vec::new(),
        related: Vec::new(),
        errors,
    })
}

/// One grid of the SoundCloud overview: its first cards, and its tab when
/// there is anything to put in it.
fn sets_section(
    page: &Result<Arc<crate::soundcloud::SetsPage>, String>,
    which: ArtistTab,
    tabs: &mut Vec<ArtistTabInfo>,
    errors: &mut Vec<SectionError>,
) -> Vec<Release> {
    match page {
        Ok(page) if page.sets.is_empty() => Vec::new(),
        Ok(page) => {
            tabs.push(ArtistTabInfo {
                tab: which,
                // Counted only when the first page was the whole list.
                count: page.next.is_none().then_some(page.sets.len() as u64),
            });
            page.sets.iter().take(OVERVIEW_ROWS).map(|set| set.release.clone()).collect()
        }
        Err(message) => {
            // Kept as a tab: it exists, it only failed to load this time.
            tabs.push(tab(which));
            errors.push(SectionError { tab: which, message: message.clone() });
            Vec::new()
        }
    }
}

async fn sc_songs(url: &str, continuation: Option<String>) -> Result<ArtistTracks, String> {
    let user = sc_user(url).await?;

    let page = async {
        match continuation {
            Some(next) => {
                crate::soundcloud::track_page(&format!("users/{}/tracks", user.id), Some(&next)).await
            }
            None => sc_first_tracks(user.id).await.map(|page| page.as_ref().clone()),
        }
    };
    let (page, albums) = tokio::join!(page, sc_first_sets(user.id, SetsTab::Albums));
    let (mut tracks, next) = page?;

    if let Ok(albums) = &albums {
        albums.place(&mut tracks);
    }

    Ok(ArtistTracks {
        source: ArtistSource::SoundCloud,
        sorts: sorts(ArtistSource::SoundCloud, &tracks, albums.is_ok()),
        tracks,
        order: Some(SongSort::Newest),
        continuation: next,
        capped: false,
    })
}

async fn sc_sets(
    url: &str,
    tab: SetsTab,
    continuation: Option<String>,
) -> Result<ArtistReleases, String> {
    let user = sc_user(url).await?;

    let page = match continuation {
        Some(next) => {
            let path = format!("users/{}/{}", user.id, tab.endpoint());
            crate::soundcloud::sets_page(&path, Some(&next), tab == SetsTab::Albums).await?
        }
        None => sc_first_sets(user.id, tab).await?.as_ref().clone(),
    };

    Ok(ArtistReleases {
        source: ArtistSource::SoundCloud,
        releases: page.sets.into_iter().map(|set| set.release).collect(),
        continuation: page.next,
    })
}

// --- YouTube channel -------------------------------------------------------

/// A channel's uploads and its tabs, once per channel for a few minutes:
/// these are yt-dlp processes, seconds each, and the overview and the tabs
/// ask for them at the same moment.
static YT_UPLOADS: Memo<Arc<crate::youtube::ChannelUploads>> = Memo::new();
static YT_TABS: Memo<Arc<crate::youtube::ChannelListing>> = Memo::new();

/// The two grids a channel can have.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ChannelTab {
    Releases,
    Playlists,
}

impl ChannelTab {
    fn path(self) -> &'static str {
        match self {
            ChannelTab::Releases => "releases",
            ChannelTab::Playlists => "playlists",
        }
    }
}

async fn yt_uploads(paths: &AppPaths, url: &str) -> Result<Arc<crate::youtube::ChannelUploads>, String> {
    YT_UPLOADS
        .get(url, || async move {
            crate::youtube::channel_uploads(paths, url).await.map(Arc::new)
        })
        .await
}

async fn yt_tab(
    paths: &AppPaths,
    url: &str,
    tab: ChannelTab,
) -> Result<Arc<crate::youtube::ChannelListing>, String> {
    YT_TABS
        .get(&format!("{url}/{}", tab.path()), || async move {
            crate::youtube::channel_listing(paths, url, tab.path(), tab == ChannelTab::Releases)
                .await
                .map(Arc::new)
        })
        .await
}

async fn yt_overview(paths: &AppPaths, url: &str) -> Result<ArtistOverview, String> {
    let (uploads, releases, playlists) = tokio::join!(
        yt_uploads(paths, url),
        yt_tab(paths, url, ChannelTab::Releases),
        yt_tab(paths, url, ChannelTab::Playlists),
    );

    // The header comes from whichever extraction answered: every tab's
    // envelope names the channel.
    let from_tabs = [&releases, &playlists]
        .into_iter()
        .find_map(|tab| tab.as_ref().ok().and_then(|tab| tab.collection.clone()));
    let artist = match (&uploads, from_tabs) {
        (Ok(uploads), _) => uploads.collection.clone(),
        (Err(_), Some(collection)) => collection,
        (Err(message), None) => return Err(message.clone()),
    };

    let mut errors = Vec::new();
    let mut tabs = vec![tab(ArtistTab::Overview)];
    let (popular, latest_track) = match &uploads {
        Ok(uploads) => {
            tabs.push(ArtistTabInfo {
                tab: ArtistTab::Songs,
                count: (!uploads.capped).then_some(uploads.tracks.len() as u64),
            });
            let mut popular = uploads.tracks.clone();
            sort_by_plays(&mut popular);
            popular.truncate(OVERVIEW_ROWS);
            (popular, uploads.tracks.first().cloned())
        }
        Err(message) => {
            tabs.push(tab(ArtistTab::Songs));
            errors.push(SectionError { tab: ArtistTab::Songs, message: message.clone() });
            (Vec::new(), None)
        }
    };

    let mut grid = |listing: &Result<Arc<crate::youtube::ChannelListing>, String>, which: ArtistTab| {
        match listing {
            Ok(listing) if listing.items.is_empty() => Vec::new(),
            Ok(listing) => {
                tabs.push(ArtistTabInfo {
                    tab: which,
                    count: Some(listing.items.len() as u64),
                });
                listing.items.iter().take(OVERVIEW_ROWS).cloned().collect()
            }
            Err(message) => {
                errors.push(SectionError { tab: which, message: message.clone() });
                Vec::new()
            }
        }
    };
    let releases = grid(&releases, ArtistTab::Releases);
    let playlists = grid(&playlists, ArtistTab::Playlists);

    Ok(ArtistOverview {
        source: ArtistSource::YouTube,
        artist,
        monthly_audience: None,
        tabs,
        popular,
        latest_track,
        latest_release: None,
        releases,
        playlists,
        videos: Vec::new(),
        related: Vec::new(),
        errors,
    })
}

async fn yt_songs(paths: &AppPaths, url: &str) -> Result<ArtistTracks, String> {
    let uploads = yt_uploads(paths, url).await?;

    Ok(ArtistTracks {
        source: ArtistSource::YouTube,
        sorts: sorts(ArtistSource::YouTube, &uploads.tracks, false),
        tracks: uploads.tracks.clone(),
        order: Some(SongSort::Newest),
        continuation: None,
        capped: uploads.capped,
    })
}

// --- sorting ---------------------------------------------------------------

/// What the sort menu may offer for this list, and why not where it may not.
///
/// Read from the tracks rather than a fixed table where the data decides:
/// "Newest" needs dates, and whether a list has them is a fact about this
/// list. `releases_loaded` says whether the release list the songs were
/// placed on arrived, which is the difference between "this artist has no
/// albums" and "they could not be loaded".
pub(crate) fn sorts(
    source: ArtistSource,
    tracks: &[CatalogTrack],
    releases_loaded: bool,
) -> Vec<SortOption> {
    let dated = tracks.iter().any(|t| t.track.uploaded_at.is_some());
    let yeared = tracks
        .iter()
        .any(|t| t.release.as_ref().is_some_and(|release| release.year.is_some()));
    let placed = tracks.iter().any(|t| t.release.is_some());

    let (plays, date) = match source {
        ArtistSource::YouTubeMusic => (SortBasis::Plays, SortBasis::ReleaseYear),
        ArtistSource::SoundCloud => (SortBasis::Plays, SortBasis::UploadDate),
        ArtistSource::YouTube => (SortBasis::Views, SortBasis::ApproximateUploadDate),
    };
    let has_dates = match date {
        SortBasis::ReleaseYear => yeared,
        _ => dated,
    };
    let no_dates = match source {
        ArtistSource::YouTubeMusic if !releases_loaded => {
            "The release years could not be loaded"
        }
        ArtistSource::YouTubeMusic => "YouTube Music did not say when these came out",
        ArtistSource::SoundCloud => "SoundCloud did not date these tracks",
        ArtistSource::YouTube => "YouTube did not date these uploads",
    };
    let no_releases = match source {
        ArtistSource::YouTube => {
            "Uploads are videos, not a release's songs: see the Releases tab"
        }
        _ if !releases_loaded => "The releases could not be loaded",
        _ => "None of these are on a release",
    };

    let option = |sort, basis, available: bool, reason: &str| SortOption {
        sort,
        basis,
        available,
        reason: (!available).then(|| reason.to_string()),
    };
    let has_plays = tracks.iter().any(|t| t.track.view_count.is_some());

    vec![
        option(SongSort::Popular, plays, has_plays, "No play counts came with these"),
        option(SongSort::Newest, date, has_dates, no_dates),
        option(SongSort::Oldest, date, has_dates, no_dates),
        option(SongSort::Title, SortBasis::Title, true, ""),
        option(
            SongSort::Release,
            SortBasis::Release,
            source != ArtistSource::YouTube && placed,
            no_releases,
        ),
    ]
}

/// Most played first, unknown counts last, ties in the order they came.
pub(crate) fn sort_by_plays(tracks: &mut [CatalogTrack]) {
    tracks.sort_by_key(|t| std::cmp::Reverse(t.track.view_count));
}

/// Newest first, undated last, ties in the provider's order.
fn newest_first(releases: &mut [Release]) {
    releases.sort_by_key(|r| std::cmp::Reverse((r.released_at, r.year)));
}

/// Puts each release's year on the songs from it.
///
/// YouTube Music's song rows name the album and never its year; the year is
/// on the album's card. Matched by browse id, which both carry.
pub(crate) fn fill_years(tracks: &mut [CatalogTrack], releases: &[Release]) {
    for track in tracks {
        let Some(release) = track.release.as_mut() else {
            continue;
        };
        if release.year.is_some() {
            continue;
        }
        release.year = releases
            .iter()
            .find(|candidate| candidate.id == release.id)
            .and_then(|candidate| candidate.year);
    }
}

fn tab(tab: ArtistTab) -> ArtistTabInfo {
    ArtistTabInfo { tab, count: None }
}

// --- URLs and ids ------------------------------------------------------------

/// The channel id in `…/channel/UC…`, checked, or `None` for any other shape.
///
/// A `@handle` cannot be offered to YouTube Music: its browse endpoint takes
/// ids, and resolving a handle is a yt-dlp call of its own.
pub(crate) fn channel_id(url: &str) -> Option<String> {
    let rest = url
        .strip_prefix("https://www.youtube.com/channel/")
        .or_else(|| url.strip_prefix("https://music.youtube.com/channel/"))
        .or_else(|| url.strip_prefix("https://youtube.com/channel/"))
        .or_else(|| url.strip_prefix("https://m.youtube.com/channel/"))?;
    let id = rest.split(['/', '?', '#']).next()?;
    is_channel_id(id).then(|| id.to_string())
}

/// `UC` and 22 more characters of `[A-Za-z0-9_-]`. Checked because it goes
/// into a request and, as a URL, to yt-dlp.
pub(crate) fn is_channel_id(id: &str) -> bool {
    id.len() == 24
        && id.starts_with("UC")
        && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// A YouTube Music album's browse id: `MPREb_` and an opaque tail.
pub(crate) fn is_album_id(id: &str) -> bool {
    id.len() <= 64
        && id
            .strip_prefix("MPREb_")
            .is_some_and(|tail| {
                !tail.is_empty()
                    && tail.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
            })
}

fn is_music_channel_url(url: &str) -> bool {
    url.starts_with("https://music.youtube.com/channel/") && channel_id(url).is_some()
}

fn music_channel(url: &str) -> Result<String, String> {
    channel_id(url).ok_or_else(|| "That is not a YouTube Music artist.".to_string())
}

fn soundcloud_artist(url: &str) -> Result<String, String> {
    if !Provider::SoundCloud.accepts_url(url) {
        return Err("That does not look like a SoundCloud link.".to_string());
    }
    Ok(url.trim_end_matches('/').to_string())
}

/// The channel's own URL, with any tab it was opened on taken off.
///
/// Every tab command appends its own (`/videos`, `/releases`, …), so a URL
/// that already names one -- the uploads tab is a common thing to have copied
/// -- has to be brought back to the channel first.
pub(crate) fn youtube_channel(url: &str) -> Result<String, String> {
    const TABS: [&str; 8] = [
        "/videos", "/featured", "/releases", "/playlists", "/streams", "/shorts", "/music", "/about",
    ];

    if !Provider::YouTube.accepts_url(url) {
        return Err("That does not look like a YouTube link.".to_string());
    }
    let mut channel = url.split(['?', '#']).next().unwrap_or(url).trim_end_matches('/');
    if let Some(tab) = TABS.iter().find(|tab| channel.ends_with(*tab)) {
        channel = &channel[..channel.len() - tab.len()];
    }
    Ok(channel.to_string())
}

// --- small parsers shared by the providers --------------------------------

/// `"136K plays"`, `"1.51M monthly audience"`, `"1,234 views"`, `"348K"` to a
/// number.
///
/// YouTube Music writes counts for people, not machines: abbreviated, and
/// with the noun attached. The abbreviation costs precision -- "27M" is
/// anything from 26.5 to 27.5 million -- which is fine for ranking and is why
/// nothing here pretends otherwise.
pub(crate) fn parse_count(text: &str) -> Option<u64> {
    let figure = text.split_whitespace().next()?.replace(',', "");
    let (digits, scale) = match figure.chars().last()? {
        'K' | 'k' => (&figure[..figure.len() - 1], 1e3),
        'M' | 'm' => (&figure[..figure.len() - 1], 1e6),
        'B' | 'b' => (&figure[..figure.len() - 1], 1e9),
        _ => (figure.as_str(), 1.0),
    };
    let value: f64 = digits.parse().ok()?;
    if !value.is_finite() || value < 0.0 {
        return None;
    }
    Some((value * scale).round() as u64)
}

/// `"2026-11-11T11:57:06Z"` (optionally with fractional seconds) to unix
/// seconds.
///
/// SoundCloud dates everything this way and only this way, always in UTC.
/// Hand-rolled because it is one fixed format and the alternative is a date
/// crate for a single call site; anything that does not match exactly is
/// `None`, never a guess.
pub(crate) fn parse_utc_timestamp(text: &str) -> Option<i64> {
    let text = text.trim();
    let bytes = text.as_bytes();
    if bytes.len() < 20 || bytes[4] != b'-' || bytes[7] != b'-' || bytes[10] != b'T' {
        return None;
    }
    if bytes[13] != b':' || bytes[16] != b':' || !text.ends_with('Z') {
        return None;
    }
    let number = |range: std::ops::Range<usize>| -> Option<i64> {
        let part = text.get(range)?;
        part.bytes().all(|b| b.is_ascii_digit()).then(|| part.parse().ok())?
    };
    let (year, month, day) = (number(0..4)?, number(5..7)?, number(8..10)?);
    let (hour, minute, second) = (number(11..13)?, number(14..16)?, number(17..19)?);
    // Whatever sits between the seconds and the `Z` must be a fraction.
    let fraction = text.get(19..text.len() - 1)?;
    if !(fraction.is_empty()
        || fraction.strip_prefix('.').is_some_and(|f| !f.is_empty() && f.bytes().all(|b| b.is_ascii_digit())))
    {
        return None;
    }
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || hour > 23 || minute > 59 || second > 60 {
        return None;
    }

    Some(days_from_civil(year, month, day) * 86_400 + hour * 3_600 + minute * 60 + second)
}

/// Days since 1970-01-01 for a proleptic Gregorian date (Howard Hinnant's
/// `days_from_civil`).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let day_of_year = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// The year in a date or a subtitle part: the first run of exactly four
/// digits that reads as one.
pub(crate) fn year_in(text: &str) -> Option<i32> {
    text.split(|c: char| !c.is_ascii_digit())
        .filter(|part| part.len() == 4)
        .filter_map(|part| part.parse::<i32>().ok())
        .find(|year| (1900..=2200).contains(year))
}

// --- the memo ----------------------------------------------------------------

/// How long a fetched page is reused. Long enough to cover one visit -- the
/// overview, then the tabs, then back -- and short enough that an artist who
/// releases something is not stale for the rest of the session.
const MEMO_TTL: Duration = Duration::from_secs(10 * 60);

/// How many pages one memo holds. A visit touches one artist; this is room
/// for wandering between a few of them, not a cache of the catalogue.
const MEMO_SLOTS: usize = 16;

/// A small single-flight cache of fetch results, keyed by string.
///
/// Single-flight is the half that matters: the overview and the Songs tab are
/// asked for at the same moment, and both start by fetching the same artist
/// page. The second caller waits on the first one's request instead of making
/// its own. Failures are not kept -- the next caller tries again -- and
/// nothing outlives [`MEMO_TTL`].
pub(crate) struct Memo<T> {
    slots: Mutex<Vec<Slot<T>>>,
}

struct Slot<T> {
    key: String,
    made: Instant,
    cell: Arc<OnceCell<Result<T, String>>>,
}

impl<T: Clone> Memo<T> {
    pub(crate) const fn new() -> Self {
        Self { slots: Mutex::new(Vec::new()) }
    }

    /// The value for `key`, fetching it with `make` if nobody has, or is.
    pub(crate) async fn get<F, Fut>(&self, key: &str, make: F) -> Result<T, String>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<T, String>>,
    {
        let cell = self.cell(key);
        let result = cell.get_or_init(make).await.clone();
        if result.is_err() {
            self.forget(&cell);
        }
        result
    }

    fn cell(&self, key: &str) -> Arc<OnceCell<Result<T, String>>> {
        // A poisoned lock only means another caller panicked mid-update; the
        // list itself is still a valid list.
        let mut slots = self.slots.lock().unwrap_or_else(|e| e.into_inner());
        slots.retain(|slot| slot.made.elapsed() < MEMO_TTL);

        if let Some(slot) = slots.iter().find(|slot| slot.key == key) {
            return Arc::clone(&slot.cell);
        }
        if slots.len() >= MEMO_SLOTS {
            slots.remove(0);
        }
        let cell = Arc::new(OnceCell::new());
        slots.push(Slot {
            key: key.to_string(),
            made: Instant::now(),
            cell: Arc::clone(&cell),
        });
        cell
    }

    fn forget(&self, cell: &Arc<OnceCell<Result<T, String>>>) {
        let mut slots = self.slots.lock().unwrap_or_else(|e| e.into_inner());
        slots.retain(|slot| !Arc::ptr_eq(&slot.cell, cell));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(id: &str, plays: Option<u64>) -> CatalogTrack {
        CatalogTrack::loose(SearchResult {
            provider: Provider::YouTube,
            remote_id: id.to_string(),
            remote_url: format!("https://www.youtube.com/watch?v={id}"),
            title: id.to_string(),
            channel: None,
            duration_secs: None,
            view_count: plays,
            thumbnail_url: None,
            channel_url: None,
            is_live: false,
            artists: Vec::new(),
            collaboration: false,
            preview: false,
            uploaded_at: None,
        })
    }

    fn release(id: &str, year: Option<i32>) -> Release {
        Release {
            source: ArtistSource::YouTubeMusic,
            id: id.to_string(),
            url: None,
            title: id.to_string(),
            kind: ReleaseKind::Album,
            year,
            released_at: None,
            thumbnail_url: None,
            track_count: None,
        }
    }

    fn sort_of(options: &[SortOption], sort: SongSort) -> &SortOption {
        options.iter().find(|option| option.sort == sort).expect("every sort is listed")
    }

    #[test]
    fn counts_are_read_the_way_youtube_music_writes_them() {
        assert_eq!(parse_count("136K plays"), Some(136_000));
        assert_eq!(parse_count("27M plays"), Some(27_000_000));
        assert_eq!(parse_count("1.51M monthly audience"), Some(1_510_000));
        assert_eq!(parse_count("1.2B views"), Some(1_200_000_000));
        assert_eq!(parse_count("1,234 views"), Some(1_234));
        assert_eq!(parse_count("348K"), Some(348_000));
    }

    #[test]
    fn text_that_is_not_a_count_is_none() {
        assert_eq!(parse_count("No views"), None);
        assert_eq!(parse_count(""), None);
        assert_eq!(parse_count("Bonobo"), None);
    }

    #[test]
    fn soundcloud_dates_become_unix_seconds() {
        assert_eq!(parse_utc_timestamp("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(parse_utc_timestamp("2026-11-11T11:57:06Z"), Some(1_794_398_226));
        assert_eq!(parse_utc_timestamp("2000-03-01T00:00:00.000Z"), Some(951_868_800));
    }

    #[test]
    fn a_date_of_another_shape_is_never_guessed() {
        assert_eq!(parse_utc_timestamp("2026-11-11"), None);
        assert_eq!(parse_utc_timestamp("2026-11-11T11:57:06+01:00"), None);
        assert_eq!(parse_utc_timestamp("2026-13-11T11:57:06Z"), None);
        assert_eq!(parse_utc_timestamp("2026-11-11T11:57:06.Z"), None);
        assert_eq!(parse_utc_timestamp("not a date at all, honestly"), None);
    }

    #[test]
    fn a_year_is_found_in_a_subtitle_part() {
        assert_eq!(year_in("2026"), Some(2026));
        assert_eq!(year_in("2013-04-01T00:00:00Z"), Some(2013));
        assert_eq!(year_in("Single"), None);
        assert_eq!(year_in("12345"), None);
    }

    #[test]
    fn most_played_comes_first_and_unknown_counts_last() {
        let mut tracks = vec![track("a", Some(5)), track("b", None), track("c", Some(50))];
        sort_by_plays(&mut tracks);

        let order: Vec<&str> = tracks.iter().map(|t| t.track.remote_id.as_str()).collect();
        assert_eq!(order, ["c", "a", "b"]);
    }

    #[test]
    fn songs_take_the_year_of_the_release_they_are_on() {
        let mut song = track("a", None);
        song.release = Some(TrackRelease { id: "MPREb_x".into(), title: "X".into(), year: None });
        let mut tracks = vec![song, track("b", None)];

        fill_years(&mut tracks, &[release("MPREb_x", Some(2013))]);

        assert_eq!(tracks[0].release.as_ref().and_then(|r| r.year), Some(2013));
        assert_eq!(tracks[1].release, None);
    }

    #[test]
    fn releases_are_newest_first_and_undated_last() {
        let mut releases = vec![release("old", Some(2003)), release("none", None), release("new", Some(2022))];
        newest_first(&mut releases);

        let order: Vec<&str> = releases.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(order, ["new", "old", "none"]);
    }

    /// The design's rule: on a channel, By release is off with its reason.
    #[test]
    fn a_channel_cannot_sort_uploads_by_release() {
        let options = sorts(ArtistSource::YouTube, &[track("a", Some(1))], false);
        let by_release = sort_of(&options, SongSort::Release);

        assert!(!by_release.available);
        assert!(by_release.reason.as_deref().is_some_and(|r| r.contains("Releases tab")));
    }

    #[test]
    fn undated_uploads_cannot_be_sorted_by_date() {
        let options = sorts(ArtistSource::YouTube, &[track("a", Some(1))], false);

        assert!(!sort_of(&options, SongSort::Newest).available);
        assert!(!sort_of(&options, SongSort::Oldest).available);
        assert!(sort_of(&options, SongSort::Title).available);
    }

    #[test]
    fn dated_uploads_sort_by_an_approximate_date() {
        let mut dated = track("a", Some(1));
        dated.track.uploaded_at = Some(1_794_528_000);
        let options = sorts(ArtistSource::YouTube, &[dated], false);

        let newest = sort_of(&options, SongSort::Newest);
        assert!(newest.available);
        assert_eq!(newest.basis, SortBasis::ApproximateUploadDate);
    }

    #[test]
    fn youtube_music_dates_by_release_year_once_years_are_known() {
        let mut song = track("a", Some(1));
        song.release = Some(TrackRelease { id: "MPREb_x".into(), title: "X".into(), year: Some(2013) });
        let options = sorts(ArtistSource::YouTubeMusic, &[song], true);

        let newest = sort_of(&options, SongSort::Newest);
        assert!(newest.available);
        assert_eq!(newest.basis, SortBasis::ReleaseYear);
        assert!(sort_of(&options, SongSort::Release).available);
    }

    /// The difference between "no albums" and "could not load them" is
    /// worth a different sentence.
    #[test]
    fn failed_release_years_say_so() {
        let mut song = track("a", Some(1));
        song.release = Some(TrackRelease { id: "MPREb_x".into(), title: "X".into(), year: None });
        let options = sorts(ArtistSource::YouTubeMusic, &[song], false);

        assert_eq!(
            sort_of(&options, SongSort::Newest).reason.as_deref(),
            Some("The release years could not be loaded")
        );
    }

    #[test]
    fn a_list_without_counts_cannot_be_ranked() {
        let options = sorts(ArtistSource::SoundCloud, &[track("a", None)], true);
        assert!(!sort_of(&options, SongSort::Popular).available);
    }

    #[test]
    fn channel_ids_are_read_and_checked() {
        assert_eq!(
            channel_id("https://www.youtube.com/channel/UCWBqhkfK4YT2OI3mJRQnNXg").as_deref(),
            Some("UCWBqhkfK4YT2OI3mJRQnNXg")
        );
        assert_eq!(
            channel_id("https://music.youtube.com/channel/UCWBqhkfK4YT2OI3mJRQnNXg/videos").as_deref(),
            Some("UCWBqhkfK4YT2OI3mJRQnNXg")
        );
        assert_eq!(channel_id("https://www.youtube.com/@bonobo"), None);
        assert_eq!(channel_id("https://www.youtube.com/channel/UC../../etc/passwd"), None);
        assert_eq!(channel_id("https://evil.example/channel/UCWBqhkfK4YT2OI3mJRQnNXg"), None);
    }

    #[test]
    fn album_ids_are_checked() {
        assert!(is_album_id("MPREb_QGrrd7Ht3FP"));
        assert!(!is_album_id("MPREb_"));
        assert!(!is_album_id("VLOLAK5uy_lBajyeOSW9U1YwsAFzIAYM-IARA1au0K0"));
        assert!(!is_album_id("MPREb_../../x"));
    }

    #[test]
    fn a_channel_url_loses_the_tab_it_was_opened_on() {
        assert_eq!(
            youtube_channel("https://www.youtube.com/@bonobo/videos").as_deref(),
            Ok("https://www.youtube.com/@bonobo")
        );
        assert_eq!(
            youtube_channel("https://www.youtube.com/channel/UCgyl5xVlLLUZVpgfMGw-ETA/").as_deref(),
            Ok("https://www.youtube.com/channel/UCgyl5xVlLLUZVpgfMGw-ETA")
        );
        assert!(youtube_channel("https://evil.example/@bonobo").is_err());
    }

    #[tokio::test]
    async fn the_memo_fetches_once_for_callers_that_arrive_together() {
        static MEMO: Memo<u32> = Memo::new();
        static CALLS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

        let fetch = || async {
            CALLS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            tokio::time::sleep(Duration::from_millis(20)).await;
            Ok(7)
        };
        let (a, b) = tokio::join!(MEMO.get("k", fetch), MEMO.get("k", fetch));

        assert_eq!((a, b), (Ok(7), Ok(7)));
        assert_eq!(CALLS.load(std::sync::atomic::Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn the_memo_does_not_keep_a_failure() {
        static MEMO: Memo<u32> = Memo::new();

        let failed = MEMO.get("k", || async { Err("offline".to_string()) }).await;
        let retried = MEMO.get("k", || async { Ok(1) }).await;

        assert_eq!(failed, Err("offline".to_string()));
        assert_eq!(retried, Ok(1));
    }
}
