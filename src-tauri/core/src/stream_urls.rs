//! Short-lived cache of resolved stream URLs.
//!
//! Resolving one costs a yt-dlp process and 6-7 seconds, and it was being paid
//! on *every* play -- including replaying the track that just finished, or
//! coming back to one skipped past a moment ago.
//!
//! The URLs are good for far longer than that: measured against live services,
//! a YouTube link carried five hours of validity and a SoundCloud link ninety
//! minutes. Both state it plainly in their query string, so the lifetime is
//! read rather than guessed.
//!
//! Correctness does not depend on the expiry being right. A link can be
//! revoked early, and a cached one that fails is invalidated and re-resolved,
//! so the worst case is the old behaviour plus one wasted attempt.

use std::collections::HashMap;
use std::path::Path;
use std::future::Future;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use sqlx::SqlitePool;

/// Trimmed off any parsed expiry, so a URL is never handed out moments before
/// it dies -- a stream that starts and then stops is worse than a slow start.
const SAFETY_MARGIN: Duration = Duration::from_secs(300);

/// Used when the URL states no expiry we recognise.
///
/// Short enough to be safe against a policy we cannot see, long enough to
/// still cover the replays and skip-backs that motivate the cache at all.
const DEFAULT_TTL: Duration = Duration::from_secs(600);

/// Which encoding of a track to ask the provider for.
///
/// Both services publish the same audio several times over, and the choice is
/// not purely about quality: ffmpeg's native AAC decoder rejects some streams
/// outright -- a SoundCloud track reported `Number of bands (49) exceeds limit
/// (32)` mid-listen and could not be decoded at all. Nothing about that track
/// is broken; the other encoding of it plays.
///
/// So the encoding is a *choice the caller can revise* rather than a constant.
/// One that will not decode stops being a dead track and becomes one retry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Encoding {
    /// AAC in mp4 where it exists.
    ///
    /// Cheap to decode, widely available, and the highest bitrate SoundCloud
    /// offers (160k, against 128k for its mp3). The bare fallback is Opus on
    /// YouTube and mp3 on SoundCloud.
    Preferred,
    /// Anything except that.
    ///
    /// Deliberately expressed as an exclusion rather than a second list of
    /// preferences: the only thing known at this point is which encoding just
    /// failed, and every remaining option is better than none.
    Alternate,
}

impl Encoding {
    /// The yt-dlp format selector this asks for.
    pub fn selector(self) -> &'static str {
        match self {
            Encoding::Preferred => "bestaudio[ext=m4a]/bestaudio",
            Encoding::Alternate => "bestaudio[ext!=m4a]/bestaudio",
        }
    }
}

#[derive(Debug, Clone)]
struct Entry {
    url: String,
    good_until: SystemTime,
}

/// Keyed by the provider's page URL and the encoding asked for.
///
/// The page URL is what identifies a track across both services and is what
/// the caller already holds; the encoding is part of the key because the two
/// resolve to different streams and a fallback must not be handed the link
/// that just failed to decode.
#[derive(Default)]
pub struct StreamUrlCache {
    entries: Mutex<HashMap<(String, Encoding), Entry>>,
    /// One gate per track being resolved right now.
    ///
    /// A play that arrives while the prefetch of the same track is still
    /// running -- pressing next near the end of a song is exactly that -- used
    /// to miss the cache and start a second yt-dlp, then wait a whole resolve
    /// for it. Now it waits on the gate for whatever is left of the first one
    /// and reads its answer from the cache. Different tracks have different
    /// gates, so a search or another track never queues behind this one.
    in_flight: Mutex<HashMap<(String, Encoding), Arc<tokio::sync::Mutex<()>>>>,
    /// Absent in tests, which exercise the expiry logic and nothing else.
    pool: Option<SqlitePool>,
}

impl StreamUrlCache {
    /// A cache that also records what a resolve happens to teach it.
    ///
    /// The pool is here rather than in the caller because this is the only
    /// place that observes a resolve actually running -- everything above sees
    /// a URL and cannot tell a fresh one from a cached one. Since the resolve
    /// is the one moment a YouTube upload date is available for free, the
    /// write belongs where that moment is visible.
    pub fn with_pool(pool: SqlitePool) -> Self {
        Self {
            entries: Mutex::default(),
            in_flight: Mutex::default(),
            pool: Some(pool),
        }
    }

