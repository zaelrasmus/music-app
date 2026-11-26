//! SoundCloud's own search API, for the two questions yt-dlp cannot answer.
//!
//! yt-dlp searches SoundCloud tracks (`scsearch`) and expands any set or user
//! page by URL, but it exposes no *search* for playlists or users at all --
//! `soundcloud.com/search/sets?q=` is routed to the user extractor and 404s.
//! So the only way to find a SoundCloud playlist by name is the API its own
//! web player uses.
//!
//! **The shape this takes, and why.** Searching goes through here; everything
//! afterwards goes back through yt-dlp. A result is a title and a
//! `permalink_url`, and that URL is handed straight to the same expansion that
//! serves YouTube. So this module is confined to discovery, and the worst it
//! can do when it breaks is fail to find things -- it is never on the path to
//! playing one.
//!
//! **What makes it fragile.** `api-v2` is undocumented, and it demands a
//! `client_id` that appears in no documentation either: the web player carries
//! one inside its JavaScript, and it rotates. Both facts are worked around
//! below the way yt-dlp itself works around them, which is the strongest
//! precedent available -- and the same caveat applies as to YouTube's search
//! filters: no yt-dlp update fixes this if it changes, because yt-dlp is not
//! involved.

use std::time::Duration;

use serde::Deserialize;
use tokio::sync::Mutex;

use crate::artist_page::{CatalogTrack, Release, ReleaseKind, TrackRelease};
use crate::collections::Collection;
use crate::providers::{Provider, SearchKind};
use crate::youtube::SearchResult;

/// How long to wait on SoundCloud before giving up.
///
/// A search the user is watching; two of these can happen in a row when a
/// stale `client_id` forces a retry, so it stays well inside the patience of
/// someone who has just pressed a key.
const TIMEOUT: Duration = Duration::from_secs(12);

/// How much of a bundle to read before resorting to all of it.
///
/// The key is written into the player's configuration, which minifiers put at
/// the front. Measured: in the 2.97 MB bundle that carries it, `client_id`
/// sits at **byte 992** — so the old code downloaded three megabytes to read
/// the first kilobyte of them, nine times over.
///
/// A ranged request for this much costs **1.5 seconds** against 14 to 56 for
/// the whole file, and the full download is still there behind it for the day
/// the key moves. 256 KB is far past any plausible configuration preamble
/// while still being a rounding error next to the bundle.
const HEAD_BYTES: u64 = 256 * 1024;

/// How long to wait on the leading slice of a bundle.
///
/// A quarter-megabyte over a connection that managed 2.97 MB in 14 seconds is
/// a second or two, so this is generous without being an invitation to hang.
const HEAD_TIMEOUT: Duration = Duration::from_secs(20);

/// How long to wait when a whole bundle really is needed.
///
/// Only reached if the key has moved past [`HEAD_BYTES`]. Sized from
/// measurement rather than taste: the bundles range from 1.5 KB to 2.97 MB,
/// and fetching all nine at once took 59 seconds on a link that did the
/// biggest one alone in 14. The old value applied to this was [`TIMEOUT`] —
/// twelve seconds — which the key's own bundle could not meet, so discovery
/// failed on a download that was merely slow.
const ASSET_TIMEOUT: Duration = Duration::from_secs(75);

/// The `client_id` in use, once one has been found.
///
/// Cached for the life of the process rather than refetched per search:
/// finding one costs a page load plus a JavaScript bundle. It is dropped and
/// re-found only when SoundCloud rejects it, which is the sole reliable
/// signal that it has rotated -- there is no expiry to read.
///
/// An async lock, held *across* the discovery rather than around the cache
/// read, which makes finding one single-flight: callers that arrive while a
/// search is already looking wait for its answer instead of starting their own
/// scrape. Observed the other way round first -- five concurrent lookups, each
/// fetching the home page and a megabyte of JavaScript, and SoundCloud
/// refusing several of them.
static CLIENT_ID: Mutex<Option<String>> = Mutex::const_new(None);

/// Finds playlists or users matching `query`.
pub async fn search(
    kind: SearchKind,
    query: &str,
    limit: u32,
) -> Result<Vec<Collection>, String> {
    let endpoint = match kind {
        SearchKind::Playlist => "playlists",
        SearchKind::Artist => "users",
        // Tracks go through yt-dlp like every other provider's do; there is
        // nothing this API offers that `scsearch` does not.
        SearchKind::Track => return Ok(Vec::new()),
    };

    let client = client()?;

    // One retry, and only on the failure that means the key rotated. A
    // rejected key is indistinguishable from a wrong one, and both are fixed
    // the same way; anything else is a real failure and is reported as one.
    match fetch(&client, endpoint, kind, query, limit, cached_client_id(&client).await?).await {
        Ok(found) => Ok(found),
        Err(Rejected::Stale) => {
            forget_client_id().await;
            let fresh = cached_client_id(&client).await?;
            fetch(&client, endpoint, kind, query, limit, fresh)
                .await
                .map_err(|e| e.into_message())
        }
        Err(other) => Err(other.into_message()),
    }
}

/// The page to expand for an artist's own songs.
///
/// A bare SoundCloud user URL is the **All** tab, which includes everything
/// they have reposted -- so an artist page built from it fills with other
/// people's music, correctly credited to whoever uploaded it, which is exactly
/// what makes it confusing. `/tracks` is the tab that means "what this person
/// made": measured on one account, 69 entries of which 36 were someone else's,
/// against 30 that were all their own.
///
/// Left alone if the URL already names a tab, so a deliberate `/sets` or
/// `/likes` still means what it says.
pub fn artist_tracks_url(url: &str) -> String {
    const TABS: [&str; 6] = ["/tracks", "/albums", "/sets", "/reposts", "/likes", "/spotlight"];

    let trimmed = url.trim_end_matches('/');
    if TABS.iter().any(|tab| trimmed.ends_with(tab)) {
        return trimmed.to_string();
    }

    format!("{trimmed}/tracks")
}

/// What a set or user page says about itself.
///
/// One `/resolve` call. yt-dlp's envelope cannot answer this: for a user it
/// carries no picture at all, and it titles the page after the tab -- "Daft
/// Punk (All)" -- which is how "All" ended up displayed as an artist's name.
pub async fn describe(url: &str, kind: SearchKind) -> Result<Collection, String> {
    let client = client()?;
    let resolved = resolve(&client, url).await?;

    Ok(resolved.into_collection(kind, url))
}

/// Every track in a set, in order.
///
/// yt-dlp cannot be used for this, and the reason is worth stating exactly
/// because the symptom misleads. SoundCloud returns a set with only its first
/// few tracks filled in and the rest as bare `{id}` stubs. yt-dlp faithfully
/// emits all of them -- but a stub carries no page URL, so every one is
/// dropped as unplayable, and a 33-track playlist arrives as 5. It looks like
/// a fixed limit of five; it is however many SoundCloud happened to fill in.
///
/// The stubs still carry ids, and ids are all this needs: measured on that
/// same set, 5 tracks through yt-dlp against 33 through here.
pub async fn expand_set(url: &str, limit: u32) -> Result<Vec<SearchResult>, String> {
    let client = client()?;
    let resolved = resolve(&client, url).await?;

    let mut tracks: Vec<SearchResult> = resolved
        .tracks
        .into_iter()
        .take(limit as usize)
        .map(|track| track.into_result())
        .collect();

    if tracks.is_empty() {
        return Err("There is nothing in that playlist.".to_string());
    }

    hydrate(&mut tracks).await;

    // A stub that hydration could not fill has no page to play. Dropped here
    // rather than shown as a row that fails when clicked.
    tracks.retain(|track| !track.remote_url.is_empty());

    Ok(tracks)
}

async fn resolve(client: &reqwest::Client, url: &str) -> Result<Resolved, String> {
    let request = |client_id: String| {
        format!(
            "https://api-v2.soundcloud.com/resolve?url={}&client_id={}",
            crate::providers::percent_encode(url),
            crate::providers::percent_encode(&client_id),
        )
    };

    let first = request(cached_client_id(client).await?);
    let response = match send_json::<Resolved>(client, &first).await {
        Ok(resolved) => return Ok(resolved),
        Err(Rejected::Stale) => {
            forget_client_id().await;
            let retry = request(cached_client_id(client).await?);
            send_json::<Resolved>(client, &retry).await
        }
        Err(other) => Err(other),
    };

    response.map_err(|e| e.into_message())
}

async fn send_json<T: serde::de::DeserializeOwned>(
    client: &reqwest::Client,
    url: &str,
) -> Result<T, Rejected> {
    let response = client
        .get(url)
        .send()
        .await
        .map_err(|e| Rejected::Other(format!("Could not reach SoundCloud: {e}")))?;

    if matches!(response.status().as_u16(), 401 | 403) {
        return Err(Rejected::Stale);
    }
    if !response.status().is_success() {
        return Err(Rejected::Other(format!(
            "SoundCloud refused that ({}).",
            response.status()
        )));
    }

    response
        .json()
        .await
        .map_err(|e| Rejected::Other(format!("Could not read SoundCloud's answer: {e}")))
}

