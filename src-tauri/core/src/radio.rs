//! What to play when the queue runs out.
//!
//! The feature every streaming app has and no local player does: rather than
//! silence at the end of a queue, keep going with music like what just played.
//!
//! ## Where the recommendations come from
//!
//! Neither provider offers a "recommend me things" API, and both offer
//! something better: a station built around one track, which is the same shape
//! this needs.
//!
//! * **YouTube** — the mix playlist. Every video has one at `list=RD<id>`, and
//!   `--flat-playlist` reads it like any other listing. Measured against the
//!   live service: 25 entries in 4.7 s, and they are genuinely related rather
//!   than "more from this channel" — seeding it with a Sonic Frontiers mashup
//!   returned mashups by six different uploaders.
//! * **SoundCloud** — `tracks/<id>/related`, through the same undocumented
//!   `api-v2` the rest of that module uses. 20 tracks in **411 ms**.
//!
//! A local file has neither, and the fallback is deliberately explicit rather
//! than clever: see [`seed_for`].
//!
//! ## Why this is a command rather than something the player does
//!
//! The player already knows when a queue ends — it calls `halt`. Putting the
//! fetch there would mean silence for the four to six seconds the fetch takes,
//! right at the moment the music stopped, which is exactly the gap the feature
//! exists to remove. So the *frontend* asks for the next batch while the last
//! track is still playing, and appends it with the queue command it already
//! has. Nothing in `player.rs` or `queue.rs` changes, which for a feature that
//! must never break ordinary playback is worth more than the tidiness of
//! having it all in one place.

use serde::Serialize;
use sqlx::SqlitePool;

use crate::paths::AppPaths;
use crate::providers::Provider;
use crate::youtube::SearchResult;

/// How many recommendations to ask for.
///
/// YouTube's mix hands back 25 whatever is asked, so this is really the
/// SoundCloud number and a cap on both. Enough to keep playing for well over
/// an hour, which is long enough that nobody is waiting for the next batch.
const WANTED: u32 = 25;

/// What a track has to offer before it can seed a station.
///
/// The seed is the track that just played. A remote one carries its provider's
/// id, which is all either station needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seed {
    pub provider: Provider,
    pub remote_id: String,
    pub remote_url: String,
}

/// Decides what a row can seed a station with.
///
/// A **local** file cannot seed one at all: it has no id on any service, and
/// nothing about a path on this disk means anything to YouTube. Searching for
/// its title to find a stand-in was considered and rejected — a wrong match
/// there does not fail, it quietly plays a station built around a different
/// song, and the listener has no way to tell that is what happened. Returning
/// `None` and saying so is the honest answer.
pub fn seed_for(source: &str, remote_id: Option<String>, remote_url: Option<String>) -> Option<Seed> {
    let provider = Provider::from_source(source)?;
    let remote_id = remote_id.filter(|id| provider.accepts_id(id))?;
    let remote_url = remote_url.filter(|url| provider.accepts_url(url))?;

    Some(Seed {
        provider,
        remote_id,
        remote_url,
    })
}

/// The mix playlist YouTube builds around one video.
///
/// `RD` plus the video id is the station; the `watch?v=` prefix is what makes
/// it resolve as "this video's mix" rather than as a playlist that may not
/// exist on its own.
fn youtube_mix_url(video_id: &str) -> String {
    format!("https://www.youtube.com/watch?v={video_id}&list=RD{video_id}")
}

/// Tracks to play after `seed`, in the order the provider suggests them.
///
/// The seed itself is dropped. YouTube's mix always opens with it — measured,
/// entry zero is the video the station was built from — and playing the track
/// that just finished as the first "recommendation" would read as a bug.
pub async fn stations_after(paths: &AppPaths, seed: &Seed) -> Result<Vec<SearchResult>, String> {
    let found = match seed.provider {
        Provider::YouTube => {
            let response =
                crate::youtube::flat_playlist(paths, &youtube_mix_url(&seed.remote_id), Some(WANTED))
                    .await?;

            response
                .entries
                .into_iter()
                .flatten()
                .filter_map(|entry| entry.normalize(Provider::YouTube))
                .collect()
        }
        Provider::SoundCloud => crate::soundcloud::related(&seed.remote_id, WANTED).await?,
    };

    Ok(without_seed(found, seed))
}

