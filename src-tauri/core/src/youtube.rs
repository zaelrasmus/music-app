use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

use crate::artist_page::{CatalogTrack, Release, ReleaseKind};
use crate::collections::Collection;
use crate::paths::AppPaths;
use crate::providers::{Provider, SearchKind};
use crate::sidecar::YtDlp;

/// Runs yt-dlp with `args` and returns stdout.
///
/// Uses `std::process` rather than the shell plugin's sidecar API deliberately:
/// that API delivers output as line-oriented events, which is fine for JSON but
/// unusable for the raw PCM byte stream ffmpeg will produce. Keeping one
/// spawning mechanism for both tools avoids two ways of doing the same thing.
///
/// Takes yt-dlp rather than an `AppHandle`: playback resolution runs on the
/// coordinator, which deliberately has none, and a test needs to be able to
/// point this at a real binary without a running app.
async fn run_at(yt_dlp: YtDlp, args: Vec<String>) -> Result<String, String> {
    run_within(yt_dlp, args, None).await
}

/// [`run_at`], giving up -- and killing yt-dlp -- once `limit` has passed.
///
/// `None` waits as long as it takes, exactly as `run_at` always has.
async fn run_within(
    yt_dlp: YtDlp,
    args: Vec<String>,
    limit: Option<std::time::Duration>,
) -> Result<String, String> {
    // yt-dlp takes seconds -- ~4 for a search, ~7 to resolve a stream -- and is
    // a blocking process spawn. Running it inline would park a runtime worker
    // for that whole time, stalling every other command including playback.
    let output = crate::runtime::spawn_blocking(move || {
        let mut command = yt_dlp.command();
        command.args(&args);
        match limit {
            None => command.output().map(Some),
            Some(limit) => output_within(command, limit),
        }
    })
    .await
    .map_err(|e| format!("yt-dlp task failed: {e}"))?
    .map_err(|e| format!("Could not start yt-dlp: {e}"))?
    .ok_or_else(|| "The provider took too long to answer.".to_string())?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);

        // An extraction that broke, rather than a track that is gone: worth
        // asking whether a newer yt-dlp knows what this one does not.
        if crate::updater::looks_stale(&stderr) {
            crate::updater::nudge(crate::updater::Trigger::Suspected);
        }

        return Err(explain(&stderr));
    }

    String::from_utf8(output.stdout).map_err(|_| "yt-dlp returned invalid UTF-8.".to_string())
}

/// `Command::output`, except that the process is killed once `limit` has
/// passed, which is answered with `None`.
fn output_within(
    mut command: std::process::Command,
    limit: std::time::Duration,
) -> std::io::Result<Option<std::process::Output>> {
    use std::io::Read;
    use std::process::Stdio;

    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    // Drained on their own threads: a child that fills a pipe nobody reads
    // blocks forever, which would look exactly like the hang this exists to
    // end.
    let drain = |mut pipe: Box<dyn Read + Send>| {
        std::thread::spawn(move || {
            let mut bytes = Vec::new();
            let _ = pipe.read_to_end(&mut bytes);
            bytes
        })
    };
    let stdout = drain(Box::new(child.stdout.take().expect("stdout is piped")));
    let stderr = drain(Box::new(child.stderr.take().expect("stderr is piped")));

    let deadline = std::time::Instant::now() + limit;
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(Some(std::process::Output {
                status,
                stdout: stdout.join().unwrap_or_default(),
                stderr: stderr.join().unwrap_or_default(),
            }));
        }
        if std::time::Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            // The readers are left to finish on their own rather than joined:
            // anything yt-dlp started can still hold the pipes open, and
            // waiting on that would bring the hang straight back.
            return Ok(None);
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

/// How long resolving a stream link may take before it counts as failed.
///
/// A resolve is ~7s, more on a cold start. Past this it is not going to
/// answer, and the player retries the track once rather than showing
/// "loading" for as long as the process cares to hang.
const RESOLVE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);

/// Turns yt-dlp's stderr into something worth showing a user.
///
/// Raw stderr is long, noisy, and mentions flags the user never typed, so the
/// common failures get a plain sentence and everything else falls back to the
/// last meaningful line.
pub(crate) fn explain(stderr: &str) -> String {
    let lowered = stderr.to_lowercase();

    if lowered.contains("sign in to confirm your age") || lowered.contains("age-restricted") {
        return "That track is age-restricted and needs a signed-in account.".to_string();
    }
    if lowered.contains("video unavailable") || lowered.contains("has been removed") {
        return "That track is no longer available.".to_string();
    }
    if lowered.contains("private video") || lowered.contains("this track is not available") {
        return "That track is private.".to_string();
    }
    // SoundCloud gates label uploads behind Go+ and serves a snippet instead.
    if lowered.contains("only available to go+ members") || lowered.contains("go+ subscription") {
        return "SoundCloud only offers a 30-second preview of that track. \
                Another upload of the same song may be full length."
            .to_string();
    }
    if lowered.contains("not available in your country") || lowered.contains("geo") {
        return "That track is blocked in your region.".to_string();
    }
    if lowered.contains("failed to resolve")
        || lowered.contains("temporary failure in name resolution")
        || lowered.contains("unable to download webpage")
    {
        // Deliberately not naming a service: this runs for every provider, and
        // the stderr does not reliably say which one was being reached.
        return "Could not reach the service. Check your internet connection.".to_string();
    }

    stderr
        .lines()
        .filter(|line| !line.trim().is_empty())
        .next_back()
        .unwrap_or("yt-dlp failed.")
        .trim()
        .to_string()
}

// --- raw search --------------------------------------------------------

/// Upper bound on results. yt-dlp fetches these serially, so a large number
/// mostly buys waiting.
const MAX_RESULTS: u32 = 25;

/// One of the people a track is credited to, and the way to their page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct Artist {
    pub name: String,
    /// Their own page, when the provider names one for *them*.
    ///
    /// YouTube Music carries a link per credited artist, so every one of them
    /// is reachable. yt-dlp does not: it reports all the credited names but
    /// only the owning channel's URL, so the rest arrive with `None` and the
    /// UI falls back to searching for the name.
    pub url: Option<String>,
}

/// One row in the results list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct SearchResult {
    /// Which service this came from. Carried through to `tracks.source`.
    pub provider: Provider,
    pub remote_id: String,
    /// The provider's page for this track.
    ///
    /// Kept rather than derived: SoundCloud URLs contain the uploader's handle
    /// and cannot be rebuilt from the numeric id.
    pub remote_url: String,
    /// The raw upload title, untouched. Picking a song out of a ten-hour loop
    /// or a full-album rip depends on seeing exactly what was uploaded.
    pub title: String,
    pub channel: Option<String>,
    pub duration_secs: Option<f64>,
    pub view_count: Option<u64>,
    pub thumbnail_url: Option<String>,
    /// The uploader's own page, when the provider gives one.
    ///
    /// This is what makes "go to the artist" work from any track, on both
    /// providers -- including SoundCloud, where artists cannot be *searched*
    /// for at all. Every search result already carries it, so the route that
    /// needs no search is the one that always works.
    pub channel_url: Option<String>,
    /// Live streams have no duration, so the UI shows this instead of a blank.
    pub is_live: bool,
    /// Everyone credited, when the provider says who they are.
    ///
    /// Empty on an ordinary result, where `channel` is the whole answer.
    /// Filled by YouTube Music, which lists the credited artists as separate
    /// linked runs. yt-dlp's flat listing does not carry them at all, and
    /// [`collaboration`](SearchResult::collaboration) is what marks the rows
    /// where they exist but have not been fetched.
    #[serde(default)]
    pub artists: Vec<Artist>,
    /// Whether `channel` is a byline covering several people.
    ///
    /// YouTube lets channels co-own an upload, and the flat listing then
    /// reports `channel` as the *byline* -- "benny blanco and 2 more",
    /// "Latto and Doja Cat" -- which is the name of no channel at all, and is
    /// what was being saved as the artist.
    ///
    /// Read structurally rather than off the string: a co-owned upload is the
    /// one case where yt-dlp reports a channel name and **no** `channel_url`.
    /// Measured over 40 live search results, 34 carried a URL and the 6 that
    /// did not were exactly the collaborations, while no ordinary channel was
    /// ever missing one. A string test would have to tell "Latto and Doja Cat"
    /// from "Simon and Garfunkel", which nothing in the text can do.
    #[serde(default)]
    pub collaboration: bool,
    /// Whether the provider serves only a 30-second snippet of it.
    ///
    /// True only when the provider says so: SoundCloud's `SNIP` policy, read
    /// from its API because yt-dlp's flat listing does not carry it. Never
    /// guessed from a 30-second length; every other provider says false.
    #[serde(default)]
    pub preview: bool,
    /// Publication time in unix seconds, or `None` when the provider does not
    /// say. Never guessed -- an unknown date sorts last rather than as 1970.
    pub uploaded_at: Option<i64>,
}

/// `--flat-playlist` returns a playlist envelope around the entries.
///
/// The envelope is ignored by a search -- where it only repeats the query --
/// and is the whole point when opening a collection, because it is the page
/// describing itself.
#[derive(Debug, Deserialize)]
pub(crate) struct SearchResponse {
    #[serde(default)]
    pub(crate) entries: Vec<Option<SearchEntry>>,
    /// The playlist's name, or a channel tab's ("Daft Punk - Videos").
    #[serde(default)]
    title: Option<String>,
    /// The channel's own name, without the tab suffix.
    #[serde(default)]
    channel: Option<String>,
    #[serde(default)]
    uploader: Option<String>,
    #[serde(default)]
    playlist_count: Option<u64>,
    #[serde(default)]
    channel_follower_count: Option<u64>,
    #[serde(default)]
    thumbnails: Vec<Thumbnail>,
}

impl SearchResponse {
    /// What the page says about itself.
    ///
    /// `url` is passed back rather than read from the envelope: it is the one
    /// already validated for this provider, and everything downstream --
    /// playing, importing, opening again -- goes through it.
    pub(crate) fn collection(
        &self,
        provider: Provider,
        kind: SearchKind,
        url: &str,
    ) -> crate::collections::Collection {
        // An artist is the channel, not the tab. Opening a channel lands on
        // its videos, and the envelope titles that "Daft Punk - Videos" --
        // which is the tab's name, not the artist's.
        let title = match kind {
            SearchKind::Artist => self.channel.clone().or_else(|| self.title.clone()),
            _ => self.title.clone(),
        }
        .unwrap_or_else(|| "(untitled)".to_string());

        crate::collections::Collection {
            provider,
            kind,
            url: url.to_string(),
            title,
            uploader: match kind {
                SearchKind::Artist => None,
                _ => self.channel.clone().or_else(|| self.uploader.clone()),
            },
            item_count: self.playlist_count,
            follower_count: self.channel_follower_count,
            // An artist is a face; a playlist is cover art.
            thumbnail_url: match kind {
                SearchKind::Artist => pick_avatar(&self.thumbnails),
                _ => pick_thumbnail(&self.thumbnails),
            },
        }
    }
}

