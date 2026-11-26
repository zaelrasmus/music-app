//! Searching YouTube Music's catalogue instead of YouTube's uploads.
//!
//! Not a provider. Everything found here is an ordinary YouTube video with an
//! ordinary video id, stored with `source = 'youtube'` and streamed down the
//! same path as anything else -- the schema's CHECK allows no third value, and
//! inventing one would be a lie about where the audio comes from. This is a
//! different way of *searching*, and nothing downstream can tell.
//!
//! # What this is actually for
//!
//! The obvious answer -- "cleaner results" -- is the weaker half, and measured
//! against a handful of real queries it does not always hold: a search for
//! "bohemian rhapsody queen" returns Live Aid, a Panic! At The Disco cover and
//! an upload misattributed to "Freddy Mercury", while plain `ytsearch` finds
//! the Queen original. Tidy metadata is not the same as correct metadata, and
//! this catalogue has its own junk -- junk that looks authoritative.
//!
//! The half that does hold is **structure**. A result here carries the title,
//! the artist and the duration as separate fields, because the catalogue knows
//! them:
//!
//! ```text
//! YouTube Music   title "Duality"                           artist "Set It Off"
//! ytsearch        title "Set It Off-Duality (Lyrics Video)"  uploader "Music Terminal"
//! ```
//!
//! `save_remote_track` writes both straight into the library, so the second
//! files that song under an artist called "Music Terminal". That is what this
//! fixes, and it is a fix no amount of ranking would give.
//!
//! So the two searches are peers rather than a preference and a fallback. This
//! one knows what a song is called; `ytsearch` reaches everything, including
//! the user upload of a version that was never released.
//!
//! # Standing on sand
//!
//! `youtubei` is a private API. The client version below is a string somebody
//! read off a web player, and `FILTER_SONGS` is an opaque protobuf blob. Both
//! can stop working without notice -- which is the entire reason yt-dlp
//! exists. Every caller therefore has a yt-dlp path to fall back to, and this
//! module returning an error is an ordinary event rather than a fault.

use serde_json::Value;

use crate::artist_page::{CatalogTrack, Release, ReleaseKind, TrackRelease};
use crate::collections::{Collection, Expansion};
use crate::providers::{Provider, SearchKind};
use crate::youtube::SearchResult;

/// Every call here is a POST to one of these, `search` or `browse`.
const API: &str = "https://music.youtube.com/youtubei/v1";

/// The YouTube Music web client.
///
/// Half of what separates this from a plain YouTube search: a different client
/// reaches a different catalogue, whatever filter is applied.
const CLIENT_NAME: &str = "WEB_REMIX";

/// Read off the web player, and the most likely thing here to go stale.
const CLIENT_VERSION: &str = "1.20240801.01.00";

/// The other half: a protobuf selecting the "songs" result type.
///
/// Decoded, it is `12 05 8a 01 02 08 01 ...` -- field 1 set to 1. Without it
/// the same endpoint returns albums, artists, playlists and music videos mixed
/// together, which is most of what makes a YouTube search hard to read.
///
/// Sent url-encoded because that is the form the endpoint is documented (by
/// observation) to accept.
const FILTER_SONGS: &str = "EgWKAQIIAWoQEAMQBBAJEAoQBRAREBAQFQ%3D%3D";

/// Long enough for a slow connection, short enough that the fallback still
/// feels like part of the same search rather than a second attempt.
const TIMEOUT: std::time::Duration = std::time::Duration::from_secs(8);

/// One call to the API: `request` plus the client context, as JSON.
///
/// The context is the whole of what makes this YouTube Music rather than
/// YouTube, and `hl` is pinned to English on purpose: the artist page is read
/// partly by its shelf titles ("Albums", "Singles & EPs"), which are
/// localised, so the language they arrive in is part of the contract.
async fn post(method: &str, mut request: Value) -> Result<Value, String> {
    if let Some(body) = request.as_object_mut() {
        body.insert(
            "context".to_string(),
            serde_json::json!({ "client": {
                "clientName": CLIENT_NAME,
                "clientVersion": CLIENT_VERSION,
                "hl": "en",
                "gl": "US",
            }}),
        );
    }

    let client = reqwest::Client::builder()
        .timeout(TIMEOUT)
        .build()
        .map_err(|e| format!("Could not start an HTTPS client: {e}"))?;

    let response = client
        .post(format!("{API}/{method}?prettyPrint=false"))
        .header("Content-Type", "application/json")
        .header("Origin", "https://music.youtube.com")
        // Without a browser-shaped agent the endpoint answers, but with a
        // different page layout that none of the paths below match.
        .header(
            "User-Agent",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 \
             (KHTML, like Gecko) Chrome/128.0.0.0 Safari/537.36",
        )
        .json(&request)
        .send()
        .await
        .map_err(|e| format!("YouTube Music did not answer: {e}"))?;

    if !response.status().is_success() {
        return Err(format!("YouTube Music answered {}", response.status()));
    }

    response
        .json()
        .await
        .map_err(|e| format!("YouTube Music sent something unreadable: {e}"))
}

/// Searches the music catalogue.
///
/// `Err` for anything at all -- the endpoint moving, the shape changing, the
/// network being down. The caller falls back to yt-dlp rather than surfacing
/// it, because a listener does not care which of two searches answered.
pub async fn search(query: &str, limit: u32) -> Result<Vec<SearchResult>, String> {
    let found = search_catalog(query, limit).await?;
    Ok(found.into_iter().map(|song| song.track).collect())
}

/// The same search, keeping the album each song is on.
///
/// A search row names it -- "Artist • Album • 3:31", the album a linked run
/// of its own -- and [`search`] drops it only because a `SearchResult` has no
/// field for it.
pub async fn search_catalog(query: &str, limit: u32) -> Result<Vec<CatalogTrack>, String> {
    let query = query.trim();
    if query.is_empty() {
        return Ok(Vec::new());
    }

    let json = post(
        "search",
        serde_json::json!({ "query": query, "params": FILTER_SONGS }),
    )
    .await?;

    let mut songs = Vec::new();
    collect(&json, &mut songs);

    if songs.is_empty() {
        // Either the query genuinely matched nothing or the response shape
        // moved. Indistinguishable from here, and both are better served by
        // letting yt-dlp try than by showing an empty list.
        return Err("YouTube Music returned nothing usable.".to_string());
    }

    // Only trimmed when the caller asked for fewer than arrived.
    //
    // One page is twenty rows whatever `limit` says -- the endpoint has no
    // page-size parameter, so a smaller number throws away results already
    // paid for. It was set to fifteen, which discarded five every search and
    // is a large part of why the list felt short next to a real music app.
    if (limit as usize) < songs.len() {
        songs.truncate(limit as usize);
    }
    Ok(songs)
}

/// Walks the response for song rows.
///
/// Recursive on the row type rather than following a fixed path. The tower of
/// renderer objects above a result changes with the page layout; the row's own
/// name is the most stable thing in the document.
fn collect(value: &Value, out: &mut Vec<CatalogTrack>) {
    match value {
        Value::Object(map) => {
            if let Some(item) = map.get("musicResponsiveListItemRenderer") {
                if let Some(song) = read_song(item) {
                    out.push(CatalogTrack {
                        release: album_of(item),
                        track: song,
                    });
                }
            }
            for nested in map.values() {
                collect(nested, out);
            }
        }
        Value::Array(items) => items.iter().for_each(|item| collect(item, out)),
        _ => {}
    }
}