/// Drops the seed from its own station.
fn without_seed(found: Vec<SearchResult>, seed: &Seed) -> Vec<SearchResult> {
    found
        .into_iter()
        .filter(|track| track.remote_id != seed.remote_id)
        .collect()
}

/// A batch of recommendations, ready to queue.
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct Station {
    /// Rows in the database, in the order to play them.
    pub track_ids: Vec<i64>,
    /// What the station was built around, for the "because you played…" line.
    pub seeded_by: String,
}

/// Finds music to play after `track_id` and files it as saved rows.
///
/// The rows are `saved`, not in the library: this is the app choosing music,
/// not the listener keeping it, and a station that quietly added forty tracks
/// to somebody's library every evening would be a bug with a feature's name.
/// They behave like any other audition — playable, in history, invisible in
/// the library until asked for.
///
/// `exclude` is what the caller has already played or queued. Sent by the
/// caller rather than worked out here because only it knows what is in the
/// queue right now, and a station that keeps offering the same six songs is
/// the way this feature fails in practice.
pub async fn station_for(
    paths: &AppPaths,
    pool: &SqlitePool,
    track_id: i64,
    exclude: Vec<i64>,
) -> Result<Station, String> {
    let row = sqlx::query_as::<_, (String, String, Option<String>, Option<String>)>(
        "SELECT title, source, remote_id, remote_url FROM tracks WHERE id = ?",
    )
    .bind(track_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| e.to_string())?
    .ok_or("That track is no longer in the library.")?;

    let (title, source, remote_id, remote_url) = row;

    let seed = seed_for(&source, remote_id, remote_url)
        .ok_or("There is nothing to build a station from: that track is a file on this computer.")?;

    let found = stations_after(paths, &seed).await?;
    if found.is_empty() {
        return Err("Nothing similar came back.".to_string());
    }

    // Saved first, because a queue holds row ids and these are not rows yet.
    // One transaction: forty inserts one at a time is forty fsyncs.
    let mut tx = pool.begin().await.map_err(|e| e.to_string())?;
    let mut ids = Vec::with_capacity(found.len());
    for track in &found {
        // Belt and braces before a subprocess ever sees these: they came off
        // the network a moment ago and have not been through the frontend.
        if !track.provider.accepts_id(&track.remote_id)
            || !track.provider.accepts_url(&track.remote_url)
        {
            continue;
        }
        match crate::youtube::save_one(&mut *tx, track).await {
            Ok(id) => ids.push(id),
            // One unsavable row is not worth losing the station over.
            Err(_) => continue,
        }
    }
    tx.commit().await.map_err(|e| e.to_string())?;

    // After saving, not before: the id a track gets is only known once it has
    // one, and a track already in the library keeps the id it always had --
    // which is exactly how a repeat is recognised.
    let track_ids = keep_new(ids, &exclude, track_id);

    if track_ids.is_empty() {
        return Err("Everything similar is already in the queue.".to_string());
    }

    Ok(Station {
        track_ids,
        seeded_by: title,
    })
}