    /// Returns a playable stream URL, resolving only when necessary.
    pub async fn resolve(
        &self,
        yt_dlp: &Path,
        page_url: &str,
        encoding: Encoding,
    ) -> Result<String, String> {
        self.resolve_with(page_url, encoding, || {
            crate::youtube::resolve_stream_url(yt_dlp, page_url, encoding)
        })
        .await
    }

    /// [`resolve`](Self::resolve) with the extraction passed in, so the
    /// one-at-a-time rule can be tested without yt-dlp or a network.
    async fn resolve_with<F, Fut>(
        &self,
        page_url: &str,
        encoding: Encoding,
        extract: F,
    ) -> Result<String, String>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<crate::youtube::ResolvedStream, String>>,
    {
        if let Some(url) = self.lookup(page_url, encoding, SystemTime::now()) {
            return Ok(url);
        }

        let key = (page_url.to_string(), encoding);
        let gate = {
            let mut in_flight = self.in_flight.lock().map_err(|e| e.to_string())?;
            Arc::clone(in_flight.entry(key.clone()).or_default())
        };
        let held = gate.lock().await;

        // Whoever held the gate before us may have just stored the answer.
        // A failure is not stored, so after one the next caller tries again.
        let outcome = match self.lookup(page_url, encoding, SystemTime::now()) {
            Some(url) => Ok(url),
            None => self.extract_and_store(page_url, encoding, extract).await,
        };

        drop(held);
        // The last one through takes the gate down; anyone still waiting holds
        // a clone of it, which keeps the count above the map's and ours.
        if let Ok(mut in_flight) = self.in_flight.lock() {
            // Only our own gate, and only once nobody else holds it.
            if in_flight
                .get(&key)
                .is_some_and(|g| Arc::ptr_eq(g, &gate) && Arc::strong_count(g) == 2)
            {
                in_flight.remove(&key);
            }
        }
        outcome
    }

    async fn extract_and_store<F, Fut>(
        &self,
        page_url: &str,
        encoding: Encoding,
        extract: F,
    ) -> Result<String, String>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<crate::youtube::ResolvedStream, String>>,
    {
        let resolved = extract().await?;
        self.store(page_url, encoding, resolved.url.clone(), SystemTime::now());

        if let Some(uploaded_at) = resolved.uploaded_at {
            self.remember_upload_date(page_url, uploaded_at);
        }
        self.remember_credits(page_url, &resolved.credits);
        self.name_track(page_url, &resolved.credits);

        Ok(resolved.url)
    }

    /// Files the upload date against whichever track has this page URL.
    ///
    /// Fire-and-forget, and only fills a gap: `uploaded_at IS NULL` means a
    /// date already recorded at save time -- SoundCloud reports one in search
    /// results -- is never overwritten by a later resolve. Failure costs
    /// nothing, because the next play resolves again.
    fn remember_upload_date(&self, page_url: &str, uploaded_at: i64) {
        let Some(pool) = self.pool.clone() else {
            return;
        };
        let page_url = page_url.to_string();

        crate::runtime::spawn(async move {
            let _ = sqlx::query(
                "UPDATE tracks SET uploaded_at = ? \
                 WHERE remote_url = ? AND uploaded_at IS NULL",
            )
            .bind(uploaded_at)
            .bind(&page_url)
            .execute(&pool)
            .await;
        });
    }

    /// The statement behind [`remember_credits`](Self::remember_credits).
    ///
    /// A named const so the test exercises this exact SQL. Two of its clauses
    /// are the whole point and both are silent when broken.
    ///
    /// `artist IS remote_uploader` is "the user has not touched this". A
    /// remote track is saved with the two equal -- `title`/`artist` are the
    /// editable display copy of `remote_title`/`remote_uploader` -- so they
    /// part company only when someone edits the artist by hand. `IS` rather
    /// than `=` because both are NULL on a track whose uploader was never
    /// reported, and `=` is NULL there rather than true.
    ///
    /// `source = 'youtube'` because that is the only provider that reports a
    /// byline in place of a name.
    pub(crate) const CREDIT_TRACK: &'static str = "UPDATE tracks
            SET artist = ?, remote_uploader = ?
          WHERE remote_url = ?
            AND source = 'youtube'
            AND artist IS remote_uploader";