/// The visible text of one flex column, with separators dropped.
fn runs(column: &Value) -> Vec<String> {
    column
        .pointer("/musicResponsiveListItemFlexColumnRenderer/text/runs")
        .and_then(Value::as_array)
        .map(|runs| {
            runs.iter()
                .filter_map(|run| run.get("text").and_then(Value::as_str))
                .map(str::trim)
                .filter(|text| !text.is_empty() && *text != "•" && *text != "·")
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

fn read_song(item: &Value) -> Option<SearchResult> {
    let columns = item.get("flexColumns")?.as_array()?;
    let first = columns.first()?;

    let title = runs(first).into_iter().next()?;

    // The id hangs off the title's navigation endpoint on most rows, and off
    // the thumbnail's play button on the rest.
    let video_id = first
        .pointer(
            "/musicResponsiveListItemFlexColumnRenderer/text/runs/0\
             /navigationEndpoint/watchEndpoint/videoId",
        )
        .or_else(|| {
            item.pointer(
                "/overlay/musicItemThumbnailOverlayRenderer/content\
                 /musicPlayButtonRenderer/playNavigationEndpoint/watchEndpoint/videoId",
            )
        })
        .and_then(Value::as_str)?
        .to_string();

    // Never trusted. This is network data on its way to a URL and a database
    // row, and the same check every other provider result goes through.
    if !Provider::YouTube.accepts_id(&video_id) {
        return None;
    }

    // Second column reads "Artist • Album • 3:31", with any part omitted.
    let rest = columns.get(1).map(runs).unwrap_or_default();
    let duration_secs = rest.iter().rev().find_map(|part| parse_duration(part));

    // Everyone credited, which on this endpoint is known for free -- see
    // `credited_artists`. The single name stays `channel` so every existing
    // reader is unaffected, and the list is what the picker uses.
    let artists = columns.get(1).map(credited_artists).unwrap_or_default();
    let artist = if artists.is_empty() {
        rest.first().cloned()
    } else {
        // Joined rather than truncated to the first. This string is what gets
        // saved as the track's artist, and "Metro Boomin" alone for a song by
        // three people is the same wrong answer YouTube's own byline gives.
        Some(
            artists
                .iter()
                .map(|artist| artist.name.as_str())
                .collect::<Vec<_>>()
                .join(", "),
        )
    };

    Some(SearchResult {
        provider: Provider::YouTube,
        remote_url: format!("https://www.youtube.com/watch?v={video_id}"),
        remote_id: video_id,
        title,
        channel: artist,
        duration_secs,
        // Never a byline here. This endpoint names the artists individually,
        // so there is nothing hidden behind an "and 2 more".
        collaboration: false,
        preview: false,
        artists,
        // The catalogue does not report play counts, and a zero here would be
        // shown as a real figure.
        view_count: None,
        thumbnail_url: best_thumbnail(item),
        channel_url: columns.get(1).and_then(artist_url),
        is_live: false,
        // Not reported either. Never guessed -- an unknown date sorts last
        // rather than as 1970.
        uploaded_at: None,
    })
}

/// Everyone credited in the second column, each with their own page.
///
/// The column reads "Artist • Album • 3:31", but structurally it is a row of
/// runs, and a song by several people spells them out one run each:
/// `["Metro Boomin", ", ", "The Weeknd", " & ", "21 Savage", " • ", ...]`.
/// Every name carries its own artist endpoint, so all three are reachable --
/// which is what makes this endpoint worth preferring over yt-dlp, whose flat
/// listing collapses the same song to the byline "Metro Boomin and 2 more"
/// with a link to nobody at all.
///
/// Reading stops at the first bullet, because everything past it is the album
/// and the duration. The joiners between names are matched as punctuation
/// rather than as words: "and" is part of a name in "Florence and the
/// Machine", where "," and "&" never are.
///
/// Empty for a single artist, which is the ordinary case and needs no picker
/// -- `channel` already says it.
fn credited_artists(column: &Value) -> Vec<crate::youtube::Artist> {
    /// Separates the artists from the album that follows them.
    const SECTION: [&str; 2] = ["•", "·"];
    /// Separates one artist from the next.
    const JOINERS: [&str; 3] = [",", "&", "/"];

    let Some(runs) = column
        .pointer("/musicResponsiveListItemFlexColumnRenderer/text/runs")
        .and_then(Value::as_array)
    else {
        return Vec::new();
    };

    let mut artists = Vec::new();
    for run in runs {
        let Some(text) = run.get("text").and_then(Value::as_str).map(str::trim) else {
            continue;
        };
        if SECTION.contains(&text) {
            break;
        }
        if text.is_empty() || JOINERS.contains(&text) {
            continue;
        }

        artists.push(crate::youtube::Artist {
            name: text.to_string(),
            url: run_artist_url(run),
        });
    }

    // One name is not a collaboration, and a list of one would put a picker in
    // front of the only thing it could pick.
    if artists.len() < 2 {
        return Vec::new();
    }
    artists
}

/// The artist's channel, from whichever run carries a link to one.
///
/// The second column is a row of links, not plain text: the artist, the album
/// and the credits each hang a `navigationEndpoint` off their own run. They
/// are told apart by `pageType` rather than by position, because a song with
/// no album has one fewer link and matching on order would then follow the
/// album's endpoint for the artist -- or the other way round.
///
/// This is what makes "go to the artist" work from a music result. An earlier
/// version of this file asserted in a comment that the response carried no
/// artist page at all, which was simply wrong: it carries one per song, and
/// the feature was missing because nobody looked.
fn artist_url(column: &Value) -> Option<String> {
    column
        .pointer("/musicResponsiveListItemFlexColumnRenderer/text/runs")?
        .as_array()?
        .iter()
        .find_map(run_artist_url)
}

/// One run's artist page, when that run links to one.
///
/// Split out of [`artist_url`] so a column naming several artists can ask the
/// question once per name rather than once for the row.
fn run_artist_url(run: &Value) -> Option<String> {
    let endpoint = run.pointer("/navigationEndpoint/browseEndpoint")?;

    let is_artist = endpoint
        .pointer(
            "/browseEndpointContextSupportedConfigs\
             /browseEndpointContextMusicConfig/pageType",
        )
        .and_then(Value::as_str)
        .is_some_and(|page| page == "MUSIC_PAGE_TYPE_ARTIST");

    if !is_artist {
        return None;
    }

    let browse_id = endpoint.get("browseId").and_then(Value::as_str)?;
    // Channel ids are `UC` plus 22 more characters. Checked because this
    // becomes a URL handed to yt-dlp.
    if !browse_id.starts_with("UC")
        || browse_id.len() != 24
        || !browse_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return None;
    }

    Some(format!("https://www.youtube.com/channel/{browse_id}"))
}

/// `"3:31"` or `"1:02:11"` to seconds.
fn parse_duration(text: &str) -> Option<f64> {
    let text = text.trim();
    if !text.contains(':') {
        return None;
    }

    let mut total = 0f64;
    for part in text.split(':') {
        let value: f64 = part.trim().parse().ok()?;
        total = total * 60.0 + value;
    }
    Some(total)
}

/// The largest artwork offered.
///
/// This is album art from the catalogue rather than a video thumbnail, which
/// is the better picture for a song -- and it is served from a host the app's
/// CSP already allows.
fn best_thumbnail(item: &Value) -> Option<String> {
    item.pointer("/thumbnail/musicThumbnailRenderer/thumbnail/thumbnails")
        .and_then(Value::as_array)
        .and_then(|thumbnails| {
            thumbnails
                .iter()
                .max_by_key(|t| t.get("width").and_then(Value::as_u64).unwrap_or(0))
                .and_then(|t| t.get("url").and_then(Value::as_str))
        })
        .map(upscale)
}

/// What the art is requested at, in pixels.
///
/// Comfortably above any size the app draws it, because this is one URL for
/// every use of that image -- a search row now, a player bar cover later.
const ARTWORK_SIZE: u32 = 544;

/// Asks Google's image host for a bigger copy.
///
/// The response only ever offers 60 and 120 pixels, which is a thumbnail for a
/// list on a phone and visibly soft anywhere else. The size lives in the URL
/// as `=w120-h120-l90-rj`, and the host will render whatever is asked for --
/// so the small sizes in the response are a default rather than a limit.
///
/// Left exactly as found if it does not have that shape. A URL from somewhere
/// else is better delivered untouched than mangled by an assumption.
fn upscale(url: &str) -> String {
    let Some((base, params)) = url.rsplit_once('=') else {
        return url.to_string();
    };

    // `w120-h120-l90-rj` -> the size fields replaced, everything else kept,
    // because the trailing flags control cropping and format.
    let rewritten: Vec<String> = params
        .split('-')
        .map(|part| match part.as_bytes().first() {
            Some(b'w') if part[1..].chars().all(|c| c.is_ascii_digit()) => {
                format!("w{ARTWORK_SIZE}")
            }
            Some(b'h') if part[1..].chars().all(|c| c.is_ascii_digit()) => {
                format!("h{ARTWORK_SIZE}")
            }
            _ => part.to_string(),
        })
        .collect();

    // Nothing looked like a size, so this was not the URL shape assumed.
    if rewritten == params.split('-').collect::<Vec<_>>() {
        return url.to_string();
    }

    format!("{base}={}", rewritten.join("-"))
}

// --- artist pages --------------------------------------------------------
//
// Everything below reads `browse` responses, whose shapes were taken from live
// answers for Bonobo (November 2026): the artist page, its "Top songs"
// playlist and that playlist's continuation, an album page and the Albums
// discography grid. Where a shape below was *not* seen live it says so.

/// A page to `browse` to: its id and, for some pages, an opaque `params` blob
/// that selects one view of it (the Albums grid rather than the Singles one).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Browse {
    pub(crate) id: String,
    pub(crate) params: Option<String>,
}

impl Browse {
    fn request(&self) -> Value {
        let mut request = serde_json::json!({ "browseId": self.id });
        if let Some(params) = &self.params {
            request["params"] = Value::String(params.clone());
        }
        request
    }
}

/// An artist's page, as the overview and every tab need it.
///
/// The shelves are the first handful of each kind; the `*_browse` targets are
/// their "see all" pages, `None` when the shelf already holds everything.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct ArtistPage {
    pub(crate) name: String,
    pub(crate) picture: Option<String>,
    pub(crate) subscribers: Option<u64>,
    pub(crate) monthly_audience: Option<u64>,
    pub(crate) top_songs: Vec<CatalogTrack>,
    pub(crate) songs_browse: Option<Browse>,
    pub(crate) albums: Vec<Release>,
    pub(crate) albums_browse: Option<Browse>,
    pub(crate) singles: Vec<Release>,
    pub(crate) singles_browse: Option<Browse>,
    pub(crate) videos: Vec<CatalogTrack>,
    pub(crate) videos_browse: Option<Browse>,
    pub(crate) related: Vec<Collection>,
}

impl ArtistPage {
    /// Whether this is a musician's page rather than a channel YouTube Music
    /// merely knows about. Browsing an ordinary channel's id answers too --
    /// with a header and shelves of videos and playlists -- and only a page
    /// with songs or releases on it is worth reading as an artist.
    pub(crate) fn is_artist(&self) -> bool {
        !self.top_songs.is_empty() || !self.albums.is_empty() || !self.singles.is_empty()
    }

    /// The header as a collection, addressed by the channel it was browsed
    /// as -- the URL every tab command is handed back.
    pub(crate) fn collection(&self, channel_id: &str) -> Collection {
        Collection {
            provider: Provider::YouTube,
            kind: SearchKind::Artist,
            url: format!("https://www.youtube.com/channel/{channel_id}"),
            title: self.name.clone(),
            uploader: None,
            item_count: None,
            follower_count: self.subscribers,
            thumbnail_url: self.picture.clone(),
        }
    }
}

/// Browses an artist's page. `channel_id` has been checked by the caller.
pub(crate) async fn artist(channel_id: &str) -> Result<ArtistPage, String> {
    let json = post("browse", serde_json::json!({ "browseId": channel_id })).await?;
    read_artist(&json).ok_or_else(|| "YouTube Music has no page for that channel.".to_string())
}