/// Runs one `--flat-playlist` extraction and parses the envelope.
///
/// The single place that shape is produced, because four callers now want it:
/// a track search, a playlist search, an artist search, and expanding any of
/// the last two. They differ only in the argument yt-dlp is pointed at --
/// a search prefix, a results URL, a playlist URL, a channel URL -- which is
/// exactly the difference this takes as a parameter.
///
/// `limit` caps the entries. Left off, a channel with two thousand uploads is
/// two thousand entries of JSON before anything can be shown.
pub(crate) async fn flat_playlist(
    paths: &AppPaths,
    target: &str,
    limit: Option<u32>,
) -> Result<SearchResponse, String> {
    flat_playlist_at(YtDlp::resolve(paths)?, target, limit).await
}

/// Same, for callers that already know where yt-dlp lives.
///
/// Split for the same reason `run_at` is: it makes the extraction reachable
/// without an `AppHandle`, which is what lets a test point it at a real
/// service and check what actually comes back.
pub(crate) async fn flat_playlist_at(
    yt_dlp: YtDlp,
    target: &str,
    limit: Option<u32>,
) -> Result<SearchResponse, String> {
    flat_playlist_with(yt_dlp, target, limit, &[]).await
}

/// Same, with extra arguments for yt-dlp -- an `--extractor-args` switch, say.
/// `extra` is fixed by the caller, never user input.
async fn flat_playlist_with(
    yt_dlp: YtDlp,
    target: &str,
    limit: Option<u32>,
    extra: &[&str],
) -> Result<SearchResponse, String> {
    let mut args = vec![
        target.to_string(),
        "--flat-playlist".to_string(),
        "-J".to_string(),
        "--no-warnings".to_string(),
    ];

    if let Some(limit) = limit {
        args.push("--playlist-end".to_string());
        args.push(limit.to_string());
    }
    args.extend(extra.iter().map(|arg| arg.to_string()));

    let json = run_at(yt_dlp, args).await?;

    serde_json::from_str(&json).map_err(|e| format!("Could not read what came back: {e}"))
}

/// Only `id` is guaranteed. Entries can even be `null` when a video became
/// unavailable between indexing and the query, hence `Vec<Option<_>>` above.
#[derive(Debug, Deserialize)]
pub(crate) struct SearchEntry {
    id: String,
    /// The canonical page. yt-dlp also sends `url`, but for SoundCloud that is
    /// an `api.soundcloud.com` form with percent-encoded ids; `webpage_url` is
    /// the stable public one, and both providers always send it.
    #[serde(default)]
    webpage_url: Option<String>,
    /// The other URL yt-dlp sends, and the only one a *collection* entry has:
    /// a playlist or channel row carries `url` and no `webpage_url` at all.
    #[serde(default)]
    url: Option<String>,
    /// Which extractor would handle this entry.
    ///
    /// `YoutubeTab` for a playlist or a channel, `Youtube` for a video. This
    /// is what proves a filtered search really was filtered, rather than
    /// having quietly returned videos.
    #[serde(default)]
    ie_key: Option<String>,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    channel: Option<String>,
    #[serde(default)]
    uploader: Option<String>,
    /// The uploader's page. `channel_url` on YouTube, `uploader_url` on
    /// SoundCloud -- both providers send one, under their own name.
    #[serde(default)]
    channel_url: Option<String>,
    #[serde(default)]
    uploader_url: Option<String>,
    #[serde(default)]
    duration: Option<f64>,
    #[serde(default)]
    view_count: Option<u64>,
    #[serde(default)]
    live_status: Option<String>,
    #[serde(default)]
    thumbnails: Vec<Thumbnail>,
    /// When the upload was published, as unix seconds.
    ///
    /// SoundCloud sets this in search results. YouTube does not -- it reports
    /// null for `timestamp`, `upload_date` and `release_timestamp` alike in
    /// `--flat-playlist` mode, and the real date needs a per-video extraction.
    #[serde(default)]
    timestamp: Option<i64>,
    /// An official release date, where the provider distinguishes it from the
    /// upload. Only a fallback: the upload time is what "date uploaded" means.
    #[serde(default)]
    release_timestamp: Option<i64>,
}

#[derive(Debug, Deserialize)]
struct Thumbnail {
    url: String,
    #[serde(default)]
    width: Option<u32>,
    /// Read only to tell an avatar from a banner -- see `pick_avatar`.
    #[serde(default)]
    height: Option<u32>,
}

impl SearchEntry {
    /// Turns a raw entry into a result, or drops it.
    ///
    /// `None` when the entry cannot be played later: an id the provider would
    /// not recognise, or no usable page URL. Dropping one dead row is right --
    /// the alternative is a result that saves fine and then fails at play time
    /// with nothing to point at.
    /// Turns a raw entry into a playlist or artist row, or drops it.
    ///
    /// The `ie_key` check is the load-bearing part. YouTube's result filters
    /// are undocumented parameters it may stop honouring, and an unrecognised
    /// one is *ignored* rather than refused -- so the same request that used
    /// to return playlists starts returning videos, with no error anywhere.
    /// Only a `YoutubeTab` entry is a collection; a video says `Youtube` and
    /// is dropped here, which is what turns a silent wrong answer into a
    /// visibly empty one the caller can complain about.
    pub(crate) fn into_collection(
        self,
        provider: Provider,
        kind: SearchKind,
    ) -> Option<Collection> {
        if self.ie_key.as_deref() != Some("YoutubeTab") {
            return None;
        }

        // A collection entry carries `url`; only a video carries
        // `webpage_url`. Both are checked so neither shape can slip through
        // unvalidated into a subprocess argument.
        let url = self
            .url
            .or(self.webpage_url)
            .filter(|url| provider.accepts_url(url))?;

        Some(Collection {
            provider,
            kind,
            url,
            title: self.title.unwrap_or_else(|| "(untitled)".to_string()),
            // An artist row's uploader is its own name, which would read as
            // "Daft Punk, by Daft Punk".
            uploader: match kind {
                SearchKind::Artist => None,
                _ => self.channel.or(self.uploader),
            },
            // YouTube does not report a length on a search result. Left empty
            // rather than filled with a plausible-looking guess.
            item_count: None,
            follower_count: None,
            thumbnail_url: match kind {
                SearchKind::Artist => pick_avatar(&self.thumbnails),
                _ => pick_thumbnail(&self.thumbnails),
            },
        })
    }

    pub(crate) fn normalize(self, provider: Provider) -> Option<SearchResult> {
        if !provider.accepts_id(&self.id) {
            return None;
        }

        // Three candidates, first acceptable one wins -- and the order is the
        // whole point.
        //
        // `webpage_url` is the stable public page and is what a *search*
        // result carries. Expanding a collection does not: a SoundCloud set
        // lists entries with `url` alone, so preferring `webpage_url` and
        // stopping there dropped every track in every set.
        //
        // `url` cannot simply be trusted in its place, which is why this
        // filters rather than picks: on a SoundCloud search it is an
        // `api.soundcloud.com` form with percent-encoded ids, and that host is
        // not one this provider accepts -- so it is skipped there and used
        // here, without either case needing to know about the other.
        //
        // The derived page URL is last and exists only for YouTube; SoundCloud
        // URLs embed the uploader's handle and cannot be rebuilt from an id.
        let remote_url = [self.webpage_url, self.url]
            .into_iter()
            .flatten()
            .chain(provider.page_url(&self.id))
            .find(|url| provider.accepts_url(url))?;

        // `channel` is the canonical name; `uploader` is the older field, and
        // the only one SoundCloud sends.
        let channel = self.channel.or(self.uploader);
        let channel_url = self
            .channel_url
            .or(self.uploader_url)
            .filter(|url| provider.accepts_url(url));

        Some(SearchResult {
            provider,
            remote_id: self.id,
            remote_url,
            title: self.title.unwrap_or_else(|| "(untitled)".to_string()),
            duration_secs: self.duration,
            view_count: self.view_count,
            thumbnail_url: pick_thumbnail(&self.thumbnails),
            uploaded_at: self.timestamp.or(self.release_timestamp),
            is_live: self.live_status.as_deref() == Some("is_live"),
            // Nobody is listed here. The flat listing names one byline and
            // stops; who is behind it costs a full extraction, which
            // `credited` pays only when someone asks.
            artists: Vec::new(),
            collaboration: is_collaboration(provider, channel.as_deref(), channel_url.as_deref()),
            // The flat listing does not say; SoundCloud's are marked from its
            // API afterwards (`soundcloud::mark_previews`).
            preview: false,
            channel,
            channel_url,
        })
    }
}

/// Whether a flat listing's channel name is a byline rather than a channel.
///
/// See [`SearchResult::collaboration`] for the measurement behind this. Kept a
/// free function so the rule has one home and both the normaliser and its
/// tests reach the same one.
///
/// SoundCloud is excluded outright. Expanding one of its sets yields entries
/// with neither a name nor a URL until `hydrate` fills them, and a stub is not
/// a collaboration.
fn is_collaboration(provider: Provider, channel: Option<&str>, channel_url: Option<&str>) -> bool {
    provider == Provider::YouTube && channel.is_some() && channel_url.is_none()
}

/// Chooses a list-sized thumbnail.
///
/// yt-dlp returns them smallest-first, so the widest one under the cap keeps
/// the list crisp without pulling a full-resolution image per row.
///
/// Entries without a width are *skipped*, not kept. SoundCloud ends its list
/// with an `original` entry that has no width at all -- treating "no width" as
/// "within the cap" selected exactly that one, pulling the full-size artwork
/// for every row. YouTube never exposed this because all of its thumbnails
/// carry dimensions.
/// The squarest picture in the set, for a face rather than a banner.
///
/// A channel's `thumbnails` lead with six banner crops -- 1060x175 rising to
/// 2560x424 -- and put the avatar *last*, at 900x900. [`pick_thumbnail`] wants
/// the widest one under a cap, and against a banner-first list nothing meets
/// the cap at all, so it falls back to the first: a sliver of the channel
/// banner in a round frame, which on a dark or plain banner reads as empty.
///
/// Squareness is the signal rather than position or size. It is what actually
/// separates an avatar from a banner, and it keeps working if YouTube reorders
/// the list or changes the sizes it offers.
fn pick_avatar(thumbnails: &[Thumbnail]) -> Option<String> {
    /// How far from square a picture may be and still be a face. Avatars are
    /// exactly 1:1; the narrowest banner here is 6:1.
    const TOLERANCE: u32 = 5;
    /// Above this it is a source image, not something to draw at 144px.
    const MAX_WIDTH: u32 = 1200;

    let square = |t: &&Thumbnail| match (t.width, t.height) {
        (Some(width), Some(height)) if width > 0 && height > 0 => {
            let (long, short) = if width >= height {
                (width, height)
            } else {
                (height, width)
            };
            long * 4 <= short * TOLERANCE
        }
        // No dimensions to judge by. A track thumbnail carries them, and so
        // does every channel picture seen so far.
        _ => false,
    };

    thumbnails
        .iter()
        .filter(square)
        .filter(|t| t.width.is_some_and(|w| w <= MAX_WIDTH))
        .max_by_key(|t| t.width.unwrap_or(0))
        // Every square one is enormous: take the smallest of them rather than
        // no picture at all.
        .or_else(|| thumbnails.iter().filter(square).min_by_key(|t| t.width.unwrap_or(0)))
        .map(|t| t.url.clone())
        .or_else(|| pick_thumbnail(thumbnails))
}