/// A set or a user, as `/resolve` describes it.
#[derive(Debug, Deserialize)]
struct Resolved {
    /// The numeric id every per-user endpoint is addressed by.
    #[serde(default)]
    id: Option<u64>,
    /// `"user"`, `"playlist"` or `"track"`.
    #[serde(default)]
    kind: Option<String>,
    /// A set's name.
    #[serde(default)]
    title: Option<String>,
    /// A user's name.
    #[serde(default)]
    username: Option<String>,
    #[serde(default)]
    track_count: Option<u64>,
    #[serde(default)]
    followers_count: Option<u64>,
    #[serde(default)]
    artwork_url: Option<String>,
    #[serde(default)]
    avatar_url: Option<String>,
    #[serde(default)]
    user: Option<EntryUser>,
    /// A set's contents. Mostly stubs beyond the first few.
    #[serde(default)]
    tracks: Vec<TrackDetail>,
}

impl Resolved {
    fn into_collection(self, kind: SearchKind, url: &str) -> Collection {
        let uploader = self.user.as_ref().and_then(|user| user.username.clone());

        Collection {
            provider: Provider::SoundCloud,
            kind,
            url: url.to_string(),
            title: match kind {
                SearchKind::Artist => self.username.or(self.title),
                _ => self.title.or(self.username),
            }
            .unwrap_or_else(|| "(untitled)".to_string()),
            uploader: match kind {
                SearchKind::Artist => None,
                _ => uploader,
            },
            item_count: self.track_count,
            follower_count: self.followers_count,
            thumbnail_url: self
                .artwork_url
                .or(self.avatar_url)
                .or_else(|| self.user.and_then(|user| user.avatar_url)),
        }
    }
}

/// How many track ids one hydration request carries.
///
/// SoundCloud accepts a list; fifty keeps the URL well short of anything a
/// server or proxy objects to, and a 200-track playlist costs four requests.
const HYDRATE_BATCH: usize = 50;

/// Fills in what yt-dlp's flat listing leaves out.
///
/// `--flat-playlist` is what makes opening a collection take seconds rather
/// than minutes, and the price is that SoundCloud's flat entries are almost
/// empty: a *set* lists its tracks as bare ids with no title at all, and
/// neither sets nor users carry artwork. Every row therefore arrives as
/// "(untitled)" with a generated tile -- which is not a cosmetic problem, it
/// makes a playlist unreadable.
///
/// The ids are the part yt-dlp gets right, and the API turns ids into
/// everything else. So this fills the gaps rather than replacing the
/// extraction: order, URLs and the cap all stay where they already work.
///
/// Best effort throughout. A failure here leaves the listing exactly as
/// yt-dlp produced it, which is worse-looking but still playable, and that is
/// a far better outcome than refusing to open a playlist because its pictures
/// could not be fetched.
pub async fn hydrate(tracks: &mut [SearchResult]) {
    if tracks.is_empty() {
        return;
    }

    let Ok(client) = client() else {
        return;
    };
    let Ok(client_id) = cached_client_id(&client).await else {
        return;
    };

    for batch in tracks.chunks_mut(HYDRATE_BATCH) {
        let ids: Vec<&str> = batch.iter().map(|track| track.remote_id.as_str()).collect();

        // `continue`, not `return`: one refused batch used to abandon every
        // later one, so a 150-track playlist could come back with its first
        // fifty named and the rest left as "(untitled)" by an unknown artist.
        let Some(details) = details(&client, &client_id, &ids).await else {
            continue;
        };

        // Returned in the API's order, not the one asked for -- measured, and
        // it does not match. Matching by id is the only way to put a title on
        // the right row.
        for track in batch.iter_mut() {
            let Some(detail) = details
                .iter()
                .find(|detail| detail.id.to_string() == track.remote_id)
            else {
                continue;
            };

            if let Some(title) = detail.title.clone() {
                track.title = title;
            }
            if track.channel.is_none() {
                track.channel = detail.user.as_ref().and_then(|user| user.username.clone());
            }
            if track.duration_secs.is_none() {
                // Milliseconds, unlike everything else in this app.
                track.duration_secs = detail.duration.map(|ms| ms as f64 / 1000.0);
            }
            if track.remote_url.is_empty() {
                if let Some(url) = detail
                    .permalink_url
                    .clone()
                    .filter(|url| Provider::SoundCloud.accepts_url(url))
                {
                    track.remote_url = url;
                }
            }
            if track.channel_url.is_none() {
                track.channel_url = detail
                    .user
                    .as_ref()
                    .and_then(|user| user.permalink_url.clone());
            }
            if track.view_count.is_none() {
                track.view_count = detail.playback_count;
            }
            if track.uploaded_at.is_none() {
                track.uploaded_at = detail.uploaded_at();
            }
            track.thumbnail_url = detail
                .artwork_url
                .clone()
                .or_else(|| detail.user.as_ref().and_then(|user| user.avatar_url.clone()));
            track.preview = detail.is_preview();
        }
    }
}

/// Marks the 30-second snippets among search results, and nothing else.
///
/// yt-dlp's flat search reports a snippet's 30 s as its length and carries no
/// policy (measured: none of its fields says), so the API is asked for the
/// same ids. Not `hydrate`: the search rows are already complete, and its
/// artwork would replace the larger thumbnail they picked.
///
/// Best effort, and bounded: a key still being discovered or a refused
/// request leaves every row unmarked rather than holding the search up.
pub async fn mark_previews(tracks: &mut [SearchResult]) {
    if tracks.is_empty() {
        return;
    }
    let _ = tokio::time::timeout(PREVIEW_WAIT, async {
        let Ok(client) = client() else {
            return;
        };
        let Ok(client_id) = cached_client_id(&client).await else {
            return;
        };

        for batch in tracks.chunks_mut(HYDRATE_BATCH) {
            let ids: Vec<&str> = batch.iter().map(|track| track.remote_id.as_str()).collect();
            if let Some(details) = details(&client, &client_id, &ids).await {
                mark_previews_from(batch, &details);
            }
        }
    })
    .await;
}

/// How long a search waits for its preview marks before showing without them.
const PREVIEW_WAIT: Duration = Duration::from_secs(4);

/// Each track the API described, marked by its own record (matched by id; the
/// API answers in its own order). One it left out stays as it was.
fn mark_previews_from(tracks: &mut [SearchResult], details: &[TrackDetail]) {
    for track in tracks {
        if let Some(detail) = details
            .iter()
            .find(|detail| detail.id.to_string() == track.remote_id)
        {
            track.preview = detail.is_preview();
        }
    }
}

/// The API's records for up to [`HYDRATE_BATCH`] ids, or `None` when it
/// could not be reached or refused.
async fn details(client: &reqwest::Client, client_id: &str, ids: &[&str]) -> Option<Vec<TrackDetail>> {
    let url = format!(
        "https://api-v2.soundcloud.com/tracks?ids={}&client_id={}",
        ids.join("%2C"),
        crate::providers::percent_encode(client_id),
    );

    let response = client.get(&url).send().await.ok()?;
    if !response.status().is_success() {
        return None;
    }
    response.json::<Vec<TrackDetail>>().await.ok()
}

/// One track as the API describes it.
///
/// Everything but the id is optional because a set lists most of its contents
/// as `{id, kind, policy}` and nothing else -- the stub this exists to fill.
#[derive(Debug, Deserialize)]
struct TrackDetail {
    id: u64,
    #[serde(default)]
    title: Option<String>,
    /// Milliseconds.
    #[serde(default)]
    duration: Option<u64>,
    #[serde(default)]
    permalink_url: Option<String>,
    #[serde(default)]
    artwork_url: Option<String>,
    #[serde(default)]
    user: Option<EntryUser>,
    /// What SoundCloud lets this listener hear: `SNIP` for a Go+ upload served
    /// as a 30-second snippet; `ALLOW` and `MONETIZE` play in full, `BLOCK`
    /// not at all. Even a set's stubs carry it.
    #[serde(default)]
    policy: Option<String>,
    /// How many times it has been played: SoundCloud's equivalent of a view
    /// count, and what "Popular" ranks by.
    #[serde(default)]
    playback_count: Option<u64>,
    /// When it was uploaded, `"2026-11-11T11:57:06Z"`. Not `release_date`,
    /// which most uploads leave empty and which is a label's claim rather
    /// than the moment it appeared.
    #[serde(default)]
    created_at: Option<String>,
}

impl TrackDetail {
    /// Whether SoundCloud serves only a snippet. Said only on `SNIP`: a
    /// missing or unknown policy is not a preview.
    fn is_preview(&self) -> bool {
        self.policy.as_deref() == Some("SNIP")
    }

    fn uploaded_at(&self) -> Option<i64> {
        self.created_at
            .as_deref()
            .and_then(crate::artist_page::parse_utc_timestamp)
    }

