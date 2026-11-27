//! Cover art, stored once and shared by everything that points at it.
//!
//! Three sources feed this store -- pictures embedded in a local file's tags,
//! thumbnails fetched from a provider, and images the user picks for a
//! playlist -- and they all land in the same place under the same rules.
//!
//! Entries are content-addressed: the key is a hash of the *source* bytes, so
//! an album whose twelve tracks embed the same cover stores it once and pays
//! the decode once. Hashing the source rather than the normalised output is
//! what makes that dedupe happen before the expensive work rather than after.
//!
//! Nothing here is authoritative. Every entry can be deleted and regenerated
//! from the file or URL it came from, which is why sweeping orphans is safe
//! and why a failure to store one is never worth failing the caller for.

use std::collections::HashSet;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use image::codecs::jpeg::JpegEncoder;
use sha2::{Digest, Sha256};
use sqlx::Row;

use crate::events::{AppEvent, Events};
use crate::paths::AppPaths;

/// The longest edge of a stored cover, in pixels.
///
/// Sized for the largest place one is drawn: the fullscreen hero and the song
/// details panel, where a 600px cap was visibly soft. 1400 is the largest copy
/// Google serves of a YouTube Music cover (measured: `s0` answers 1400), and
/// still far under the 3000x3000 originals tags routinely embed; keeping those
/// would mean decoding nine megapixels to paint forty pixels every time a row
/// scrolls past.
const MAX_EDGE: u32 = 1400;

/// Quality of the stored JPEG.
///
/// 82 is the usual point where artefacts stop being visible on photographic
/// content. Album art is photographic often enough that going lower shows.
const QUALITY: u8 = 82;

/// Refuses absurd input before handing it to a decoder.
///
/// A malformed or hostile image can claim enormous dimensions in its header
/// and have the decoder allocate for them. 64 MB is far above any real cover
/// and far below anything that would matter.
const MAX_SOURCE_BYTES: usize = 64 * 1024 * 1024;

#[derive(Clone)]
pub struct CoverStore {
    dir: PathBuf,
    /// Tracks whose stored cover has been offered an upgrade this session.
    /// Shared by every clone, so the fullscreen hero and the details panel
    /// asking for the same track cost one download between them.
    upgraded: Arc<Mutex<HashSet<i64>>>,
}

impl CoverStore {
    pub fn new(dir: PathBuf) -> Self {
        Self {
            dir,
            upgraded: Arc::default(),
        }
    }