fn pick_thumbnail(thumbnails: &[Thumbnail]) -> Option<String> {
    const MAX_WIDTH: u32 = 480;

    thumbnails
        .iter()
        .filter(|t| t.width.is_some_and(|w| w <= MAX_WIDTH))
        .next_back()
        // Nothing had a usable width: fall back to the first, which is the
        // smallest and so the cheapest wrong answer.
        .or_else(|| thumbnails.first())
        .map(|t| t.url.clone())
}

/// Raw search against one provider.
///
/// Deliberately `--flat-playlist`: it returns listing metadata only. Resolving
/// each track's formats during a search would multiply the runtime by the
/// result count for data nothing displays.
pub async fn search_provider(
    paths: &AppPaths,
    provider: Provider,
    query: String,
    limit: Option<u32>,
) -> Result<Vec<SearchResult>, String> {
    let query = query.trim().to_string();
    if query.is_empty() {
        return Ok(Vec::new());
    }

    let limit = limit.unwrap_or(10).clamp(1, MAX_RESULTS);
    let prefix = provider.search_prefix();

    // The query is one argv entry embedded after `<prefix>N:`, and no shell is
    // involved, so it cannot become a flag or a second argument.
    let response = flat_playlist(paths, &format!("{prefix}{limit}:{query}"), None).await?;

    let mut results: Vec<SearchResult> = response
        .entries
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.normalize(provider))
        .collect();

    // One API request for the whole page, and only on SoundCloud: the only
    // provider that serves snippets, and the only one whose listing hides it.
    if provider == Provider::SoundCloud {
        crate::soundcloud::mark_previews(&mut results).await;
    }

    Ok(results)
}

/// Resolves a directly playable audio stream URL for a provider page URL.
///
/// Takes the page URL rather than an id because that is the only thing that
/// generalises: a YouTube URL is `watch?v=` plus the id, but a SoundCloud one
/// is `soundcloud.com/<uploader>/<slug>` and cannot be rebuilt from its
/// numeric id at all. The caller has already checked the URL against its
/// provider.
///
/// Called on every play and never cached. The URLs providers hand back carry
/// an `expire` timestamp and are tied to the requesting IP, so storing one
/// would produce a track that plays today and fails tomorrow for no visible
/// reason.
///
/// Which encoding to ask for is the caller's decision -- see
/// [`crate::stream_urls::Encoding`]. It is not a fixed preference because a
/// stream that will not decode has to be retried as a different one.
pub async fn resolve_stream_url(
    yt_dlp: &YtDlp,
    page_url: &str,
    encoding: crate::stream_urls::Encoding,
) -> Result<ResolvedStream, String> {
    // Belt and braces: the caller validates against the provider, but this is
    // the function that actually hands a string to a subprocess.
    if !page_url.starts_with("https://") {
        return Err("That track has no usable source URL.".to_string());
    }

    let stdout = run_within(
        yt_dlp.clone(),
        vec![
            "-f".to_string(),
            encoding.selector().to_string(),
            // Print the URL instead of downloading.
            "-g".to_string(),
            // Free. yt-dlp has already done the full extraction to produce the
            // URL above, so the upload date is sitting in the same info dict --
            // measured at 3.9s with this flag against 4.0s without.
            //
            // This is the only place a YouTube upload date can be had cheaply:
            // `--flat-playlist` search, which is what populates the results
            // list, returns null for every date field. So a YouTube track
            // learns its date the first time it is played.
            "--print".to_string(),
            "timestamp".to_string(),
            // Free for the same reason the timestamp is: the extraction that
            // produced the URL already holds the credits. This is the only
            // moment a YouTube collaboration's real artists can be had without
            // spending a second process on it, so a track learns who is on it
            // the first time it is played.
            "--print".to_string(),
            CREDITS_TEMPLATE.to_string(),
            "--no-warnings".to_string(),
            "--no-playlist".to_string(),
            page_url.to_string(),
        ],
        Some(RESOLVE_TIMEOUT),
    )
    .await?;

    parse_resolved(&stdout)
}

/// What a resolve produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedStream {
    pub url: String,
    /// Publication time in unix seconds, when the provider reported one.
    pub uploaded_at: Option<i64>,
    /// Who the upload credits, as the same extraction happened to report it.
    pub credits: Credits,
}

/// What a full extraction says about who made a track.
///
/// The flat listing behind a search knows none of this. For a co-owned upload
/// it reports `channel` as the byline -- "benny blanco and 2 more" -- and no
/// `channel_url` at all, so the credited names are unknown and not one of the
/// artists is reachable. A full extraction has both: the owning channel under
/// its own name, and `creators`, the list YouTube shows under the video.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Credits {
    /// The channel that owns the upload, under its own name rather than the
    /// byline: "benny blanco", never "benny blanco and 2 more".
    pub channel: Option<String>,
    pub channel_url: Option<String>,
    /// Everyone credited, in the order YouTube lists them. Empty when the
    /// upload credits nobody beyond whoever posted it, which is most of them.
    pub creators: Vec<String>,
}

impl Credits {
    /// The credits as rows for a picker, each with a page where there is one.
    ///
    /// Only the owning channel has a URL, because only it has one to report --
    /// see [`Artist::url`]. Matching by name is what pairs them up, and it is
    /// case- and space-insensitive because the two fields are written by
    /// different parts of YouTube and need not agree on either.
    pub fn artists(&self) -> Vec<Artist> {
        let same = |name: &str| {
            self.channel
                .as_deref()
                .is_some_and(|channel| channel.trim().eq_ignore_ascii_case(name.trim()))
        };

        if self.creators.is_empty() {
            // Nothing was credited: the channel is the whole answer, which is
            // the ordinary case and needs no picker.
            return self
                .channel
                .clone()
                .map(|name| {
                    vec![Artist {
                        name,
                        url: self.channel_url.clone(),
                    }]
                })
                .unwrap_or_default();
        }

        self.creators
            .iter()
            .map(|name| Artist {
                name: name.clone(),
                url: if same(name) {
                    self.channel_url.clone()
                } else {
                    None
                },
            })
            .collect()
    }
}

/// Tells a full extraction to report the credits alongside everything else.
///
/// One `--print` template rather than three, so the fields arrive on a single
/// line in a known order and cannot be confused with the URL `-g` writes to
/// the same stream. The literal prefix is what identifies the line: a URL
/// starts with `http` and a timestamp parses as a number, and neither can
/// begin with this.
const CREDITS_TEMPLATE: &str = "credits\t%(channel_url)s\t%(channel)s\t%(creators)j";

/// The prefix [`CREDITS_TEMPLATE`] writes, and what [`parse_resolved`] looks
/// for.
const CREDITS_PREFIX: &str = "credits\t";

/// Reads the line [`CREDITS_TEMPLATE`] produces.
///
/// yt-dlp writes `NA` for a field it has no value for, and `null` for a JSON
/// one, so both are absences rather than names. Anything it cannot parse comes
/// back as empty credits: this is decoration on a resolve whose real job is to
/// return a stream URL, and it must never be the reason a track will not play.
fn parse_credits(line: &str) -> Credits {
    let rest = line.strip_prefix(CREDITS_PREFIX).unwrap_or_default();
    let mut fields = rest.splitn(3, '\t');

    let clean = |value: Option<&str>| {
        value
            .map(str::trim)
            .filter(|value| !value.is_empty() && *value != "NA")
            .map(str::to_string)
    };

    let channel_url = clean(fields.next()).filter(|url| Provider::YouTube.accepts_url(url));
    let channel = clean(fields.next());
    let creators = clean(fields.next())
        .and_then(|json| serde_json::from_str::<Vec<String>>(&json).ok())
        .unwrap_or_default()
        .into_iter()
        .map(|name| name.trim().to_string())
        .filter(|name| !name.is_empty())
        .collect();

    Credits {
        channel,
        channel_url,
        creators,
    }
}

/// Everyone credited on one track, for the picker behind a collaboration.
///
/// A command rather than something the search fills in per row: this is a full
/// extraction, measured at 4.2s for an ordinary video and 4.8s for a
/// collaboration, so twenty-five results would be two minutes of waiting for
/// something almost nobody clicks.
pub async fn track_artists(
    paths: &AppPaths,
    pool: &SqlitePool,
    url: String,
) -> Result<Vec<Artist>, String> {
    // The URL reaches a subprocess and arrives from the frontend.
    if !Provider::YouTube.accepts_url(&url) {
        return Err("That is not a YouTube link.".to_string());
    }

    let credits = credits_at(YtDlp::resolve(paths)?, &url).await?;

    let artists = credits.artists();

    // The expensive part is over and the answer is in hand, so the row keeps
    // it. That is what stops this being paid twice for the same track -- and
    // it is the only route by which a co-owned upload, which never had a
    // channel URL to save, ever gets one. Keeping the *list* is what stops the
    // next click going straight to whoever happens to be first.
    crate::tracks::name_remote_track(
        pool,
        &url,
        credits.channel.as_deref(),
        credits.channel_url.as_deref(),
        &artists,
    )
    .await;

    if artists.is_empty() {
        return Err("YouTube does not say who is on that track.".to_string());
    }
    Ok(artists)
}

/// Same, for callers that already know where yt-dlp lives.
///
/// Split for the same reason `flat_playlist_at` is: it makes the lookup
/// reachable without an `AppHandle`, which is what lets a test point it at the
/// real service and check what actually comes back.
pub(crate) async fn credits_at(
    yt_dlp: YtDlp,
    page_url: &str,
) -> Result<Credits, String> {
    let stdout = run_at(
        yt_dlp,
        vec![
            "--print".to_string(),
            CREDITS_TEMPLATE.to_string(),
            // No formats to select and nothing to fetch: this asks only what
            // the extraction already knows.
            "--skip-download".to_string(),
            "--no-warnings".to_string(),
            "--no-playlist".to_string(),
            page_url.to_string(),
        ],
    )
    .await?;

    Ok(stdout
        .lines()
        .map(str::trim)
        .find(|line| line.starts_with(CREDITS_PREFIX))
        .map(parse_credits)
        .unwrap_or_default())
}

/// Picks the URL and the timestamp out of yt-dlp's output.
///
/// Identified by shape rather than by line number: `--print` and `-g` write to
/// the same stream and nothing documents their relative order, so relying on
/// "the date is line one" would be relying on an implementation detail. A
/// missing field prints `NA`, which simply fails to parse as a number.
fn parse_resolved(stdout: &str) -> Result<ResolvedStream, String> {
    let mut url = None;
    let mut uploaded_at = None;
    let mut credits = Credits::default();

    for line in stdout.lines().map(str::trim) {
        if line.starts_with(CREDITS_PREFIX) {
            credits = parse_credits(line);
        } else if line.starts_with("http") {
            url.get_or_insert_with(|| line.to_string());
        } else if let Ok(seconds) = line.parse::<i64>() {
            // A zero or negative timestamp is a provider saying nothing
            // useful, not a track uploaded in 1970.
            if seconds > 0 {
                uploaded_at.get_or_insert(seconds);
            }
        }
    }

    Ok(ResolvedStream {
        url: url.ok_or("yt-dlp returned no playable stream for that track.")?,
        uploaded_at,
        credits,
    })
}