    /// The row this track will be, before hydration fills the gaps.
    ///
    /// A stub becomes a result with an id and nothing else, which is exactly
    /// what `hydrate` needs and what it matches on.
    fn into_result(self) -> SearchResult {
        let preview = self.is_preview();
        let uploaded_at = self.uploaded_at();
        let user = self.user;

        SearchResult {
            provider: Provider::SoundCloud,
            remote_id: self.id.to_string(),
            // Empty when this is a stub. Filled by hydration, and dropped by
            // the caller if it never is -- a row with no page cannot be played.
            remote_url: self
                .permalink_url
                .filter(|url| Provider::SoundCloud.accepts_url(url))
                .unwrap_or_default(),
            title: self.title.unwrap_or_else(|| "(untitled)".to_string()),
            channel: user.as_ref().and_then(|user| user.username.clone()),
            duration_secs: self.duration.map(|ms| ms as f64 / 1000.0),
            view_count: self.playback_count,
            thumbnail_url: self.artwork_url,
            channel_url: user.and_then(|user| user.permalink_url),
            is_live: false,
            uploaded_at,
            // SoundCloud has no co-owned uploads: a track belongs to the one
            // account that posted it, and `user` above is that account.
            artists: Vec::new(),
            collaboration: false,
            preview,
        }
    }
}

/// Why a request did not produce results.
enum Rejected {
    /// SoundCloud refused the key. The one failure worth retrying.
    Stale,
    Other(String),
}

impl Rejected {
    fn into_message(self) -> String {
        match self {
            Rejected::Stale => {
                "SoundCloud would not accept the app's search key. Try again in a moment."
                    .to_string()
            }
            Rejected::Other(message) => message,
        }
    }
}

fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(TIMEOUT)
        .build()
        .map_err(|e| format!("Could not start an HTTPS client: {e}"))
}

async fn fetch(
    client: &reqwest::Client,
    endpoint: &str,
    kind: SearchKind,
    query: &str,
    limit: u32,
    client_id: String,
) -> Result<Vec<Collection>, Rejected> {
    // Built rather than assembled by the client: reqwest's own query builder
    // is behind a feature this does not otherwise need, and the encoding rule
    // is already written down once in `providers`. The key is encoded too --
    // it is always alphanumeric, so this changes nothing today and cannot be
    // the reason a stranger value breaks the URL tomorrow.
    let url = format!(
        "https://api-v2.soundcloud.com/search/{endpoint}?q={}&client_id={}&limit={limit}",
        crate::providers::percent_encode(query),
        crate::providers::percent_encode(&client_id),
    );

    let response = client
        .get(&url)
        .send()
        .await
        .map_err(|e| Rejected::Other(format!("Could not reach SoundCloud: {e}")))?;

    if matches!(response.status().as_u16(), 401 | 403) {
        return Err(Rejected::Stale);
    }
    if !response.status().is_success() {
        return Err(Rejected::Other(format!(
            "SoundCloud refused that search ({}).",
            response.status()
        )));
    }

    let page: SearchPage = response
        .json()
        .await
        .map_err(|e| Rejected::Other(format!("Could not read SoundCloud's answer: {e}")))?;

    Ok(page
        .collection
        .into_iter()
        .filter_map(|entry| entry.into_collection(kind))
        .collect())
}

// --- the response ------------------------------------------------------

#[derive(Debug, Deserialize)]
struct SearchPage {
    #[serde(default)]
    collection: Vec<Entry>,
}

/// One playlist or user.
///
/// The two endpoints return different shapes, and this holds the union rather
/// than being split in two: they differ by three fields, and a second type
/// would mean a second parse, a second conversion and a second place for the
/// URL check to be forgotten.
#[derive(Debug, Deserialize)]
struct Entry {
    /// The page, and the only field that must be right: it is what expansion,
    /// playback and import all go through afterwards.
    permalink_url: Option<String>,
    /// A playlist's name.
    #[serde(default)]
    title: Option<String>,
    /// A user's name.
    #[serde(default)]
    username: Option<String>,
    #[serde(default)]
    track_count: Option<u64>,
    #[serde(default)]
    followers_count: Option<u64>,
    #[serde(default)]
    artwork_url: Option<String>,
    #[serde(default)]
    avatar_url: Option<String>,
    #[serde(default)]
    user: Option<EntryUser>,
    /// A playlist's contents, of which only the first is ever read.
    #[serde(default)]
    tracks: Vec<EntryTrack>,
}

#[derive(Debug, Deserialize)]
struct EntryUser {
    #[serde(default)]
    username: Option<String>,
    #[serde(default)]
    avatar_url: Option<String>,
    /// Their page, so a track inside a playlist still links to its artist.
    #[serde(default)]
    permalink_url: Option<String>,
}

#[derive(Debug, Deserialize)]
struct EntryTrack {
    #[serde(default)]
    artwork_url: Option<String>,
}

impl Entry {
    fn into_collection(self, kind: SearchKind) -> Option<Collection> {
        // Checked here rather than trusted, because this URL goes on to be a
        // subprocess argument. A host that is not SoundCloud's is dropped.
        let url = self
            .permalink_url
            .filter(|url| Provider::SoundCloud.accepts_url(url))?;

        let uploader = self.user.as_ref().and_then(|user| user.username.clone());

        // Playlists are titled; users are named. Whichever the endpoint sent.
        let title = self.title.or(self.username)?;

        // A playlist with no cover of its own borrows its first track's, which
        // is what SoundCloud's own web player shows -- an empty tile in a grid
        // of covers reads as a broken playlist rather than an unillustrated
        // one. The uploader's avatar is the last resort.
        let thumbnail_url = self
            .artwork_url
            .or_else(|| self.tracks.first().and_then(|track| track.artwork_url.clone()))
            .or(self.avatar_url)
            .or_else(|| self.user.and_then(|user| user.avatar_url));

        Some(Collection {
            provider: Provider::SoundCloud,
            kind,
            url,
            title,
            // An artist row's uploader is its own name, which would read as
            // "Daft Punk, by Daft Punk".
            uploader: match kind {
                SearchKind::Artist => None,
                _ => uploader,
            },
            item_count: self.track_count,
            follower_count: self.followers_count,
            thumbnail_url,
        })
    }
}

// --- the client id -----------------------------------------------------

async fn cached_client_id(client: &reqwest::Client) -> Result<String, String> {
    // Held across the discovery on purpose -- see CLIENT_ID.
    let mut cached = CLIENT_ID.lock().await;

    if let Some(id) = cached.as_ref() {
        return Ok(id.clone());
    }

    let found = discover_client_id(client).await?;
    *cached = Some(found.clone());

    Ok(found)
}

async fn forget_client_id() {
    *CLIENT_ID.lock().await = None;
}

/// Finds a usable `client_id` the way the web player hands one out.
///
/// The home page loads a handful of JavaScript bundles and exactly one of them
/// carries the key. Which one is not stable, so they are tried in order --
/// measured today: the ninth of nine, which is an argument against guessing.
async fn discover_client_id(client: &reqwest::Client) -> Result<String, String> {
    let home = client
        .get("https://soundcloud.com/")
        .send()
        .await
        .map_err(|e| format!("Could not reach SoundCloud: {e}"))?
        .text()
        .await
        .map_err(|e| format!("Could not read SoundCloud's home page: {e}"))?;

    let candidates = script_urls(&home);
    if candidates.is_empty() {
        return Err(NO_BUNDLES.to_string());
    }

    // All at once, first answer wins.
    //
    // Sequentially, the total is the *sum* of nine downloads, and one bundle
    // measured at 50 seconds for under a megabyte — so a scan could outlast
    // any timeout worth having before ever reaching the bundle with the key.
    // Fetched together, the wait is the slowest one that matters instead, and
    // a bundle being throttled no longer hides the eight beside it.
    let (tx, mut rx) = tokio::sync::mpsc::channel(candidates.len());
    let total = candidates.len();
    let mut running = Vec::with_capacity(total);

    for src in candidates {
        let client = client.clone();
        let tx = tx.clone();
        running.push(crate::runtime::spawn(async move {
            let _ = tx.send(client_id_from(&client, &src).await).await;
        }));
    }
    // The loop below ends when every sender is gone, so this one has to go now.
    drop(tx);

    let mut failures = Vec::new();
    let mut found = None;

    while let Some(outcome) = rx.recv().await {
        match outcome {
            Ok(Some(id)) => {
                found = Some(id);
                break;
            }
            Ok(None) => {}
            Err(why) => failures.push(why),
        }
    }

    // Whatever is still downloading is now megabytes nobody will read.
    for task in running {
        task.abort();
    }

    found.ok_or_else(|| discovery_error(total, &failures))
}

/// Whether one bundle carries a key.
///
/// `Ok(None)` is "this one does not have it", `Err` is "this one could not be
/// read". Those were the same thing before, and collapsing them is what made
/// the failure impossible to diagnose from the message.
///
/// Reads the front of the bundle first and only pays for the rest if that
/// comes up empty — see [`HEAD_BYTES`]. The whole-file path is not dead code
/// waiting to rot: it is what keeps this working on the day SoundCloud's
/// minifier moves the configuration, at the cost of being slow that day
/// instead of broken.
async fn client_id_from(client: &reqwest::Client, src: &str) -> Result<Option<String>, String> {
    let (head, partial) = fetch_script(client, src, Some(HEAD_BYTES), HEAD_TIMEOUT).await?;

    if let Some(found) = client_id_in(&head) {
        return Ok(Some(found));
    }
    // The server ignored the range and sent everything, so there is nothing
    // left to ask for.
    if !partial {
        return Ok(None);
    }

    let (whole, _) = fetch_script(client, src, None, ASSET_TIMEOUT).await?;
    Ok(client_id_in(&whole))
}