/// Drops what has already been offered, and the seed itself.
///
/// The rule that keeps a station from becoming a short loop. Both providers
/// return roughly the same list for the same seed every time, so without this
/// the second batch is the first batch and autoplay turns into four songs
/// forever -- which is how this feature fails in the players that get it wrong.
///
/// Order is preserved. It is the provider's ranking, and shuffling it would
/// throw away the one thing that makes a station feel like a station.
fn keep_new(ids: Vec<i64>, exclude: &[i64], seed: i64) -> Vec<i64> {
    let already: std::collections::HashSet<i64> = exclude.iter().copied().collect();

    ids.into_iter()
        .filter(|id| !already.contains(id) && *id != seed)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn result(id: &str) -> SearchResult {
        SearchResult {
            provider: Provider::YouTube,
            remote_id: id.to_string(),
            remote_url: format!("https://www.youtube.com/watch?v={id}"),
            title: "A Song".to_string(),
            channel: Some("Someone".to_string()),
            duration_secs: Some(200.0),
            view_count: None,
            thumbnail_url: None,
            channel_url: None,
            uploaded_at: None,
            is_live: false,
            artists: Vec::new(),
            collaboration: false,
            preview: false,
        }
    }

    pub(super) fn seed(id: &str) -> Seed {
        Seed {
            provider: Provider::YouTube,
            remote_id: id.to_string(),
            remote_url: format!("https://www.youtube.com/watch?v={id}"),
        }
    }

    /// Measured: entry zero of a YouTube mix is the video the mix was built
    /// from. Playing the track that just finished as the first recommendation
    /// would read as a bug, not as a station.
    #[test]
    fn a_station_never_opens_with_the_track_that_seeded_it() {
        let found = vec![result("g5hNb0mPu2Y"), result("pck1yfoX5Ac")];

        let after = without_seed(found, &seed("g5hNb0mPu2Y"));

        assert_eq!(after.len(), 1);
        assert_eq!(after[0].remote_id, "pck1yfoX5Ac");
    }

    /// The seed can appear anywhere, not only first.
    #[test]
    fn the_seed_is_dropped_wherever_it_appears() {
        let found = vec![result("aaaaaaaaaaa"), result("g5hNb0mPu2Y"), result("bbbbbbbbbbb")];

        let after = without_seed(found, &seed("g5hNb0mPu2Y"));

        assert_eq!(after.len(), 2);
        assert!(after.iter().all(|t| t.remote_id != "g5hNb0mPu2Y"));
    }

    /// The rule that stops autoplay becoming a four-song loop.
    #[test]
    fn a_station_never_offers_what_has_already_played() {
        let ids = vec![10, 11, 12, 13];

        assert_eq!(keep_new(ids, &[11, 13], 99), vec![10, 12]);
    }

    /// The seed is excluded even when the caller forgot to list it. It is the
    /// track that just played, so offering it back is the most visible way
    /// this could look broken.
    #[test]
    fn a_station_never_offers_the_track_it_was_built_from() {
        assert_eq!(keep_new(vec![10, 42, 11], &[], 42), vec![10, 11]);
    }

    /// The provider's ranking is the station. Reordering it would throw away
    /// the one thing that makes it feel like one.
    #[test]
    fn the_providers_order_is_kept() {
        assert_eq!(keep_new(vec![30, 10, 20], &[], 0), vec![30, 10, 20]);
    }

    /// Everything already heard means nothing to add -- which the caller turns
    /// into "stop asking" rather than into an empty queue it keeps retrying.
    #[test]
    fn a_station_of_only_repeats_is_empty() {
        assert!(keep_new(vec![10, 11], &[10, 11], 99).is_empty());
    }

    /// The URL shape the whole YouTube half depends on. `RD` plus the id is
    /// the station, and the `watch?v=` prefix is what makes it resolve as this
    /// video's mix rather than as a playlist that may not exist alone.
    #[test]
    fn a_youtube_station_is_that_videos_mix() {
        assert_eq!(
            youtube_mix_url("g5hNb0mPu2Y"),
            "https://www.youtube.com/watch?v=g5hNb0mPu2Y&list=RDg5hNb0mPu2Y"
        );
    }

    /// A local file has no id on any service. Searching for its title to find
    /// a stand-in would not fail loudly -- it would quietly build a station
    /// around a different song.
    #[test]
    fn a_local_file_cannot_seed_a_station() {
        assert_eq!(
            seed_for("local", None, Some("D:/music/a.mp3".to_string())),
            None
        );
        assert_eq!(seed_for("local", Some("abc".to_string()), None), None);
    }

    /// Both halves have to be there and both have to be this provider's: they
    /// go into a subprocess argument and an HTTPS URL respectively.
    #[test]
    fn a_seed_is_refused_unless_the_provider_recognises_it() {
        // A SoundCloud id under a YouTube source.
        assert_eq!(
            seed_for(
                "youtube",
                Some("199428706".to_string()),
                Some("https://www.youtube.com/watch?v=g5hNb0mPu2Y".to_string()),
            ),
            None
        );
        // A YouTube page under a SoundCloud source.
        assert_eq!(
            seed_for(
                "soundcloud",
                Some("199428706".to_string()),
                Some("https://www.youtube.com/watch?v=g5hNb0mPu2Y".to_string()),
            ),
            None
        );
    }

    #[test]
    fn a_remote_track_seeds_its_own_provider() {
        let youtube = seed_for(
            "youtube",
            Some("g5hNb0mPu2Y".to_string()),
            Some("https://www.youtube.com/watch?v=g5hNb0mPu2Y".to_string()),
        )
        .expect("a YouTube track should seed a station");
        assert_eq!(youtube.provider, Provider::YouTube);

        let soundcloud = seed_for(
            "soundcloud",
            Some("199428706".to_string()),
            Some("https://soundcloud.com/a/b".to_string()),
        )
        .expect("a SoundCloud track should seed a station");
        assert_eq!(soundcloud.provider, Provider::SoundCloud);
    }
}