#[cfg(test)]
mod resolve_tests {
    use super::*;

    /// The real shape, measured: `--print` writes the timestamp, `-g` the URL.
    #[test]
    fn a_resolve_yields_both_the_url_and_the_upload_date() {
        let resolved = parse_resolved("1235444540\nhttps://rr4.googlevideo.com/x?a=b\n").unwrap();

        assert_eq!(resolved.url, "https://rr4.googlevideo.com/x?a=b");
        assert_eq!(resolved.uploaded_at, Some(1_235_444_540));
    }

    /// Nothing documents the order of `--print` against `-g`, so neither does
    /// this. If yt-dlp ever swaps them the parse must not care.
    #[test]
    fn the_order_of_the_two_lines_does_not_matter() {
        let forward = parse_resolved("1366236325\nhttps://cdn.example/a").unwrap();
        let reversed = parse_resolved("https://cdn.example/a\n1366236325").unwrap();

        assert_eq!(forward, reversed);
    }

    /// What yt-dlp prints when the field is not available.
    #[test]
    fn a_missing_date_is_absent_rather_than_an_error() {
        let resolved = parse_resolved("NA\nhttps://cdn.example/a").unwrap();

        assert_eq!(resolved.url, "https://cdn.example/a");
        assert_eq!(resolved.uploaded_at, None);
    }

    /// A live stream reports 0, which is not a track uploaded in 1970.
    #[test]
    fn a_zero_timestamp_is_treated_as_no_date() {
        assert_eq!(
            parse_resolved("0\nhttps://cdn.example/a").unwrap().uploaded_at,
            None
        );
    }

    /// The URL is the thing playback cannot do without; the date is a bonus.
    #[test]
    fn no_url_is_still_a_failure_even_with_a_date() {
        assert!(parse_resolved("1366236325\n").is_err());
        assert!(parse_resolved("").is_err());
    }

    /// The exact line a collaboration produces, copied from a live run
    /// against `youtube.com/watch?v=XGKJxb2b3ZI`.
    #[test]
    fn a_collaboration_yields_the_owning_channel_and_everyone_credited() {
        let resolved = parse_resolved(&[
            "1737504000",
            "credits\thttps://www.youtube.com/channel/UCjDsGV6fgTtXiNsKqwKIxJQ\tbenny blanco\t\
             [\"benny blanco\", \"Selena Gomez\", \"Becky G\"]",
            "https://rr4.googlevideo.com/x?a=b",
        ]
        .join("\n"))
        .unwrap();

        assert_eq!(resolved.url, "https://rr4.googlevideo.com/x?a=b");
        assert_eq!(resolved.uploaded_at, Some(1_737_504_000));
        // The *channel*, not the byline the search showed: "benny blanco",
        // never "benny blanco and 2 more".
        assert_eq!(resolved.credits.channel.as_deref(), Some("benny blanco"));
        assert_eq!(
            resolved.credits.creators,
            ["benny blanco", "Selena Gomez", "Becky G"]
        );
    }

    /// The ordinary case, also copied from a live run: a video credits nobody
    /// beyond the channel that posted it, and yt-dlp prints `NA`.
    #[test]
    fn an_ordinary_video_credits_only_its_channel() {
        let resolved = parse_resolved(&[
            "credits\thttps://www.youtube.com/channel/UC_kRDKYrUlrbtrSiyu5Tflg\tDaft Punk\tNA",
            "https://cdn.example/a",
        ]
        .join("\n"))
        .unwrap();

        assert_eq!(resolved.credits.channel.as_deref(), Some("Daft Punk"));
        assert!(resolved.credits.creators.is_empty());
        // One artist, so nothing to pick between.
        assert_eq!(
            resolved.credits.artists(),
            [Artist {
                name: "Daft Punk".to_string(),
                url: Some("https://www.youtube.com/channel/UC_kRDKYrUlrbtrSiyu5Tflg".to_string()),
            }]
        );
    }

    /// Only the owning channel has a page, because only it has one reported.
    /// The rest are names to search for, and saying so is the point -- a
    /// fabricated URL would open the wrong artist.
    #[test]
    fn only_the_owning_channel_carries_a_link() {
        let credits = Credits {
            channel: Some("Latto".to_string()),
            channel_url: Some("https://www.youtube.com/channel/UCGm22n-02oom5R_1lITZyAw".to_string()),
            creators: vec!["Latto".to_string(), "Doja Cat".to_string()],
        };

        let artists = credits.artists();
        assert_eq!(artists.len(), 2);
        assert!(artists[0].url.is_some(), "the owner should be reachable");
        assert_eq!(artists[1].name, "Doja Cat");
        assert_eq!(artists[1].url, None, "no URL was reported for a guest");
    }

    /// The two fields come from different parts of YouTube and need not agree
    /// on case or spacing, so pairing them up must not either.
    #[test]
    fn the_owner_is_matched_regardless_of_case_or_spacing() {
        let credits = Credits {
            channel: Some("benny blanco".to_string()),
            channel_url: Some("https://www.youtube.com/channel/UCjDsGV6fgTtXiNsKqwKIxJQ".to_string()),
            creators: vec![" Benny Blanco ".to_string(), "Becky G".to_string()],
        };

        assert!(credits.artists()[0].url.is_some());
    }

    /// A URL that is not YouTube's is refused rather than passed on. It would
    /// go straight back into a subprocess as a page to open.
    #[test]
    fn a_channel_url_from_somewhere_else_is_dropped() {
        let credits = parse_credits("credits\thttps://evil.example/x\tSomeone\tNA");

        assert_eq!(credits.channel_url, None);
        assert_eq!(credits.channel.as_deref(), Some("Someone"));
    }

    /// Credits are decoration on a resolve whose job is to return a stream
    /// URL. Nothing about them may stop a track playing.
    #[test]
    fn unreadable_credits_do_not_fail_the_resolve() {
        let resolved =
            parse_resolved("credits\tnot\twhat\twas expected\nhttps://cdn.example/a").unwrap();

        assert_eq!(resolved.url, "https://cdn.example/a");
        assert!(resolved.credits.creators.is_empty());
    }

    /// The whole feature, against the live service.
    ///
    /// The unit tests above parse a line that was copied from a real run, so
    /// they prove the reading and nothing about the asking. This proves yt-dlp
    /// still answers that question in that shape -- which is the part that can
    /// change without anybody here touching a file.
    ///
    /// Pinned to a video that is genuinely co-owned: three channels, a byline
    /// of "benny blanco and 2 more", and no channel URL in the flat listing
    /// that a search would have used.
    #[tokio::test]
    #[ignore = "hits the live YouTube service"]
    async fn a_real_collaboration_names_all_three_artists() {
        let yt_dlp = YtDlp::at(std::path::PathBuf::from(
            "binaries/yt-dlp-x86_64-pc-windows-msvc.exe",
        ));
        let started = std::time::Instant::now();

        let artists = credits_at(yt_dlp, "https://www.youtube.com/watch?v=XGKJxb2b3ZI")
            .await
            .expect("the lookup should answer")
            .artists();

        println!("{} artists in {:?}: {artists:#?}", artists.len(), started.elapsed());

        let names: Vec<&str> = artists.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(names, ["benny blanco", "Selena Gomez", "Becky G"]);
        // The owner is reachable directly; the guests are names to search for.
        assert!(artists[0].url.is_some(), "the owning channel has a page");
        assert!(artists[1].url.is_none());
    }

    /// Some extractors emit several formats. The first URL is the chosen one,
    /// and a later line must not replace it.
    #[test]
    fn the_first_url_wins() {
        let resolved = parse_resolved(
            "1366236325\nhttps://cdn.example/chosen\nhttps://cdn.example/other",
        )
        .unwrap();

        assert_eq!(resolved.url, "https://cdn.example/chosen");
    }
}

#[cfg(test)]
mod save_tests {
    use super::*;
    use sqlx::{Row, SqlitePool};