    /// Files the credited artists against whichever track has this page URL.
    ///
    /// The fix for a real bug with no other moment to fix it in. A YouTube
    /// upload can be co-owned by several channels, and the flat listing behind
    /// a search then reports the *byline* as the channel -- "benny blanco and
    /// 2 more" -- which is the name of nobody, and which is what got saved as
    /// the artist. A full extraction of the same video says "benny blanco" and
    /// credits `["benny blanco", "Selena Gomez", "Becky G"]`, and a resolve is
    /// a full extraction: the answer is already in hand and costs nothing.
    ///
    /// Fire-and-forget, like the upload date beside it. Failure costs nothing
    /// because the next play resolves again.
    ///
    /// Only when the extraction actually credited somebody. An upload that
    /// credits nobody reports `NA`, and the channel name is then already the
    /// best answer there is -- rewriting it with itself would be churn, and
    /// rewriting it with something else would be inventing.
    fn remember_credits(&self, page_url: &str, credits: &crate::youtube::Credits) {
        let Some(pool) = self.pool.clone() else {
            return;
        };
        if credits.creators.is_empty() {
            return;
        }
        let Some(channel) = credits.channel.clone() else {
            return;
        };

        let artist = credits.creators.join(", ");
        let page_url = page_url.to_string();

        crate::runtime::spawn(async move {
            let _ = sqlx::query(Self::CREDIT_TRACK)
                .bind(&artist)
                .bind(&channel)
                .bind(&page_url)
                .execute(&pool)
                .await;
        });
    }

    /// Fills in what a saved track never learned.
    ///
    /// Two holes, both from the same cause: a listing that did not repeat what
    /// its page had already said. A channel's uploads carry no uploader per
    /// row -- measured, 192 of 192 on one channel -- so anything saved from
    /// one before that was noticed has no artist at all; and nothing saved
    /// before `0025` has a channel URL, so clicking its artist can only guess
    /// by searching for the name.
    ///
    /// A resolve is a full extraction and knows both. Like the upload date
    /// beside it this is fire-and-forget and only ever additive, so the worst
    /// case is that the hole stays a hole until the next play.
    fn name_track(&self, page_url: &str, credits: &crate::youtube::Credits) {
        let Some(pool) = self.pool.clone() else {
            return;
        };
        if credits.channel.is_none() && credits.channel_url.is_none() && credits.creators.is_empty()
        {
            return;
        }

        let channel = credits.channel.clone();
        let channel_url = credits.channel_url.clone();
        let artists = credits.artists();
        let page_url = page_url.to_string();

        crate::runtime::spawn(async move {
            crate::tracks::name_remote_track(
                &pool,
                &page_url,
                channel.as_deref(),
                channel_url.as_deref(),
                &artists,
            )
            .await;
        });
    }

    /// Forgets every cached URL for `page_url`, whatever encoding it was for.
    ///
    /// Returns whether there was one. The caller uses that to decide whether
    /// retrying is worthwhile: a failure with nothing cached was not our
    /// staleness, so retrying would just fail again more slowly.
    ///
    /// All encodings, not just the one that failed: staleness is a property of
    /// the moment rather than of the encoding, so links resolved alongside the
    /// dead one are no more trustworthy than it was.
    pub fn invalidate(&self, page_url: &str) -> bool {
        self.entries
            .lock()
            .map(|mut entries| {
                let before = entries.len();
                entries.retain(|(url, _), _| url != page_url);
                entries.len() != before
            })
            .unwrap_or(false)
    }

    /// `now` is a parameter so the expiry logic is testable without waiting.
    fn lookup(&self, page_url: &str, encoding: Encoding, now: SystemTime) -> Option<String> {
        let entries = self.entries.lock().ok()?;
        let entry = entries.get(&(page_url.to_string(), encoding))?;
        (entry.good_until > now).then(|| entry.url.clone())
    }

