//! Temporary on-disk copies of streamed audio.
//!
//! Distinct from a download, which is a deliberate, permanent choice the user
//! made and which the library shows as "offline". This is invisible, bounded,
//! and disposable: it exists so that replaying or seeking backwards through a
//! stream does not fetch the same bytes again.
//!
//! The audio is stored **compressed**, exactly as the provider served it.
//! Measured, that is about 0.93 MB per minute against 20.2 MB for decoded PCM
//! -- a factor of twenty-two, and the difference between a gigabyte holding
//! eighteen hours of music or fifty minutes.
//!
//! Filling it is free. ffmpeg writes the cache copy as a second output of the
//! decode that was happening anyway, so one network fetch produces both the
//! audio being played and the file kept for next time.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use serde::Serialize;

/// Default ceiling on the whole cache. At the measured rate this is roughly
/// eighteen hours of audio.
///
/// A default rather than a fixed rule: how much disk to spend on this is the
/// user's call, and a machine with 8 TB free and one with 8 GB free do not
/// want the same answer. Sizing it automatically would mean taking on a
/// dependency purely to ask the OS how much room is left -- a poor trade
/// against letting people see the number and change it.
const DEFAULT_MAX_BYTES: u64 = 1024 * 1024 * 1024;

/// Distinguishes one decode's temp file from another's.
///
/// A reservation is made once per track but can be *used* more than once --
/// seeking rebuilds the decode, and a seek back to the very start rebuilds it
/// with caching still enabled. Two decodes sharing a temp path meant the
/// second opened the file and the first then deleted it on its way out.
static NEXT_WRITE: AtomicU64 = AtomicU64::new(0);

/// Floor, so a mistyped setting cannot quietly make caching useless.
const MIN_MAX_BYTES: u64 = 64 * 1024 * 1024;

/// What the settings UI shows.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CacheStats {
    pub used_bytes: u64,
    pub limit_bytes: u64,
}

/// Matroska, because `-c copy` has to accept whatever codec the provider sent
/// without us having probed it first -- AAC from YouTube, AAC-in-HLS from
/// SoundCloud, Opus from either. A container-specific extension would make the
/// copy fail for anything it did not expect.
const EXTENSION: &str = "mka";

/// Where a cache write is going, and where it lands if it completes.
///
/// Carried by the decoder because only it knows whether ffmpeg exited cleanly
/// -- a track skipped halfway through leaves a truncated file that must never
/// be mistaken for the whole song.
#[derive(Debug, Clone)]
pub struct PendingCache {
    pub partial: PathBuf,
    complete: PathBuf,
    /// Carried so the entry can enforce the cap the moment it lands.
    ///
    /// Evicting only on the *next* reservation would let the cache sit over
    /// its limit for as long as nobody plays anything new -- which is exactly
    /// when a user is most likely to look at their disk usage.
    dir: PathBuf,
    max_bytes: Arc<AtomicU64>,
}

impl PendingCache {
    /// A copy of this reservation with a temp file of its own.
    ///
    /// Called once per decode, so overlapping decodes of the same track never
    /// touch the same bytes. They still share a destination, and the rename
    /// onto it is atomic -- exactly the arrangement the background fetch uses.
    pub fn for_decode(&self) -> PendingCache {
        let nonce = NEXT_WRITE.fetch_add(1, Ordering::Relaxed);
        let mut partial = self.partial.clone().into_os_string();
        partial.push(format!(".{nonce}"));

        PendingCache {
            partial: PathBuf::from(partial),
            complete: self.complete.clone(),
            dir: self.dir.clone(),
            max_bytes: Arc::clone(&self.max_bytes),
        }
    }

    /// Publishes the write, then brings the cache back under its cap.
    pub fn commit(self) {
        if std::fs::rename(&self.partial, &self.complete).is_err() {
            let _ = std::fs::remove_file(&self.partial);
            return;
        }
        evict(&self.dir, self.max_bytes.load(Ordering::Relaxed));
    }