    async fn pool(name: &str) -> SqlitePool {
        let dir = std::env::temp_dir().join(format!("music-app-save-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        crate::db::init(&dir).await.unwrap().pool
    }

    /// Runs the real statement the command runs.
    async fn save(pool: &SqlitePool, remote_id: &str, uploaded_at: Option<i64>) -> i64 {
        sqlx::query_scalar(SAVE_REMOTE_TRACK)
            .bind("soundcloud")
            .bind("A Song")
            .bind(Some("An Uploader"))
            .bind(Some(180i64))
            .bind(remote_id)
            .bind(format!("https://soundcloud.com/u/{remote_id}"))
            .bind(Some("An Uploader"))
            .bind("A Song")
            .bind(Some("https://i1.sndcdn.com/t300.jpg"))
            .bind(uploaded_at)
            .bind(Some("https://soundcloud.com/u"))
            .fetch_one(pool)
            .await
            .unwrap()
    }

    async fn in_library(pool: &SqlitePool, id: i64) -> bool {
        sqlx::query_scalar::<_, i64>("SELECT in_library FROM tracks WHERE id = ?")
            .bind(id)
            .fetch_one(pool)
            .await
            .unwrap()
            != 0
    }

    /// A result as the frontend hands one back.
    fn result() -> SearchResult {
        SearchResult {
            provider: Provider::SoundCloud,
            remote_id: "199428706".to_string(),
            remote_url: "https://soundcloud.com/daftpunk/one-more-time".to_string(),
            title: "One More Time".to_string(),
            channel: Some("Daft Punk".to_string()),
            duration_secs: Some(322.606),
            view_count: Some(5),
            thumbnail_url: Some("https://i1.sndcdn.com/t300.jpg".to_string()),
            channel_url: Some("https://soundcloud.com/daftpunk".to_string()),
            uploaded_at: Some(1_366_236_325),
            is_live: false,
            artists: Vec::new(),
            collaboration: false,
            preview: false,
        }
    }

    /// Below two there is nothing to choose between, and the column stays
    /// NULL -- which is what tells the backfill a row is finished with.
    #[test]
    fn a_single_artist_is_not_stored_as_a_list() {
        let one = [Artist { name: "Daft Punk".to_string(), url: None }];

        assert_eq!(credited_json(&[]), None);
        assert_eq!(credited_json(&one), None);
        assert!(credited_json(&[
            one[0].clone(),
            Artist { name: "Pharrell".to_string(), url: None },
        ])
        .is_some());
    }

    /// The list a saved row keeps, read back as the UI will read it.
    #[tokio::test]
    async fn a_result_with_several_artists_keeps_all_of_them() {
        let pool = pool("artists").await;
        let mut result = result();
        result.artists = vec![
            Artist {
                name: "Daft Punk".to_string(),
                url: Some("https://soundcloud.com/daftpunk".to_string()),
            },
            Artist { name: "Pharrell Williams".to_string(), url: None },
        ];

        let id = save_one(&pool, &result).await.unwrap();

        let json: Option<String> =
            sqlx::query_scalar("SELECT remote_artists FROM tracks WHERE id = ?")
                .bind(id)
                .fetch_one(&pool)
                .await
                .unwrap();
        let back: Vec<Artist> = serde_json::from_str(&json.expect("a list should be stored"))
            .expect("it should read back");

        assert_eq!(back, result.artists);
    }

    /// Every value the save path binds, against the columns it should land in.
    ///
    /// Eleven binds, four of them the same two strings twice over. Nothing
    /// about a mismatch would fail -- the uploader would simply be filed as
    /// the title -- so the whole list is read back rather than sampled.
    #[tokio::test]
    async fn every_field_of_a_result_lands_in_its_own_column() {
        let pool = pool("bindings").await;
        let id = save_one(&pool, &result()).await.expect("the save should run");

        let row = sqlx::query(
            "SELECT source, title, artist, duration_secs, remote_id, remote_url,
                    remote_uploader, remote_title, remote_thumbnail_url, uploaded_at,
                    remote_channel_url, state, in_library
               FROM tracks WHERE id = ?",
        )
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();

        assert_eq!(row.get::<String, _>("source"), "soundcloud");
        assert_eq!(row.get::<String, _>("title"), "One More Time");
        assert_eq!(row.get::<Option<String>, _>("artist").as_deref(), Some("Daft Punk"));
        // Rounded, not truncated: 322.606 seconds is 323, not 322.
        assert_eq!(row.get::<Option<i64>, _>("duration_secs"), Some(323));
        assert_eq!(row.get::<String, _>("remote_id"), "199428706");
        assert_eq!(
            row.get::<String, _>("remote_url"),
            "https://soundcloud.com/daftpunk/one-more-time"
        );
        // The verbatim copies, which the metadata editor must not touch.
        assert_eq!(
            row.get::<Option<String>, _>("remote_uploader").as_deref(),
            Some("Daft Punk")
        );
        assert_eq!(
            row.get::<Option<String>, _>("remote_title").as_deref(),
            Some("One More Time")
        );
        assert_eq!(
            row.get::<Option<String>, _>("remote_thumbnail_url").as_deref(),
            Some("https://i1.sndcdn.com/t300.jpg")
        );
        assert_eq!(row.get::<Option<i64>, _>("uploaded_at"), Some(1_366_236_325));
        // The way back to the artist, which saving used to throw away.
        assert_eq!(
            row.get::<Option<String>, _>("remote_channel_url").as_deref(),
            Some("https://soundcloud.com/daftpunk")
        );
        assert_eq!(row.get::<String, _>("state"), "saved");
        assert_eq!(row.get::<i64, _>("in_library"), 0);
    }

    /// A page already known survives a result that carries none.
    ///
    /// The two routes to a row do not know the same things: a channel listing
    /// reports no uploader per entry at all, so re-saving the same track from
    /// one must not blank the page an earlier save recorded.
    #[tokio::test]
    async fn a_known_artist_page_is_not_blanked_by_a_result_without_one() {
        let pool = pool("channel-url-keep").await;
        let id = save(&pool, "199428706", None).await;

        // The same track again, this time from a listing that named nobody.
        sqlx::query(SAVE_REMOTE_TRACK)
            .bind("soundcloud")
            .bind("A Song")
            .bind(None::<String>)
            .bind(None::<i64>)
            .bind("199428706")
            .bind("https://soundcloud.com/u/199428706")
            .bind(None::<String>)
            .bind("A Song")
            .bind(None::<String>)
            .bind(None::<i64>)
            .bind(None::<String>)
            .execute(&pool)
            .await
            .unwrap();

        let url: Option<String> =
            sqlx::query_scalar("SELECT remote_channel_url FROM tracks WHERE id = ?")
                .bind(id)
                .fetch_one(&pool)
                .await
                .unwrap();

        assert_eq!(url.as_deref(), Some("https://soundcloud.com/u"));
    }

    /// The same rule as the channel page above, for the list of artists.
    ///
    /// A plain YouTube search names nobody individually, so re-saving a song
    /// found that way must not erase the three artists a YouTube Music result
    /// already recorded for it.
    #[tokio::test]
    async fn a_known_artist_list_is_not_blanked_by_a_result_without_one() {
        let pool = pool("artists-keep").await;
        let mut rich = result();
        rich.artists = vec![
            Artist { name: "Daft Punk".to_string(), url: None },
            Artist { name: "Pharrell Williams".to_string(), url: None },
        ];
        let id = save_one(&pool, &rich).await.unwrap();

        // The same track again, from a route that credits nobody.
        save_one(&pool, &result()).await.unwrap();

        let json: Option<String> =
            sqlx::query_scalar("SELECT remote_artists FROM tracks WHERE id = ?")
                .bind(id)
                .fetch_one(&pool)
                .await
                .unwrap();
        let back: Vec<Artist> =
            serde_json::from_str(&json.expect("the list should have survived")).unwrap();

        assert_eq!(back.len(), 2);
    }

    /// The whole point of the change: auditioning is not keeping.
    #[tokio::test]
    async fn a_saved_result_does_not_join_the_library() {
        let pool = pool("fresh").await;
        let id = save(&pool, "111", None).await;

        assert!(
            !in_library(&pool, id).await,
            "playing something to find out whether you like it must not file it"
        );
    }

    /// Play a track you already keep, and it must still be kept.
    #[tokio::test]
    async fn re_auditioning_does_not_unfile_a_track_the_user_kept() {
        let pool = pool("kept").await;
        let id = save(&pool, "222", None).await;

        sqlx::query("UPDATE tracks SET in_library = 1 WHERE id = ?")
            .bind(id)
            .execute(&pool)
            .await
            .unwrap();

        assert_eq!(save(&pool, "222", None).await, id, "must reuse the row");
        assert!(
            in_library(&pool, id).await,
            "the conflict branch must leave in_library alone"
        );
    }

    /// And the other direction: replaying something you rejected must not
    /// quietly file it.
    #[tokio::test]
    async fn re_auditioning_does_not_file_a_track_the_user_did_not_keep() {
        let pool = pool("rejected").await;
        let id = save(&pool, "333", None).await;
        save(&pool, "333", None).await;

        assert!(!in_library(&pool, id).await);
    }

    #[tokio::test]
    async fn an_upload_date_is_stored_and_never_overwritten_with_nothing() {
        let pool = pool("uploaded").await;
        let id = save(&pool, "444", Some(1_366_236_325)).await;

        // The same track seen again from a provider that did not report one.
        save(&pool, "444", None).await;

        let stored: Option<i64> = sqlx::query_scalar("SELECT uploaded_at FROM tracks WHERE id = ?")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();

        assert_eq!(
            stored,
            Some(1_366_236_325),
            "a known date must survive a later result that omits it"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// yt-dlp speaks snake_case, and `SearchEntry` matches it field for field.
    ///
    /// Worth pinning because the failure is silent: `#[serde(default)]` turns
    /// a name that does not match into `None` rather than an error, so a
    /// mismatch shows up only as every view count being mysteriously blank.
    #[test]
    fn real_yt_dlp_field_names_deserialize() {
        let json = r#"{
            "id": "dQw4w9WgXcQ",
            "webpage_url": "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
            "title": "Never Gonna Give You Up",
            "channel": "Rick Astley",
            "duration": 213.0,
            "view_count": 1803881842,
            "live_status": "not_live"
        }"#;

        let entry: SearchEntry = serde_json::from_str(json).expect("should parse");

        assert_eq!(entry.id, "dQw4w9WgXcQ");
        assert_eq!(entry.channel.as_deref(), Some("Rick Astley"));
        assert_eq!(entry.duration, Some(213.0));
        assert_eq!(
            entry.view_count,
            Some(1_803_881_842),
            "view_count is snake_case in yt-dlp output"
        );
        assert_eq!(
            entry.webpage_url.as_deref(),
            Some("https://www.youtube.com/watch?v=dQw4w9WgXcQ"),
            "webpage_url is snake_case too"
        );
    }

    /// Live streams have no duration, flat listings often have no view count.
    #[test]
    fn missing_optional_fields_do_not_fail_the_parse() {
        let json = r#"{ "id": "dQw4w9WgXcQ", "title": "Live" }"#;
        let entry: SearchEntry = serde_json::from_str(json).expect("should parse");

        assert_eq!(entry.duration, None);
        assert_eq!(entry.view_count, None);
        assert_eq!(entry.channel, None);
        assert_eq!(entry.webpage_url, None);
    }

    /// `SearchResult` makes a full round trip: the backend sends it to the UI,
    /// and the UI hands the same object back to `save_remote_track`.
    ///
    /// So serialize and deserialize have to agree. If they drifted apart,
    /// searching would look perfectly fine and *saving* would break.
    #[test]
    fn a_search_result_survives_the_round_trip_to_the_frontend() {
        let result = SearchResult {
            provider: Provider::SoundCloud,
            remote_id: "199428706".to_string(),
            remote_url: "https://soundcloud.com/a/b".to_string(),
            title: "One More Time".to_string(),
            channel: Some("Daft Punk".to_string()),
            duration_secs: Some(322.606),
            view_count: Some(5),
            thumbnail_url: None,
            channel_url: Some("https://soundcloud.com/daftpunk".to_string()),
            uploaded_at: None,
            is_live: false,
            artists: vec![Artist {
                name: "Daft Punk".to_string(),
                url: Some("https://soundcloud.com/daftpunk".to_string()),
            }],
            collaboration: false,
            preview: false,
        };

        let json = serde_json::to_string(&result).unwrap();
        assert!(json.contains("\"remoteId\""), "got {json}");
        assert!(json.contains("\"remoteUrl\""), "got {json}");
        assert!(json.contains("\"viewCount\""), "got {json}");
        assert!(json.contains("\"channelUrl\""), "got {json}");
        assert!(json.contains("\"artists\""), "got {json}");
        assert!(json.contains("\"collaboration\""), "got {json}");
        assert!(json.contains("\"soundcloud\""), "got {json}");

        let back: SearchResult = serde_json::from_str(&json).expect("should parse back");
        assert_eq!(back, result);
    }

    #[test]
    fn known_failures_get_a_plain_explanation() {
        assert!(explain("ERROR: Video unavailable").contains("no longer available"));
        assert!(explain("ERROR: Private video, sign in").contains("private"));
        assert!(explain("unable to download webpage: timed out").contains("internet connection"));
    }

    /// The wording is shared by every provider now, so it must not tell a
    /// SoundCloud user that YouTube is unreachable.
    #[test]
    fn a_connection_failure_does_not_blame_one_service() {
        let message = explain("unable to download webpage: timed out");
        assert!(!message.contains("YouTube"), "got: {message}");
    }

    #[test]
    fn a_go_plus_gated_track_is_explained_rather_than_dumped() {
        let message = explain("ERROR: This track is only available to Go+ members");
        assert!(message.contains("30-second preview"), "got: {message}");
    }

    #[test]
    fn an_unrecognised_failure_falls_back_to_the_last_line() {
        let stderr = "some noise\nERROR: something new broke\n\n";
        assert_eq!(explain(stderr), "ERROR: something new broke");
    }
}

#[cfg(test)]
mod search_tests {
    use super::*;

    /// Shaped from real `--flat-playlist` output, including the parts that
    /// differ from a single-video `-J` call: `thumbnails` is an array and there
    /// is no `thumbnail` field at all.
    const FLAT_SEARCH_JSON: &str = r#"{
        "_type": "playlist",
        "entries": [
            {
                "_type": "url",
                "id": "XFkzRNyygfk",
                "webpage_url": "https://www.youtube.com/watch?v=XFkzRNyygfk",
                "title": "Radiohead - Creep",
                "channel": "Radiohead",
                "duration": 237,
                "view_count": 1535000969,
                "live_status": null,
                "thumbnails": [
                    { "url": "https://i.ytimg.com/small.jpg", "height": 202, "width": 360 },
                    { "url": "https://i.ytimg.com/large.jpg", "height": 404, "width": 720 }
                ]
            }
        ]
    }"#;

    /// Shaped from a real `scsearch` response. The differences from YouTube are
    /// the whole point: a numeric id, `uploader` instead of `channel`, and a
    /// URL that embeds the uploader's handle so it cannot be derived.
    const SOUNDCLOUD_SEARCH_JSON: &str = r#"{
        "_type": "playlist",
        "entries": [
            {
                "_type": "url",
                "id": "199428706",
                "uploader": "Daft Punk",
                "title": "One More Time",
                "duration": 322.606,
                "view_count": 3944553,
                "webpage_url": "https://soundcloud.com/daft-punk-id/daft-punk-one-more-time",
                "url": "https://api.soundcloud.com/tracks/soundcloud%3Atracks%3A199428706",
                "thumbnails": [
                    { "id": "small", "url": "https://i1.sndcdn.com/small.jpg", "width": 32 },
                    { "id": "t300x300", "url": "https://i1.sndcdn.com/t300.jpg", "width": 300 }
                ]
            }
        ]
    }"#;

    fn parse_as(json: &str, provider: Provider) -> Vec<SearchResult> {
        let response: SearchResponse = serde_json::from_str(json).expect("should parse");
        response
            .entries
            .into_iter()
            .flatten()
            .filter_map(|entry| entry.normalize(provider))
            .collect()
    }

    fn parse(json: &str) -> Vec<SearchResult> {
        parse_as(json, Provider::YouTube)
    }

    #[test]
    fn a_flat_search_entry_normalizes() {
        let results = parse(FLAT_SEARCH_JSON);
        assert_eq!(results.len(), 1);

        let first = &results[0];
        assert_eq!(first.remote_id, "XFkzRNyygfk");
        assert_eq!(first.title, "Radiohead - Creep");
        assert_eq!(first.channel.as_deref(), Some("Radiohead"));
        assert_eq!(first.duration_secs, Some(237.0));
        assert_eq!(first.view_count, Some(1_535_000_969));
        assert!(!first.is_live);
    }

    /// The same parser, unchanged, has to handle SoundCloud -- that is what
    /// makes adding a provider cheap rather than a second code path.
    #[test]
    fn a_soundcloud_entry_normalizes_through_the_same_parser() {
        let results = parse_as(SOUNDCLOUD_SEARCH_JSON, Provider::SoundCloud);
        assert_eq!(results.len(), 1);

        let first = &results[0];
        assert_eq!(first.provider, Provider::SoundCloud);
        assert_eq!(first.remote_id, "199428706");
        assert_eq!(first.title, "One More Time");
        assert_eq!(
            first.channel.as_deref(),
            Some("Daft Punk"),
            "SoundCloud only sends `uploader`"
        );
        assert_eq!(first.duration_secs, Some(322.606));
    }

    /// The public page URL, not the `api.soundcloud.com` form yt-dlp also
    /// sends -- that one carries percent-encoded ids and would not survive the
    /// host check on the way back out.
    #[test]
    fn the_stored_url_is_the_public_page() {
        let results = parse_as(SOUNDCLOUD_SEARCH_JSON, Provider::SoundCloud);
        assert_eq!(
            results[0].remote_url,
            "https://soundcloud.com/daft-punk-id/daft-punk-one-more-time"
        );
    }

    /// A YouTube URL is derivable, so an entry missing `webpage_url` still
    /// works. This is exactly the assumption SoundCloud breaks.
    #[test]
    fn a_youtube_entry_without_a_url_falls_back_to_deriving_one() {
        let results = parse(r#"{ "entries": [ { "id": "XFkzRNyygfk" } ] }"#);
        assert_eq!(
            results[0].remote_url,
            "https://www.youtube.com/watch?v=XFkzRNyygfk"
        );
    }

    /// Nothing to derive from, so the row is dropped rather than saved as
    /// something that would fail only at play time.
    #[test]
    fn a_soundcloud_entry_without_a_url_is_dropped() {
        let results = parse_as(
            r#"{ "entries": [ { "id": "199428706" } ] }"#,
            Provider::SoundCloud,
        );
        assert!(results.is_empty());
    }

    /// An id of the wrong shape means the provider would reject it later, so
    /// it must not become a saveable row now.
    #[test]
    fn an_entry_whose_id_does_not_fit_the_provider_is_dropped() {
        let results = parse_as(FLAT_SEARCH_JSON, Provider::SoundCloud);
        assert!(results.is_empty(), "a YouTube id is not a SoundCloud id");
    }

    /// A 720px image per row is wasteful in a list; the smaller one is enough.
    #[test]
    fn the_thumbnail_is_sized_for_a_list_row() {
        let results = parse(FLAT_SEARCH_JSON);
        assert_eq!(
            results[0].thumbnail_url.as_deref(),
            Some("https://i.ytimg.com/small.jpg")
        );
    }

    /// SoundCloud terminates its thumbnail list with a width-less `original`
    /// entry. Treating "no width" as "within the cap" picked that one -- the
    /// full-resolution artwork -- for every row.
    #[test]
    fn a_thumbnail_without_a_width_is_not_mistaken_for_a_small_one() {
        let json = r#"{
            "entries": [
                {
                    "id": "199428706",
                    "webpage_url": "https://soundcloud.com/a/b",
                    "thumbnails": [
                        { "url": "https://i1.sndcdn.com/small.jpg", "width": 32 },
                        { "url": "https://i1.sndcdn.com/t300.jpg", "width": 300 },
                        { "url": "https://i1.sndcdn.com/original.jpg" }
                    ]
                }
            ]
        }"#;

        let results = parse_as(json, Provider::SoundCloud);
        assert_eq!(
            results[0].thumbnail_url.as_deref(),
            Some("https://i1.sndcdn.com/t300.jpg"),
            "the width-less `original` must not win"
        );
    }

    /// If nothing has a width there is no good answer, so take the smallest.
    #[test]
    fn thumbnails_without_any_widths_fall_back_to_the_first() {
        let json = r#"{
            "entries": [
                {
                    "id": "199428706",
                    "webpage_url": "https://soundcloud.com/a/b",
                    "thumbnails": [
                        { "url": "https://i1.sndcdn.com/a.jpg" },
                        { "url": "https://i1.sndcdn.com/b.jpg" }
                    ]
                }
            ]
        }"#;

        let results = parse_as(json, Provider::SoundCloud);
        assert_eq!(
            results[0].thumbnail_url.as_deref(),
            Some("https://i1.sndcdn.com/a.jpg")
        );
    }