/// Fetches a bundle, or as much of one as asked for.
///
/// The flag says whether what came back is a *slice* — a `206`. A server that
/// ignores `Range` answers `200` with the whole file, and treating that as a
/// slice would mean a pointless second download of something already in hand.
///
/// Cutting at a byte boundary can split a multi-byte character; `text()`
/// replaces it rather than failing, and a mangled character at the very end
/// cannot affect a key found earlier in the buffer. A key that straddles the
/// boundary is simply not found here, and the caller falls through to the
/// whole file.
async fn fetch_script(
    client: &reqwest::Client,
    src: &str,
    limit: Option<u64>,
    timeout: Duration,
) -> Result<(String, bool), String> {
    let mut request = client.get(src).timeout(timeout);
    if let Some(bytes) = limit {
        request = request.header("Range", format!("bytes=0-{}", bytes - 1));
    }

    let response = request.send().await.map_err(|e| format!("{src}: {e}"))?;

    let partial = response.status().as_u16() == 206;
    let script = response.text().await.map_err(|e| format!("{src}: {e}"))?;

    Ok((script, partial))
}

const NO_BUNDLES: &str =
    "SoundCloud's home page listed no player code. Searching for tracks still works.";

/// Says which of the two failures happened.
///
/// The distinction is the whole point of the rewrite. "Every bundle failed to
/// download" is a network problem that will pass; "all nine downloaded and
/// none had a key" means SoundCloud changed where it keeps one, and somebody
/// has to go and look. One message for both is what turned a twelve-second
/// timeout into a mystery.
fn discovery_error(total: usize, failures: &[String]) -> String {
    if failures.len() == total {
        return format!(
            "Could not download SoundCloud's player code ({total} attempts failed). \
             Searching for tracks still works."
        );
    }
    if failures.is_empty() {
        return format!(
            "SoundCloud's player code no longer carries a search key \
             ({total} bundles checked). Searching for tracks still works."
        );
    }
    format!(
        "Could not find SoundCloud's search key: {} of {total} bundles had no key, \
         {} could not be downloaded. Searching for tracks still works.",
        total - failures.len(),
        failures.len()
    )
}

/// The script bundles a page loads from SoundCloud's asset host.
///
/// Deliberately not a regex, and not an HTML parser: this looks for one
/// attribute on one host, and either dependency would be a large answer to a
/// small question. Anything it mis-parses simply fails to be a URL that
/// returns JavaScript, and the next candidate is tried.
fn script_urls(html: &str) -> Vec<String> {
    const PREFIX: &str = "https://a-v2.sndcdn.com/assets/";

    let mut found = Vec::new();
    let mut rest = html;

    while let Some(start) = rest.find(PREFIX) {
        rest = &rest[start..];

        // The URL ends at the quote that closes the attribute.
        let Some(end) = rest.find(['"', '\'']) else {
            break;
        };

        let url = &rest[..end];
        if url.ends_with(".js") {
            found.push(url.to_string());
        }

        rest = &rest[end..];
    }

    found
}