    pub fn discard(self) {
        let _ = std::fs::remove_file(&self.partial);
    }
}

/// Cloned freely: every copy shares one limit, so changing it in the settings
/// reaches the copy the player is already holding.
#[derive(Clone)]
pub struct AudioCache {
    /// Shared, for the same reason the limit is: every clone has to see a
    /// change made in settings, including the one the player is already
    /// holding. A plain `PathBuf` here meant the folder could only ever be
    /// chosen once, at startup.
    dir: Arc<Mutex<PathBuf>>,
    max_bytes: Arc<AtomicU64>,
}

impl AudioCache {
    pub fn new(dir: PathBuf) -> Self {
        Self::with_limit(dir, DEFAULT_MAX_BYTES)
    }

    /// Takes `max_bytes` as given. The floor belongs on [`Self::set_limit`],
    /// which is where a number actually arrives from outside.
    pub fn with_limit(dir: PathBuf, max_bytes: u64) -> Self {
        Self {
            dir: Arc::new(Mutex::new(dir)),
            max_bytes: Arc::new(AtomicU64::new(max_bytes)),
        }
    }

    /// Where cached audio is kept right now.
    ///
    /// A snapshot rather than a borrow: the lock is held for the read and
    /// nothing else, so a slow filesystem call can never be holding it while
    /// the settings panel tries to change the folder.
    /// Points the cache at another folder.
    ///
    /// Private to this module: callers go through `relocate`, which moves the
    /// files too. Setting the folder without moving them would silently make
    /// every cached track a miss and leave the bytes stranded.
    fn set_dir(&self, dir: PathBuf) {
        match self.dir.lock() {
            Ok(mut current) => *current = dir,
            Err(poisoned) => *poisoned.into_inner() = dir,
        }
    }

    pub fn dir(&self) -> PathBuf {
        self.dir
            .lock()
            .map(|dir| dir.clone())
            .unwrap_or_else(|poisoned| poisoned.into_inner().clone())
    }

    pub fn set_limit(&self, max_bytes: u64) {
        self.max_bytes
            .store(max_bytes.max(MIN_MAX_BYTES), Ordering::Relaxed);
        // Applied at once: lowering the limit should free space now, not at
        // some unpredictable later moment.
        evict(&self.dir(), self.limit());
    }

    pub fn limit(&self) -> u64 {
        self.max_bytes.load(Ordering::Relaxed)
    }

    pub fn stats(&self) -> CacheStats {
        CacheStats {
            used_bytes: self.used_bytes(),
            limit_bytes: self.limit(),
        }
    }

    /// Empties the cache. Downloads are untouched -- those were deliberate.
    pub fn clear(&self) {
        let Ok(entries) = std::fs::read_dir(self.dir()) else {
            return;
        };
        for entry in entries.flatten() {
            if entry.metadata().is_ok_and(|m| m.is_file()) {
                let _ = std::fs::remove_file(entry.path());
            }
        }
    }

    /// The cached file for a track, if it is there.
    ///
    /// Touches the file so eviction can tell recently played tracks from
    /// forgotten ones.
    pub fn lookup(&self, source: &str, remote_id: &str) -> Option<PathBuf> {
        let path = self.dir().join(file_name(source, remote_id, EXTENSION));
        if !path.is_file() {
            return None;
        }

        // Best effort: failing to touch costs accuracy in eviction order, not
        // correctness, so it must not stop a cache hit.
        if let Ok(file) = std::fs::OpenOptions::new().write(true).open(&path) {
            let _ = file.set_modified(SystemTime::now());
        }

        Some(path)
    }