    /// Nothing but `id` is guaranteed, so a bare entry must still come through.
    #[test]
    fn an_entry_with_almost_nothing_still_yields_a_result() {
        let results = parse(r#"{ "entries": [ { "id": "abcdefghijk" } ] }"#);

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].title, "(untitled)");
        assert_eq!(results[0].duration_secs, None);
        assert_eq!(results[0].thumbnail_url, None);
    }

    /// yt-dlp emits a null entry when a video vanished between indexing and the
    /// query. One dead result must not discard the whole page.
    #[test]
    fn a_null_entry_is_skipped_rather_than_failing_the_search() {
        let results = parse(r#"{ "entries": [ null, { "id": "abcdefghijk" }, null ] }"#);
        assert_eq!(results.len(), 1);
    }

    #[test]
    fn live_streams_are_flagged_since_they_have_no_duration() {
        let results = parse(
            r#"{ "entries": [ { "id": "abcdefghijk", "live_status": "is_live" } ] }"#,
        );

        assert!(results[0].is_live);
        assert_eq!(results[0].duration_secs, None);
    }

    /// Older listings carry `uploader` where newer ones carry `channel`.
    /// A co-owned upload, copied field for field from a live search for
    /// "benny blanco Selena Gomez Becky G Te Olvido".
    ///
    /// The byline is where "and 2 more" was coming from, and the missing
    /// `channel_url` is why the row could not open any artist at all.
    #[test]
    fn a_co_owned_upload_is_marked_as_a_collaboration() {
        let results = parse(
            r#"{ "entries": [ {
                "id": "XGKJxb2b3ZI",
                "webpage_url": "https://www.youtube.com/watch?v=XGKJxb2b3ZI",
                "title": "benny blanco, Selena Gomez, Becky G - Te Olvido (La La)",
                "channel": "benny blanco and 2 more",
                "uploader": "benny blanco and 2 more"
            } ] }"#,
        );

        assert!(results[0].collaboration);
        assert_eq!(results[0].channel_url, None);
        // Who they are is not known yet. It costs a full extraction, which
        // `track_artists` pays only when the user asks.
        assert!(results[0].artists.is_empty());
    }

    /// An ordinary row, from the same search. A name *and* a page is a
    /// channel, and the overwhelming majority of rows are this.
    #[test]
    fn an_ordinary_upload_is_not_a_collaboration() {
        let results = parse(
            r#"{ "entries": [ {
                "id": "JaQzshX4-WM",
                "webpage_url": "https://www.youtube.com/watch?v=JaQzshX4-WM",
                "title": "Te Olvido (La La)",
                "channel": "Creative Chaos",
                "channel_url": "https://www.youtube.com/channel/UCAKAf5d5-O5t58gEjXhF3mg"
            } ] }"#,
        );

        assert!(!results[0].collaboration);
    }

    /// SoundCloud has no co-owned uploads. Expanding one of its sets yields
    /// entries with neither a name nor a page until `hydrate` fills them in,
    /// and a stub is not a collaboration.
    #[test]
    fn a_soundcloud_stub_is_never_a_collaboration() {
        let entry: SearchEntry = serde_json::from_str(
            r#"{ "id": "199428706", "url": "https://soundcloud.com/a/b", "channel": "Someone" }"#,
        )
        .unwrap();

        let result = entry.normalize(Provider::SoundCloud).unwrap();
        assert!(!result.collaboration);
    }

    #[test]
    fn uploader_stands_in_when_channel_is_absent() {
        let results = parse(
            r#"{ "entries": [ { "id": "abcdefghijk", "uploader": "Some Uploader" } ] }"#,
        );

        assert_eq!(results[0].channel.as_deref(), Some("Some Uploader"));
    }
}