    /// Whether this is the first upgrade asked for `track_id` this session.
    ///
    /// Claimed before the fetch rather than after it, so a second ask while
    /// the first is still downloading is turned away too. A failed attempt
    /// is not retried until the next launch: offline, every reopening of
    /// fullscreen would otherwise spawn ffmpeg to fail again.
    pub fn first_upgrade(&self, track_id: i64) -> bool {
        self.upgraded
            .lock()
            .map(|mut seen| seen.insert(track_id))
            .unwrap_or(false)
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// The file a key names. Not guaranteed to exist.
    pub fn path(&self, key: &str) -> PathBuf {
        self.dir.join(key)
    }

    /// Stores an image, returning the key that names it.
    ///
    /// Cheap to call repeatedly with the same bytes: the hash is computed
    /// first and an existing entry short-circuits before anything is decoded.
    pub fn store(&self, bytes: &[u8]) -> Result<String, String> {
        if bytes.is_empty() {
            return Err("That image is empty.".to_string());
        }
        if bytes.len() > MAX_SOURCE_BYTES {
            return Err("That image is too large.".to_string());
        }

        let key = key_for(bytes);
        let path = self.path(&key);

        // The dedupe. Twelve tracks sharing an album cover reach this line
        // twelve times and decode once.
        if path.exists() {
            return Ok(key);
        }

        let jpeg = normalise(bytes)?;

        std::fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;

        // Written beside the target and renamed, so a crash or a second writer
        // cannot leave a half-written JPEG that `exists()` would then accept
        // forever. Rename is atomic on both filesystems this ships to.
        let temp = self.dir.join(format!("{key}.part"));
        std::fs::write(&temp, &jpeg).map_err(|e| e.to_string())?;
        match std::fs::rename(&temp, &path) {
            Ok(()) => {}
            Err(e) => {
                let _ = std::fs::remove_file(&temp);
                // Losing the race is success: the other writer stored the same
                // bytes, because the name is derived from them.
                if !path.exists() {
                    return Err(e.to_string());
                }
            }
        }

        Ok(key)
    }

    /// Deletes every entry no longer referenced.
    ///
    /// Returns how many went. Called after a scan, when the set of live keys
    /// has just been recomputed anyway -- doing it on a timer would mean
    /// holding that set somewhere or rebuilding it for no reason.
    pub fn sweep(&self, keep: &HashSet<String>) -> usize {
        let Ok(entries) = std::fs::read_dir(&self.dir) else {
            return 0;
        };

        let mut removed = 0;
        for entry in entries.flatten() {
            // Subdirectories are not covers and are not swept. `generated`
            // holds the placeholder art the media panel falls back to, keyed
            // by the track's text rather than by content -- nothing in the
            // database references it, so a sweep by key would take all of it
            // every time. This survived before only because `remove_file`
            // happens to fail on a directory, which is not a rule anyone
            // should have to know.
            if entry.path().is_dir() {
                continue;
            }

            let name = entry.file_name();
            let Some(name) = name.to_str() else { continue };

            // `.part` files are interrupted writes, and no live key ends in
            // one -- so this also cleans up after a crash mid-store.
            if keep.contains(name) {
                continue;
            }
            if std::fs::remove_file(entry.path()).is_ok() {
                removed += 1;
            }
        }
        removed
    }
}

/// The filename for some bytes.
///
/// Truncated to 32 hex characters -- 128 bits, where a collision across a
/// library of any imaginable size remains impossible. The extension is always
/// `.jpg` because the stored form always is, whatever arrived.
fn key_for(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut key = String::with_capacity(36);
    for byte in &digest[..16] {
        key.push_str(&format!("{byte:02x}"));
    }
    key.push_str(".jpg");
    key
}

/// Decodes, shrinks and re-encodes as JPEG.
///
/// Always re-encodes, even when the source is already a small JPEG. The point
/// is that every entry in the store is known to be one decodable format at one
/// bounded size -- a store that sometimes holds a 12 MB PNG is a store whose
/// cost nobody can reason about.
fn normalise(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let image = image::load_from_memory(bytes)
        .map_err(|e| format!("That image could not be read: {e}"))?;

    // `thumbnail` rather than `resize`: it is markedly faster and the
    // difference is invisible on the way down to `MAX_EDGE`.
    let shrunk = if image.width() > MAX_EDGE || image.height() > MAX_EDGE {
        image.thumbnail(MAX_EDGE, MAX_EDGE)
    } else {
        image
    };

    // JPEG has no alpha channel. Flattening to RGB first is what stops a
    // transparent PNG encoding as noise.
    let rgb = shrunk.to_rgb8();

    let mut out = Cursor::new(Vec::new());
    JpegEncoder::new_with_quality(&mut out, QUALITY)
        .encode_image(&rgb)
        .map_err(|e| format!("That image could not be converted: {e}"))?;

    Ok(out.into_inner())
}

// --- Commands ---------------------------------------------------------------

/// Where cover files live, so the frontend can build asset URLs itself.
///
/// One call at startup rather than one per image: the alternative is an IPC
/// round trip for every row in a list, which is the thing the asset protocol
/// exists to avoid.
pub fn cover_dir(covers: &CoverStore) -> String {
    covers.dir().to_string_lossy().to_string()
}

/// Gives a playlist artwork from a file the user picked.
///
/// The file is *copied* into the store, not referenced. A path into the user's
/// pictures folder would break the first time they moved the file, and would
/// sit outside the asset protocol's scope, so the webview could not load it
/// even while it existed.
pub async fn set_playlist_cover(
    pool: &sqlx::SqlitePool,
    covers: &CoverStore,
    playlist_id: i64,
    path: String,
) -> Result<(), String> {
    let store = covers.clone();
    let key = crate::runtime::spawn_blocking(move || {
        let bytes = std::fs::read(&path).map_err(|e| format!("Could not read that file: {e}"))?;
        store.store(&bytes)
    })
    .await
    .map_err(|e| e.to_string())??;

    let outcome = sqlx::query("UPDATE playlists SET cover_key = ? WHERE id = ?")
        .bind(&key)
        .bind(playlist_id)
        .execute(pool)
        .await
        .map_err(|e| e.to_string())?;

    if outcome.rows_affected() == 0 {
        return Err("That playlist no longer exists.".to_string());
    }

    Ok(())
}

/// Drops a playlist's artwork, falling back to the generated kind.
///
/// The file itself is left for the next sweep rather than deleted here: another
/// playlist or track may point at the same key, because the key is a hash of
/// the image and identical images share one.
pub async fn clear_playlist_cover(pool: &sqlx::SqlitePool, playlist_id: i64) -> Result<(), String> {
    sqlx::query("UPDATE playlists SET cover_key = NULL WHERE id = ?")
        .bind(playlist_id)
        .execute(pool)
        .await
        .map_err(|e| e.to_string())?;

    Ok(())
}

/// Fetches a provider thumbnail into the store, through ffmpeg.
///
/// ffmpeg rather than an HTTP client because it is already how everything else
/// in this app reaches the network, and because a remote track cannot play
/// without it anyway -- so this adds no requirement that streaming did not
/// already impose. It decodes to PNG so the only lossy step is our own JPEG
/// encode, rather than re-compressing an already-compressed thumbnail.
pub async fn fetch_remote_cover(
    ffmpeg: PathBuf,
    url: String,
    covers: CoverStore,
) -> Result<String, String> {
    let output = crate::runtime::spawn_blocking(move || {
        crate::sidecar::quiet(&mut std::process::Command::new(&ffmpeg))
            .arg("-hide_banner")
            .args(["-loglevel", "error"])
            .args(["-reconnect", "1"])
            .args(["-reconnect_delay_max", "5"])
            // Name the input demuxer instead of letting ffmpeg guess from the
            // URL. Left to itself it reads the extension, and a SoundCloud
            // thumbnail ends in a literal `.jpg`, which selects `image2` -- the
            // *file sequence* demuxer. Over HTTP that yields a stream whose
            // size it cannot determine, so the decode produces no frame and the
            // cover silently never appears.
            //
            // YouTube escaped this only by accident: its thumbnails carry a
            // query string, so there is no extension to misread and ffmpeg
            // probes the content instead. Being explicit makes both providers
            // take the same path rather than leaving one of them to luck.
            .args(["-f", "image2pipe"])
            .arg("-i")
            .arg(&url)
            // One frame, as PNG, to stdout. `image2pipe` is the muxer that
            // does not insist on a filename with a sequence pattern in it.
            .args(["-frames:v", "1", "-f", "image2pipe", "-c:v", "png"])
            .arg("-")
            .output()
    })
    .await
    .map_err(|e| format!("cover task failed: {e}"))?
    .map_err(|e| format!("Could not start ffmpeg: {e}"))?;

    if !output.status.success() || output.stdout.is_empty() {
        return Err(format!(
            "ffmpeg could not fetch that image: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }

    let store = covers;
    let bytes = output.stdout;
    crate::runtime::spawn_blocking(move || store.store(&bytes))
        .await
        .map_err(|e| e.to_string())?
}

/// What a saved track asks Google's image host for, in pixels: the largest it
/// serves (`s0` answers 1400 too).
const GOOGLE_LARGE: u32 = 1400;

/// SoundCloud's largest fixed size, tried after the uploaded original.
const SOUNDCLOUD_LARGE: &str = "t500x500";

/// The uploaded artwork, at whatever size it was uploaded. Its extension is
/// not in the thumbnail's URL and the wrong one is a 404, not a redirect
/// (measured), so both are tried; JPEG first, as most uploads are.
const SOUNDCLOUD_ORIGINALS: [&str; 2] = ["original.jpg", "original.png"];

/// YouTube's missing-image placeholder, which it can serve in place of a
/// larger copy it does not have.
const PLACEHOLDER: (u32, u32) = (120, 90);

/// Larger copies of a provider thumbnail, best first, ending with the URL itself.
///
/// A search keeps the thumbnail a list needs, which is soft once a stored
/// cover fills the fullscreen hero or the details panel. Every provider here
/// serves bigger copies of the same image at a predictable address, so the
/// stored copy asks for those and falls back down the list when one does not
/// exist.
///
/// Mirrors `largeArtCandidates` in `src/lib/large-art.ts`, which does the same
/// for what the frontend draws straight from the URL.
pub(crate) fn large_variants(url: &str) -> Vec<String> {
    let mut variants = Vec::new();

    if let Ok(parsed) = url::Url::parse(url) {
        let host = parsed.host_str().unwrap_or_default();
        if host.ends_with("googleusercontent.com") || host.ends_with("ggpht.com") {
            variants.extend(google_sized(url));
        } else if host.ends_with("sndcdn.com") {
            variants.extend(soundcloud_sized(url));
        } else if is_video_thumbnail_host(host) {
            // `/vi/<id>/hqdefault.jpg?sqp=…` or `/vi_webp/<id>/…`. maxres is
            // missing for many videos, so sd and hq follow it.
            if let Some(id) = video_id(parsed.path()) {
                for name in ["maxresdefault", "sddefault", "hqdefault"] {
                    variants.push(format!("https://i.ytimg.com/vi/{id}/{name}.jpg"));
                }
            }
        }
    }

    variants.push(url.to_string());

    let mut seen = HashSet::new();
    variants.retain(|variant| seen.insert(variant.clone()));
    variants
}

/// `…=w120-h120-l90-rj` or `…=s120` with the size fields enlarged, flags kept.
fn google_sized(url: &str) -> Option<String> {
    let (base, params) = url.rsplit_once('=')?;
    let mut changed = false;
    let sized: Vec<String> = params
        .split('-')
        .map(|part| match part.split_at_checked(1) {
            Some((field @ ("w" | "h" | "s"), digits))
                if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) =>
            {
                changed = true;
                format!("{field}{GOOGLE_LARGE}")
            }
            _ => part.to_string(),
        })
        .collect();

    changed.then(|| format!("{base}={}", sized.join("-")))
}

/// `-large.jpg`, `-t300x300.png` and the other sized names SoundCloud uses,
/// rewritten to the uploaded original, then to the largest fixed size. The
/// first such name in the URL wins.
fn soundcloud_sized(url: &str) -> Vec<String> {
    url.match_indices('-')
        .find_map(|(at, _)| {
            let rest = &url[at + 1..];
            let token = soundcloud_size_len(rest)?;
            let after_dot = rest[token..].strip_prefix('.')?;
            let ext = ["jpg", "jpeg", "png"]
                .into_iter()
                .find(|ext| after_dot.starts_with(ext))?;
            let (head, tail) = (&url[..at], &url[at + 1 + token + 1 + ext.len()..]);
            let mut sized: Vec<String> = SOUNDCLOUD_ORIGINALS
                .iter()
                .map(|original| format!("{head}-{original}{tail}"))
                .collect();
            sized.push(format!("{head}-{SOUNDCLOUD_LARGE}.{ext}{tail}"));
            Some(sized)
        })
        .unwrap_or_default()
}

/// Length of the size name `rest` starts with: one of the named sizes, or
/// `t<digits>x<digits>`.
fn soundcloud_size_len(rest: &str) -> Option<usize> {
    for name in ["large", "crop", "small", "tiny", "badge", "mini"] {
        if rest.starts_with(name) {
            return Some(name.len());
        }
    }

    let digits = |s: &str| s.bytes().take_while(u8::is_ascii_digit).count();
    let width = rest.strip_prefix('t')?;
    let width_len = digits(width);
    if width_len == 0 {
        return None;
    }
    let height = width[width_len..].strip_prefix('x')?;
    let height_len = digits(height);
    (height_len > 0).then_some(1 + width_len + 1 + height_len)
}

/// `i.ytimg.com` or one of its numbered mirrors, `i9.ytimg.com`.
fn is_video_thumbnail_host(host: &str) -> bool {
    let Some(prefix) = host.strip_suffix(".ytimg.com") else {
        return false;
    };
    match prefix.as_bytes() {
        [b'i'] => true,
        [b'i', digit] => digit.is_ascii_digit(),
        _ => false,
    }
}

/// The video id in `/vi/<id>/…` or `/vi_webp/<id>/…`.
fn video_id(path: &str) -> Option<&str> {
    let rest = path
        .strip_prefix("/vi/")
        .or_else(|| path.strip_prefix("/vi_webp/"))?;
    let (id, _) = rest.split_once('/')?;
    (!id.is_empty()).then_some(id)
}

/// Whether a stored cover is YouTube's missing-image placeholder.
///
/// Read from the stored file's header, which is cheap; normalising never
/// touches an image that small, so its size survives the store.
fn is_placeholder(covers: &CoverStore, key: &str) -> bool {
    image::image_dimensions(covers.path(key)).is_ok_and(|size| size == PLACEHOLDER)
}

/// The longest edge of a stored cover, read from its header; `None` when the
/// file is missing or unreadable.
fn longest_edge(covers: &CoverStore, key: &str) -> Option<u32> {
    image::image_dimensions(covers.path(key))
        .ok()
        .map(|(width, height)| width.max(height))
}

/// The announcement that a track's artwork has landed.
///
/// Lives here rather than with the provider search that used to own it: the
/// fetch is no longer part of finding a track, it is part of keeping one, and
/// keeping happens in places that know nothing about searching.
#[derive(Debug, Clone, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct CoverReady {
    pub track_id: i64,
    pub cover_key: String,
}

/// Stores a remote track's artwork, if it has none yet.
///
/// Called when a track is **kept** -- filed in the library, or downloaded --
/// and deliberately not when one is merely auditioned. A preview already shows
/// the provider's thumbnail straight from its URL, which the webview is
/// allowed to load and which costs nothing to hold; a *stored* copy only earns
/// its disk once the track has to survive being offline.
///
/// Every failure here is silent by design. It runs detached from the gesture
/// that triggered it, that gesture has already succeeded, and a missing
/// picture is not worth a toast over a track that is otherwise fine.
/// The URL worth fetching for a row, if any.
///
/// Split out because both answers are easy to get wrong in a way nothing would
/// notice: fetching again for a row that already has a key costs a process and
/// a download to arrive at the identical content-addressed name, and fetching
/// for a row with no thumbnail URL spawns ffmpeg to fail.
fn fetch_wanted(cover_key: Option<&str>, thumbnail_url: Option<&str>) -> Option<String> {
    if cover_key.is_some() {
        return None;
    }

    // A URL that is present but empty is the same as absent. SQLite is happy
    // to hold `''`, and ffmpeg would be asked to open nothing.
    thumbnail_url
        .map(str::trim)
        .filter(|url| !url.is_empty())
        .map(str::to_string)
}

pub async fn ensure_for_track(
    paths: AppPaths,
    events: Events,
    pool: sqlx::SqlitePool,
    covers: CoverStore,
    track_id: i64,
) {
    let row = sqlx::query("SELECT cover_key, remote_thumbnail_url FROM tracks WHERE id = ?")
        .bind(track_id)
        .fetch_optional(&pool)
        .await;

    let Ok(Some(row)) = row else {
        return;
    };

    let Some(url) = fetch_wanted(
        row.get::<Option<String>, _>("cover_key").as_deref(),
        row.get::<Option<String>, _>("remote_thumbnail_url").as_deref(),
    ) else {
        return;
    };

    let Ok(ffmpeg) = crate::sidecar::resolve(&paths, crate::sidecar::Tool::Ffmpeg) else {
        return;
    };

    let key = match fetch_largest(ffmpeg.path.clone(), &covers, &url).await {
        Ok(key) => key,
        Err(failure) => {
            eprintln!("cover art skipped for track {track_id}: {failure}");
            return;
        }
    };

    if sqlx::query("UPDATE tracks SET cover_key = ? WHERE id = ?")
        .bind(&key)
        .bind(track_id)
        .execute(&pool)
        .await
        .is_err()
    {
        return;
    }

    events.emit(AppEvent::CoverReady(CoverReady {
        track_id,
        cover_key: key,
    }));
}

/// Fetches the largest copy of a thumbnail the provider has into the store.
///
/// Largest first. A copy the provider does not have fails the fetch (a
/// missing YouTube maxres is a 404) or comes back as the placeholder, and
/// either way the next one down is tried. The original URL, last, is kept
/// whatever it is: it is the thumbnail the search already chose.
async fn fetch_largest(ffmpeg: PathBuf, covers: &CoverStore, url: &str) -> Result<String, String> {
    let variants = large_variants(url);
    let last = variants.len() - 1;
    let mut failure = String::new();
    for (index, variant) in variants.into_iter().enumerate() {
        match fetch_remote_cover(ffmpeg.clone(), variant, covers.clone()).await {
            Ok(key) if index < last && is_placeholder(covers, &key) => {
                failure = "the larger copy was only a placeholder".to_string();
            }
            Ok(key) => return Ok(key),
            Err(e) => failure = e,
        }
    }
    Err(failure)
}

/// The thumbnail URL worth fetching to upgrade a row's stored cover, if any.
///
/// Only a cover that came from that thumbnail is ever replaced. A track's
/// `cover_key` has two writers: the scanner, which stores the picture
/// embedded in a local file (`source = 'local'` rows only), and
/// [`ensure_for_track`], which stores a provider row's thumbnail. Nothing lets
/// the user pick a track's cover -- `TrackEdit` carries title, artist and
/// album only -- so a provider row's stored cover is always its thumbnail and
/// a local row's is always the file's own.
fn upgrade_wanted(
    source: &str,
    cover_key: Option<&str>,
    thumbnail_url: Option<&str>,
) -> Option<String> {
    if source == "local" || cover_key.is_none() {
        return None;
    }
    thumbnail_url
        .map(str::trim)
        .filter(|url| !url.is_empty())
        .map(str::to_string)
}

/// Whether a fetched cover replaces the stored one: only when its longest
/// edge is strictly larger. A stored file that is gone loses to anything
/// readable; an unreadable fetch never wins.
fn is_sharper(stored: Option<u32>, fetched: Option<u32>) -> bool {
    match (stored, fetched) {
        (_, None) => false,
        (None, Some(_)) => true,
        (Some(stored), Some(fetched)) => fetched > stored,
    }
}

/// Replaces a saved track's stored cover with the provider's larger copy.
///
/// Asked for by the large views (fullscreen, the details panel), which show
/// the stored cover until this lands. Covers stored before the larger copies
/// were fetched are 600px at most, and the stored copy is the one drawn,
/// offline included, so the upgrade has to be stored too. Once per track per
/// session, see [`CoverStore::first_upgrade`].
///
/// Returns the new key when the cover was replaced, after announcing it with
/// [`CoverReady`]. Every failure is silent, as in [`ensure_for_track`]: the
/// stored cover is still there and still fine.
pub async fn upgrade_for_track(
    paths: AppPaths,
    events: Events,
    pool: sqlx::SqlitePool,
    covers: CoverStore,
    track_id: i64,
) -> Option<String> {
    if !covers.first_upgrade(track_id) {
        return None;
    }

    let row = sqlx::query("SELECT source, cover_key, remote_thumbnail_url FROM tracks WHERE id = ?")
        .bind(track_id)
        .fetch_optional(&pool)
        .await
        .ok()??;

    let stored: String = row.get::<Option<String>, _>("cover_key")?;
    let url = upgrade_wanted(
        row.get::<String, _>("source").as_str(),
        Some(&stored),
        row.get::<Option<String>, _>("remote_thumbnail_url").as_deref(),
    )?;

    // Already as large as the store keeps: nothing to download.
    let stored_edge = longest_edge(&covers, &stored);
    if stored_edge.is_some_and(|edge| edge >= MAX_EDGE) {
        return None;
    }

    let ffmpeg = crate::sidecar::resolve(&paths, crate::sidecar::Tool::Ffmpeg).ok()?;
    let key = match fetch_largest(ffmpeg.path.clone(), &covers, &url).await {
        Ok(key) => key,
        Err(failure) => {
            eprintln!("cover upgrade skipped for track {track_id}: {failure}");
            return None;
        }
    };

    // A copy no larger is left as an orphan for the next sweep.
    if !is_sharper(stored_edge, longest_edge(&covers, &key)) {
        return None;
    }

    // Guarded on the key read above, so a cover written meanwhile is kept.
    let outcome = sqlx::query("UPDATE tracks SET cover_key = ? WHERE id = ? AND cover_key = ?")
        .bind(&key)
        .bind(track_id)
        .bind(&stored)
        .execute(&pool)
        .await;
    match outcome {
        Ok(done) if done.rows_affected() == 1 => {}
        Ok(_) => return None,
        Err(e) => {
            eprintln!("cover upgrade not saved for track {track_id}: {e}");
            return None;
        }
    }

    events.emit(AppEvent::CoverReady(CoverReady {
        track_id,
        cover_key: key.clone(),
    }));
    Some(key)
}

/// Spawns [`ensure_for_track`], so keeping a track never waits on a picture.
///
/// The row is complete and usable the moment the caller returns; the artwork
/// arrives later and announces itself.
pub fn ensure_for_track_detached(
    paths: &AppPaths,
    events: &Events,
    pool: &sqlx::SqlitePool,
    covers: &CoverStore,
    track_id: i64,
) {
    let paths = paths.clone();
    let events = events.clone();
    let pool = pool.clone();
    let covers = covers.clone();

    crate::runtime::spawn(async move {
        ensure_for_track(paths, events, pool, covers, track_id).await;
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageFormat, RgbImage};

    /// Serves `body` once, at a URL ending in `.jpg`, and returns that URL.
    ///
    /// Both halves matter. The bug this guards needed a real HTTP source *and*
    /// a path ffmpeg would read an extension from: given `.jpg` it selects the
    /// `image2` file-sequence demuxer, which cannot size a single image over
    /// HTTP. A local file reproduces nothing, and neither does an HTTP URL
    /// carrying a query string -- which is exactly why YouTube worked while
    /// SoundCloud did not.
    fn serve_one_jpeg(body: Vec<u8>) -> String {
        use std::io::{Read, Write};
        use std::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").expect("a local port");
        let port = listener.local_addr().unwrap().port();

        std::thread::spawn(move || {
            let Ok((mut stream, _)) = listener.accept() else {
                return;
            };
            // Read the request line so the client is not writing into a closed
            // socket; the content is irrelevant, only that it is drained.
            let mut scratch = [0u8; 1024];
            let _ = stream.read(&mut scratch);

            let header = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: image/jpeg\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(header.as_bytes());
            let _ = stream.write_all(&body);
            let _ = stream.flush();
        });

        format!("http://127.0.0.1:{port}/artwork.jpg")
    }

    fn jpeg(width: u32, height: u32) -> Vec<u8> {
        let mut buffer = RgbImage::new(width, height);
        for (x, y, pixel) in buffer.enumerate_pixels_mut() {
            *pixel = image::Rgb([(x % 256) as u8, (y % 256) as u8, 200]);
        }
        let mut out = Cursor::new(Vec::new());
        image::DynamicImage::ImageRgb8(buffer)
            .write_to(&mut out, ImageFormat::Jpeg)
            .unwrap();
        out.into_inner()
    }

    /// Covers the fetch path end to end: HTTP in, a key on disk out.
    ///
    /// NOT a regression test for the SoundCloud bug, though it was written as
    /// one. Checked by reverting the `-f image2pipe` fix and re-running: this
    /// still passed, so it does not reproduce the failure. Whatever the real
    /// difference is, a locally served baseline JPEG does not have it -- the
    /// SoundCloud image was checked and is baseline too, so that is not it.
    ///
    /// The fix rests on measurement against the live URLs instead: SoundCloud
    /// returned 0 bytes before and 138,248 after, while YouTube returned an
    /// identical 132,754 both ways. Left here for the coverage it does give,
    /// and labelled so nobody trusts it for more than that.
    #[tokio::test]
    async fn a_thumbnail_url_is_fetched_and_stored() {
        let Some(ffmpeg) = which_ffmpeg() else {
            eprintln!("SKIP: ffmpeg is not available");
            return;
        };

        let dir = std::env::temp_dir().join(format!("music-app-sc-cover-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let store = CoverStore::new(dir.clone());

        let url = serve_one_jpeg(jpeg(300, 300));
        let key = fetch_remote_cover(ffmpeg, url, store)
            .await
            .expect("a .jpg URL served over HTTP must yield a cover");

        assert!(
            dir.join(&key).is_file(),
            "the stored cover {key} should exist on disk"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    // The cases below are the ones `src/lib/large-art.test.ts` pins for the
    // frontend half, so both sides ask for the same addresses.

    #[test]
    fn a_youtube_music_cover_is_asked_for_at_1400px_flags_kept() {
        let url = "https://lh3.googleusercontent.com/abc=w544-h544-l90-rj";
        assert_eq!(
            large_variants(url),
            ["https://lh3.googleusercontent.com/abc=w1400-h1400-l90-rj", url]
        );
    }

    #[test]
    fn a_square_sized_google_url_is_enlarged_too() {
        let url = "https://yt3.ggpht.com/abc=s88-c-k-c0x00ffffff-no-rj";
        assert_eq!(
            large_variants(url)[0],
            "https://yt3.ggpht.com/abc=s1400-c-k-c0x00ffffff-no-rj"
        );
    }

    #[test]
    fn a_soundcloud_thumbnail_tries_the_original_then_its_500px_copy() {
        // The original's extension is not in the thumbnail's URL, and the
        // wrong one is a 404 rather than a redirect, so both are tried.
        for size in ["large", "t300x300"] {
            let url = format!("https://i1.sndcdn.com/artworks-000123-abc-{size}.jpg");
            assert_eq!(
                large_variants(&url),
                [
                    "https://i1.sndcdn.com/artworks-000123-abc-original.jpg".to_string(),
                    "https://i1.sndcdn.com/artworks-000123-abc-original.png".to_string(),
                    "https://i1.sndcdn.com/artworks-000123-abc-t500x500.jpg".to_string(),
                    url.clone()
                ]
            );
        }
    }

    #[test]
    fn a_soundcloud_original_is_left_as_it_is() {
        let url = "https://i1.sndcdn.com/artworks-000123-abc-original.png";
        assert_eq!(large_variants(url), [url]);
    }

    #[test]
    fn a_youtube_video_thumbnail_falls_back_from_maxres_to_sd_to_hq() {
        let url = "https://i.ytimg.com/vi/dQw4w9WgXcQ/hqdefault.jpg?sqp=-oaymwE&rs=AOn4";
        assert_eq!(
            large_variants(url),
            [
                "https://i.ytimg.com/vi/dQw4w9WgXcQ/maxresdefault.jpg",
                "https://i.ytimg.com/vi/dQw4w9WgXcQ/sddefault.jpg",
                "https://i.ytimg.com/vi/dQw4w9WgXcQ/hqdefault.jpg",
                url,
            ]
        );
    }

    #[test]
    fn a_webp_video_thumbnail_is_found_by_its_id() {
        let url = "https://i9.ytimg.com/vi_webp/dQw4w9WgXcQ/mqdefault.webp";
        assert_eq!(
            large_variants(url)[0],
            "https://i.ytimg.com/vi/dQw4w9WgXcQ/maxresdefault.jpg"
        );
    }

    #[test]
    fn anything_else_is_left_exactly_as_it_is() {
        for url in [
            "asset://localhost/covers/ab12.jpg",
            "https://example.com/cover.jpg",
            "https://lh3.googleusercontent.com/no-size-here",
            "not a url",
        ] {
            assert_eq!(large_variants(url), [url]);
        }
    }

    #[test]
    fn only_the_120x90_placeholder_counts_as_one() {
        let store = store("placeholder");
        let placeholder = store.store(&png(120, 90)).unwrap();
        let square = store.store(&png(120, 120)).unwrap();

        assert!(is_placeholder(&store, &placeholder));
        assert!(!is_placeholder(&store, &square));
        assert!(!is_placeholder(&store, "missing.jpg"));
    }

    /// ffmpeg is optional, so this test reports rather than fails without it.
    fn which_ffmpeg() -> Option<PathBuf> {
        let name = if cfg!(windows) { "ffmpeg.exe" } else { "ffmpeg" };
        std::env::split_paths(&std::env::var_os("PATH")?)
            .map(|dir| dir.join(name))
            .find(|candidate| candidate.is_file())
    }

    fn png(width: u32, height: u32) -> Vec<u8> {
        let mut buffer = RgbImage::new(width, height);
        // Not a flat fill: a solid colour compresses to almost nothing, which
        // would make the size assertions meaningless.
        for (x, y, pixel) in buffer.enumerate_pixels_mut() {
            *pixel = image::Rgb([(x % 256) as u8, (y % 256) as u8, 128]);
        }
        let mut out = Cursor::new(Vec::new());
        image::DynamicImage::ImageRgb8(buffer)
            .write_to(&mut out, ImageFormat::Png)
            .unwrap();
        out.into_inner()
    }

    fn store(name: &str) -> CoverStore {
        let dir = std::env::temp_dir().join(format!("music-app-covers-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        CoverStore::new(dir)
    }

    #[test]
    fn the_same_image_stores_once() {
        let store = store("dedupe");
        let bytes = png(64, 64);

        let first = store.store(&bytes).unwrap();
        let second = store.store(&bytes).unwrap();

        assert_eq!(first, second, "identical bytes must share a key");
        assert_eq!(
            std::fs::read_dir(store.dir()).unwrap().count(),
            1,
            "an album's shared cover must not be written per track"
        );
    }

    #[test]
    fn different_images_get_different_keys() {
        let store = store("distinct");
        assert_ne!(
            store.store(&png(64, 64)).unwrap(),
            store.store(&png(48, 48)).unwrap()
        );
    }

    /// The reason the store exists at all.
    #[test]
    fn an_oversized_cover_is_shrunk() {
        let store = store("shrink");
        let key = store.store(&png(2000, 2000)).unwrap();

        let stored = image::open(store.path(&key)).unwrap();
        assert!(
            stored.width() <= MAX_EDGE && stored.height() <= MAX_EDGE,
            "stored {}x{}, expected no edge over {MAX_EDGE}",
            stored.width(),
            stored.height()
        );
    }

    /// Google serves its covers up to 1400px; the store keeps all of it.
    #[test]
    fn a_1400px_cover_is_kept_at_1400px() {
        let store = store("keep-1400");
        let key = store.store(&png(1400, 1400)).unwrap();

        let stored = image::open(store.path(&key)).unwrap();
        assert_eq!((stored.width(), stored.height()), (1400, 1400));
    }

    #[test]
    fn a_small_cover_is_not_enlarged() {
        let store = store("small");
        let key = store.store(&png(80, 80)).unwrap();

        let stored = image::open(store.path(&key)).unwrap();
        assert_eq!((stored.width(), stored.height()), (80, 80));
    }

    #[test]
    fn everything_is_stored_as_jpeg_whatever_arrived() {
        let store = store("format");
        let key = store.store(&png(100, 100)).unwrap();

        assert!(key.ends_with(".jpg"));
        assert_eq!(
            image::ImageReader::open(store.path(&key))
                .unwrap()
                .format()
                .unwrap(),
            ImageFormat::Jpeg
        );
    }

    #[test]
    fn rubbish_is_refused_rather_than_stored() {
        let store = store("rubbish");

        assert!(store.store(b"not an image at all").is_err());
        assert!(store.store(&[]).is_err());
        assert_eq!(
            std::fs::read_dir(store.dir()).map(|d| d.count()).unwrap_or(0),
            0,
            "a rejected image must leave nothing behind"
        );
    }

    #[test]
    fn sweeping_keeps_what_is_referenced_and_removes_the_rest() {
        let store = store("sweep");
        let kept = store.store(&png(64, 64)).unwrap();
        let orphan = store.store(&png(32, 32)).unwrap();

        let keep: HashSet<String> = std::iter::once(kept.clone()).collect();
        assert_eq!(store.sweep(&keep), 1);

        assert!(store.path(&kept).exists());
        assert!(!store.path(&orphan).exists());
    }

    /// A crash mid-write must not leave something `store` would later trust.
    #[test]
    fn an_interrupted_write_is_swept() {
        let store = store("interrupted");
        let kept = store.store(&png(64, 64)).unwrap();
        std::fs::write(store.dir().join("deadbeef.jpg.part"), b"half").unwrap();

        let keep: HashSet<String> = std::iter::once(kept).collect();
        assert_eq!(store.sweep(&keep), 1);
    }

    #[test]
    fn a_track_that_already_has_artwork_is_left_alone() {
        // The store is content-addressed, so a second fetch would spend a
        // process and a download to write the identical file back.
        assert_eq!(
            fetch_wanted(Some("abc123"), Some("https://i.ytimg.com/vi/x/hq.jpg")),
            None
        );
    }

    #[test]
    fn a_track_with_no_thumbnail_is_left_alone() {
        assert_eq!(fetch_wanted(None, None), None);
        // SQLite will hold an empty string quite happily, and ffmpeg would be
        // spawned to open nothing at all.
        assert_eq!(fetch_wanted(None, Some("")), None);
        assert_eq!(fetch_wanted(None, Some("   ")), None);
    }

    #[test]
    fn a_kept_track_with_only_a_thumbnail_url_is_fetched() {
        assert_eq!(
            fetch_wanted(None, Some("https://i.ytimg.com/vi/x/hq.jpg")),
            Some("https://i.ytimg.com/vi/x/hq.jpg".to_string())
        );
    }

    #[test]
    fn a_saved_provider_cover_is_offered_for_an_upgrade() {
        for source in ["youtube", "soundcloud"] {
            assert_eq!(
                upgrade_wanted(source, Some("abc.jpg"), Some(" https://i.ytimg.com/vi/x/hq.jpg ")),
                Some("https://i.ytimg.com/vi/x/hq.jpg".to_string())
            );
        }
    }

    #[test]
    fn art_embedded_in_a_local_file_is_never_upgraded() {
        // The scanner is the only writer of a local row's cover, and what it
        // writes is the file's own picture.
        assert_eq!(
            upgrade_wanted("local", Some("abc.jpg"), Some("https://i.ytimg.com/vi/x/hq.jpg")),
            None
        );
    }

    #[test]
    fn only_a_stored_cover_with_a_thumbnail_url_is_upgraded() {
        // No stored cover: that is `ensure_for_track`'s job, not this one.
        assert_eq!(upgrade_wanted("youtube", None, Some("https://i.ytimg.com/vi/x/hq.jpg")), None);
        assert_eq!(upgrade_wanted("youtube", Some("abc.jpg"), None), None);
        assert_eq!(upgrade_wanted("youtube", Some("abc.jpg"), Some("  ")), None);
    }

    #[test]
    fn only_a_strictly_larger_cover_replaces_the_stored_one() {
        assert!(is_sharper(Some(600), Some(1400)));
        assert!(!is_sharper(Some(600), Some(600)));
        assert!(!is_sharper(Some(1400), Some(720)));
        // Unreadable download: nothing to compare, so nothing changes.
        assert!(!is_sharper(Some(600), None));
        // The stored file is gone (swept, or never written): anything readable wins.
        assert!(is_sharper(None, Some(300)));
    }

    #[test]
    fn the_longest_edge_is_read_from_the_stored_file() {
        let store = store("edge");
        let wide = store.store(&png(320, 180)).unwrap();

        assert_eq!(longest_edge(&store, &wide), Some(320));
        assert_eq!(longest_edge(&store, "missing.jpg"), None);
    }

    #[test]
    fn a_track_is_upgraded_once_per_session() {
        let store = store("once");
        let shared = store.clone();

        assert!(store.first_upgrade(7));
        assert!(!store.first_upgrade(7), "reopening fullscreen must not refetch");
        assert!(!shared.first_upgrade(7), "every handle to the store shares the record");
        assert!(shared.first_upgrade(8));
    }
}

/// That a sweep does not take the media panel's placeholder art with it.
///
/// The store sweeps by filename against the keys the database holds, and
/// nothing in the database references a placeholder -- it is keyed by the
/// track's text, not by content. So a sweep that took subdirectories would
/// clear the panel's artwork after every scan.
///
/// Honest about what it catches: this passes with or without the explicit
/// `is_dir` skip, because `remove_file` refuses a directory anyway. It guards
/// the *outcome* against a future sweep that reaches for `remove_dir_all` or
/// starts recursing -- both of which would pass every other test here.
#[cfg(test)]
mod sweep_tests {
    use super::*;

    #[test]
    fn a_sweep_leaves_the_generated_art_alone() {
        let dir = std::env::temp_dir().join("music-app-cover-sweep");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let store = CoverStore::new(dir.clone());
        let kept = store.store(&tiny_jpeg()).expect("store failed");
        let orphan = store.store(&other_jpeg()).expect("store failed");

        let generated = dir.join("generated");
        std::fs::create_dir_all(&generated).unwrap();
        let placeholder = generated.join("deadbeef.jpg");
        std::fs::write(&placeholder, b"not really a jpeg").unwrap();

        let keep: HashSet<String> = [kept.clone()].into_iter().collect();
        let removed = store.sweep(&keep);

        assert!(store.path(&kept).is_file(), "a referenced cover was swept");
        assert!(
            !store.path(&orphan).is_file(),
            "an unreferenced cover survived, so the sweep did nothing"
        );
        assert!(
            placeholder.is_file(),
            "the sweep took the media panel's placeholder art with it"
        );
        assert_eq!(removed, 1, "the sweep counted the directory as a removal");

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Two distinct, valid, tiny images -- the store re-encodes whatever it is
    /// given, so these only have to decode.
    fn tiny_jpeg() -> Vec<u8> {
        encode(&[255, 0, 0])
    }

    fn other_jpeg() -> Vec<u8> {
        encode(&[0, 0, 255])
    }

    fn encode(rgb: &[u8; 3]) -> Vec<u8> {
        use image::codecs::jpeg::JpegEncoder;
        use image::{ExtendedColorType, ImageEncoder};

        let pixels: Vec<u8> = rgb.iter().copied().cycle().take(8 * 8 * 3).collect();
        let mut out = Vec::new();
        JpegEncoder::new_with_quality(&mut out, 90)
            .write_image(&pixels, 8, 8, ExtendedColorType::Rgb8)
            .unwrap();
        out
    }
}