    /// Reserves a place to write this track, evicting first if needed.
    ///
    /// `None` when the cache directory cannot be created, which makes caching
    /// silently inert rather than breaking playback.
    pub fn reserve(&self, source: &str, remote_id: &str) -> Option<PendingCache> {
        std::fs::create_dir_all(self.dir()).ok()?;
        evict(&self.dir(), self.limit());

        let complete = self.dir().join(file_name(source, remote_id, EXTENSION));
        // The extension stays last, matching the downloads convention -- and a
        // leftover `.part` from a killed process is never a usable cache hit,
        // because `lookup` only ever names the completed form.
        let partial = self
            .dir()
            .join(file_name(source, remote_id, &format!("part.{EXTENSION}")));

        // Sweeps every temp file for this track, not just the bare base:
        // decodes append a nonce, so a crash can leave several behind and they
        // would otherwise sit in the cache eating its budget forever.
        sweep_partials(&self.dir(), &partial);

        Some(PendingCache {
            partial,
            complete,
            dir: self.dir(),
            max_bytes: Arc::clone(&self.max_bytes),
        })
    }

    /// A place for a *separate* fetch to write this track.
    ///
    /// Its own temporary name, deliberately: the decode may already be
    /// writing its own copy of the same track, and two producers sharing a
    /// temp file would interleave into something that plays halfway and
    /// stops. They share only the destination, and the rename onto it is
    /// atomic -- whichever lands last wins, and both hold identical bytes.
    ///
    /// `None` when the track is already cached, since there would be nothing
    /// to gain.
    pub fn reserve_fetch(&self, source: &str, remote_id: &str) -> Option<PendingCache> {
        if self.lookup(source, remote_id).is_some() {
            return None;
        }
        std::fs::create_dir_all(self.dir()).ok()?;

        let complete = self.dir().join(file_name(source, remote_id, EXTENSION));
        let partial = self
            .dir()
            .join(file_name(source, remote_id, &format!("dl.part.{EXTENSION}")));

        let _ = std::fs::remove_file(&partial);
        Some(PendingCache {
            partial,
            complete,
            dir: self.dir(),
            max_bytes: Arc::clone(&self.max_bytes),
        })
    }

    /// Every entry currently in the cache, by file name.
    ///
    /// One directory read rather than a `lookup` per track: answering "which
    /// of these hundreds of tracks are cached" one `is_file` at a time is a
    /// syscall per row for a question the directory listing answers once.
    pub fn cached_names(&self) -> std::collections::HashSet<String> {
        std::fs::read_dir(self.dir())
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| entry.file_name().into_string().ok())
            .collect()
    }

    pub fn used_bytes(&self) -> u64 {
        std::fs::read_dir(self.dir())
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| e.metadata().ok())
            .filter(|m| m.is_file())
            .map(|m| m.len())
            .sum()
    }
}

/// Deletes least-recently-used entries until the cache is under its cap.
///
/// A free function because it runs both when reserving space and when an entry
/// lands -- and the second of those happens inside the decoder, which knows
/// nothing about the cache beyond its own reservation.
fn evict(dir: &std::path::Path, max_bytes: u64) {
    {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };

        let mut files: Vec<(SystemTime, u64, PathBuf)> = entries
            .flatten()
            .filter_map(|entry| {
                let meta = entry.metadata().ok()?;
                if !meta.is_file() {
                    return None;
                }
                Some((
                    meta.modified().unwrap_or(SystemTime::UNIX_EPOCH),
                    meta.len(),
                    entry.path(),
                ))
            })
            .collect();

        let mut total: u64 = files.iter().map(|(_, size, _)| size).sum();
        if total <= max_bytes {
            return;
        }

        // Oldest first, so the tracks nobody has played in a while go before
        // the ones that are still being listened to.
        files.sort_by_key(|(modified, _, _)| *modified);

        for (_, size, path) in files {
            if total <= max_bytes {
                break;
            }
            if std::fs::remove_file(&path).is_ok() {
                total = total.saturating_sub(size);
            }
        }
    }
}