// --- saving a result as a track ----------------------------------------

/// The upsert behind [`save_remote_track`].
///
/// A named const so its tests exercise this exact statement. The two rules it
/// encodes are easy to break silently and impossible to notice by hand: the
/// conflict branch must leave `in_library` alone, and must not overwrite a
/// known upload date with a NULL from a provider that did not report one.
pub(crate) const SAVE_REMOTE_TRACK: &str = "INSERT INTO tracks (
         source, title, artist, duration_secs, state,
         remote_id, remote_url, remote_uploader, remote_title,
         remote_thumbnail_url, uploaded_at, remote_channel_url, remote_artists,
         in_library
     )
     VALUES (?, ?, ?, ?, 'saved', ?, ?, ?, ?, ?, ?, ?, ?, 0)
     ON CONFLICT(source, remote_id) DO UPDATE SET
         remote_thumbnail_url = excluded.remote_thumbnail_url,
         -- Filled in rather than replaced: a row saved before there was a
         -- column for this, or one whose byline hid the channel, learns the
         -- page the next time the same track is seen. A URL already known is
         -- not overwritten with a NULL from a result that carried none.
         remote_channel_url = COALESCE(excluded.remote_channel_url, tracks.remote_channel_url),
         -- Same rule, same reason: the two routes to a row do not know the
         -- same things. A plain YouTube search names nobody individually, so
         -- re-saving a song from one must not erase the three artists a
         -- YouTube Music result already recorded.
         remote_artists = COALESCE(excluded.remote_artists, tracks.remote_artists),
         -- Deliberately absent: in_library. Re-auditioning a track the user
         -- added must not silently remove it, and re-auditioning one they did
         -- not add must not silently add it.
         uploaded_at = COALESCE(excluded.uploaded_at, tracks.uploaded_at),
         -- A SoundCloud slug can change when an uploader renames a track,
         -- which would leave the stored link resolving to nothing.
         remote_url = excluded.remote_url
     RETURNING id";

/// The credited artists as `remote_artists` stores them.
///
/// `None` below two, which is the column's whole convention -- see `0026`. A
/// single artist is already fully described by `artist` and
/// `remote_channel_url`, and a one-element array would only make every
/// ordinary track look like it had something to decide.
pub(crate) fn credited_json(artists: &[Artist]) -> Option<String> {
    if artists.len() < 2 {
        return None;
    }
    // A serialisation failure here is not worth failing a save over: the
    // track still saves, and the artists are re-learnable from the provider.
    serde_json::to_string(artists).ok()
}

/// Runs [`SAVE_REMOTE_TRACK`] for one result.
///
/// One place rather than two. The statement takes eleven values, four of which
/// are the same two strings bound twice -- `title` and `channel` go to both
/// the editable columns and the verbatim `remote_` ones -- and the single and
/// bulk save paths each bound the whole list by hand. A disagreement between
/// them would not fail: it would quietly file the uploader as the title, or
/// drop a column off the end, on one path only.
///
/// Remote metadata is dirty -- a slowed+reverb upload has no clean artist tag
/// -- so the upload's own title and uploader are kept verbatim in their own
/// columns while `title`/`artist` become the editable display copy.
///
/// Generic over the executor so the bulk path can hand it a transaction and a
/// test can hand it a pool.
pub(crate) async fn save_one<'c, E>(executor: E, result: &SearchResult) -> Result<i64, String>
where
    E: sqlx::Executor<'c, Database = sqlx::Sqlite>,
{
    sqlx::query_scalar(SAVE_REMOTE_TRACK)
        .bind(result.provider.as_str())
        .bind(&result.title)
        .bind(&result.channel)
        .bind(result.duration_secs.map(|d| d.round() as i64))
        .bind(&result.remote_id)
        .bind(&result.remote_url)
        .bind(&result.channel)
        .bind(&result.title)
        .bind(&result.thumbnail_url)
        .bind(result.uploaded_at)
        // The way back to whoever made it. Every search result already carries
        // this; saving used to drop it, which left the library with a name and
        // no page to open.
        .bind(&result.channel_url)
        .bind(credited_json(&result.artists))
        .fetch_one(executor)
        .await
        .map_err(|e| e.to_string())
}

/// Turns a chosen search result into a `saved` track and returns its id.
///
/// Saving is not joining the library. A row has to exist before anything can
/// play, queue or remember it -- but `in_library` stays 0 until the user says
/// otherwise, so auditioning ten songs to find one does not leave nine behind.
/// Forgetting to add one is what history is for.
///
/// Idempotent per provider: choosing the same track twice returns the existing
/// row rather than creating a duplicate, and deliberately does **not**
/// overwrite `title` or `artist`, which the user may have edited.
pub async fn save_remote_track(
    pool: &SqlitePool,
    result: SearchResult,
) -> Result<i64, String> {
    // The result round-trips through the frontend, so neither field is trusted
    // on the way back in.
    if !result.provider.accepts_id(&result.remote_id) {
        return Err(format!(
            "That is not a valid {} track id.",
            result.provider.display_name()
        ));
    }
    if !result.provider.accepts_url(&result.remote_url) {
        return Err(format!(
            "That is not a valid {} link.",
            result.provider.display_name()
        ));
    }

    let id = save_one(pool, &result).await?;

    // No artwork is fetched here, deliberately.
    //
    // Saving is what auditioning does, and nine auditions out of ten are
    // rejected -- so fetching a cover at this point spends disk on a decision
    // the user has not made yet, and the row keeps referencing it forever.
    // `remote_thumbnail_url` is on the row, the webview may load it directly,
    // and the picture looks identical either way.
    //
    // The stored copy is bought where it is needed: `tracks::set_in_library`
    // and `download::download_track`, the two places that mean "keep this".
    Ok(id)
}

/// Saves many results at once, returning their ids in the order given.
///
/// Exists because a playlist is not fifty separate decisions. Calling the
/// single-track command fifty times would be fifty IPC round trips and fifty
/// transactions to record one gesture, and a failure halfway would leave the
/// playlist half saved with nothing to say which half.
///
/// One transaction, so the set either lands or does not. Order is preserved
/// because the caller is about to use it as a queue or a playlist, where the
/// order *is* the content.
pub async fn save_remote_tracks(
    pool: &SqlitePool,
    results: Vec<SearchResult>,
) -> Result<Vec<i64>, String> {
    let mut tx = pool.begin().await.map_err(|e| e.to_string())?;
    let mut ids = Vec::with_capacity(results.len());

    for result in results {
        // Same checks as the single-track path, for the same reason: these
        // round-trip through the frontend before coming back here.
        if !result.provider.accepts_id(&result.remote_id)
            || !result.provider.accepts_url(&result.remote_url)
        {
            return Err(format!(
                "One of those is not a valid {} track.",
                result.provider.display_name()
            ));
        }

        let id = save_one(&mut *tx, &result).await?;

        ids.push(id);
    }

    tx.commit().await.map_err(|e| e.to_string())?;

    Ok(ids)
}

#[cfg(test)]
mod thumbnail_tests {
    use super::*;
    /// The reported bug: a YouTube artist's picture was empty once the page
    /// finished loading.
    ///
    /// Shaped from a real channel envelope. The six banners come first and the
    /// avatar comes last, which is exactly what defeats "widest under a cap,
    /// else the first one".
    #[test]
    fn a_channel_avatar_is_preferred_over_its_banner() {
        let thumbnails: Vec<Thumbnail> = serde_json::from_str(
            r#"[
                {"url": "banner-1060", "width": 1060, "height": 175},
                {"url": "banner-1138", "width": 1138, "height": 188},
                {"url": "banner-1707", "width": 1707, "height": 283},
                {"url": "banner-2120", "width": 2120, "height": 351},
                {"url": "banner-2276", "width": 2276, "height": 377},
                {"url": "banner-2560", "width": 2560, "height": 424},
                {"url": "avatar-900", "width": 900, "height": 900}
            ]"#,
        )
        .unwrap();

        assert_eq!(
            pick_avatar(&thumbnails).as_deref(),
            Some("avatar-900"),
            "a round frame filled with a sliver of banner is the bug"
        );

        // The old rule, kept honest: it takes the first banner, which is how
        // this happened.
        assert_eq!(pick_thumbnail(&thumbnails).as_deref(), Some("banner-1060"));
    }

    #[test]
    fn a_search_rows_avatar_still_wins() {
        // Artist *search* results carry only square avatars, at two sizes.
        let thumbnails: Vec<Thumbnail> = serde_json::from_str(
            r#"[
                {"url": "s88", "width": 88, "height": 88},
                {"url": "s176", "width": 176, "height": 176}
            ]"#,
        )
        .unwrap();

        assert_eq!(pick_avatar(&thumbnails).as_deref(), Some("s176"));
    }

    #[test]
    fn a_channel_with_only_banners_still_shows_something() {
        let thumbnails: Vec<Thumbnail> = serde_json::from_str(
            r#"[{"url": "banner", "width": 1060, "height": 175}]"#,
        )
        .unwrap();

        assert_eq!(
            pick_avatar(&thumbnails).as_deref(),
            Some("banner"),
            "a wrong picture beats a blank circle"
        );
    }

    #[test]
    fn an_enormous_avatar_is_still_used_when_it_is_the_only_square_one() {
        let thumbnails: Vec<Thumbnail> = serde_json::from_str(
            r#"[{"url": "huge", "width": 4000, "height": 4000}]"#,
        )
        .unwrap();

        assert_eq!(pick_avatar(&thumbnails).as_deref(), Some("huge"));
    }

}

/// Searches YouTube Music's catalogue, falling back to yt-dlp.
///
/// The fallback is *technical*, not a preference. `youtubei` is a private API
/// whose client version and filter blob are constants somebody else derived;
/// when it stops answering, a search that returns nothing would look like the
/// app being broken rather than one route of two being unavailable.
///
/// It is deliberately not the other way round either. These two searches are
/// peers -- see the module docs on `crate::ytmusic` -- and picking between them
/// is the user's choice, made in the UI. This command is "the music catalogue,
/// or the best we can manage".
pub async fn search_yt_music(
    paths: &AppPaths,
    query: String,
    limit: Option<u32>,
) -> Result<Vec<SearchResult>, String> {
    let limit = limit.unwrap_or(10).clamp(1, MAX_RESULTS);

    match crate::ytmusic::search(&query, limit).await {
        Ok(results) => Ok(results),
        Err(_) => search_provider(paths, Provider::YouTube, query, Some(limit)).await,
    }
}

/// The same search, keeping the album each song is on.
///
/// What the app's own search command returns: the rows are `SearchResult`s
/// with one more key, so everything that reads them is unaffected. The
/// yt-dlp fallback knows no albums, and its rows say so with `None`.
pub async fn search_yt_music_catalog(
    paths: &AppPaths,
    query: String,
    limit: Option<u32>,
) -> Result<Vec<CatalogTrack>, String> {
    let limit = limit.unwrap_or(10).clamp(1, MAX_RESULTS);

    match crate::ytmusic::search_catalog(&query, limit).await {
        Ok(results) => Ok(results),
        Err(_) => Ok(search_provider(paths, Provider::YouTube, query, Some(limit))
            .await?
            .into_iter()
            .map(CatalogTrack::loose)
            .collect()),
    }
}