/// The artist page's parts, read by shelf.
///
/// Shelves are told apart by their titles, which is why [`post`] pins the
/// language: structurally an Albums shelf and a Singles shelf are identical,
/// down to the discography page they both link to. The song shelf is the one
/// exception, being the page's only list rather than a carousel.
fn read_artist(json: &Value) -> Option<ArtistPage> {
    let header = json.get("header")?;
    let header = header
        .get("musicImmersiveHeaderRenderer")
        .or_else(|| header.get("musicVisualHeaderRenderer"))?;

    let mut page = ArtistPage {
        name: text(header.get("title"))?,
        // The immersive header's picture is a wide banner (540x225 and up).
        // Its host crops to whatever is asked for, so asking for a square
        // gets the middle of it -- which is where the artist usually is.
        picture: largest(header.pointer("/thumbnail/musicThumbnailRenderer/thumbnail/thumbnails"))
            .or_else(|| {
                largest(header.pointer("/foregroundThumbnail/musicThumbnailRenderer/thumbnail/thumbnails"))
            })
            .map(|url| upscale(&url)),
        subscribers: text(header.pointer(
            "/subscriptionButton/subscribeButtonRenderer/subscriberCountText",
        ))
        .and_then(|count| crate::artist_page::parse_count(&count)),
        monthly_audience: text(header.get("monthlyListenerCount"))
            .and_then(|count| crate::artist_page::parse_count(&count)),
        ..ArtistPage::default()
    };

    let sections = json
        .pointer("/contents/singleColumnBrowseResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();

    for section in sections {
        if let Some(shelf) = section.get("musicShelfRenderer") {
            if page.top_songs.is_empty() {
                page.top_songs = items(shelf).filter_map(read_listing_row).collect();
                page.songs_browse = shelf
                    .pointer("/title/runs/0/navigationEndpoint")
                    .or_else(|| shelf.get("bottomEndpoint"))
                    .and_then(browse_of);
            }
            continue;
        }

        let Some(shelf) = section.get("musicCarouselShelfRenderer") else {
            continue;
        };
        let head = shelf.pointer("/header/musicCarouselShelfBasicHeaderRenderer");
        let title = text(head.and_then(|head| head.get("title"))).unwrap_or_default();
        let more = head.and_then(|head| {
            head.pointer("/title/runs/0/navigationEndpoint")
                .or_else(|| head.pointer("/moreContentButton/buttonRenderer/navigationEndpoint"))
                .and_then(browse_of)
        });
        let cards = || items(shelf).filter_map(|item| item.get("musicTwoRowItemRenderer"));

        match title.as_str() {
            "Albums" => {
                page.albums = cards().filter_map(|c| read_release_card(c, ReleaseKind::Album)).collect();
                page.albums_browse = more;
            }
            "Singles & EPs" | "Singles" | "EPs" => {
                page.singles = cards().filter_map(|c| read_release_card(c, ReleaseKind::Single)).collect();
                page.singles_browse = more;
            }
            "Videos" => {
                page.videos = cards().filter_map(read_video_card).collect();
                page.videos_browse = more;
            }
            "Fans might also like" | "Fans also like" => {
                page.related = cards().filter_map(read_artist_card).collect();
            }
            // "Live performances", "Featured on", "Playlists by …": other
            // people's playlists and duplicates of the videos, none of which
            // the tabs show.
            _ => {}
        }
    }

    Some(page)
}

/// A shelf's entries, whichever key this kind of shelf keeps them under.
fn items(shelf: &Value) -> impl Iterator<Item = &Value> {
    shelf
        .get("contents")
        .or_else(|| shelf.get("items"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
}

/// The page a navigation endpoint leads to, when it leads to one.
fn browse_of(endpoint: &Value) -> Option<Browse> {
    let browse = endpoint.get("browseEndpoint")?;
    Some(Browse {
        id: browse.get("browseId")?.as_str()?.to_string(),
        params: browse.get("params").and_then(Value::as_str).map(str::to_string),
    })
}

/// The visible text of a `{ runs: [...] }` (or `{ simpleText }`), joined.
fn text(value: Option<&Value>) -> Option<String> {
    let value = value?;
    let joined = match value.get("runs").and_then(Value::as_array) {
        Some(runs) => runs
            .iter()
            .filter_map(|run| run.get("text").and_then(Value::as_str))
            .collect::<String>(),
        None => value.get("simpleText")?.as_str()?.to_string(),
    };
    let joined = joined.trim();
    (!joined.is_empty()).then(|| joined.to_string())
}

/// A subtitle's parts, separators dropped: `["Single", "2026"]`.
fn parts(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(|value| value.get("runs"))
        .and_then(Value::as_array)
        .map(|runs| {
            runs.iter()
                .filter_map(|run| run.get("text").and_then(Value::as_str))
                .map(str::trim)
                .filter(|text| !text.is_empty() && *text != "•" && *text != "·")
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// The widest picture in a `thumbnails` list.
fn largest(thumbnails: Option<&Value>) -> Option<String> {
    thumbnails?
        .as_array()?
        .iter()
        .max_by_key(|t| t.get("width").and_then(Value::as_u64).unwrap_or(0))
        .and_then(|t| t.get("url").and_then(Value::as_str))
        .map(str::to_string)
}

fn kind_word(word: &str) -> Option<ReleaseKind> {
    match word {
        "Album" => Some(ReleaseKind::Album),
        "Single" => Some(ReleaseKind::Single),
        "EP" => Some(ReleaseKind::Ep),
        _ => None,
    }
}

/// An album or single card (`musicTwoRowItemRenderer`).
///
/// The subtitle says what it is and when -- `"Single • 2026"` -- except on
/// the artist page's Albums shelf, where it is the year alone and the shelf
/// says the rest; `default` is that.
fn read_release_card(card: &Value, default: ReleaseKind) -> Option<Release> {
    let title = text(card.get("title"))?;
    let id = card
        .get("navigationEndpoint")
        .and_then(browse_of)
        .or_else(|| card.pointer("/title/runs/0/navigationEndpoint").and_then(browse_of))?
        .id;
    if !crate::artist_page::is_album_id(&id) {
        return None;
    }

    let subtitle = parts(card.get("subtitle"));
    Some(Release {
        source: crate::artist_page::ArtistSource::YouTubeMusic,
        url: Some(format!("https://music.youtube.com/browse/{id}")),
        id,
        title,
        kind: subtitle.iter().find_map(|part| kind_word(part)).unwrap_or(default),
        year: subtitle.iter().find_map(|part| crate::artist_page::year_in(part)),
        released_at: None,
        thumbnail_url: largest(card.pointer("/thumbnailRenderer/musicThumbnailRenderer/thumbnail/thumbnails"))
            .map(|url| upscale(&url)),
        track_count: None,
    })
}

/// A video card from the Videos shelf: playable, with its view count.
///
/// The subtitle reads `"Bonobo • 103K views"`, the artist a linked run.
fn read_video_card(card: &Value) -> Option<CatalogTrack> {
    let video_id = card
        .pointer("/navigationEndpoint/watchEndpoint/videoId")
        .and_then(Value::as_str)?;
    if !Provider::YouTube.accepts_id(video_id) {
        return None;
    }

    let subtitle = card.pointer("/subtitle/runs").and_then(Value::as_array);
    let runs = subtitle.map(Vec::as_slice).unwrap_or_default();
    let artist_run = runs.iter().find(|run| run_artist_url(run).is_some());
    let view_count = parts(card.get("subtitle"))
        .iter()
        .filter(|part| is_count(part))
        .find_map(|part| crate::artist_page::parse_count(part));

    Some(CatalogTrack::loose(SearchResult {
        provider: Provider::YouTube,
        remote_id: video_id.to_string(),
        remote_url: format!("https://www.youtube.com/watch?v={video_id}"),
        title: text(card.get("title"))?,
        channel: artist_run
            .and_then(|run| run.get("text").and_then(Value::as_str))
            .map(str::to_string),
        duration_secs: None,
        view_count,
        thumbnail_url: largest(card.pointer("/thumbnailRenderer/musicThumbnailRenderer/thumbnail/thumbnails")),
        channel_url: artist_run.and_then(run_artist_url),
        is_live: false,
        artists: Vec::new(),
        collaboration: false,
        preview: false,
        uploaded_at: None,
    }))
}

/// A "Fans might also like" card: another artist, as a row to open.
fn read_artist_card(card: &Value) -> Option<Collection> {
    let endpoint = card.get("navigationEndpoint")?;
    let url = run_artist_url(&serde_json::json!({ "navigationEndpoint": endpoint }))?;

    Some(Collection {
        provider: Provider::YouTube,
        kind: SearchKind::Artist,
        url,
        title: text(card.get("title"))?,
        uploader: None,
        item_count: None,
        // The subtitle is their monthly audience, which is not a follower
        // count, and a wrong number is worse than none.
        follower_count: None,
        thumbnail_url: largest(card.pointer("/thumbnailRenderer/musicThumbnailRenderer/thumbnail/thumbnails"))
            .map(|url| upscale(&url)),
    })
}

/// Whether a column's text is a play or view count: `"136K plays"`.
fn is_count(text: &str) -> bool {
    let last = text.rsplit(' ').next().unwrap_or_default();
    matches!(last, "plays" | "play" | "views" | "view")
}

/// One row of an artist's song list, a playlist or an album.
///
/// The layout differs from a search row's. Measured on the artist page, its
/// Top songs playlist and an album page, the flex columns are the title, the
/// artists (empty on an album page, where the album names them once), the
/// play count, and the album; the length sits apart in `fixedColumns`. The
/// search row's reader still does the common part -- the id, the title, the
/// credited artists -- and this adds what only these rows carry.
fn read_listing_row(item: &Value) -> Option<CatalogTrack> {
    let item = item.get("musicResponsiveListItemRenderer").unwrap_or(item);
    let mut track = read_song(item)?;

    let columns = item.get("flexColumns").and_then(Value::as_array);
    track.view_count = columns
        .into_iter()
        .flatten()
        .map(runs)
        .filter_map(|parts| parts.into_iter().next())
        .filter(|text| is_count(text))
        .find_map(|text| crate::artist_page::parse_count(&text));
    if track.duration_secs.is_none() {
        track.duration_secs = item
            .pointer("/fixedColumns/0/musicResponsiveListItemFixedColumnRenderer/text/runs/0/text")
            .and_then(Value::as_str)
            .and_then(parse_duration);
    }

    Some(CatalogTrack {
        release: album_of(item),
        track,
    })
}

/// The album a row links to, from whichever run carries the link.
///
/// Told apart from the artist's link by `pageType`, the same way
/// [`artist_url`] tells the artist apart from it. The year is not on the row
/// at all; the artist page fills it in from its release list.
fn album_of(item: &Value) -> Option<TrackRelease> {
    item.get("flexColumns")?
        .as_array()?
        .iter()
        .filter_map(|column| {
            column
                .pointer("/musicResponsiveListItemFlexColumnRenderer/text/runs")
                .and_then(Value::as_array)
        })
        .flatten()
        .find_map(|run| {
            let endpoint = run.pointer("/navigationEndpoint/browseEndpoint")?;
            let page = endpoint
                .pointer("/browseEndpointContextSupportedConfigs/browseEndpointContextMusicConfig/pageType")
                .and_then(Value::as_str)?;
            if page != "MUSIC_PAGE_TYPE_ALBUM" {
                return None;
            }
            let id = endpoint.get("browseId").and_then(Value::as_str)?;
            crate::artist_page::is_album_id(id).then(|| TrackRelease {
                id: id.to_string(),
                title: run.get("text").and_then(Value::as_str).unwrap_or_default().trim().to_string(),
                year: None,
            })
        })
}

/// The token for the next page, wherever in the response it is.
///
/// Two shapes. `continuationItemRenderer` closes a page's list -- measured,
/// on the Top songs playlist and on its own continuation. The older
/// `nextContinuationData` is assumed from other clients and kept as a
/// fallback, because it costs nothing to look for.
fn continuation_token(value: &Value) -> Option<String> {
    match value {
        Value::Object(map) => {
            if let Some(token) = map
                .get("continuationItemRenderer")
                .and_then(|item| item.pointer("/continuationEndpoint/continuationCommand/token"))
                .or_else(|| map.get("nextContinuationData").and_then(|data| data.get("continuation")))
                .and_then(Value::as_str)
            {
                return Some(token.to_string());
            }
            map.values().find_map(continuation_token)
        }
        Value::Array(items) => items.iter().find_map(continuation_token),
        _ => None,
    }
}

/// Every row of a list page and the token for the page after it.
fn read_listing(json: &Value) -> (Vec<CatalogTrack>, Option<String>) {
    let mut rows = Vec::new();
    each(json, "musicResponsiveListItemRenderer", &mut |item| {
        if let Some(row) = read_listing_row(item) {
            rows.push(row);
        }
    });
    (rows, continuation_token(json))
}

/// Calls `visit` on every value stored under `key`, at any depth.
fn each<'a>(value: &'a Value, key: &str, visit: &mut dyn FnMut(&'a Value)) {
    match value {
        Value::Object(map) => {
            if let Some(found) = map.get(key) {
                visit(found);
            }
            for nested in map.values() {
                each(nested, key, visit);
            }
        }
        Value::Array(items) => items.iter().for_each(|item| each(item, key, visit)),
        _ => {}
    }
}

/// A song list ("see all" songs or videos): its first page.
pub(crate) async fn listing(browse: &Browse) -> Result<(Vec<CatalogTrack>, Option<String>), String> {
    let json = post("browse", browse.request()).await?;
    Ok(read_listing(&json))
}

/// The page after `token`.
///
/// The token is opaque and arrives back from the webview, so it is held to
/// the alphabet real ones use -- base64url and its percent-escapes -- and a
/// sane length. It only ever travels inside a JSON body, never a URL or an
/// argument, so this is hygiene rather than a defence.
pub(crate) async fn continue_listing(token: &str) -> Result<(Vec<CatalogTrack>, Option<String>), String> {
    if !is_token(token) {
        return Err("That is not a YouTube Music page token.".to_string());
    }
    let json = post("browse", serde_json::json!({ "continuation": token })).await?;
    Ok(read_listing(&json))
}

fn is_token(token: &str) -> bool {
    !token.is_empty()
        && token.len() <= 4096
        && token
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '%' | '='))
}

/// Every release of one kind, from its discography page when there is one.
///
/// Falls back to the shelf the artist page already had: when there is no
/// "see all" the shelf is the whole list, and when the discography page
/// parses to nothing that is a shape change rather than an artist with no
/// albums. Only the first page of the grid is read -- 11 albums arrived in one
/// for Bonobo with no continuation, and how a larger grid pages was not seen.
pub(crate) async fn releases_or_shelf(
    browse: Option<&Browse>,
    shelf: &[Release],
    default: ReleaseKind,
) -> Result<Vec<Release>, String> {
    let Some(browse) = browse else {
        return Ok(shelf.to_vec());
    };
    let json = post("browse", browse.request()).await?;
    let found = read_release_grid(&json, default);
    if found.is_empty() {
        return Ok(shelf.to_vec());
    }
    Ok(found)
}

fn read_release_grid(json: &Value, default: ReleaseKind) -> Vec<Release> {
    let mut releases = Vec::new();
    each(json, "musicTwoRowItemRenderer", &mut |card| {
        if let Some(release) = read_release_card(card, default) {
            releases.push(release);
        }
    });
    releases
}

/// An album page: the release and its songs.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Album {
    pub(crate) id: String,
    pub(crate) title: String,
    pub(crate) artist: Option<String>,
    pub(crate) kind: ReleaseKind,
    pub(crate) year: Option<i32>,
    pub(crate) thumbnail_url: Option<String>,
    pub(crate) track_count: Option<u64>,
    /// The album as a YouTube playlist (`OLAK5uy_…`), which is what
    /// expanding, importing and saving it all go through afterwards.
    pub(crate) playlist_url: Option<String>,
    pub(crate) tracks: Vec<SearchResult>,
}

impl Album {
    /// The album as the existing playlist view shows one.
    pub(crate) fn into_expansion(self) -> Expansion {
        let item_count = self.track_count.or(Some(self.tracks.len() as u64));
        Expansion {
            collection: Collection {
                provider: Provider::YouTube,
                kind: SearchKind::Playlist,
                url: self
                    .playlist_url
                    .unwrap_or_else(|| format!("https://music.youtube.com/browse/{}", self.id)),
                title: self.title,
                uploader: self.artist,
                item_count,
                follower_count: None,
                thumbnail_url: self.thumbnail_url,
            },
            tracks: self.tracks,
        }
    }
}

/// Browses an album. `id` has been checked by the caller.
pub(crate) async fn album(id: &str) -> Result<Album, String> {
    let json = post("browse", serde_json::json!({ "browseId": id })).await?;
    read_album(&json, id).ok_or_else(|| "YouTube Music has no such album.".to_string())
}

fn read_album(json: &Value, id: &str) -> Option<Album> {
    let mut header = None;
    each(json, "musicResponsiveHeaderRenderer", &mut |found| {
        header.get_or_insert(found);
    });
    // The older layout, kept as a fallback; not seen live.
    let header = header.or_else(|| json.pointer("/header/musicDetailHeaderRenderer"))?;

    let subtitle = parts(header.get("subtitle"));
    // `"13 songs • 58 minutes"`.
    let track_count = parts(header.get("secondSubtitle"))
        .first()
        .filter(|part| part.ends_with("songs") || part.ends_with("song"))
        .and_then(|part| crate::artist_page::parse_count(part));
    // The album's artist, named once above the tracks. Assumed from other
    // clients: the live album page sent it, but it was not inspected.
    let strapline = header.pointer("/straplineTextOne/runs").and_then(Value::as_array);
    let artist = text(header.get("straplineTextOne"));
    let artist_url = strapline.into_iter().flatten().find_map(run_artist_url);
    let thumbnail_url = largest(header.pointer("/thumbnail/musicThumbnailRenderer/thumbnail/thumbnails"))
        .map(|url| upscale(&url));

    let (rows, _) = read_listing(json.pointer("/contents/twoColumnBrowseResultsRenderer/secondaryContents").unwrap_or(json));
    let tracks: Vec<SearchResult> = rows
        .into_iter()
        .map(|row| {
            let mut track = row.track;
            // An album row leaves its artists blank and has no picture: the
            // page says both once, for every song on it.
            if track.channel.is_none() {
                track.channel = artist.clone();
            }
            if track.channel_url.is_none() {
                track.channel_url = artist_url.clone();
            }
            if track.thumbnail_url.is_none() {
                track.thumbnail_url = thumbnail_url.clone();
            }
            track
        })
        .collect();

    Some(Album {
        id: id.to_string(),
        title: text(header.get("title"))?,
        kind: subtitle.iter().find_map(|part| kind_word(part)).unwrap_or(ReleaseKind::Album),
        year: subtitle.iter().find_map(|part| crate::artist_page::year_in(part)),
        artist,
        thumbnail_url,
        track_count,
        playlist_url: album_playlist(json),
        tracks,
    })
}

/// The album's playlist id, as a `youtube.com/playlist` URL.
///
/// From the page's canonical URL (`music.youtube.com/playlist?list=OLAK5uy_…`)
/// or, failing that, from any song's own `watchEndpoint`, which names the same
/// playlist.
fn album_playlist(json: &Value) -> Option<String> {
    let canonical = json
        .pointer("/microformat/microformatDataRenderer/urlCanonical")
        .and_then(Value::as_str)
        .and_then(|url| url.split_once("list="))
        .map(|(_, list)| list.split('&').next().unwrap_or(list).to_string());

    let mut from_rows = None;
    if canonical.is_none() {
        each(json, "watchEndpoint", &mut |endpoint| {
            if from_rows.is_none() {
                from_rows = endpoint.get("playlistId").and_then(Value::as_str).map(str::to_string);
            }
        });
    }

    canonical
        .or(from_rows)
        .filter(|list| {
            !list.is_empty()
                && list.len() <= 64
                && list.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        })
        .map(|list| format!("https://www.youtube.com/playlist?list={list}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The artist link, which an earlier version of this file wrongly claimed
    /// the response did not contain.
    #[test]
    fn the_artist_channel_is_read_from_its_own_run() {
        let column = serde_json::json!({
            "musicResponsiveListItemFlexColumnRenderer": { "text": { "runs": [
                { "text": "Queen", "navigationEndpoint": { "browseEndpoint": {
                    "browseId": "UC5J__UU0Y7ZAVluolcIjrbw",
                    "browseEndpointContextSupportedConfigs": {
                        "browseEndpointContextMusicConfig": {
                            "pageType": "MUSIC_PAGE_TYPE_ARTIST" } } } } },
                { "text": " • " },
                { "text": "A Night at the Opera", "navigationEndpoint": { "browseEndpoint": {
                    "browseId": "MPREb_someAlbumId",
                    "browseEndpointContextSupportedConfigs": {
                        "browseEndpointContextMusicConfig": {
                            "pageType": "MUSIC_PAGE_TYPE_ALBUM" } } } } }
            ]}}
        });

        assert_eq!(
            artist_url(&column).as_deref(),
            Some("https://www.youtube.com/channel/UC5J__UU0Y7ZAVluolcIjrbw"),
        );
    }

    /// The second column of a real three-artist row, copied run for run from a
    /// live response for "Creepin'".
    fn three_artists() -> Value {
        let artist = |name: &str, id: &str| {
            serde_json::json!({
                "text": name,
                "navigationEndpoint": { "browseEndpoint": {
                    "browseId": id,
                    "browseEndpointContextSupportedConfigs": {
                        "browseEndpointContextMusicConfig": {
                            "pageType": "MUSIC_PAGE_TYPE_ARTIST" } } } }
            })
        };

        serde_json::json!({
            "musicResponsiveListItemFlexColumnRenderer": { "text": { "runs": [
                artist("Metro Boomin", "UCVFF-2vgS_Ee1BUXPKUqTAg"),
                { "text": ", " },
                artist("The Weeknd", "UC0WP5P-ufpRfjbNrmOWwLBQ"),
                { "text": " & " },
                artist("21 Savage", "UCF6d2nSaLqrbrH-2wXpOaBw"),
                { "text": " • " },
                { "text": "HEROES & VILLAINS", "navigationEndpoint": { "browseEndpoint": {
                    "browseId": "MPREb_someAlbumId",
                    "browseEndpointContextSupportedConfigs": {
                        "browseEndpointContextMusicConfig": {
                            "pageType": "MUSIC_PAGE_TYPE_ALBUM" } } } } },
                { "text": " • " },
                { "text": "3:42" }
            ]}}
        })
    }

    /// The bug this fixes: only the first of three artists was read, so a song
    /// by three people was filed under one of them.
    #[test]
    fn every_credited_artist_is_read() {
        let names: Vec<String> = credited_artists(&three_artists())
            .into_iter()
            .map(|artist| artist.name)
            .collect();

        assert_eq!(names, ["Metro Boomin", "The Weeknd", "21 Savage"]);
    }

    /// And each of them is reachable. This is what yt-dlp cannot do: its flat
    /// listing gives the byline "Metro Boomin and 2 more" and no link at all.
    #[test]
    fn each_credited_artist_carries_its_own_page() {
        let artists = credited_artists(&three_artists());

        assert!(
            artists.iter().all(|artist| artist.url.is_some()),
            "got {artists:?}"
        );
        assert_ne!(artists[0].url, artists[1].url);
    }

    /// Reading stops at the bullet. The album and the duration are not people.
    #[test]
    fn the_album_and_the_duration_are_not_artists() {
        let names: Vec<String> = credited_artists(&three_artists())
            .into_iter()
            .map(|artist| artist.name)
            .collect();

        assert!(!names.iter().any(|name| name == "HEROES & VILLAINS"));
        assert!(!names.iter().any(|name| name == "3:42"));
    }

    /// One artist is not a collaboration, and a picker over a list of one
    /// would offer the only thing it could pick.
    #[test]
    fn a_single_artist_is_not_a_list() {
        let column = serde_json::json!({
            "musicResponsiveListItemFlexColumnRenderer": { "text": { "runs": [
                { "text": "Set It Off" },
                { "text": " • " },
                { "text": "Duality" },
                { "text": " • " },
                { "text": "3:31" }
            ]}}
        });

        assert!(credited_artists(&column).is_empty());
    }

    /// "and" is part of a name; "," and "&" never are. Splitting on the word
    /// would file this band as two.
    #[test]
    fn a_name_containing_and_is_one_artist() {
        let column = serde_json::json!({
            "musicResponsiveListItemFlexColumnRenderer": { "text": { "runs": [
                { "text": "Florence and the Machine" },
                { "text": " • " },
                { "text": "Lungs" },
                { "text": " • " },
                { "text": "3:52" }
            ]}}
        });

        assert!(
            credited_artists(&column).is_empty(),
            "one artist, however many words"
        );
    }

    /// The whole point of reading them: the saved artist names everyone,
    /// rather than whichever one YouTube happened to list first.
    #[test]
    fn a_multi_artist_row_is_saved_under_every_name() {
        let item = serde_json::json!({
            "flexColumns": [
                { "musicResponsiveListItemFlexColumnRenderer": { "text": { "runs": [
                    { "text": "Creepin'", "navigationEndpoint": { "watchEndpoint": {
                        "videoId": "2Ekiqhhr8fY" } } }
                ]}}},
                three_artists()
            ]
        });

        let song = read_song(&item).expect("the row should parse");
        assert_eq!(
            song.channel.as_deref(),
            Some("Metro Boomin, The Weeknd, 21 Savage")
        );
        assert_eq!(song.artists.len(), 3);
        assert_eq!(song.duration_secs, Some(222.0));
        // Nothing is hidden behind a byline here, so there is nothing to
        // fetch: the picker already has every name and every link.
        assert!(!song.collaboration);
    }

    /// Position is not the signal. A song with no album has one link fewer,
    /// and matching on order would follow the wrong endpoint.
    #[test]
    fn an_album_link_is_never_mistaken_for_an_artist() {
        let column = serde_json::json!({
            "musicResponsiveListItemFlexColumnRenderer": { "text": { "runs": [
                { "text": "Some Album", "navigationEndpoint": { "browseEndpoint": {
                    "browseId": "MPREb_onlyAnAlbum",
                    "browseEndpointContextSupportedConfigs": {
                        "browseEndpointContextMusicConfig": {
                            "pageType": "MUSIC_PAGE_TYPE_ALBUM" } } } } }
            ]}}
        });
        assert_eq!(artist_url(&column), None);
    }

    /// The id becomes a URL handed to yt-dlp, so it is never trusted.
    #[test]
    fn a_malformed_channel_id_is_refused() {
        let column = serde_json::json!({
            "musicResponsiveListItemFlexColumnRenderer": { "text": { "runs": [
                { "text": "Nope", "navigationEndpoint": { "browseEndpoint": {
                    "browseId": "UC../../etc/passwd",
                    "browseEndpointContextSupportedConfigs": {
                        "browseEndpointContextMusicConfig": {
                            "pageType": "MUSIC_PAGE_TYPE_ARTIST" } } } } }
            ]}}
        });
        assert_eq!(artist_url(&column), None);
    }

    #[test]
    fn plain_text_with_no_links_is_not_an_error() {
        let column = serde_json::json!({
            "musicResponsiveListItemFlexColumnRenderer": { "text": { "runs": [
                { "text": "Some Artist" }
            ]}}
        });
        assert_eq!(artist_url(&column), None);
    }

    #[test]
    fn durations_are_read_in_both_shapes() {
        assert_eq!(parse_duration("3:31"), Some(211.0));
        assert_eq!(parse_duration("0:45"), Some(45.0));
        assert_eq!(parse_duration("1:02:11"), Some(3731.0));
        assert_eq!(parse_duration("not a time"), None);
        assert_eq!(parse_duration(""), None);
        // An album name that happens to contain a colon must not become a
        // duration, which is why this parses rather than pattern-matches.
        assert_eq!(parse_duration("Volume: One"), None);
    }

    #[test]
    fn the_largest_artwork_is_chosen() {
        let item = serde_json::json!({
            "thumbnail": { "musicThumbnailRenderer": { "thumbnail": { "thumbnails": [
                { "url": "small", "width": 60, "height": 60 },
                { "url": "large", "width": 544, "height": 544 },
                { "url": "medium", "width": 120, "height": 120 },
            ]}}}
        });
        assert_eq!(best_thumbnail(&item).as_deref(), Some("large"));
    }

    /// The response offers 60 and 120 pixels; both are soft at the size the
    /// app draws artwork.
    #[test]
    fn artwork_is_requested_at_a_usable_size() {
        assert_eq!(
            upscale("https://yt3.googleusercontent.com/abc=w120-h120-l90-rj"),
            "https://yt3.googleusercontent.com/abc=w544-h544-l90-rj",
        );
        // The trailing flags control cropping and format and must survive.
        assert_eq!(
            upscale("https://x/y=w60-h60-l90-rj-flags"),
            "https://x/y=w544-h544-l90-rj-flags",
        );
    }

    /// A URL of another shape is better untouched than mangled.
    #[test]
    fn an_unfamiliar_artwork_url_is_left_alone() {
        for url in [
            "https://i.ytimg.com/vi/dQw4w9WgXcQ/hqdefault.jpg",
            "https://example.invalid/art.png",
            "https://example.invalid/art=notasize",
        ] {
            assert_eq!(upscale(url), url, "{url} should have been left as it was");
        }
    }

    #[test]
    fn a_response_with_no_artwork_is_not_an_error() {
        assert_eq!(best_thumbnail(&serde_json::json!({})), None);
    }

    /// The row shape, parsed from a cut-down copy of a real response.
    #[test]
    fn a_song_row_becomes_a_search_result() {
        let item = serde_json::json!({
            "flexColumns": [
                { "musicResponsiveListItemFlexColumnRenderer": { "text": { "runs": [
                    { "text": "Duality", "navigationEndpoint": { "watchEndpoint": {
                        "videoId": "HJRz4pROLxE" } } }
                ]}}},
                { "musicResponsiveListItemFlexColumnRenderer": { "text": { "runs": [
                    { "text": "Set It Off" },
                    { "text": " • " },
                    { "text": "Duality" },
                    { "text": " • " },
                    { "text": "4:03" }
                ]}}}
            ]
        });

        let song = read_song(&item).expect("a well-formed row should parse");
        assert_eq!(song.title, "Duality");
        // The point of the whole module: an artist, not an uploader.
        assert_eq!(song.channel.as_deref(), Some("Set It Off"));
        assert_eq!(song.duration_secs, Some(243.0));
        assert_eq!(song.remote_id, "HJRz4pROLxE");
        assert_eq!(
            song.remote_url,
            "https://www.youtube.com/watch?v=HJRz4pROLxE"
        );
        assert_eq!(song.provider, Provider::YouTube);
    }

    /// The id reaches a URL and a database row, so a bad one is refused here.
    #[test]
    fn a_row_with_an_unusable_id_is_dropped() {
        let item = serde_json::json!({
            "flexColumns": [
                { "musicResponsiveListItemFlexColumnRenderer": { "text": { "runs": [
                    { "text": "Nope", "navigationEndpoint": { "watchEndpoint": {
                        "videoId": "../../etc/passwd" } } }
                ]}}}
            ]
        });
        assert!(read_song(&item).is_none());
    }

    /// Rows carrying the id on the play button instead must still parse.
    #[test]
    fn an_id_on_the_play_button_is_found_too() {
        let item = serde_json::json!({
            "flexColumns": [
                { "musicResponsiveListItemFlexColumnRenderer": { "text": { "runs": [
                    { "text": "Chop Suey!" }
                ]}}}
            ],
            "overlay": { "musicItemThumbnailOverlayRenderer": { "content": {
                "musicPlayButtonRenderer": { "playNavigationEndpoint": {
                    "watchEndpoint": { "videoId": "MlcJQYON2Go" } } } } } }
        });

        let song = read_song(&item).expect("the overlay id should be found");
        assert_eq!(song.remote_id, "MlcJQYON2Go");
        // No second column, so neither is claimed.
        assert_eq!(song.channel, None);
        assert_eq!(song.duration_secs, None);
    }

    /// The walk must find rows wherever the page layout has buried them.
    #[test]
    fn rows_are_found_at_any_depth() {
        let response = serde_json::json!({
            "contents": { "tabbedSearchResultsRenderer": { "tabs": [ { "tabRenderer": {
                "content": { "sectionListRenderer": { "contents": [ { "musicShelfRenderer": {
                    "contents": [ { "musicResponsiveListItemRenderer": {
                        "flexColumns": [
                            { "musicResponsiveListItemFlexColumnRenderer": { "text": { "runs": [
                                { "text": "Buried", "navigationEndpoint": { "watchEndpoint": {
                                    "videoId": "dQw4w9WgXcQ" } } }
                            ]}}}
                        ]
                    }}]
                }}]}}
            }}]}}
        });

        let mut found = Vec::new();
        collect(&response, &mut found);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].track.title, "Buried");
    }
}

#[cfg(test)]
mod network_tests {
    use super::*;

    /// The multi-artist reading, against the live endpoint.
    ///
    /// The unit tests above parse a column copied from a real response, so
    /// they prove the reading and nothing about the shape still arriving. This
    /// is the part that changes without anybody here touching a file.
    ///
    /// A song credited to three people, which yt-dlp's flat listing would
    /// collapse to the byline "Metro Boomin and 2 more" with a link to nobody.
    #[tokio::test]
    #[ignore = "hits the live YouTube Music endpoint"]
    async fn a_song_by_three_people_names_all_three() {
        let results = match search("Creepin Metro Boomin The Weeknd 21 Savage", 10).await {
            Ok(results) => results,
            Err(e) => {
                eprintln!("skipped: {e}");
                return;
            }
        };

        let song = results
            .iter()
            .find(|song| song.artists.len() > 1)
            .expect("a song credited to several people should be in these results");

        println!("{} - {:?}", song.title, song.artists);

        // Everyone, in the order the catalogue lists them -- and the saved
        // artist says all of them rather than only the first.
        assert!(song.artists.len() >= 2, "got {:?}", song.artists);
        let joined = song
            .artists
            .iter()
            .map(|artist| artist.name.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        assert_eq!(song.channel.as_deref(), Some(joined.as_str()));

        // Each of them is reachable, which is the thing yt-dlp cannot offer.
        assert!(
            song.artists.iter().all(|artist| artist.url.is_some()),
            "every credited artist should carry a page: {:?}",
            song.artists
        );
    }

    /// The claim this module exists for, against the live endpoint.
    ///
    /// Not "the results are better" -- that was measured and does not reliably
    /// hold. What must hold is that the *fields are separated*: a title that
    /// is only the song, and an artist that is the artist rather than whoever
    /// uploaded it. That is what ends up in the library.
    #[tokio::test]
    #[ignore = "hits the live YouTube Music endpoint"]
    async fn results_carry_a_real_artist_rather_than_an_uploader() {
        let results = match search("duality set it off", 10).await {
            Ok(results) => results,
            Err(e) => {
                // A private API being unavailable is not a test failure; the
                // command falls back to yt-dlp for exactly this.
                eprintln!("SKIP: {e}");
                return;
            }
        };

        assert!(!results.is_empty(), "no rows parsed from a live response");

        let first = &results[0];
        eprintln!(
            "first: {:?} / {:?} / {:?}s / {}",
            first.title, first.channel, first.duration_secs, first.remote_id
        );

        assert_eq!(
            first.title, "Duality",
            "the title should be the song alone, with no artist or suffix",
        );
        assert_eq!(
            first.channel.as_deref(),
            Some("Set It Off"),
            "the artist should be the band, not an uploader",
        );
        assert!(
            first.duration_secs.is_some_and(|d| (200.0..300.0).contains(&d)),
            "a plausible duration should come back, got {:?}",
            first.duration_secs,
        );

        // Every row has to be usable, not just the one inspected above.
        for song in &results {
            assert!(
                Provider::YouTube.accepts_id(&song.remote_id),
                "unusable id survived: {:?}",
                song.remote_id,
            );
            assert!(!song.title.trim().is_empty(), "a row arrived with no title");
        }
    }
}

/// The artist-page readers, against fixtures cut down from live `browse`
/// answers for Bonobo (November 2026): the renderer names, the column order,
/// the run shapes and the ids are as they arrived; only tracking fields,
/// menus and most rows were dropped.
#[cfg(test)]
mod artist_tests {
    use super::*;
    use serde_json::json;

    fn browse(id: &str, page: &str, params: Option<&str>) -> Value {
        let mut endpoint = json!({ "browseEndpoint": {
            "browseId": id,
            "browseEndpointContextSupportedConfigs": {
                "browseEndpointContextMusicConfig": { "pageType": page } } } });
        if let Some(params) = params {
            endpoint["browseEndpoint"]["params"] = json!(params);
        }
        endpoint
    }

    fn column(runs: Value) -> Value {
        json!({ "musicResponsiveListItemFlexColumnRenderer": { "text": { "runs": runs } } })
    }

    /// A row of the Top songs shelf or its playlist: title, artist, plays,
    /// album, and the length in `fixedColumns`.
    fn song_row(title: &str, id: &str, plays: &str, album: Option<(&str, &str)>) -> Value {
        let album = match album {
            Some((name, browse_id)) => column(json!([{
                "text": name,
                "navigationEndpoint": browse(browse_id, "MUSIC_PAGE_TYPE_ALBUM", None)
            }])),
            None => json!({ "musicResponsiveListItemFlexColumnRenderer": { "text": {} } }),
        };
        json!({ "musicResponsiveListItemRenderer": {
            "thumbnail": { "musicThumbnailRenderer": { "thumbnail": { "thumbnails": [
                { "url": "https://yt3.googleusercontent.com/x=w60-h60-l90-rj", "width": 60, "height": 60 } ] } } },
            "flexColumns": [
                column(json!([{ "text": title, "navigationEndpoint": { "watchEndpoint": {
                    "videoId": id, "playlistId": "OLAK5uy_lBajyeOSW9U1YwsAFzIAYM-IARA1au0K0" } } }])),
                column(json!([{ "text": "Bonobo",
                    "navigationEndpoint": browse("UCWBqhkfK4YT2OI3mJRQnNXg", "MUSIC_PAGE_TYPE_ARTIST", None) }])),
                column(json!([{ "text": plays }])),
                album
            ],
            "fixedColumns": [ { "musicResponsiveListItemFixedColumnRenderer": {
                "text": { "runs": [ { "text": "5:53" } ] } } } ]
        } })
    }

    fn release_card(title: &str, id: &str, subtitle: &[&str]) -> Value {
        let mut runs = Vec::new();
        for (i, part) in subtitle.iter().enumerate() {
            if i > 0 {
                runs.push(json!({ "text": " • " }));
            }
            runs.push(json!({ "text": part }));
        }
        json!({ "musicTwoRowItemRenderer": {
            "thumbnailRenderer": { "musicThumbnailRenderer": { "thumbnail": { "thumbnails": [
                { "url": "https://yt3.googleusercontent.com/c=w226-h226-l90-rj", "width": 226, "height": 226 } ] } } },
            "title": { "runs": [ { "text": title,
                "navigationEndpoint": browse(id, "MUSIC_PAGE_TYPE_ALBUM", Some("ggMr")) } ] },
            "subtitle": { "runs": runs },
            "navigationEndpoint": browse(id, "MUSIC_PAGE_TYPE_ALBUM", Some("ggMr"))
        } })
    }

    fn carousel(title: &str, more: Option<Value>, contents: Vec<Value>) -> Value {
        let mut head = json!({ "title": { "runs": [ { "text": title } ] } });
        if let Some(more) = more {
            head["title"]["runs"][0]["navigationEndpoint"] = more.clone();
            head["moreContentButton"] = json!({ "buttonRenderer": { "navigationEndpoint": more } });
        }
        json!({ "musicCarouselShelfRenderer": {
            "header": { "musicCarouselShelfBasicHeaderRenderer": head },
            "contents": contents } })
    }

    fn artist_response(sections: Vec<Value>) -> Value {
        json!({
            "header": { "musicImmersiveHeaderRenderer": {
                "title": { "runs": [ { "text": "Bonobo" } ] },
                "subscriptionButton": { "subscribeButtonRenderer": {
                    "subscriberCountText": { "runs": [ { "text": "348K" } ] } } },
                "monthlyListenerCount": { "runs": [ { "text": "1.51M monthly audience" } ] },
                "thumbnail": { "musicThumbnailRenderer": { "thumbnail": { "thumbnails": [
                    { "url": "https://lh3.googleusercontent.com/b=w540-h225-p-l90-rj", "width": 540, "height": 225 },
                    { "url": "https://lh3.googleusercontent.com/b=w1440-h600-p-l90-rj", "width": 1440, "height": 600 } ] } } }
            } },
            "contents": { "singleColumnBrowseResultsRenderer": { "tabs": [ { "tabRenderer": {
                "content": { "sectionListRenderer": { "contents": sections } } } } ] } }
        })
    }

    fn full_artist() -> Value {
        let songs_all = browse(
            "VLOLAK5uy_lBajyeOSW9U1YwsAFzIAYM-IARA1au0K0",
            "MUSIC_PAGE_TYPE_PLAYLIST",
            Some("ggMCCAI%3D"),
        );
        let discography = browse(
            "MPADUCWBqhkfK4YT2OI3mJRQnNXg",
            "MUSIC_PAGE_TYPE_ARTIST_DISCOGRAPHY",
            Some("ggMIegYIARoCAQI%3D"),
        );
        let videos_all = browse(
            "VLOLAK5uy_mgOmV3c8pgkg6ey9COQyOmXpEeII15Y18",
            "MUSIC_PAGE_TYPE_PLAYLIST",
            Some("ggMCCAI%3D"),
        );
        let bonobo = browse("UCWBqhkfK4YT2OI3mJRQnNXg", "MUSIC_PAGE_TYPE_ARTIST", None);

        artist_response(vec![
            json!({ "musicShelfRenderer": {
                "title": { "runs": [ { "text": "Top songs", "navigationEndpoint": songs_all.clone() } ] },
                "bottomEndpoint": songs_all,
                "contents": [
                    song_row("Vakata", "EHWPttX5qvs", "136K plays",
                        Some(("Memory Signal / Vakata", "MPREb_LxWhAIAMbQq"))),
                    song_row("Cirrus", "KivTOMUltBs", "27M plays",
                        Some(("The North Borders", "MPREb_QGrrd7Ht3FP")))
                ] } }),
            carousel("Albums", Some(discography), vec![
                release_card("Distance in Static", "MPREb_GvPMXBmBE6G", &["2026"]),
                release_card("The North Borders", "MPREb_QGrrd7Ht3FP", &["2013"]),
            ]),
            carousel("Singles & EPs", None, vec![
                release_card("Memory Signal / Vakata", "MPREb_LxWhAIAMbQq", &["Single", "2026"]),
                release_card("Flashlight", "MPREb_flashlightEP1", &["EP", "2014"]),
            ]),
            carousel("Videos", Some(videos_all), vec![json!({ "musicTwoRowItemRenderer": {
                "title": { "runs": [ { "text": "Bonobo - Memory Signal (Official Video)" } ] },
                "subtitle": { "runs": [
                    { "text": "Bonobo", "navigationEndpoint": bonobo },
                    { "text": " • " }, { "text": "103K views" } ] },
                "navigationEndpoint": { "watchEndpoint": { "videoId": "efLx7KeGnWA" } } } })]),
            carousel("Live performances", None, vec![json!({ "musicTwoRowItemRenderer": {
                "title": { "runs": [ { "text": "Emkay" } ] },
                "navigationEndpoint": { "watchEndpoint": { "videoId": "N9I5bvTR3as" } } } })]),
            carousel("Fans might also like", None, vec![json!({ "musicTwoRowItemRenderer": {
                "title": { "runs": [ { "text": "Massive Attack" } ] },
                "subtitle": { "runs": [ { "text": "59.4M monthly audience" } ] },
                "navigationEndpoint": browse("UCr1uxon7aFztw_dnrau0TDA", "MUSIC_PAGE_TYPE_ARTIST", None) } })]),
            json!({ "musicDescriptionShelfRenderer": { "header": { "runs": [ { "text": "About" } ] } } }),
        ])
    }

    fn page() -> ArtistPage {
        read_artist(&full_artist()).expect("the artist page parses")
    }

    #[test]
    fn the_header_names_the_artist_and_their_audience() {
        let page = page();
        assert_eq!(page.name, "Bonobo");
        assert_eq!(page.subscribers, Some(348_000));
        assert_eq!(page.monthly_audience, Some(1_510_000));
    }

    /// The banner is asked for square, at the size the rest of the art is.
    #[test]
    fn the_banner_is_requested_square() {
        assert_eq!(
            page().picture.as_deref(),
            Some("https://lh3.googleusercontent.com/b=w544-h544-p-l90-rj")
        );
    }

    #[test]
    fn top_songs_carry_plays_album_and_length() {
        let page = page();
        let cirrus = &page.top_songs[1];
        assert_eq!(cirrus.track.title, "Cirrus");
        assert_eq!(cirrus.track.view_count, Some(27_000_000));
        assert_eq!(cirrus.track.duration_secs, Some(353.0));
        assert_eq!(cirrus.track.channel.as_deref(), Some("Bonobo"));
        assert_eq!(
            cirrus.release,
            Some(TrackRelease {
                id: "MPREb_QGrrd7Ht3FP".into(),
                title: "The North Borders".into(),
                year: None
            })
        );
    }

    #[test]
    fn the_songs_see_all_is_its_playlist() {
        assert_eq!(
            page().songs_browse,
            Some(Browse {
                id: "VLOLAK5uy_lBajyeOSW9U1YwsAFzIAYM-IARA1au0K0".into(),
                params: Some("ggMCCAI%3D".into())
            })
        );
    }

    /// On the Albums shelf the subtitle is the year alone; the shelf says
    /// the rest.
    #[test]
    fn albums_take_their_kind_from_the_shelf() {
        let page = page();
        assert_eq!(page.albums.len(), 2);
        assert!(page.albums.iter().all(|album| album.kind == ReleaseKind::Album));
        assert_eq!(page.albums[0].year, Some(2026));
        assert_eq!(
            page.albums_browse.as_ref().map(|b| b.id.as_str()),
            Some("MPADUCWBqhkfK4YT2OI3mJRQnNXg")
        );
    }

    #[test]
    fn singles_and_eps_say_which_they_are() {
        let kinds: Vec<ReleaseKind> = page().singles.iter().map(|r| r.kind).collect();
        assert_eq!(kinds, [ReleaseKind::Single, ReleaseKind::Ep]);
    }

    /// No "More" on a shelf means the shelf is the whole list.
    #[test]
    fn a_shelf_without_more_has_no_see_all() {
        assert_eq!(page().singles_browse, None);
    }

    #[test]
    fn a_release_card_opens_by_its_browse_id() {
        let album = page().albums.remove(1);
        assert_eq!(album.id, "MPREb_QGrrd7Ht3FP");
        assert_eq!(
            album.url.as_deref(),
            Some("https://music.youtube.com/browse/MPREb_QGrrd7Ht3FP")
        );
        assert_eq!(
            album.thumbnail_url.as_deref(),
            Some("https://yt3.googleusercontent.com/c=w544-h544-l90-rj")
        );
    }

    #[test]
    fn videos_are_playable_with_their_views() {
        let page = page();
        assert_eq!(page.videos.len(), 1, "live performances are not the Videos tab");
        let video = &page.videos[0].track;
        assert_eq!(video.remote_id, "efLx7KeGnWA");
        assert_eq!(video.view_count, Some(103_000));
        assert_eq!(video.channel.as_deref(), Some("Bonobo"));
    }

    #[test]
    fn fans_also_like_are_artists_without_a_follower_count() {
        let related = page().related;
        assert_eq!(related.len(), 1);
        assert_eq!(related[0].url, "https://www.youtube.com/channel/UCr1uxon7aFztw_dnrau0TDA");
        assert_eq!(related[0].follower_count, None);
    }

    #[test]
    fn a_page_with_songs_is_an_artist() {
        assert!(page().is_artist());
    }

    /// An ordinary channel browsed in YouTube Music: a visual header and
    /// shelves of podcasts and playlists, measured on YouTube's own channel.
    #[test]
    fn a_channel_without_songs_or_releases_is_not_an_artist() {
        let json = json!({
            "header": { "musicVisualHeaderRenderer": { "title": { "runs": [ { "text": "YouTube" } ] } } },
            "contents": { "singleColumnBrowseResultsRenderer": { "tabs": [ { "tabRenderer": { "content": {
                "sectionListRenderer": { "contents": [ carousel("Podcasts", None, vec![]) ] } } } } ] } }
        });
        let page = read_artist(&json).expect("a channel page still parses");
        assert!(!page.is_artist());
    }

    #[test]
    fn missing_shelves_are_empty_not_errors() {
        let page = read_artist(&artist_response(vec![])).expect("a bare header parses");
        assert!(page.top_songs.is_empty() && page.albums.is_empty() && page.videos.is_empty());
        assert_eq!(page.songs_browse, None);
        assert!(!page.is_artist());
    }

    #[test]
    fn a_response_without_a_header_is_not_a_page() {
        assert!(read_artist(&json!({ "contents": {} })).is_none());
    }

    /// The Top songs playlist: 100 rows, closed by a continuation.
    #[test]
    fn a_song_list_hands_back_its_continuation() {
        let json = json!({ "contents": { "singleColumnBrowseResultsRenderer": { "tabs": [ { "tabRenderer": {
            "content": { "sectionListRenderer": { "contents": [ { "musicPlaylistShelfRenderer": { "contents": [
                song_row("Vakata", "EHWPttX5qvs", "136K plays", None),
                { "continuationItemRenderer": { "continuationEndpoint": { "continuationCommand": {
                    "token": "4qmFsgKVARIrVkxPTEFL", "request": "CONTINUATION_REQUEST_TYPE_BROWSE" } } } }
            ] } } ] } } } } ] } } });

        let (rows, next) = read_listing(&json);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].release, None);
        assert_eq!(next.as_deref(), Some("4qmFsgKVARIrVkxPTEFL"));
    }

    /// Its continuation: the rows under `appendContinuationItemsAction`, and
    /// no token on the last page.
    #[test]
    fn the_last_continuation_has_no_token() {
        let json = json!({ "onResponseReceivedActions": [ { "appendContinuationItemsAction": {
            "continuationItems": [
                song_row("Surface", "dQw4w9WgXcQ", "1.3M plays", Some(("Migration", "MPREb_migration01")))
            ] } } ] });

        let (rows, next) = read_listing(&json);
        assert_eq!(rows[0].track.view_count, Some(1_300_000));
        assert_eq!(next, None);
    }

    #[test]
    fn page_tokens_are_held_to_their_alphabet() {
        assert!(is_token("4qmFsgKVARIrVkxPTEFL%3D"));
        assert!(!is_token(""));
        assert!(!is_token("a\"}, \"browseId\": \"x"));
        assert!(!is_token(&"a".repeat(5000)));
    }

    /// The discography grid: every card says its kind.
    #[test]
    fn a_discography_grid_lists_every_release() {
        let json = json!({ "contents": { "singleColumnBrowseResultsRenderer": { "tabs": [ { "tabRenderer": {
            "content": { "sectionListRenderer": { "contents": [ { "gridRenderer": { "items": [
                release_card("Distance in Static", "MPREb_GvPMXBmBE6G", &["Album", "2026"]),
                release_card("Dial 'M' for Monkey", "MPREb_dialMforMonk", &["Album", "2003"])
            ] } } ] } } } } ] } } });

        let releases = read_release_grid(&json, ReleaseKind::Single);
        let years: Vec<Option<i32>> = releases.iter().map(|r| r.year).collect();
        assert_eq!(years, [Some(2026), Some(2003)]);
        assert!(releases.iter().all(|r| r.kind == ReleaseKind::Album));
    }

    #[test]
    fn an_empty_grid_is_no_releases() {
        assert!(read_release_grid(&json!({ "contents": {} }), ReleaseKind::Album).is_empty());
    }

    #[test]
    fn a_card_that_is_not_an_album_is_not_a_release() {
        let card = json!({ "title": { "runs": [ { "text": "Presenting Bonobo" } ] },
            "navigationEndpoint": browse("VLRDCLAK5uy_m8dBcjI", "MUSIC_PAGE_TYPE_PLAYLIST", None) });
        assert!(read_release_card(&card, ReleaseKind::Album).is_none());
    }

    /// An album page: the header in the first section, the rows in the
    /// secondary contents with their artist left blank.
    fn album_response() -> Value {
        let row = |title: &str, id: &str, plays: &str| {
            json!({ "musicResponsiveListItemRenderer": {
                "flexColumns": [
                    column(json!([{ "text": title, "navigationEndpoint": { "watchEndpoint": {
                        "videoId": id, "playlistId": "OLAK5uy_mnZn4rdwHDSPM0fPV1qvNMjTJKqN6CSO8" } } }])),
                    { "musicResponsiveListItemFlexColumnRenderer": { "text": {} } },
                    column(json!([{ "text": plays }]))
                ],
                "fixedColumns": [ { "musicResponsiveListItemFixedColumnRenderer": {
                    "text": { "runs": [ { "text": "4:39" } ] } } } ],
                "index": { "runs": [ { "text": "1" } ] } } })
        };

        json!({
            "contents": { "twoColumnBrowseResultsRenderer": {
                "tabs": [ { "tabRenderer": { "content": { "sectionListRenderer": { "contents": [
                    { "musicResponsiveHeaderRenderer": {
                        "thumbnail": { "musicThumbnailRenderer": { "thumbnail": { "thumbnails": [
                            { "url": "https://yt3.googleusercontent.com/a=w544-h544-l90-rj", "width": 544, "height": 544 } ] } } },
                        "title": { "runs": [ { "text": "The North Borders" } ] },
                        "subtitle": { "runs": [ { "text": "Album" }, { "text": " • " }, { "text": "2013" } ] },
                        "secondSubtitle": { "runs": [ { "text": "13 songs" }, { "text": " • " }, { "text": "58 minutes" } ] },
                        "straplineTextOne": { "runs": [ { "text": "Bonobo",
                            "navigationEndpoint": browse("UCWBqhkfK4YT2OI3mJRQnNXg", "MUSIC_PAGE_TYPE_ARTIST", None) } ] }
                    } } ] } } } } ],
                "secondaryContents": { "sectionListRenderer": { "contents": [ { "musicShelfRenderer": { "contents": [
                    row("First Fires (feat. Grey Reverend)", "62Z4ibZFA6c", "6.2M plays"),
                    row("Emkay", "N9I5bvTR3as", "2.1M plays")
                ] } } ] } }
            } },
            "microformat": { "microformatDataRenderer": {
                "urlCanonical": "https://music.youtube.com/playlist?list=OLAK5uy_mnZn4rdwHDSPM0fPV1qvNMjTJKqN6CSO8" } }
        })
    }

    fn album() -> Album {
        read_album(&album_response(), "MPREb_QGrrd7Ht3FP").expect("the album parses")
    }

    #[test]
    fn an_album_page_reads_its_header() {
        let album = album();
        assert_eq!(album.title, "The North Borders");
        assert_eq!(album.kind, ReleaseKind::Album);
        assert_eq!(album.year, Some(2013));
        assert_eq!(album.track_count, Some(13));
        assert_eq!(album.artist.as_deref(), Some("Bonobo"));
    }

    /// The rows name nobody and show no picture; the page says both once.
    #[test]
    fn album_songs_take_the_albums_artist_and_cover() {
        let album = album();
        let first = &album.tracks[0];
        assert_eq!(first.channel.as_deref(), Some("Bonobo"));
        assert_eq!(
            first.channel_url.as_deref(),
            Some("https://www.youtube.com/channel/UCWBqhkfK4YT2OI3mJRQnNXg")
        );
        assert_eq!(
            first.thumbnail_url.as_deref(),
            Some("https://yt3.googleusercontent.com/a=w544-h544-l90-rj")
        );
        assert_eq!(first.view_count, Some(6_200_000));
        assert_eq!(first.duration_secs, Some(279.0));
    }

    /// Opened, it is a playlist the rest of the app can expand and import.
    #[test]
    fn an_album_opens_as_a_youtube_playlist() {
        let expansion = album().into_expansion();
        assert_eq!(
            expansion.collection.url,
            "https://www.youtube.com/playlist?list=OLAK5uy_mnZn4rdwHDSPM0fPV1qvNMjTJKqN6CSO8"
        );
        assert!(Provider::YouTube.accepts_url(&expansion.collection.url));
        assert_eq!(expansion.collection.kind, SearchKind::Playlist);
        assert_eq!(expansion.tracks.len(), 2);
    }

    #[test]
    fn an_album_without_a_canonical_url_uses_its_songs_playlist() {
        let mut json = album_response();
        json["microformat"] = json!({});
        assert_eq!(
            album_playlist(&json).as_deref(),
            Some("https://www.youtube.com/playlist?list=OLAK5uy_mnZn4rdwHDSPM0fPV1qvNMjTJKqN6CSO8")
        );
    }

    #[test]
    fn a_page_that_is_not_an_album_is_none() {
        assert!(read_album(&json!({ "contents": {} }), "MPREb_x").is_none());
    }

    /// The search half of the change: a search row keeps its album.
    #[test]
    fn a_search_row_keeps_its_album() {
        let item = json!({ "flexColumns": [
            column(json!([{ "text": "Creepin'",
                "navigationEndpoint": { "watchEndpoint": { "videoId": "2Ekiqhhr8fY" } } }])),
            column(json!([
                { "text": "Metro Boomin",
                  "navigationEndpoint": browse("UCVFF-2vgS_Ee1BUXPKUqTAg", "MUSIC_PAGE_TYPE_ARTIST", None) },
                { "text": " • " },
                { "text": "HEROES & VILLAINS",
                  "navigationEndpoint": browse("MPREb_someAlbumId", "MUSIC_PAGE_TYPE_ALBUM", None) },
                { "text": " • " },
                { "text": "3:42" }
            ]))
        ] });

        assert_eq!(
            album_of(&item),
            Some(TrackRelease {
                id: "MPREb_someAlbumId".into(),
                title: "HEROES & VILLAINS".into(),
                year: None
            })
        );
    }
}