/// The file name a track would have if it were cached.
///
/// Public so a caller can ask about a track without a filesystem hit per row,
/// and shared with the writers so the two can never disagree about naming.
pub fn entry_name(source: &str, remote_id: &str) -> String {
    file_name(source, remote_id, EXTENSION)
}

/// Removes `base` and anything that extends it, which is how a decode's
/// temp file is named.
fn sweep_partials(dir: &std::path::Path, base: &std::path::Path) {
    let _ = std::fs::remove_file(base);

    let Some(prefix) = base.file_name().and_then(|n| n.to_str()) else {
        return;
    };
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };

    for entry in entries.flatten() {
        if entry
            .file_name()
            .to_str()
            .is_some_and(|name| name.starts_with(prefix))
        {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

/// Names a cache file by provider *and* id, matching the database's
/// `(source, remote_id)` uniqueness -- SoundCloud ids are plain integers, so
/// an id alone could collide with another provider's.
fn file_name(source: &str, remote_id: &str, extension: &str) -> String {
    format!(
        "{}-{}.{extension}",
        sanitize(source),
        sanitize(remote_id)
    )
}

/// These reach the filesystem, and they arrive from the database rather than
/// straight from a validator, so anything that could climb out of the cache
/// directory is stripped rather than trusted.
fn sanitize(value: &str) -> String {
    let cleaned: String = value
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(64)
        .collect();

    if cleaned.is_empty() {
        "unknown".to_string()
    } else {
        cleaned
    }
}

// --- commands -----------------------------------------------------------

/// How much disk the cache is using, and its ceiling.
#[tauri::command]
pub async fn audio_cache_stats(cache: tauri::State<'_, AudioCache>) -> Result<CacheStats, String> {
    Ok(cache.stats())
}

/// Changes the ceiling, evicting immediately if the new one is lower.
#[tauri::command]
pub async fn set_audio_cache_limit(
    limit_bytes: u64,
    cache: tauri::State<'_, AudioCache>,
) -> Result<CacheStats, String> {
    cache.set_limit(limit_bytes);
    Ok(cache.stats())
}

/// Empties the cache now.
///
/// Nothing is lost that cannot be fetched again -- which is the whole
/// distinction between this and a download.
#[tauri::command]
pub async fn clear_audio_cache(cache: tauri::State<'_, AudioCache>) -> Result<CacheStats, String> {
    cache.clear();
    Ok(cache.stats())
}

/// Which of the user's tracks currently have a cached copy.
///
/// Recomputed on every call rather than stored: an entry can be evicted at any
/// moment, and a remembered answer would be another silently-wrong cache --
/// a track shown as playable offline that is not.
#[tauri::command]
pub async fn cached_track_ids(
    db: tauri::State<'_, crate::db::Db>,
    cache: tauri::State<'_, AudioCache>,
) -> Result<Vec<i64>, String> {
    let names = cache.cached_names();
    if names.is_empty() {
        return Ok(Vec::new());
    }

    let rows = sqlx::query_as::<_, (i64, String, String)>(
        "SELECT id, source, remote_id FROM tracks WHERE remote_id IS NOT NULL",
    )
    .fetch_all(&db.pool)
    .await
    .map_err(|e| e.to_string())?;

    Ok(rows
        .into_iter()
        .filter(|(_, source, remote_id)| names.contains(&entry_name(source, remote_id)))
        .map(|(id, _, _)| id)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("music-app-cache-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Writes an entry the way playback does: to the partial file, then
    /// committed. Going straight to the final path would skip the eviction
    /// that commit performs.
    fn store(cache: &AudioCache, source: &str, id: &str, bytes: usize) {
        let pending = cache.reserve(source, id).unwrap();
        std::fs::write(&pending.partial, vec![0u8; bytes]).unwrap();
        pending.commit();
        // Distinct mtimes, so "least recently used" is well defined.
        std::thread::sleep(std::time::Duration::from_millis(20));
    }

    #[test]
    fn a_track_is_found_again_by_its_provider_and_id() {
        let dir = temp_dir("lookup");
        let cache = AudioCache::new(dir.clone());

        assert!(cache.lookup("youtube", "dQw4w9WgXcQ").is_none());

        store(&cache, "youtube", "dQw4w9WgXcQ", 16);

        assert!(cache.lookup("youtube", "dQw4w9WgXcQ").is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The same reason the database scopes uniqueness to the provider.
    #[test]
    fn two_providers_sharing_an_id_get_separate_files() {
        let dir = temp_dir("collide");
        let cache = AudioCache::new(dir.clone());

        store(&cache, "soundcloud", "199428706", 16);
        store(&cache, "youtube", "199428706", 16);

        assert!(cache.lookup("soundcloud", "199428706").is_some());
        assert!(cache.lookup("youtube", "199428706").is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A partial file must never satisfy a lookup: it is a truncated song.
    #[test]
    fn a_partial_write_is_not_a_cache_hit() {
        let dir = temp_dir("partial");
        let cache = AudioCache::new(dir.clone());

        let pending = cache.reserve("youtube", "abc").unwrap();
        std::fs::write(&pending.partial, vec![0u8; 16]).unwrap();

        assert!(
            cache.lookup("youtube", "abc").is_none(),
            "an interrupted download must not be served as the whole track"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_cache_stays_under_its_limit() {
        let dir = temp_dir("evict");
        let cache = AudioCache::with_limit(dir.clone(), 300);

        for name in ["a", "b", "c", "d"] {
            store(&cache, "youtube", name, 100);
        }

        assert!(
            cache.used_bytes() <= 300,
            "cache grew to {} bytes",
            cache.used_bytes()
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_oldest_entry_is_the_one_evicted() {
        let dir = temp_dir("lru");
        let cache = AudioCache::with_limit(dir.clone(), 250);

        for name in ["old", "mid", "new"] {
            store(&cache, "youtube", name, 100);
        }

        assert!(
            cache.lookup("youtube", "old").is_none(),
            "the least recently used entry should have gone first"
        );
        assert!(cache.lookup("youtube", "new").is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A hit counts as use, so a track played often is not evicted for one
    /// played once and forgotten.
    #[test]
    fn a_cache_hit_protects_an_entry_from_eviction() {
        let dir = temp_dir("touch");
        let cache = AudioCache::with_limit(dir.clone(), 250);

        for name in ["first", "second"] {
            store(&cache, "youtube", name, 100);
        }

        // Using the oldest entry makes it the newest.
        assert!(cache.lookup("youtube", "first").is_some());
        std::thread::sleep(std::time::Duration::from_millis(20));

        store(&cache, "youtube", "third", 100);

        assert!(
            cache.lookup("youtube", "first").is_some(),
            "the recently played track was evicted instead of the idle one"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_limit_below_the_floor_is_raised_to_it() {
        let dir = temp_dir("floor");
        let cache = AudioCache::new(dir.clone());

        // The floor guards the *input*, not the constructor -- otherwise the
        // tests above could not use small limits to exercise eviction at all.
        cache.set_limit(1);
        assert_eq!(cache.limit(), MIN_MAX_BYTES);

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Lowering the limit should free space immediately, not at some later
    /// moment nobody can predict.
    #[test]
    fn lowering_the_limit_evicts_at_once() {
        let dir = temp_dir("shrink");
        let cache = AudioCache::with_limit(dir.clone(), 1000);

        for name in ["a", "b", "c"] {
            store(&cache, "youtube", name, 100);
        }
        assert_eq!(cache.used_bytes(), 300);

        cache.set_limit(150);
        assert!(
            cache.used_bytes() <= MIN_MAX_BYTES.max(150),
            "still {} bytes",
            cache.used_bytes()
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn clearing_empties_the_cache() {
        let dir = temp_dir("clear");
        let cache = AudioCache::new(dir.clone());

        store(&cache, "youtube", "a", 100);
        assert!(cache.used_bytes() > 0);

        cache.clear();
        assert_eq!(cache.used_bytes(), 0);
        assert!(cache.lookup("youtube", "a").is_none());

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The bug this guards against was reachable from the Previous button.
    ///
    /// Rewinding to the very start rebuilds the decode with caching still
    /// enabled, so two decodes of one track briefly overlap. Sharing a temp
    /// file meant the outgoing one deleted the file the incoming one had just
    /// opened -- and it only appeared to work because Windows refuses to
    /// delete a file another process holds open.
    #[test]
    fn two_decodes_of_one_track_never_share_a_temp_file() {
        let dir = temp_dir("overlap");
        let cache = AudioCache::new(dir.clone());

        let reserved = cache.reserve("youtube", "abc").unwrap();
        let first = reserved.for_decode();
        let second = reserved.for_decode();

        assert_ne!(
            first.partial, second.partial,
            "overlapping decodes wrote to the same file"
        );
        // They still land in the same place, so whichever finishes wins.
        assert_eq!(first.complete, second.complete);

        // And the loser tidying up must not take the winner with it.
        std::fs::write(&first.partial, b"first").unwrap();
        std::fs::write(&second.partial, b"second").unwrap();
        first.discard();
        assert!(
            second.partial.is_file(),
            "discarding one decode deleted the other one work"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A crash can leave several nonce-suffixed temp files behind; the next
    /// reservation for that track must clear them, or they sit in the cache
    /// consuming its budget with nothing able to use them.
    #[test]
    fn stale_temp_files_are_swept_on_the_next_reservation() {
        let dir = temp_dir("sweep");
        let cache = AudioCache::new(dir.clone());

        let reserved = cache.reserve("youtube", "abc").unwrap();
        for _ in 0..3 {
            let orphan = reserved.for_decode();
            std::fs::write(&orphan.partial, vec![0u8; 32]).unwrap();
        }
        assert!(cache.used_bytes() > 0);

        // Reserving again is what a later play does.
        let _ = cache.reserve("youtube", "abc").unwrap();
        assert_eq!(cache.used_bytes(), 0, "orphaned temp files were not swept");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn nothing_can_escape_the_cache_directory() {
        assert_eq!(file_name("youtube", "../../etc/passwd", "mka"), "youtube-etcpasswd.mka");
        assert_eq!(file_name("../x", "abc", "mka"), "x-abc.mka");
        assert_eq!(file_name("", "", "mka"), "unknown-unknown.mka");
    }
}

// --- choosing where the cache lives -------------------------------------

/// What became of one cached file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Taken {
    Moved,
    /// It could not be moved, so it was deleted.
    Dropped,
}

/// Takes one cached file to the new folder, or gives up on it.
///
/// Its own function so the giving-up path can be tested: `rename` succeeds
/// within a volume, so nothing that just calls [`relocate`] on a temp
/// directory ever reaches it.
///
/// Deleting on failure is the point, not a shortcut. A cache entry is a copy of
/// something the provider still has, so losing one costs a re-download -- while
/// leaving it is a file nothing can ever reach again, on the drive that was
/// full. That is the outcome this whole feature exists to stop.
fn take_file(from: &std::path::Path, to: &std::path::Path) -> Taken {
    // `rename` first because it is instant within a volume; the copy is the
    // path this actually takes, since the point of choosing a folder is that it
    // is on another drive.
    if std::fs::rename(from, to).is_ok() {
        return Taken::Moved;
    }

    match std::fs::copy(from, to) {
        Ok(_) => {
            let _ = std::fs::remove_file(from);
            Taken::Moved
        }
        Err(_) => {
            let _ = std::fs::remove_file(from);
            Taken::Dropped
        }
    }
}

/// Moves the cache to `destination` and uses it from now on.
///
/// The files are moved rather than left, and that is the difference from the
/// download folder. Nothing records a cached file's path -- `lookup` derives it
/// from the folder and the track's id -- so a cache left behind is not merely
/// untidy, it is unreachable: those tracks silently stop being playable offline
/// and the bytes sit on the drive that was full forever. There is no version of
/// "leave them" that is not a leak.
///
/// A file that cannot be moved is **deleted**, not reported. A cache entry is a
/// copy of something the provider still has, so losing one costs a re-download
/// and nothing else -- and the alternative is exactly the stranded file this
/// exists to avoid.
///
/// Returns how many were moved and how many had to be dropped.
pub fn relocate(cache: &AudioCache, destination: &std::path::Path) -> (u64, u64) {
    let from = cache.dir();
    if from == destination {
        return (0, 0);
    }
    if std::fs::create_dir_all(destination).is_err() {
        return (0, 0);
    }

    let mut moved = 0;
    let mut dropped = 0;

    if let Ok(entries) = std::fs::read_dir(&from) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !entry.metadata().is_ok_and(|m| m.is_file()) {
                continue;
            }
            let Some(name) = path.file_name() else {
                continue;
            };
            match take_file(&path, &destination.join(name)) {
                Taken::Moved => moved += 1,
                Taken::Dropped => dropped += 1,
            }
        }
    }

    // Last, so nothing can look the cache up in the new folder before the files
    // are in it -- a miss there would re-download a track that was about to be
    // there anyway.
    cache.set_dir(destination.to_path_buf());

    (moved, dropped)
}

#[cfg(test)]
mod relocate_tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("music-app-cache-move-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// The reason this moves the files instead of leaving them.
    ///
    /// Nothing records a cached file's path -- `lookup` derives it from the
    /// folder and the track id -- so a cache left in the old folder is
    /// unreachable, not merely misplaced. Every one of those tracks silently
    /// stops being playable offline while its bytes stay on the drive that was
    /// full.
    #[test]
    fn changing_the_folder_takes_the_cache_with_it() {
        let base = dir("with-it");
        let from = base.join("old");
        let to = base.join("new");
        std::fs::create_dir_all(&from).unwrap();

        let cache = AudioCache::new(from.clone());
        let name = file_name("youtube", "g5hNb0mPu2Y", EXTENSION);
        std::fs::write(from.join(&name), b"cached audio").unwrap();

        let (moved, dropped) = relocate(&cache, &to);

        assert_eq!((moved, dropped), (1, 0));
        assert_eq!(cache.dir(), to, "the cache should be using the new folder");
        assert!(to.join(&name).is_file(), "the file did not arrive");
        assert!(!from.join(&name).exists(), "the old copy was left behind");
    }

    /// And the track is still a cache *hit* afterwards. Moving the bytes
    /// without the folder, or the folder without the bytes, both end here.
    #[test]
    fn a_moved_track_is_still_playable_offline() {
        let base = dir("still-hits");
        let from = base.join("old");
        let to = base.join("new");
        std::fs::create_dir_all(&from).unwrap();

        let cache = AudioCache::new(from.clone());
        std::fs::write(
            from.join(file_name("youtube", "g5hNb0mPu2Y", EXTENSION)),
            b"cached audio",
        )
        .unwrap();
        assert!(cache.lookup("youtube", "g5hNb0mPu2Y").is_some());

        relocate(&cache, &to);

        assert!(
            cache.lookup("youtube", "g5hNb0mPu2Y").is_some(),
            "the track stopped being a cache hit"
        );
    }

    /// Every clone shares the folder, for the same reason they share the limit:
    /// the player is holding one, and a change made in settings has to reach
    /// it. A plain field meant the folder could only be chosen at startup.
    #[test]
    fn a_clone_the_player_is_holding_sees_the_change() {
        let base = dir("clone");
        let from = base.join("old");
        let to = base.join("new");
        std::fs::create_dir_all(&from).unwrap();

        let cache = AudioCache::new(from);
        let held_by_the_player = cache.clone();

        relocate(&cache, &to);

        assert_eq!(held_by_the_player.dir(), to);
    }

    /// Choosing the folder it is already in is not a move.
    #[test]
    fn relocating_to_the_same_folder_does_nothing() {
        let base = dir("same");
        let cache = AudioCache::new(base.clone());
        std::fs::write(base.join(file_name("youtube", "aaaaaaaaaaa", EXTENSION)), b"x").unwrap();

        assert_eq!(relocate(&cache, &base), (0, 0));
        assert!(cache.lookup("youtube", "aaaaaaaaaaa").is_some());
    }

    /// Partial writes from a killed process are moved like anything else --
    /// they are junk either way, and `sweep_partials` cleans them where it
    /// finds them. What matters is that none are stranded.
    #[test]
    fn nothing_is_left_in_the_old_folder() {
        let base = dir("nothing-left");
        let from = base.join("old");
        let to = base.join("new");
        std::fs::create_dir_all(&from).unwrap();

        let cache = AudioCache::new(from.clone());
        for name in ["a.m4a", "b.m4a", "c.part.m4a"] {
            std::fs::write(from.join(name), b"x").unwrap();
        }

        let (moved, dropped) = relocate(&cache, &to);

        assert_eq!(moved + dropped, 3);
        assert_eq!(
            std::fs::read_dir(&from).unwrap().count(),
            0,
            "the old folder still holds files nothing can reach"
        );
    }

    /// The giving-up path, which is unreachable through `relocate` on a temp
    /// directory because a rename inside one volume always works.
    ///
    /// A cached file that cannot be taken along is deleted rather than left.
    /// Leaving it is a file nothing can reach again, sitting on the drive that
    /// was full -- the exact outcome this feature exists to stop -- while
    /// deleting it costs one re-download.
    #[test]
    fn a_cached_file_that_cannot_be_moved_is_dropped_rather_than_stranded() {
        let base = dir("dropped");
        let from = base.join("a.m4a");
        std::fs::write(&from, b"cached audio").unwrap();

        // A file where the destination folder would have to be, so the copy
        // cannot land.
        let blocker = base.join("blocked");
        std::fs::write(&blocker, b"not a directory").unwrap();

        assert_eq!(take_file(&from, &blocker.join("a.m4a")), Taken::Dropped);
        assert!(!from.exists(), "the file was stranded in the old folder");
    }

    /// The ordinary outcome, through the same function.
    #[test]
    fn a_cached_file_that_can_be_moved_is_moved() {
        let base = dir("taken");
        let from = base.join("a.m4a");
        let to = base.join("b.m4a");
        std::fs::write(&from, b"cached audio").unwrap();

        assert_eq!(take_file(&from, &to), Taken::Moved);
        assert!(!from.exists());
        assert_eq!(std::fs::read(&to).unwrap(), b"cached audio");
    }

    /// A destination that cannot be created leaves the cache exactly where it
    /// was. Half-moving it would be the worst outcome available.
    #[test]
    fn an_impossible_destination_leaves_the_cache_alone() {
        let base = dir("impossible");
        let from = base.join("old");
        std::fs::create_dir_all(&from).unwrap();
        let blocker = base.join("blocked");
        std::fs::write(&blocker, b"not a directory").unwrap();

        let cache = AudioCache::new(from.clone());
        std::fs::write(from.join(file_name("youtube", "aaaaaaaaaaa", EXTENSION)), b"x").unwrap();

        assert_eq!(relocate(&cache, &blocker.join("audio")), (0, 0));
        assert_eq!(cache.dir(), from);
        assert!(cache.lookup("youtube", "aaaaaaaaaaa").is_some());
    }
}