/// Pulls a `client_id` out of a script bundle.
///
/// The key appears as `client_id:"…"` or `client_id="…"` depending on how the
/// bundle was minified, and is 32 characters of `[A-Za-z0-9]`. Length and
/// alphabet are both checked, so a shorter lookalike elsewhere in a megabyte
/// of JavaScript cannot be mistaken for one.
fn client_id_in(script: &str) -> Option<String> {
    const KEY: &str = "client_id";
    const LENGTH: usize = 32;

    let mut rest = script;

    while let Some(start) = rest.find(KEY) {
        rest = &rest[start + KEY.len()..];

        let mut chars = rest.chars();
        // `client_id` followed by an assignment and an opening quote, in
        // either of the two forms minifiers produce.
        if !matches!(chars.next(), Some(':') | Some('=')) {
            continue;
        }
        if !matches!(chars.next(), Some('"') | Some('\'')) {
            continue;
        }

        let value: String = rest[2..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric())
            .collect();

        if value.len() == LENGTH {
            return Some(value);
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_minified_client_id_is_found_in_either_form() {
        assert_eq!(
            client_id_in(r#"x.client_id:"abcdefghij0123456789ABCDEFGHIJ01",y"#).as_deref(),
            Some("abcdefghij0123456789ABCDEFGHIJ01")
        );
        assert_eq!(
            client_id_in(r#"var client_id="abcdefghij0123456789ABCDEFGHIJ01";"#).as_deref(),
            Some("abcdefghij0123456789ABCDEFGHIJ01")
        );
    }

    #[test]
    fn something_shorter_is_not_mistaken_for_a_key() {
        // A megabyte of minified JavaScript contains the words `client_id` in
        // places that are not the key. Length is what tells them apart.
        assert!(client_id_in(r#"client_id:"short""#).is_none());
        assert!(client_id_in(r#"client_id:"" "#).is_none());
        assert!(client_id_in("client_id").is_none());
        assert!(client_id_in("no key at all").is_none());
    }

    #[test]
    fn a_real_key_is_found_past_an_earlier_mention() {
        // The first occurrence is usually a parameter name, not a value.
        let script = r#"function f(client_id){}...{client_id:"abcdefghij0123456789ABCDEFGHIJ01"}"#;
        assert_eq!(
            client_id_in(script).as_deref(),
            Some("abcdefghij0123456789ABCDEFGHIJ01")
        );
    }

    #[test]
    fn only_javascript_on_the_asset_host_is_collected() {
        let html = r#"
            <script src="https://a-v2.sndcdn.com/assets/0-abc.js"></script>
            <script src="https://a-v2.sndcdn.com/assets/1-def.js"></script>
            <link href="https://a-v2.sndcdn.com/assets/style.css">
            <script src="https://example.com/other.js"></script>
        "#;

        assert_eq!(
            script_urls(html),
            vec![
                "https://a-v2.sndcdn.com/assets/0-abc.js",
                "https://a-v2.sndcdn.com/assets/1-def.js"
            ]
        );
    }

    #[test]
    fn a_playlist_entry_becomes_a_collection() {
        let entry: Entry = serde_json::from_str(
            r#"{
                "title": "Discovery",
                "track_count": 14,
                "permalink_url": "https://soundcloud.com/daftpunkofficialmusic/sets/discovery-8",
                "artwork_url": "https://i1.sndcdn.com/artworks-large.jpg",
                "user": { "username": "Daft Punk", "avatar_url": "https://i1.sndcdn.com/avatars.jpg" }
            }"#,
        )
        .unwrap();

        let collection = entry.into_collection(SearchKind::Playlist).unwrap();
        assert_eq!(collection.title, "Discovery");
        assert_eq!(collection.uploader.as_deref(), Some("Daft Punk"));
        assert_eq!(collection.item_count, Some(14));
        assert_eq!(
            collection.thumbnail_url.as_deref(),
            Some("https://i1.sndcdn.com/artworks-large.jpg")
        );
    }

    #[test]
    fn a_playlist_with_no_cover_borrows_its_first_tracks() {
        let entry: Entry = serde_json::from_str(
            r#"{
                "title": "Untitled",
                "permalink_url": "https://soundcloud.com/u/sets/x",
                "artwork_url": null,
                "tracks": [{ "artwork_url": "https://i1.sndcdn.com/first-track.jpg" }]
            }"#,
        )
        .unwrap();

        assert_eq!(
            entry
                .into_collection(SearchKind::Playlist)
                .unwrap()
                .thumbnail_url
                .as_deref(),
            Some("https://i1.sndcdn.com/first-track.jpg"),
            "an empty tile reads as a broken playlist, not an unillustrated one"
        );
    }

    #[test]
    fn a_user_entry_becomes_an_artist() {
        let entry: Entry = serde_json::from_str(
            r#"{
                "username": "Daft Punk",
                "track_count": 216,
                "permalink_url": "https://soundcloud.com/daftpunkofficialmusic",
                "avatar_url": "https://i1.sndcdn.com/avatars.jpg"
            }"#,
        )
        .unwrap();

        let collection = entry.into_collection(SearchKind::Artist).unwrap();
        assert_eq!(collection.title, "Daft Punk");
        assert_eq!(collection.item_count, Some(216));
        assert_eq!(
            collection.thumbnail_url.as_deref(),
            Some("https://i1.sndcdn.com/avatars.jpg")
        );
    }

    /// The same entry, read two ways.
    ///
    /// Written like this on purpose: a fixture with no `user` at all would
    /// come back with no uploader whatever the rule said, and pass while
    /// proving nothing. The credit has to be *present* for dropping it to
    /// mean something.
    #[test]
    fn only_a_playlist_is_credited_to_someone() {
        const ENTRY: &str = r#"{
            "title": "Discovery",
            "username": "Daft Punk",
            "permalink_url": "https://soundcloud.com/daftpunkofficialmusic/sets/x",
            "user": { "username": "Daft Punk" }
        }"#;

        let as_playlist: Entry = serde_json::from_str(ENTRY).unwrap();
        assert_eq!(
            as_playlist
                .into_collection(SearchKind::Playlist)
                .unwrap()
                .uploader
                .as_deref(),
            Some("Daft Punk"),
            "a playlist says whose it is"
        );

        let as_artist: Entry = serde_json::from_str(ENTRY).unwrap();
        assert_eq!(
            as_artist.into_collection(SearchKind::Artist).unwrap().uploader,
            None,
            "an artist row would otherwise read as \"Daft Punk, by Daft Punk\""
        );
    }

    #[test]
    fn an_entry_pointing_somewhere_else_is_dropped() {
        // The URL becomes a subprocess argument, so a host that is not
        // SoundCloud's never gets that far.
        let entry: Entry = serde_json::from_str(
            r#"{ "title": "Evil", "permalink_url": "https://example.com/x" }"#,
        )
        .unwrap();

        assert!(entry.into_collection(SearchKind::Playlist).is_none());
    }

    #[test]
    fn an_entry_with_no_url_is_dropped() {
        let entry: Entry = serde_json::from_str(r#"{ "title": "Nowhere" }"#).unwrap();
        assert!(entry.into_collection(SearchKind::Playlist).is_none());
    }

    fn detail(json: &str) -> TrackDetail {
        serde_json::from_str(json).unwrap()
    }

    /// Shaped from a real Go+ upload: the API reports the snippet's 30 s as
    /// `duration`, the song's length as `full_duration`, and says `SNIP`.
    const SNIPPED: &str = r#"{
        "id": 2366118086,
        "title": "One More Time",
        "duration": 30000,
        "full_duration": 320357,
        "policy": "SNIP",
        "permalink_url": "https://soundcloud.com/daftpunkofficialmusic/one-more-time-2"
    }"#;

    #[test]
    fn a_snipped_track_is_a_preview() {
        assert!(detail(SNIPPED).into_result().preview);
    }

    #[test]
    fn a_full_track_is_not_a_preview() {
        // `MONETIZE` is a full track with ads around it, not a snippet.
        for policy in ["ALLOW", "MONETIZE"] {
            let json = format!(r#"{{ "id": 199428706, "duration": 322606, "policy": "{policy}" }}"#);
            assert!(!detail(&json).into_result().preview, "{policy} plays in full");
        }
    }

    /// Said only when the API says so: a track exactly 30 s long is not
    /// enough, which is what the old guess went on.
    #[test]
    fn a_missing_policy_is_not_a_preview() {
        assert!(!detail(r#"{ "id": 1, "duration": 30000 }"#).into_result().preview);
    }

    /// A search result learns it from the API's record of the same id; one the
    /// API left out stays as it was.
    #[test]
    fn search_results_are_marked_by_id() {
        let result = |id: &str| SearchResult {
            remote_id: id.to_string(),
            ..detail(r#"{ "id": 0 }"#).into_result()
        };
        let mut tracks = vec![result("199428706"), result("2366118086"), result("5")];
        let details = vec![
            detail(r#"{ "id": 199428706, "policy": "ALLOW" }"#),
            detail(SNIPPED),
        ];

        mark_previews_from(&mut tracks, &details);

        let marked: Vec<bool> = tracks.iter().map(|track| track.preview).collect();
        assert_eq!(marked, vec![false, true, false]);
    }
}

/// Against the real API, because every risk here belongs to SoundCloud rather
/// than to this code: whether a key can still be found in the web player's
/// JavaScript, and whether the endpoints still answer.
#[cfg(test)]
mod network_tests {
    use super::*;

    /// The two failures the old code could not tell apart.
    ///
    /// It reported one sentence whichever happened, so a bundle that was
    /// merely slow read exactly like SoundCloud having moved the key — and the
    /// real cause (a 2.97 MB download against a 12-second timeout) stayed
    /// invisible for as long as it took somebody to time the requests by hand.
    #[test]
    fn a_slow_download_does_not_read_as_a_missing_key() {
        let all_failed = discovery_error(9, &vec!["timed out".to_string(); 9]);
        assert!(
            all_failed.contains("download"),
            "nine failed downloads should say so: {all_failed}"
        );

        let none_had_it = discovery_error(9, &[]);
        assert!(
            none_had_it.contains("no longer carries"),
            "nine clean misses mean SoundCloud moved it: {none_had_it}"
        );

        assert_ne!(all_failed, none_had_it);

        // And the mixed case names both, rather than picking a side.
        let mixed = discovery_error(9, &vec!["timed out".to_string(); 4]);
        assert!(mixed.contains('5') && mixed.contains('4'), "got: {mixed}");
    }

    #[tokio::test]
    async fn a_client_id_can_still_be_found() {
        let client = client().expect("an HTTPS client");

        let started = std::time::Instant::now();
        let id = discover_client_id(&client)
            .await
            .expect("SoundCloud's web player should still carry a key");

        assert_eq!(id.len(), 32, "got: {id}");
        assert!(id.chars().all(|c| c.is_ascii_alphanumeric()), "got: {id}");

        // Reported, not asserted. How long this takes is a fact about the
        // connection it ran on, and the test below pins the thing that is
        // actually ours to get right.
        eprintln!("found a {}-character key in {:.1?}", id.len(), started.elapsed());
    }

    /// The assumption the whole speed-up rests on.
    ///
    /// `client_id` sat at byte 992 of a 2.97 MB bundle when this was written,
    /// so a ranged request for the first [`HEAD_BYTES`] finds it in about a
    /// second where the full download took 14 to 56. If SoundCloud's minifier
    /// ever moves the configuration past that slice, discovery keeps working
    /// — the whole-bundle fallback sees to that — but silently starts paying
    /// three megabytes a bundle again.
    ///
    /// Asserted directly rather than by timing the search, because a clock
    /// reading here measures the network far more than it measures the code:
    /// with the range removed entirely this same scan finished in 11 seconds
    /// on a good link and would have passed any threshold loose enough not to
    /// be flaky on a bad one.
    #[tokio::test]
    async fn the_key_sits_in_the_leading_slice_of_a_bundle() {
        let client = client().expect("an HTTPS client");

        let home = client
            .get("https://soundcloud.com/")
            .send()
            .await
            .expect("SoundCloud's home page")
            .text()
            .await
            .expect("readable home page");

        let urls = script_urls(&home);
        assert!(!urls.is_empty(), "the home page listed no player code");

        let mut honoured_range = 0;
        let mut carrying_key = 0;

        for src in &urls {
            let Ok((head, partial)) =
                fetch_script(&client, src, Some(HEAD_BYTES), HEAD_TIMEOUT).await
            else {
                continue;
            };
            if partial {
                honoured_range += 1;
            }
            if client_id_in(&head).is_some() {
                carrying_key += 1;
            }
        }

        eprintln!(
            "{} bundles, {honoured_range} answered a range request, \
             {carrying_key} carried a key in their first {} KB",
            urls.len(),
            HEAD_BYTES / 1024
        );

        assert!(
            honoured_range > 0,
            "the asset host stopped answering range requests, so every \
             discovery now downloads whole bundles"
        );
        assert!(
            carrying_key > 0,
            "no bundle carries the key in its first {} KB any more — discovery \
             still works, but only via the whole-bundle fallback",
            HEAD_BYTES / 1024
        );
    }

    #[tokio::test]
    async fn playlists_can_be_searched() {
        let found = search(SearchKind::Playlist, "daft punk", 5)
            .await
            .expect("the playlist search should answer");

        assert!(!found.is_empty(), "no playlists at all");

        for collection in &found {
            assert!(
                collection.url.contains("/sets/"),
                "not a set URL: {}",
                collection.url
            );
            assert_eq!(collection.kind, SearchKind::Playlist);
        }

        eprintln!(
            "{} playlists, first: {} ({:?} tracks)",
            found.len(),
            found[0].title,
            found[0].item_count
        );
    }

    #[tokio::test]
    async fn artists_can_be_searched() {
        let found = search(SearchKind::Artist, "daft punk", 5)
            .await
            .expect("the user search should answer");

        assert!(!found.is_empty(), "no artists at all");
        assert!(
            found[0].uploader.is_none(),
            "an artist row must not say it is by itself"
        );

        eprintln!("{} artists, first: {}", found.len(), found[0].title);
    }

    /// The whole point of the split: what search returns has to be something
    /// the app can then open, or discovery leads nowhere.
    #[tokio::test]
    async fn a_searched_playlist_opens_to_its_full_contents() {
        let found = search(SearchKind::Playlist, "daft punk discovery", 3)
            .await
            .expect("the playlist search should answer");

        let first = found.first().expect("at least one playlist");

        let tracks = expand_set(&first.url, 200)
            .await
            .unwrap_or_else(|e| panic!("could not open {}: {e}", first.url));

        assert!(!tracks.is_empty(), "{} opened to nothing", first.url);

        // The count the search advertised is the count the page should hold.
        // Getting five of thirty-three back was the reported bug, and it is a
        // search result's own number that gives it away.
        if let Some(promised) = first.item_count {
            assert_eq!(
                tracks.len() as u64,
                promised,
                "{} promised {promised} tracks and opened to {}",
                first.title,
                tracks.len()
            );
        }

        eprintln!(
            "{} expanded to {} tracks (promised {:?})",
            first.title,
            tracks.len(),
            first.item_count
        );
    }

    /// The bug this exists for: a SoundCloud set lists bare ids, so every row
    /// arrived as "(untitled)" with no picture.
    #[tokio::test]
    async fn a_soundcloud_set_gets_titles_and_artwork() {
        let response = match crate::youtube::flat_playlist_at(
            crate::collections::network_tests::yt_dlp(),
            "https://soundcloud.com/0o8/sets/t_t",
            Some(20),
        )
        .await
        {
            Ok(response) => response,
            Err(e) => {
                eprintln!("SKIP: the fixture set is gone ({e})");
                return;
            }
        };

        let mut tracks: Vec<SearchResult> = response
            .entries
            .into_iter()
            .flatten()
            .filter_map(|entry| entry.normalize(Provider::SoundCloud))
            .collect();

        assert!(!tracks.is_empty(), "nothing to hydrate");

        // What yt-dlp alone produces, so the improvement is measured rather
        // than asserted.
        let untitled_before = tracks.iter().filter(|t| t.title == "(untitled)").count();
        let with_art_before = tracks.iter().filter(|t| t.thumbnail_url.is_some()).count();

        hydrate(&mut tracks).await;

        let untitled_after = tracks.iter().filter(|t| t.title == "(untitled)").count();
        let with_art_after = tracks.iter().filter(|t| t.thumbnail_url.is_some()).count();

        eprintln!(
            "{} tracks | untitled {untitled_before} -> {untitled_after} | with art {with_art_before} -> {with_art_after}",
            tracks.len()
        );

        assert_eq!(untitled_after, 0, "every row should have a real title");
        assert!(
            with_art_after > with_art_before,
            "hydration added no artwork at all"
        );
    }

    /// The reported bug: a SoundCloud playlist always came back with five
    /// songs. yt-dlp emits only the tracks SoundCloud pre-filled.
    #[tokio::test]
    async fn a_set_expands_past_what_yt_dlp_returns() {
        const SET: &str = "https://soundcloud.com/0o8/sets/t_t";

        // What the old path produced: yt-dlp emits every track, but most are
        // `{id}` stubs with no page URL, and a row with nowhere to play is
        // dropped. That -- not a limit in yt-dlp -- is where "always five"
        // came from.
        let via_yt_dlp = crate::youtube::flat_playlist_at(
            crate::collections::network_tests::yt_dlp(),
            SET,
            Some(200),
        )
        .await
        .map(|response| {
            response
                .entries
                .into_iter()
                .flatten()
                .filter_map(|entry| entry.normalize(Provider::SoundCloud))
                .count()
        })
        .unwrap_or(0);

        let tracks = match expand_set(SET, 200).await {
            Ok(tracks) => tracks,
            Err(e) => {
                eprintln!("SKIP: the fixture set is gone ({e})");
                return;
            }
        };

        eprintln!("yt-dlp: {via_yt_dlp} tracks | api: {} tracks", tracks.len());

        assert!(
            tracks.len() > via_yt_dlp,
            "expansion found no more than yt-dlp did ({} vs {via_yt_dlp})",
            tracks.len()
        );
        assert!(
            tracks.iter().all(|t| !t.remote_url.is_empty()),
            "a row with no page cannot be played"
        );
        assert_eq!(
            tracks.iter().filter(|t| t.title == "(untitled)").count(),
            0,
            "every row should have a real title"
        );
    }

    /// The reported bug: an artist page filled with music they did not upload,
    /// because a bare user URL is the "All" tab and All includes reposts.
    #[tokio::test]
    async fn an_artist_page_holds_only_their_own_uploads() {
        // An account that reposts. Chosen deliberately: on one that never
        // does, both tabs look identical and the test would pass whatever the
        // code did.
        const ARTIST: &str = "https://soundcloud.com/0o8";

        let all = crate::youtube::flat_playlist_at(
            crate::collections::network_tests::yt_dlp(),
            ARTIST,
            Some(200),
        )
        .await
        .expect("the All tab should list something");

        let own = crate::youtube::flat_playlist_at(
            crate::collections::network_tests::yt_dlp(),
            &artist_tracks_url(ARTIST),
            Some(200),
        )
        .await
        .expect("the tracks tab should list something");

        fn tally(response: crate::youtube::SearchResponse) -> (usize, usize) {
            let tracks: Vec<_> = response
                .entries
                .into_iter()
                .flatten()
                .filter_map(|entry| entry.normalize(Provider::SoundCloud))
                .collect();

            let foreign = tracks
                .iter()
                .filter(|track| !track.remote_url.starts_with("https://soundcloud.com/0o8/"))
                .count();

            (tracks.len(), foreign)
        }

        let (all_total, all_foreign) = tally(all);
        let (own_total, own_foreign) = tally(own);

        eprintln!(
            "All: {all_total} entries ({all_foreign} by someone else) | \n             Tracks: {own_total} entries ({own_foreign} by someone else)"
        );

        assert_eq!(
            own_foreign, 0,
            "an artist page must not list other people's uploads"
        );
    }

    /// The reported bug: the artist's picture was empty and their name showed
    /// as "all" -- both taken from yt-dlp's envelope, which titles the page
    /// after the tab and carries no avatar at all.
    #[tokio::test]
    async fn an_artist_is_described_by_name_and_picture() {
        let described = describe("https://soundcloud.com/daftpunkofficialmusic", SearchKind::Artist)
        .await
        .expect("the artist should describe itself");

        eprintln!(
            "{} | {:?} followers | {:?}",
            described.title, described.follower_count, described.thumbnail_url
        );

        assert!(
            !described.title.to_lowercase().contains("(all)")
                && !described.title.eq_ignore_ascii_case("all"),
            "the tab's name is not the artist's: {}",
            described.title
        );
        assert!(
            described.thumbnail_url.is_some(),
            "an artist page with no picture is the bug this fixes"
        );
    }

    #[test]
    fn only_a_bare_user_url_gets_the_tracks_tab() {
        assert_eq!(
            artist_tracks_url("https://soundcloud.com/daftpunk"),
            "https://soundcloud.com/daftpunk/tracks"
        );
        assert_eq!(
            artist_tracks_url("https://soundcloud.com/daftpunk/"),
            "https://soundcloud.com/daftpunk/tracks"
        );
        // A tab the caller chose on purpose is left alone.
        assert_eq!(
            artist_tracks_url("https://soundcloud.com/daftpunk/likes"),
            "https://soundcloud.com/daftpunk/likes"
        );
        assert_eq!(
            artist_tracks_url("https://soundcloud.com/daftpunk/tracks"),
            "https://soundcloud.com/daftpunk/tracks"
        );
    }
}

// --- related tracks -----------------------------------------------------

/// Tracks SoundCloud considers similar to one of its own.
///
/// The endpoint behind "autoplay": given a track id it returns a page of
/// related uploads. Measured against the live service at **411 ms** for twenty
/// tracks -- an order of magnitude quicker than YouTube's mix, which needs a
/// yt-dlp process and about five seconds.
///
/// Same `api-v2` fragility as everything else in this module, and the same one
/// retry on the one failure that means the key rotated.
pub(crate) async fn related(track_id: &str, limit: u32) -> Result<Vec<SearchResult>, String> {
    // Straight into a URL, so it is checked rather than trusted. SoundCloud
    // ids are numeric.
    if track_id.is_empty() || !track_id.chars().all(|c| c.is_ascii_digit()) {
        return Err("That is not a SoundCloud track id.".to_string());
    }

    let client = client()?;

    match fetch_related(&client, track_id, limit, cached_client_id(&client).await?).await {
        Ok(found) => Ok(found),
        Err(Rejected::Stale) => {
            forget_client_id().await;
            let fresh = cached_client_id(&client).await?;
            fetch_related(&client, track_id, limit, fresh)
                .await
                .map_err(|e| e.into_message())
        }
        Err(other) => Err(other.into_message()),
    }
}

/// The page `related` returns: the same track shape as everywhere else.
#[derive(serde::Deserialize)]
struct RelatedPage {
    #[serde(default)]
    collection: Vec<TrackDetail>,
}

async fn fetch_related(
    client: &reqwest::Client,
    track_id: &str,
    limit: u32,
    client_id: String,
) -> Result<Vec<SearchResult>, Rejected> {
    let url = format!(
        "https://api-v2.soundcloud.com/tracks/{}/related?client_id={}&limit={limit}",
        crate::providers::percent_encode(track_id),
        crate::providers::percent_encode(&client_id),
    );

    let response = client
        .get(&url)
        .send()
        .await
        .map_err(|e| Rejected::Other(format!("Could not reach SoundCloud: {e}")))?;

    if matches!(response.status().as_u16(), 401 | 403) {
        return Err(Rejected::Stale);
    }
    if !response.status().is_success() {
        return Err(Rejected::Other(format!(
            "SoundCloud had nothing similar to offer ({}).",
            response.status()
        )));
    }

    let page: RelatedPage = response
        .json()
        .await
        .map_err(|e| Rejected::Other(format!("Could not read SoundCloud's answer: {e}")))?;

    Ok(page
        .collection
        .into_iter()
        .map(TrackDetail::into_result)
        // A stub with no page cannot be played, and this list exists only to
        // be played.
        .filter(|track| Provider::SoundCloud.accepts_url(&track.remote_url))
        .collect())
}

// --- artist pages -------------------------------------------------------

/// The API every per-user endpoint lives under.
const API_V2: &str = "https://api-v2.soundcloud.com";

/// How many tracks or sets one page asks for. The existing cap on an opened
/// collection, so a SoundCloud tab is never longer per page than the flat
/// list it replaces; `next_href` reaches the rest.
const PAGE: u32 = 200;

/// One `api-v2` GET, with the one retry a rotated key earns.
///
/// `url` is complete but for the key, which is appended here so that no
/// caller -- and no continuation token handed back by the webview -- ever
/// carries one.
async fn get_v2<T: serde::de::DeserializeOwned>(url: &str) -> Result<T, String> {
    let client = client()?;
    let keyed = |client_id: &str| {
        let joiner = if url.contains('?') { '&' } else { '?' };
        format!(
            "{url}{joiner}client_id={}",
            crate::providers::percent_encode(client_id)
        )
    };

    match send_json::<T>(&client, &keyed(&cached_client_id(&client).await?)).await {
        Ok(value) => Ok(value),
        Err(Rejected::Stale) => {
            forget_client_id().await;
            let fresh = cached_client_id(&client).await?;
            send_json::<T>(&client, &keyed(&fresh))
                .await
                .map_err(Rejected::into_message)
        }
        Err(other) => Err(other.into_message()),
    }
}

/// An artist, as every SoundCloud tab needs them.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct User {
    /// What `users/{id}/…` is addressed by. Only `/resolve` knows it.
    pub(crate) id: u64,
    /// The header: name, avatar, followers.
    pub(crate) collection: Collection,
    pub(crate) track_count: Option<u64>,
}

/// Resolves an artist URL to the user behind it.
pub(crate) async fn user(url: &str) -> Result<User, String> {
    let client = client()?;
    let resolved = resolve(&client, url).await?;
    read_user(resolved, url)
}

fn read_user(resolved: Resolved, url: &str) -> Result<User, String> {
    // A set or a track resolves too, and has an id of its own that would
    // happily be fed to `users/{id}/tracks` -- listing a stranger's uploads.
    if resolved.kind.as_deref().is_some_and(|kind| kind != "user") {
        return Err("That SoundCloud link is not an artist.".to_string());
    }
    let id = resolved
        .id
        .ok_or_else(|| "SoundCloud did not say who that is.".to_string())?;
    let track_count = resolved.track_count;

    Ok(User {
        id,
        track_count,
        collection: resolved.into_collection(SearchKind::Artist, url),
    })
}

/// One page of a paged `api-v2` listing.
#[derive(Debug, Deserialize)]
struct Page<T> {
    #[serde(default = "Vec::new")]
    collection: Vec<T>,
    /// The next page, complete but for the key. Absent or null on the last
    /// page -- and always absent on `toptracks`, which is one page of
    /// thirty whatever `limit` says (measured).
    #[serde(default)]
    next_href: Option<String>,
}

/// The URL for one page of `path` (`users/8962073/tracks`): its first, or
/// the one `next` names.
///
/// `next` arrives back from the webview, so it is only accepted as the
/// continuation of this very listing: SoundCloud's own `next_href` for it,
/// on its own host, carrying no key. Anything else would make this an open
/// proxy for whatever URL the page sent.
fn page_url(path: &str, next: Option<&str>) -> Result<String, String> {
    let Some(next) = next else {
        return Ok(format!("{API_V2}/{path}?limit={PAGE}&linked_partitioning=1"));
    };

    let prefix = format!("{API_V2}/{path}?");
    let plain = next
        .chars()
        .all(|c| c.is_ascii_graphic() && c != '#' && c != '\\');
    if !next.starts_with(&prefix) || !plain || next.contains("client_id=") {
        return Err("That is not the next page of this list.".to_string());
    }
    Ok(next.to_string())
}

/// One page of tracks: `users/{id}/tracks` (newest first) or
/// `users/{id}/toptracks` (most played first).
pub(crate) async fn track_page(
    path: &str,
    next: Option<&str>,
) -> Result<(Vec<CatalogTrack>, Option<String>), String> {
    let page: Page<TrackDetail> = get_v2(&page_url(path, next)?).await?;
    Ok(read_track_page(page))
}

fn read_track_page(page: Page<TrackDetail>) -> (Vec<CatalogTrack>, Option<String>) {
    let tracks = page
        .collection
        .into_iter()
        .map(TrackDetail::into_result)
        // These listings carry whole tracks, never stubs, so a row without a
        // page is not waiting to be hydrated: it is unplayable.
        .filter(|track| Provider::SoundCloud.accepts_url(&track.remote_url))
        .map(CatalogTrack::loose)
        .collect();
    (tracks, page.next_href.filter(|next| !next.is_empty()))
}

/// One page of sets: an artist's albums or their other playlists.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SetsPage {
    pub(crate) sets: Vec<SetRelease>,
    pub(crate) next: Option<String>,
}

/// A set as a card, and which tracks are on it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SetRelease {
    pub(crate) release: Release,
    /// Every track's id, in order. The set lists all of them, if mostly as
    /// `{id}` stubs past the first few, which is all placing a track needs.
    pub(crate) track_ids: Vec<String>,
}

impl SetsPage {
    /// Names the release each track is on, where one of these sets has it.
    ///
    /// The track listings say nothing about albums; the albums say which
    /// tracks are theirs. A track on both a single and the album it came
    /// from is placed on the album, which is the release the "By release"
    /// sort means.
    pub(crate) fn place(&self, tracks: &mut [CatalogTrack]) {
        let rank = |set: &SetRelease| match set.release.kind {
            ReleaseKind::Album => 0,
            ReleaseKind::Ep => 1,
            _ => 2,
        };
        let mut sets: Vec<&SetRelease> = self.sets.iter().collect();
        sets.sort_by_key(|set| rank(set));

        for track in tracks.iter_mut().filter(|track| track.release.is_none()) {
            track.release = sets
                .iter()
                .find(|set| set.track_ids.contains(&track.track.remote_id))
                .map(|set| TrackRelease {
                    id: set.release.id.clone(),
                    title: set.release.title.clone(),
                    year: set.release.year,
                });
        }
    }
}

/// One set as `users/{id}/albums` and `…/playlists_without_albums` list it.
#[derive(Debug, Deserialize)]
struct SetEntry {
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    permalink_url: Option<String>,
    #[serde(default)]
    artwork_url: Option<String>,
    #[serde(default)]
    track_count: Option<u64>,
    /// `"album"`, `"ep"`, `"single"`, `"compilation"`, or empty on a plain
    /// playlist.
    #[serde(default)]
    set_type: Option<String>,
    /// The label's release date, when the set is a release. Null on a
    /// playlist, whose date is `published_at`.
    #[serde(default)]
    release_date: Option<String>,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    tracks: Vec<SetTrack>,
}

#[derive(Debug, Deserialize)]
struct SetTrack {
    id: u64,
    #[serde(default)]
    artwork_url: Option<String>,
}

/// One page of an artist's sets. `albums` says which listing this is, which
/// decides what a set with no `set_type` counts as.
pub(crate) async fn sets_page(path: &str, next: Option<&str>, albums: bool) -> Result<SetsPage, String> {
    let page: Page<SetEntry> = get_v2(&page_url(path, next)?).await?;
    Ok(read_sets_page(page, albums))
}

fn read_sets_page(page: Page<SetEntry>, albums: bool) -> SetsPage {
    SetsPage {
        sets: page
            .collection
            .into_iter()
            .filter_map(|entry| entry.into_release(albums))
            .collect(),
        next: page.next_href.filter(|next| !next.is_empty()),
    }
}

impl SetEntry {
    fn into_release(self, albums: bool) -> Option<SetRelease> {
        // The card's id is its page, which `expand_collection` opens; a set
        // whose page is not SoundCloud's cannot be opened, so is not shown.
        let url = self
            .permalink_url
            .filter(|url| Provider::SoundCloud.accepts_url(url))?;

        let kind = match (albums, self.set_type.as_deref()) {
            (false, _) => ReleaseKind::Playlist,
            (true, Some("single")) => ReleaseKind::Single,
            (true, Some("ep")) => ReleaseKind::Ep,
            // An album, a compilation, or a set listed under albums that
            // does not say: the endpoint already said it is one.
            (true, _) => ReleaseKind::Album,
        };
        let date = self.release_date.or(self.published_at).or(self.created_at);

        Some(SetRelease {
            track_ids: self.tracks.iter().map(|track| track.id.to_string()).collect(),
            release: Release {
                source: crate::artist_page::ArtistSource::SoundCloud,
                id: url.clone(),
                url: Some(url),
                title: self.title.unwrap_or_else(|| "(untitled)".to_string()),
                kind,
                year: date.as_deref().and_then(crate::artist_page::year_in),
                released_at: date.as_deref().and_then(crate::artist_page::parse_utc_timestamp),
                // A set without a cover borrows its first track's, as
                // SoundCloud's own player shows it.
                thumbnail_url: self
                    .artwork_url
                    .or_else(|| self.tracks.into_iter().find_map(|track| track.artwork_url)),
                track_count: self.track_count,
            },
        })
    }
}

#[cfg(test)]
mod artist_tests {
    use super::*;

    /// Cut down from a live `users/8962073/tracks?limit=2` answer (Bonobo,
    /// November 2026): two whole tracks and a `next_href` cursor.
    const TRACKS: &str = r#"{
        "collection": [
            { "id": 2436052794, "kind": "track", "title": "Vakata",
              "permalink_url": "https://soundcloud.com/bonobo/vakata-1",
              "created_at": "2026-11-11T11:57:06Z", "display_date": "2026-11-12T15:00:00Z",
              "release_date": "2026-11-12T00:00:00Z", "playback_count": 4773, "duration": 271934,
              "artwork_url": "https://i1.sndcdn.com/artworks-HJWFnyoFaSUR-0-large.png",
              "policy": "ALLOW",
              "user": { "username": "bonobo", "permalink_url": "https://soundcloud.com/bonobo" } },
            { "id": 2436049260, "kind": "track", "title": "Memory Signal",
              "permalink_url": "https://soundcloud.com/bonobo/memory-signal",
              "created_at": "2026-11-11T11:54:56Z", "playback_count": 3983, "duration": 285871,
              "policy": "SNIP",
              "user": { "username": "bonobo", "permalink_url": "https://soundcloud.com/bonobo" } }
        ],
        "next_href": "https://api-v2.soundcloud.com/users/8962073/tracks?offset=2026-11-12T15%3A00%3A00.000Z%2Ctracks%2C00000000002436049260&limit=2",
        "query_urn": null
    }"#;

    /// Cut down from a live `users/8962073/albums?limit=2` answer: the set's
    /// first tracks whole, the rest as stubs.
    const ALBUMS: &str = r#"{
        "collection": [
            { "id": 2327689845, "kind": "playlist", "title": "Memory Signal / Vakata",
              "permalink_url": "https://soundcloud.com/bonobo/sets/memory-signal-vakata",
              "created_at": "2026-11-11T13:47:46Z", "release_date": "2026-11-12T00:00:00Z",
              "published_at": "2026-11-12T00:00:00Z",
              "artwork_url": "https://i1.sndcdn.com/artworks-ccb2ff6d-0-large.jpg",
              "track_count": 5, "set_type": "single", "is_album": true,
              "tracks": [ { "id": 2436049260, "title": "Memory Signal" },
                          { "id": 2436052794, "kind": "track", "policy": "ALLOW" } ] },
            { "id": 2296079160, "kind": "playlist", "title": "Distance in Static",
              "permalink_url": "https://soundcloud.com/bonobo/sets/distance-in-static",
              "release_date": "2026-09-11T00:00:00Z", "artwork_url": null,
              "track_count": 14, "set_type": "album", "is_album": true,
              "tracks": [ { "id": 2436052794, "artwork_url": "https://i1.sndcdn.com/first.png" } ] }
        ],
        "next_href": "https://api-v2.soundcloud.com/users/8962073/albums?offset=2&limit=2"
    }"#;

    fn tracks() -> (Vec<CatalogTrack>, Option<String>) {
        read_track_page(serde_json::from_str(TRACKS).expect("the fixture parses"))
    }

    fn albums() -> SetsPage {
        read_sets_page(serde_json::from_str(ALBUMS).expect("the fixture parses"), true)
    }

    #[test]
    fn tracks_carry_their_play_counts() {
        let (tracks, _) = tracks();
        let plays: Vec<Option<u64>> = tracks.iter().map(|t| t.track.view_count).collect();
        assert_eq!(plays, [Some(4773), Some(3983)]);
    }

    #[test]
    fn tracks_are_dated_by_their_upload() {
        let (tracks, _) = tracks();
        assert_eq!(tracks[0].track.uploaded_at, Some(1_794_398_226));
    }

    #[test]
    fn a_track_page_hands_back_its_continuation() {
        let (_, next) = tracks();
        assert!(next.is_some_and(|next| {
            next.starts_with("https://api-v2.soundcloud.com/users/8962073/tracks?offset=")
        }));
    }

    /// `toptracks` is one page: no `next_href` at all.
    #[test]
    fn the_last_page_has_no_continuation() {
        let page = r#"{ "collection": [], "next_href": null, "query_urn": null }"#;
        let (tracks, next) = read_track_page(serde_json::from_str(page).unwrap());
        assert!(tracks.is_empty());
        assert_eq!(next, None);
    }

    #[test]
    fn an_empty_answer_is_an_empty_page() {
        let (tracks, next) = read_track_page(serde_json::from_str("{}").unwrap());
        assert!(tracks.is_empty());
        assert_eq!(next, None);
    }

    #[test]
    fn a_snippet_is_still_marked_on_an_artist_page() {
        let (tracks, _) = tracks();
        assert!(tracks[1].track.preview);
    }

    #[test]
    fn a_track_with_no_soundcloud_page_is_dropped() {
        let page = r#"{ "collection": [ { "id": 1, "permalink_url": "https://evil.example/x" } ] }"#;
        let (tracks, _) = read_track_page(serde_json::from_str(page).unwrap());
        assert!(tracks.is_empty());
    }

    #[test]
    fn albums_say_what_kind_of_release_they_are() {
        let kinds: Vec<ReleaseKind> = albums().sets.iter().map(|set| set.release.kind).collect();
        assert_eq!(kinds, [ReleaseKind::Single, ReleaseKind::Album]);
    }

    #[test]
    fn an_album_is_dated_by_its_release() {
        let page = albums();
        assert_eq!(page.sets[1].release.year, Some(2026));
        assert_eq!(page.sets[1].release.released_at, Some(1_789_084_800));
    }

    #[test]
    fn an_album_opens_by_its_page() {
        let page = albums();
        assert_eq!(
            page.sets[0].release.id,
            "https://soundcloud.com/bonobo/sets/memory-signal-vakata"
        );
        assert_eq!(
            page.next.as_deref(),
            Some("https://api-v2.soundcloud.com/users/8962073/albums?offset=2&limit=2")
        );
    }

    #[test]
    fn a_coverless_album_borrows_its_first_tracks_artwork() {
        assert_eq!(
            albums().sets[1].release.thumbnail_url.as_deref(),
            Some("https://i1.sndcdn.com/first.png")
        );
    }

    #[test]
    fn a_playlist_listing_makes_playlists_whatever_the_set_says() {
        let page = read_sets_page(serde_json::from_str(ALBUMS).unwrap(), false);
        assert!(page.sets.iter().all(|set| set.release.kind == ReleaseKind::Playlist));
    }

    /// The single and the album both hold Vakata; it belongs to the album.
    #[test]
    fn a_track_on_a_single_and_an_album_is_placed_on_the_album() {
        let (mut tracks, _) = tracks();
        albums().place(&mut tracks);

        let placed: Vec<Option<&str>> = tracks
            .iter()
            .map(|t| t.release.as_ref().map(|r| r.title.as_str()))
            .collect();
        assert_eq!(placed, [Some("Distance in Static"), Some("Memory Signal / Vakata")]);
    }

    #[test]
    fn the_first_page_url_asks_for_a_full_page() {
        assert_eq!(
            page_url("users/8962073/tracks", None).as_deref(),
            Ok("https://api-v2.soundcloud.com/users/8962073/tracks?limit=200&linked_partitioning=1")
        );
    }

    #[test]
    fn a_continuation_of_this_listing_is_accepted() {
        let next = "https://api-v2.soundcloud.com/users/8962073/tracks?offset=x&limit=200";
        assert_eq!(page_url("users/8962073/tracks", Some(next)).as_deref(), Ok(next));
    }

    /// The token comes back from the webview; it may only continue this list.
    #[test]
    fn a_continuation_elsewhere_is_refused() {
        for next in [
            "https://evil.example/users/8962073/tracks?offset=x",
            "https://api-v2.soundcloud.com/users/1/tracks?offset=x",
            "https://api-v2.soundcloud.com/users/8962073/albums?offset=x",
            "https://api-v2.soundcloud.com/users/8962073/tracks?offset=x&client_id=stolen",
            "https://api-v2.soundcloud.com/users/8962073/tracks?offset=x#frag",
        ] {
            assert!(page_url("users/8962073/tracks", Some(next)).is_err(), "{next}");
        }
    }

    #[test]
    fn a_user_resolves_to_its_id_and_header() {
        let resolved: Resolved = serde_json::from_str(
            r#"{ "id": 8962073, "kind": "user", "username": "bonobo", "followers_count": 1106566,
                 "track_count": 229, "avatar_url": "https://i1.sndcdn.com/avatars-x-large.jpg" }"#,
        )
        .unwrap();
        let user = read_user(resolved, "https://soundcloud.com/bonobo").unwrap();

        assert_eq!(user.id, 8962073);
        assert_eq!(user.track_count, Some(229));
        assert_eq!(user.collection.title, "bonobo");
        assert_eq!(user.collection.follower_count, Some(1106566));
    }

    /// A set resolves too, to an id that is not a user's.
    #[test]
    fn a_set_link_is_not_an_artist() {
        let resolved: Resolved =
            serde_json::from_str(r#"{ "id": 5, "kind": "playlist", "title": "x" }"#).unwrap();
        assert!(read_user(resolved, "https://soundcloud.com/bonobo/sets/x").is_err());
    }
}