    fn store(&self, page_url: &str, encoding: Encoding, url: String, now: SystemTime) {
        let good_until = usable_until(&url, now);

        if let Ok(mut entries) = self.entries.lock() {
            entries.insert(
                (page_url.to_string(), encoding),
                Entry {
                    url,
                    good_until,
                },
            );
        }
    }
}

/// How long `url` can be trusted for.
fn usable_until(url: &str, now: SystemTime) -> SystemTime {
    match parse_expiry(url) {
        // A link already inside the safety margin is kept only briefly rather
        // than being treated as good for the default -- it really is nearly
        // dead, and `now` is the honest answer.
        Some(expiry) => expiry.checked_sub(SAFETY_MARGIN).unwrap_or(now).max(now),
        None => now + DEFAULT_TTL,
    }
}

/// Reads the expiry both services put in the query string.
///
/// YouTube spells it `expire`, SoundCloud `expires`; both are unix seconds.
/// Anything else falls back to the default TTL rather than being trusted.
fn parse_expiry(url: &str) -> Option<SystemTime> {
    let (_, query) = url.split_once('?')?;

    for pair in query.split('&') {
        let Some((key, value)) = pair.split_once('=') else {
            continue;
        };
        if key != "expire" && key != "expires" {
            continue;
        }
        if let Ok(seconds) = value.parse::<u64>() {
            return Some(UNIX_EPOCH + Duration::from_secs(seconds));
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- one resolve per track at a time ---------------------------------

    use std::sync::atomic::{AtomicUsize, Ordering};

    /// A resolver that takes `delay` and counts how often it ran.
    fn slow_resolver(
        runs: Arc<AtomicUsize>,
        delay: Duration,
        outcome: Result<&'static str, &'static str>,
    ) -> impl FnOnce() -> std::pin::Pin<
        Box<dyn std::future::Future<Output = Result<crate::youtube::ResolvedStream, String>> + Send>,
    > {
        move || {
            Box::pin(async move {
                runs.fetch_add(1, Ordering::SeqCst);
                tokio::time::sleep(delay).await;
                outcome
                    .map(|url| crate::youtube::ResolvedStream {
                        url: url.to_string(),
                        uploaded_at: None,
                        credits: Default::default(),
                    })
                    .map_err(str::to_string)
            })
        }
    }

    const PAGE_A: &str = "https://www.youtube.com/watch?v=aaaaaaaaaaa";
    const PAGE_B: &str = "https://www.youtube.com/watch?v=bbbbbbbbbbb";

    /// The case that costs the listener seconds: a play arriving while the
    /// prefetch of the same track is still running. It must wait for that
    /// resolve, not start a second yt-dlp of its own.
    #[tokio::test]
    async fn a_resolve_already_running_for_a_track_is_joined_not_repeated() {
        let cache = Arc::new(StreamUrlCache::default());
        let runs = Arc::new(AtomicUsize::new(0));

        let prefetch = {
            let (cache, runs) = (cache.clone(), runs.clone());
            tokio::spawn(async move {
                cache
                    .resolve_with(PAGE_A, Encoding::Preferred, slow_resolver(runs, Duration::from_millis(300), Ok(YT)))
                    .await
            })
        };
        tokio::time::sleep(Duration::from_millis(50)).await;
        let started = std::time::Instant::now();
        let play = cache
            .resolve_with(PAGE_A, Encoding::Preferred, slow_resolver(runs.clone(), Duration::from_millis(300), Ok(YT)))
            .await;

        assert_eq!(play.as_deref(), Ok(YT));
        assert_eq!(prefetch.await.unwrap().as_deref(), Ok(YT));
        assert_eq!(runs.load(Ordering::SeqCst), 1, "one yt-dlp for one track");
        assert!(
            started.elapsed() < Duration::from_millis(290),
            "the play waited for the rest of the running resolve, not a whole new one"
        );
    }

    #[tokio::test]
    async fn different_tracks_do_not_wait_for_each_other() {
        let cache = Arc::new(StreamUrlCache::default());
        let runs = Arc::new(AtomicUsize::new(0));
        let started = std::time::Instant::now();

        let (a, b) = tokio::join!(
            cache.resolve_with(PAGE_A, Encoding::Preferred, slow_resolver(runs.clone(), Duration::from_millis(300), Ok(YT))),
            cache.resolve_with(PAGE_B, Encoding::Preferred, slow_resolver(runs.clone(), Duration::from_millis(300), Ok(SC))),
        );

        assert_eq!((a.as_deref(), b.as_deref()), (Ok(YT), Ok(SC)));
        assert_eq!(runs.load(Ordering::SeqCst), 2);
        assert!(started.elapsed() < Duration::from_millis(550), "ran side by side");
    }

    #[tokio::test]
    async fn a_failed_resolve_is_not_remembered() {
        let cache = StreamUrlCache::default();
        let runs = Arc::new(AtomicUsize::new(0));

        let failed = cache
            .resolve_with(PAGE_A, Encoding::Preferred, slow_resolver(runs.clone(), Duration::ZERO, Err("gone")))
            .await;
        let retried = cache
            .resolve_with(PAGE_A, Encoding::Preferred, slow_resolver(runs.clone(), Duration::ZERO, Ok(YT)))
            .await;

        assert_eq!(failed, Err("gone".to_string()));
        assert_eq!(retried.as_deref(), Ok(YT));
        assert_eq!(runs.load(Ordering::SeqCst), 2);
    }

    fn at(seconds: u64) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(seconds)
    }

    /// The real shapes, taken from live responses.
    const YT: &str = "https://rr2---sn-x.googlevideo.com/videoplayback?expire=2000000000&ei=abc";
    const SC: &str = "https://playback.media-streaming.soundcloud.cloud/x/playlist.m3u8?expires=2000000000&Policy=abc";

    #[test]
    fn both_providers_state_their_expiry_and_it_is_read() {
        assert_eq!(parse_expiry(YT), Some(at(2_000_000_000)));
        assert_eq!(parse_expiry(SC), Some(at(2_000_000_000)));
    }

    #[test]
    fn a_url_with_no_expiry_yields_none() {
        assert_eq!(parse_expiry("https://example.test/audio.m4a"), None);
        assert_eq!(parse_expiry("https://example.test/a?b=c"), None);
        assert_eq!(parse_expiry("https://example.test/a?expire=soon"), None);
    }

    /// The fallback must not be handed the link that just failed.
    ///
    /// Both encodings of a track share a page URL, so keying on that alone
    /// would return the AAC link when the alternate was asked for -- and the
    /// retry would fail exactly as the first attempt did.
    #[test]
    fn the_two_encodings_are_cached_apart() {
        let cache = StreamUrlCache::default();
        cache.store("page", Encoding::Preferred, YT.to_string(), at(1_000_000_000));

        assert_eq!(
            cache.lookup("page", Encoding::Alternate, at(1_000_000_100)),
            None,
            "asking for the other encoding must not return this one",
        );
        assert_eq!(
            cache.lookup("page", Encoding::Preferred, at(1_000_000_100)),
            Some(YT.to_string()),
        );
    }

    /// Staleness is a property of the moment, not of the encoding.
    #[test]
    fn invalidating_a_page_forgets_every_encoding_of_it() {
        let cache = StreamUrlCache::default();
        cache.store("page", Encoding::Preferred, YT.to_string(), at(1_000_000_000));
        cache.store("page", Encoding::Alternate, SC.to_string(), at(1_000_000_000));
        cache.store("other", Encoding::Preferred, YT.to_string(), at(1_000_000_000));

        assert!(cache.invalidate("page"));

        assert_eq!(cache.lookup("page", Encoding::Preferred, at(1_000_000_100)), None);
        assert_eq!(cache.lookup("page", Encoding::Alternate, at(1_000_000_100)), None);
        assert!(
            cache.lookup("other", Encoding::Preferred, at(1_000_000_100)).is_some(),
            "a different track must be left alone",
        );
    }

    /// The alternate has to actually exclude what the preferred asks for, or
    /// the retry resolves the same stream and fails identically.
    #[test]
    fn the_alternate_encoding_excludes_the_preferred_one() {
        assert!(Encoding::Preferred.selector().contains("ext=m4a"));
        assert!(Encoding::Alternate.selector().contains("ext!=m4a"));
        assert_ne!(Encoding::Preferred.selector(), Encoding::Alternate.selector());
    }

    #[test]
    fn a_cached_url_is_returned_without_resolving() {
        let cache = StreamUrlCache::default();
        cache.store("page", Encoding::Preferred, YT.to_string(), at(1_000_000_000));

        assert_eq!(
            cache.lookup("page", Encoding::Preferred, at(1_000_000_100)),
            Some(YT.to_string())
        );
    }

    /// The whole point: the entry must stop being used before the link dies,
    /// not after.
    #[test]
    fn an_entry_stops_being_used_before_its_link_expires() {
        let cache = StreamUrlCache::default();
        cache.store("page", Encoding::Preferred, YT.to_string(), at(1_000_000_000));

        // Inside the margin, so already treated as unusable.
        let just_before = at(2_000_000_000 - SAFETY_MARGIN.as_secs() + 1);
        assert_eq!(cache.lookup("page", Encoding::Preferred, just_before), None);

        // And comfortably before it, still fine.
        let well_before = at(2_000_000_000 - SAFETY_MARGIN.as_secs() - 60);
        assert_eq!(cache.lookup("page", Encoding::Preferred, well_before), Some(YT.to_string()));
    }

    #[test]
    fn a_url_without_an_expiry_gets_the_default_lifetime() {
        let cache = StreamUrlCache::default();
        let plain = "https://example.test/audio.m4a";
        cache.store("page", Encoding::Preferred, plain.to_string(), at(1_000));

        assert!(cache.lookup("page", Encoding::Preferred, at(1_000 + 60)).is_some());
        assert_eq!(
            cache.lookup("page", Encoding::Preferred, at(1_000 + DEFAULT_TTL.as_secs() + 1)),
            None,
            "an unknown policy must not be trusted indefinitely"
        );
    }

    /// A link that is already within the margin when stored must not be
    /// resurrected by the subtraction underflowing.
    #[test]
    fn an_almost_dead_link_is_not_treated_as_fresh() {
        let cache = StreamUrlCache::default();
        let now = at(2_000_000_000 - 10);
        cache.store("page", Encoding::Preferred, YT.to_string(), now);

        assert_eq!(cache.lookup("page", Encoding::Preferred, now), None);
    }

    #[test]
    fn invalidating_reports_whether_anything_was_cached() {
        let cache = StreamUrlCache::default();
        cache.store("page", Encoding::Preferred, YT.to_string(), at(1_000_000_000));

        assert!(cache.invalidate("page"), "there was an entry");
        assert!(!cache.invalidate("page"), "and now there is not");
        assert_eq!(cache.lookup("page", Encoding::Preferred, at(1_000_000_100)), None);
    }

    /// Two tracks must not share a cached URL.
    #[test]
    fn entries_are_keyed_per_track() {
        let cache = StreamUrlCache::default();
        cache.store("one", Encoding::Preferred, YT.to_string(), at(1_000_000_000));
        cache.store("two", Encoding::Preferred, SC.to_string(), at(1_000_000_000));

        assert_eq!(cache.lookup("one", Encoding::Preferred, at(1_000_000_100)), Some(YT.to_string()));
        assert_eq!(cache.lookup("two", Encoding::Preferred, at(1_000_000_100)), Some(SC.to_string()));
    }
}

#[cfg(test)]
mod credit_tests {
    use super::*;
    use sqlx::Row;

    const PAGE: &str = "https://www.youtube.com/watch?v=XGKJxb2b3ZI";

    async fn pool(name: &str) -> SqlitePool {
        let dir = std::env::temp_dir().join(format!("music-app-credits-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        crate::db::init(&dir).await.unwrap().pool
    }

    /// A remote track as `save_remote_track` leaves it: the byline saved as
    /// both the display artist and the recorded uploader.
    async fn save(pool: &SqlitePool, artist: &str, uploader: &str) -> i64 {
        sqlx::query_scalar(
            "INSERT INTO tracks (source, title, artist, state, remote_id, remote_url,
                                 remote_uploader, remote_title, in_library)
             VALUES ('youtube', 'Te Olvido', ?, 'saved', 'XGKJxb2b3ZI', ?, ?, 'Te Olvido', 1)
             RETURNING id",
        )
        .bind(artist)
        .bind(PAGE)
        .bind(uploader)
        .fetch_one(pool)
        .await
        .unwrap()
    }

    async fn read(pool: &SqlitePool, id: i64) -> (Option<String>, Option<String>) {
        let row = sqlx::query("SELECT artist, remote_uploader FROM tracks WHERE id = ?")
            .bind(id)
            .fetch_one(pool)
            .await
            .unwrap();
        (row.get("artist"), row.get("remote_uploader"))
    }

    /// Runs the statement the resolve runs, so the test exercises the real SQL
    /// rather than a paraphrase of it.
    async fn credit(pool: &SqlitePool, artist: &str, channel: &str) {
        sqlx::query(StreamUrlCache::CREDIT_TRACK)
            .bind(artist)
            .bind(channel)
            .bind(PAGE)
            .execute(pool)
            .await
            .unwrap();
    }

    /// The reported bug, in the database: a co-owned upload was saved under a
    /// byline that names nobody.
    #[tokio::test]
    async fn a_byline_is_replaced_by_everyone_it_was_hiding() {
        let pool = pool("replaced").await;
        let id = save(&pool, "benny blanco and 2 more", "benny blanco and 2 more").await;

        credit(&pool, "benny blanco, Selena Gomez, Becky G", "benny blanco").await;

        let (artist, uploader) = read(&pool, id).await;
        assert_eq!(artist.as_deref(), Some("benny blanco, Selena Gomez, Becky G"));
        // The recorded uploader becomes the channel's real name too, so the
        // guard below still recognises an untouched row next time.
        assert_eq!(uploader.as_deref(), Some("benny blanco"));
    }

    /// The load-bearing clause. `title`/`artist` are the *editable* copy, and
    /// a resolve happening in the background must never undo an edit.
    #[tokio::test]
    async fn an_artist_the_user_edited_is_left_alone() {
        let pool = pool("edited").await;
        let id = save(&pool, "My Own Name For It", "benny blanco and 2 more").await;

        credit(&pool, "benny blanco, Selena Gomez, Becky G", "benny blanco").await;

        let (artist, _) = read(&pool, id).await;
        assert_eq!(artist.as_deref(), Some("My Own Name For It"));
    }

    /// Both are NULL on a track whose uploader was never reported, and `=`
    /// is NULL there rather than true -- which would skip exactly the rows
    /// that have the most to gain.
    #[tokio::test]
    async fn a_track_with_no_uploader_at_all_is_still_credited() {
        let pool = pool("null").await;
        let id = sqlx::query_scalar::<_, i64>(
            "INSERT INTO tracks (source, title, state, remote_id, remote_url, in_library)
             VALUES ('youtube', 'Te Olvido', 'saved', 'XGKJxb2b3ZI', ?, 1)
             RETURNING id",
        )
        .bind(PAGE)
        .fetch_one(&pool)
        .await
        .unwrap();

        credit(&pool, "benny blanco, Selena Gomez, Becky G", "benny blanco").await;

        let (artist, _) = read(&pool, id).await;
        assert_eq!(artist.as_deref(), Some("benny blanco, Selena Gomez, Becky G"));
    }

    /// One track's credits must not land on another's. Two rows can share an
    /// artist and a title; only the page URL identifies the upload.
    #[tokio::test]
    async fn only_the_track_at_that_page_is_touched() {
        let pool = pool("other").await;
        let other = sqlx::query_scalar::<_, i64>(
            "INSERT INTO tracks (source, title, artist, state, remote_id, remote_url,
                                 remote_uploader, in_library)
             VALUES ('youtube', 'Something Else', 'benny blanco and 2 more', 'saved',
                     'aaaaaaaaaaa', 'https://www.youtube.com/watch?v=aaaaaaaaaaa',
                     'benny blanco and 2 more', 1)
             RETURNING id",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        save(&pool, "benny blanco and 2 more", "benny blanco and 2 more").await;

        credit(&pool, "benny blanco, Selena Gomez, Becky G", "benny blanco").await;

        let (artist, _) = read(&pool, other).await;
        assert_eq!(artist.as_deref(), Some("benny blanco and 2 more"));
    }
}