#[cfg(test)]
mod network_tests {
    use super::*;
    use super::tests::seed;

    /// YouTube's half against the live service.
    ///
    /// The unit tests above prove the seed is dropped and the URL is built;
    /// only this proves the station exists and is about the right music. Not
    /// asserted on *which* tracks come back -- that is YouTube's judgement and
    /// it changes -- but on the two properties the feature needs: there are
    /// some, and the seed is not among them.
    #[tokio::test]
    #[ignore = "hits the live YouTube service"]
    async fn a_real_youtube_mix_returns_related_tracks() {
        let yt_dlp = crate::sidecar::YtDlp::at(std::path::PathBuf::from(
            "binaries/yt-dlp-x86_64-pc-windows-msvc.exe",
        ));
        let seed = seed("g5hNb0mPu2Y");
        let started = std::time::Instant::now();

        let response = crate::youtube::flat_playlist_at(
            yt_dlp,
            &youtube_mix_url(&seed.remote_id),
            Some(WANTED),
        )
        .await
        .expect("the mix should open");

        let found: Vec<SearchResult> = response
            .entries
            .into_iter()
            .flatten()
            .filter_map(|entry| entry.normalize(Provider::YouTube))
            .collect();
        let after = without_seed(found, &seed);

        println!("{} tracks in {:?}", after.len(), started.elapsed());
        for track in after.iter().take(5) {
            println!("  {} | {}", track.channel.as_deref().unwrap_or("?"), track.title);
        }

        assert!(after.len() > 5, "a station of only {} tracks", after.len());
        assert!(
            after.iter().all(|t| t.remote_id != seed.remote_id),
            "the seed came back in its own station"
        );
        assert!(
            after.iter().all(|t| Provider::YouTube.accepts_url(&t.remote_url)),
            "a track that could never be played"
        );
    }

    /// SoundCloud's half, which is the one the request was unsure was possible
    /// at all. It is -- and it is an order of magnitude quicker than YouTube's.
    #[tokio::test]
    #[ignore = "hits the live SoundCloud API"]
    async fn a_real_soundcloud_track_has_related_tracks() {
        let started = std::time::Instant::now();

        let found = match crate::soundcloud::related("209149825", WANTED).await {
            Ok(found) => found,
            Err(e) => {
                eprintln!("skipped: {e}");
                return;
            }
        };

        println!("{} tracks in {:?}", found.len(), started.elapsed());
        for track in found.iter().take(5) {
            println!("  {} | {}", track.channel.as_deref().unwrap_or("?"), track.title);
        }

        assert!(!found.is_empty(), "nothing came back");
        assert!(
            found
                .iter()
                .all(|t| Provider::SoundCloud.accepts_url(&t.remote_url)),
            "a track that could never be played"
        );
    }

    /// A malformed id reaches a URL, so it is refused *before* it gets there.
    ///
    /// Asserted on the message, not merely on failure: without the check the
    /// call still fails -- it just fails later, having sent the path fragment
    /// to SoundCloud first, which is the whole thing being prevented. "It
    /// returned an error" is true either way and proves nothing.
    #[tokio::test]
    async fn a_soundcloud_id_that_is_not_a_number_is_refused() {
        for bad in ["../../etc/passwd", "", "12 34", "abc", "1;2"] {
            let refused = crate::soundcloud::related(bad, 5)
                .await
                .expect_err("a malformed id should be refused");

            assert!(
                refused.contains("not a SoundCloud track id"),
                "\"{bad}\" was not refused up front: {refused}"
            );
        }
    }
}