// --- a channel's tabs, for the artist page --------------------------------

/// Asks yt-dlp to date flat entries from YouTube's "3 weeks ago".
///
/// Without it `--flat-playlist` dates nothing on YouTube (see
/// `SearchEntry::timestamp`). Measured on `@bonobo/videos`: every entry came
/// back with a `timestamp`, at no extra cost (2.7 s with or without), exact
/// to the day for recent uploads and coarser for old ones -- "8 years ago" is
/// a year, not a date.
const APPROXIMATE_DATES: [&str; 2] = ["--extractor-args", "youtubetab:approximate_date"];

/// A channel's uploads, newest first, as its Uploads tab shows them.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ChannelUploads {
    /// The header: the channel's name, avatar and subscribers.
    pub(crate) collection: Collection,
    pub(crate) tracks: Vec<CatalogTrack>,
    /// Whether the cap was reached, so there are likely more upstream.
    pub(crate) capped: bool,
}

/// Lists `channel`'s uploads (one yt-dlp process, ~2.7 s, capped at
/// [`crate::collections::max_expanded_tracks`]).
///
/// `/videos` first, because it is the tab that always means uploads, newest
/// first; the bare channel second, for the auto-generated "- Topic" channels
/// that have no videos tab -- the reverse of `expand_collection`'s order, which
/// wants the owner's landing page when it holds songs.
pub(crate) async fn channel_uploads(paths: &AppPaths, channel: &str) -> Result<ChannelUploads, String> {
    let cap = crate::collections::max_expanded_tracks();
    let yt_dlp = YtDlp::resolve(paths)?;
    let videos = format!("{channel}/videos");

    let response = match flat_playlist_with(yt_dlp.clone(), &videos, Some(cap), &APPROXIMATE_DATES).await {
        Ok(response) => response,
        Err(_) => flat_playlist_with(yt_dlp, channel, Some(cap), &APPROXIMATE_DATES).await?,
    };
    Ok(read_channel_uploads(response, channel, cap))
}

fn read_channel_uploads(response: SearchResponse, channel: &str, cap: u32) -> ChannelUploads {
    let collection = response.collection(Provider::YouTube, SearchKind::Artist, channel);
    let listed = response.entries.len();
    let mut tracks: Vec<SearchResult> = response
        .entries
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.normalize(Provider::YouTube))
        .collect();
    crate::collections::credit_the_page(SearchKind::Artist, &collection, &mut tracks);

    ChannelUploads {
        collection,
        tracks: tracks.into_iter().map(CatalogTrack::loose).collect(),
        capped: listed >= cap as usize,
    }
}

/// A channel's Releases or Playlists tab, as cards.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ChannelListing {
    /// The header, from the tab's envelope; `None` when the channel has no
    /// such tab.
    pub(crate) collection: Option<Collection>,
    pub(crate) items: Vec<Release>,
}

/// Lists one of `channel`'s collection tabs (`releases` or `playlists`):
/// one yt-dlp process each, ~2.7 s, measured.
///
/// A channel without the tab is not an error: it is the ordinary case for
/// Releases, and it comes back empty so the page leaves the tab out.
pub(crate) async fn channel_listing(
    paths: &AppPaths,
    channel: &str,
    tab: &str,
    releases: bool,
) -> Result<ChannelListing, String> {
    let target = format!("{channel}/{tab}");
    let cap = crate::collections::max_expanded_tracks();

    match flat_playlist(paths, &target, Some(cap)).await {
        Ok(response) => Ok(read_channel_listing(response, channel, releases)),
        // yt-dlp's words for it: "This channel does not have a releases tab".
        // Assumed from its source rather than seen, since Bonobo has one.
        Err(message) if message.to_lowercase().contains("does not have a") => Ok(ChannelListing {
            collection: None,
            items: Vec::new(),
        }),
        Err(message) => Err(message),
    }
}

fn read_channel_listing(response: SearchResponse, channel: &str, releases: bool) -> ChannelListing {
    let collection = response.collection(Provider::YouTube, SearchKind::Artist, channel);
    let items = response
        .entries
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.into_collection(Provider::YouTube, SearchKind::Playlist))
        .map(|playlist| Release {
            source: crate::artist_page::ArtistSource::YouTube,
            id: playlist.url.clone(),
            url: Some(playlist.url),
            title: playlist.title,
            // A Releases tab lists albums and singles alike and says which
            // of them nothing: measured, its entries are an id, a title and
            // a URL, with no picture and no count.
            kind: if releases { ReleaseKind::Other } else { ReleaseKind::Playlist },
            year: None,
            released_at: None,
            thumbnail_url: playlist.thumbnail_url,
            track_count: playlist.item_count,
        })
        .collect();

    ChannelListing { collection: Some(collection), items }
}

#[cfg(test)]
mod channel_tests {
    use super::*;

    const CHANNEL: &str = "https://www.youtube.com/@bonobo";

    /// Cut down from a live `@bonobo/videos --flat-playlist -J` with
    /// `approximate_date` (yt-dlp 2026.11.24).
    const VIDEOS: &str = r#"{
        "title": "Bonobo - Videos", "channel": "Bonobo", "channel_follower_count": 348000,
        "thumbnails": [ { "url": "https://yt3.googleusercontent.com/avatar=s900", "width": 900, "height": 900 } ],
        "entries": [
            { "id": "efLx7KeGnWA", "ie_key": "Youtube", "_type": "url",
              "url": "https://www.youtube.com/watch?v=efLx7KeGnWA",
              "title": "Bonobo - Memory Signal (Official Video)", "duration": 287,
              "view_count": 103000, "timestamp": 1794528000, "channel_url": null },
            { "id": "WBDqBeNpboA", "ie_key": "Youtube", "_type": "url",
              "url": "https://www.youtube.com/watch?v=WBDqBeNpboA",
              "title": "Bonobo x Ichiko Aoba - Tokyo Studio Session", "duration": 110,
              "view_count": null, "timestamp": 1792972800 },
            null
        ]
    }"#;

    /// Cut down from a live `@bonobo/releases`: no pictures, no counts.
    const RELEASES: &str = r#"{
        "title": "Bonobo - Releases", "channel": "Bonobo",
        "entries": [
            { "id": "OLAK5uy_nESY_T-OJe6AeGeZXWSuNbN6ZhAwThHU8", "ie_key": "YoutubeTab", "_type": "url",
              "url": "https://www.youtube.com/playlist?list=OLAK5uy_nESY_T-OJe6AeGeZXWSuNbN6ZhAwThHU8",
              "title": "Distance in Static" },
            { "id": "efLx7KeGnWA", "ie_key": "Youtube", "url": "https://www.youtube.com/watch?v=efLx7KeGnWA" }
        ]
    }"#;

    fn uploads(cap: u32) -> ChannelUploads {
        read_channel_uploads(serde_json::from_str(VIDEOS).unwrap(), CHANNEL, cap)
    }

    #[test]
    fn uploads_carry_views_and_approximate_dates() {
        let uploads = uploads(200);
        let first = &uploads.tracks[0].track;
        assert_eq!(first.view_count, Some(103_000));
        assert_eq!(first.uploaded_at, Some(1_794_528_000));
    }

    #[test]
    fn uploads_are_credited_to_the_channel() {
        let uploads = uploads(200);
        assert_eq!(uploads.tracks[0].track.channel.as_deref(), Some("Bonobo"));
        assert_eq!(uploads.collection.title, "Bonobo");
        assert_eq!(uploads.collection.follower_count, Some(348_000));
    }

    #[test]
    fn a_vanished_entry_is_skipped_but_counted_toward_the_cap() {
        assert_eq!(uploads(200).tracks.len(), 2);
        assert!(uploads(3).capped);
        assert!(!uploads(200).capped);
    }

    #[test]
    fn uploads_are_on_no_release() {
        assert!(uploads(200).tracks.iter().all(|t| t.release.is_none()));
    }

    #[test]
    fn releases_are_cards_that_open_by_their_playlist() {
        let listing = read_channel_listing(serde_json::from_str(RELEASES).unwrap(), CHANNEL, true);

        assert_eq!(listing.items.len(), 1, "a video is not a release");
        let release = &listing.items[0];
        assert_eq!(release.title, "Distance in Static");
        assert_eq!(release.kind, ReleaseKind::Other);
        assert_eq!(
            release.id,
            "https://www.youtube.com/playlist?list=OLAK5uy_nESY_T-OJe6AeGeZXWSuNbN6ZhAwThHU8"
        );
    }

    #[test]
    fn a_playlists_tab_lists_playlists() {
        let listing = read_channel_listing(serde_json::from_str(RELEASES).unwrap(), CHANNEL, false);
        assert_eq!(listing.items[0].kind, ReleaseKind::Playlist);
    }

    #[test]
    fn an_empty_tab_is_an_empty_listing() {
        let listing = read_channel_listing(serde_json::from_str(r#"{ "entries": [] }"#).unwrap(), CHANNEL, true);
        assert!(listing.items.is_empty());
    }
}

#[cfg(test)]
mod timeout_tests {
    use super::*;

    /// A program that would sit there for half a minute, with the arguments
    /// that make it do so.
    fn hang() -> (std::path::PathBuf, Vec<String>) {
        if cfg!(windows) {
            (
                std::path::PathBuf::from(r"C:\Windows\System32\PING.EXE"),
                ["-n", "30", "127.0.0.1"].map(String::from).to_vec(),
            )
        } else {
            (std::path::PathBuf::from("sleep"), vec!["30".to_string()])
        }
    }

    /// A resolve that hangs fails, rather than leaving the track loading for
    /// as long as the process cares to hang.
    #[tokio::test]
    async fn a_run_that_outlives_its_limit_is_killed_and_fails() {
        let (program, args) = hang();
        let started = std::time::Instant::now();

        let result = run_within(
            YtDlp::at(program),
            args,
            Some(std::time::Duration::from_millis(500)),
        )
        .await;

        assert_eq!(result, Err("The provider took too long to answer.".to_string()));
        assert!(
            started.elapsed() < std::time::Duration::from_secs(5),
            "waited {:?} for a process that should have been killed",
            started.elapsed()
        );
    }

    /// No limit is the old behaviour: the run is waited for, however long.
    #[tokio::test]
    async fn a_run_within_its_limit_answers_as_before() {
        let (program, _) = hang();
        let args = if cfg!(windows) {
            ["-n", "1", "127.0.0.1"].map(String::from).to_vec()
        } else {
            vec!["0".to_string()]
        };

        let limited = run_within(
            YtDlp::at(program.clone()),
            args.clone(),
            Some(std::time::Duration::from_secs(20)),
        )
        .await;
        let unlimited = run_at(YtDlp::at(program), args).await;

        assert!(limited.is_ok(), "{limited:?}");
        assert_eq!(limited.is_ok(), unlimited.is_ok());
    }
}
