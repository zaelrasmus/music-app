//! Where downloaded audio is kept, and the rules about moving it.
//!
//! The default is a `downloads` folder inside the app's own data directory,
//! which is correct until the drive it sits on runs out of room. Then the only
//! honest answer is to let the listener say where it should go — a second SSD,
//! a spinning disk kept for bulk, anywhere with space.
//!
//! ## Why the path is held here rather than read where it is needed
//!
//! Preferences in this app live in `settings.json`, which the *frontend* owns:
//! the store plugin is a frontend API, and the established shape is that a
//! store restores its setting on startup and pushes it to the backend with a
//! command — `set_audio_cache_limit` and `set_output_device` are both this.
//! So the backend keeps the current answer in managed state and is told, and
//! nothing here reads or writes the settings file.
//!
//! The consequence worth knowing: between launch and that first command the
//! backend does not yet know about the override, so anything downloading in
//! that window lands in the default folder. In practice nothing can — a
//! download needs a track chosen in a UI that has already started — but the
//! window is real and it is why every stored path is absolute.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use crate::paths::AppPaths;
use crate::preferences::Preferences;
use crate::settings::Setting;

/// The folder downloads are written to, when the listener has chosen one.
///
/// `None` means the default. Kept as the *absence* of a choice rather than as
/// the resolved default path, because the default is derived from the app data
/// directory and resolving it once at startup would freeze an answer that is
/// meant to follow the platform.
#[derive(Debug, Clone, Default)]
pub struct DownloadDir(Arc<Mutex<Option<PathBuf>>>);

impl DownloadDir {
    pub fn get(&self) -> Option<PathBuf> {
        self.0.lock().ok().and_then(|chosen| chosen.clone())
    }

    pub fn set(&self, path: Option<PathBuf>) {
        if let Ok(mut chosen) = self.0.lock() {
            *chosen = path;
        }
    }
}

/// The folder the app would use if nobody had chosen one.
///
/// Inside the app's own data directory on purpose: it must never fall within a
/// folder the listener would add to their library, or the scanner would try to
/// claim these files as local tracks. That hazard is exactly what
/// [`check_choice`] has to enforce once the location becomes a choice.
///
/// A host can name its own (`AppPaths::with_default_download_dir`) when app
/// data is somewhere the listener cannot see; every caller of this function
/// then agrees on it, so a reset and the panel's "default" mean the same thing.
pub fn default_dir(paths: &AppPaths) -> PathBuf {
    match paths.default_download_dir() {
        Some(dir) => dir.to_path_buf(),
        None => paths.data_dir().join("downloads"),
    }
}

/// Where downloads go right now, created if it is not there yet.
///
/// Falls back to the default when a chosen folder has become unusable — an
/// external drive unplugged, a network share gone. Silently, and deliberately
/// so: the alternative is refusing to download at all because of a setting,
/// and a download that lands somewhere valid beats an error that explains a
/// preference. The row records an absolute path either way, so nothing later
/// has to guess which folder a given file came from.
pub fn resolve(paths: &AppPaths, chosen: &DownloadDir) -> Result<PathBuf, String> {
    if let Some(dir) = chosen.get() {
        if usable(&dir) {
            return Ok(dir);
        }
    }

    let dir = default_dir(paths);
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("Could not create the downloads folder: {e}"))?;
    Ok(dir)
}

/// Whether downloads can be written into `dir` right now.
///
/// Creating it is part of the question, not a step before it: a folder chosen
/// on a drive that has since been unplugged, or one whose parent has been
/// replaced by a file, cannot be created and is therefore not usable. Both are
/// ordinary -- an external disk, a folder tidied away -- and neither should
/// stop a download, which is why [`resolve`] treats a `false` here as "use the
/// default" rather than as an error.
fn usable(dir: &Path) -> bool {
    std::fs::create_dir_all(dir).is_ok() && writable(dir)
}

/// Whether a directory can actually be written to.
///
/// Asked by writing, because asking any other way is a guess: a read-only
/// mount, a permissions rule, or a full disk all present as a directory that
/// exists and looks fine. The probe file is removed immediately, and a failure
/// to remove it is not itself a failure — a stray zero-byte file is a much
/// smaller problem than refusing a folder that works.
fn writable(dir: &Path) -> bool {
    let probe = dir.join(".music-app-write-test");
    match std::fs::write(&probe, b"") {
        Ok(()) => {
            let _ = std::fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

/// Whether a folder can hold downloads, and where it really is.
///
/// Takes the library folders as plain strings rather than reaching for the
/// database, which is what lets the rule below be tested against real
/// directories without a running app. Failures are messages rather than an
/// enum: every one is shown to a person, and nothing branches on which it was.
pub fn check_library_overlap(candidate: &str, library: &[String]) -> Result<PathBuf, String> {
    let canonical = dunce::canonicalize(candidate)
        .map_err(|_| format!("Could not open \"{candidate}\". Is the drive connected?"))?;

    if !canonical.is_dir() {
        return Err(format!("\"{candidate}\" is not a folder."));
    }

    let path = canonical
        .to_str()
        .ok_or("That folder's path is not valid UTF-8.")?
        .to_string();
    let key = crate::library::comparison_key(&path);

    // The hazard the default location existed to avoid, now that the location
    // is a choice. A downloads folder inside a library folder would have the
    // scanner claim every downloaded file as a *separate* local track --
    // duplicating the whole download library, and pointing two rows at one
    // file. Both directions are refused: inside one, or containing one.
    for folder in library {
        let folder_key = crate::library::comparison_key(folder);
        if key == folder_key {
            return Err(format!(
                "\"{folder}\" is one of your library folders. Downloads have to live \
                 somewhere the scanner does not look, or every download would also be \
                 filed as a local file."
            ));
        }
        if crate::library::is_inside(&key, &folder_key) {
            return Err(format!(
                "That folder is inside \"{folder}\", which is in your library. Downloads \
                 have to live somewhere the scanner does not look."
            ));
        }
        if crate::library::is_inside(&folder_key, &key) {
            return Err(format!(
                "That folder contains \"{folder}\", which is in your library. Downloads \
                 have to live somewhere the scanner does not look."
            ));
        }
    }

    if !writable(&canonical) {
        return Err("That folder cannot be written to. Check its permissions, or pick another."
            .to_string());
    }

    Ok(canonical)
}

/// What the settings panel shows about a folder.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct FolderReport {
    /// The folder in use right now, chosen or not.
    pub path: String,
    /// Whether that is the app's own default rather than a choice.
    pub is_default: bool,
    /// Bytes the downloaded files take up, or `None` when the folder cannot be
    /// read. Not a failure: an unreadable folder is worth showing as unknown
    /// rather than as zero, which would read as "nothing is stored here".
    pub used_bytes: Option<u64>,
    /// How many files that is.
    pub file_count: u64,
    /// Free space on the drive it sits on, when the platform will say.
    ///
    /// The number the whole feature is for: "the default one has nothing left"
    /// is a thing you should be able to see rather than infer from a download
    /// that failed.
    pub free_bytes: Option<u64>,
}

/// Measures a folder for the settings panel.
///
/// Blocking, and the caller runs it off the async runtime: this walks a
/// directory that can hold hundreds of files, on a drive that can be asleep.
pub fn report(path: PathBuf, is_default: bool) -> FolderReport {
    let mut used: u64 = 0;
    let mut count: u64 = 0;
    let mut readable = false;

    if let Ok(entries) = std::fs::read_dir(&path) {
        readable = true;
        for entry in entries.flatten() {
            if let Ok(meta) = entry.metadata() {
                if meta.is_file() {
                    used += meta.len();
                    count += 1;
                }
            }
        }
    }

    FolderReport {
        free_bytes: free_space(&path),
        path: path.to_string_lossy().into_owned(),
        is_default,
        used_bytes: readable.then_some(used),
        file_count: count,
    }
}

/// Free space on the volume holding `path`, in bytes.
///
/// `None` when the platform will not say, which is treated as "do not show a
/// number" rather than as zero -- a wrong zero here would read as a full disk
/// and is exactly the thing this is meant to answer.
#[cfg(windows)]
fn free_space(path: &Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;

    // The API wants a directory that exists, and the one asked about may not --
    // a folder chosen in a dialog but not created yet. Walking up to the
    // nearest existing ancestor answers about the same volume, which is the
    // only thing the number is about.
    let existing = std::iter::successors(Some(path), |p| p.parent()).find(|p| p.exists())?;

    let wide: Vec<u16> = existing
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    let mut free: u64 = 0;
    // SAFETY: `wide` is a NUL-terminated UTF-16 string that outlives the call,
    // and `free` is a stack local the API only writes to. The two totals this
    // does not ask for are passed as `None`.
    let called = unsafe { GetDiskFreeSpaceExW(PCWSTR(wide.as_ptr()), Some(&mut free), None, None) };

    called.ok().map(|()| free)
}

#[cfg(not(windows))]
fn free_space(path: &Path) -> Option<u64> {
    let _ = path;
    None
}

/// Reports where downloads are kept and what is there.
///
/// Asks [`resolve`] rather than reading the choice, so the panel names the
/// folder downloads would *actually* land in. The two differ exactly when a
/// chosen folder has become unusable — an external drive unplugged — and that
/// is the moment a panel confidently naming the missing drive would be at its
/// most misleading.
pub async fn download_folder(paths: &AppPaths, chosen: &DownloadDir) -> Result<FolderReport, String> {
    let in_use = resolve(paths, chosen)?;
    let default = default_dir(paths);
    let is_default = in_use == default;

    crate::runtime::spawn_blocking(move || report(in_use, is_default))
        .await
        .map_err(|e| e.to_string())
}

/// Chooses where downloads are kept from now on.
///
/// `None` goes back to the default. Existing files are **not** moved by this --
/// see [`move_downloads`], which is a separate decision because it is the one
/// that can take minutes and fail halfway.
pub async fn set_download_folder(
    paths: &AppPaths,
    pool: &sqlx::SqlitePool,
    chosen: &DownloadDir,
    preferences: &Preferences,
    path: Option<String>,
) -> Result<FolderReport, String> {
    // Saved only once the folder has been accepted, so a rejected one is not
    // tried again on the next launch -- and saved as the listener chose it,
    // not as canonicalized, so the setting reads the way it was picked.
    let requested = path.clone();
    let Some(path) = path else {
        chosen.set(None);
        preferences.set(Setting::DownloadFolder(None));
        // Through `resolve` so the default folder exists before it is measured:
        // on a fresh install it has never been created, and reporting it as
        // unreadable would read as a fault rather than as an empty folder.
        let in_use = resolve(paths, chosen)?;
        return crate::runtime::spawn_blocking(move || report(in_use, true))
            .await
            .map_err(|e| e.to_string());
    };

    let library: Vec<String> = sqlx::query_scalar("SELECT path FROM library_folders")
        .fetch_all(pool)
        .await
        .map_err(|e| e.to_string())?;

    // Off the async runtime: canonicalizing and probing touch the filesystem,
    // and on a disconnected network share that blocks for seconds.
    let checked =
        crate::runtime::spawn_blocking(move || check_library_overlap(&path, &library))
            .await
            .map_err(|e| e.to_string())??;

    chosen.set(Some(checked));
    preferences.set(Setting::DownloadFolder(requested));

    let in_use = resolve(paths, chosen)?;
    let is_default = in_use == default_dir(paths);

    crate::runtime::spawn_blocking(move || report(in_use, is_default))
        .await
        .map_err(|e| e.to_string())
}

// --- moving what is already downloaded ---------------------------------

/// What a move did.
///
/// Counts rather than a bare success, because a partial move is the expected
/// outcome, not an edge case: one file locked by another program does not make
/// the other four hundred a failure.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct MoveReport {
    pub moved: u64,
    /// Already in the destination, so nothing to do.
    pub skipped: u64,
    pub failed: u64,
    /// The first few failures, named. A count alone tells you something went
    /// wrong; the names tell you what to go and look at.
    pub problems: Vec<String>,
}

/// How many failures are worth naming before the list stops being readable.
const NAMED_PROBLEMS: usize = 5;

/// Moves one file, preferring a rename and falling back to a copy.
///
/// `rename` is instantaneous within a volume and fails across them, which is
/// precisely the case this feature exists for -- "my drive is full" means the
/// destination is a *different* drive. So the fallback is the normal path here,
/// not the exception.
///
/// Copy-then-delete rather than a copy that leaves the original: the whole
/// point is to reclaim the space. The delete only runs once the copy has
/// succeeded, so an interruption leaves two copies rather than none -- the
/// failure that costs disk instead of data.
fn move_file(from: &Path, to: &Path) -> Result<(), String> {
    if std::fs::rename(from, to).is_ok() {
        return Ok(());
    }
    copy_then_delete(from, to)
}

/// The cross-volume half of a move.
///
/// Its own function so a test can reach it: `rename` succeeds within a volume,
/// so a test that just calls [`move_file`] never runs a line of this -- and
/// this is the path the feature actually takes, since "my drive is full" means
/// the destination is a different drive.
///
/// The delete only runs once the copy has succeeded, so an interruption leaves
/// two copies rather than none: the failure that costs disk instead of data.
fn copy_then_delete(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::copy(from, to).map_err(|e| e.to_string())?;

    if let Err(e) = std::fs::remove_file(from) {
        // The copy landed, so the track is safe and the row can be repointed.
        // Saying so is still worth it: the old file is now dead weight on the
        // drive that was full, which is the thing being solved.
        return Err(format!("copied, but the original could not be removed: {e}"));
    }
    Ok(())
}

/// Moves every downloaded file into the folder now in use.
///
/// Row by row, and each row is repointed the moment its own file lands. That
/// ordering is the whole design: interrupt this at any point -- a crash, a full
/// destination, the app closed -- and every row still points at a file that
/// exists. The alternative, moving everything and then updating the database,
/// has a window in which the entire download library is unplayable.
///
/// Only `downloaded` rows with a local path are touched. A track whose file has
/// gone missing is left exactly as it is: it is already broken, and inventing a
/// move for it would only hide that.
pub async fn move_downloads(
    paths: &AppPaths,
    pool: &sqlx::SqlitePool,
    chosen: &DownloadDir,
) -> Result<MoveReport, String> {
    let destination = resolve(paths, chosen)?;

    let rows: Vec<(i64, String)> = sqlx::query_as(
        "SELECT id, local_path FROM tracks
          WHERE state = 'downloaded' AND local_path IS NOT NULL AND source != 'local'",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())?;

    let mut report = MoveReport::default();

    for (id, current) in rows {
        let from = PathBuf::from(&current);

        let Some(name) = from.file_name() else {
            report.failed += 1;
            continue;
        };
        let to = destination.join(name);

        if from == to {
            report.skipped += 1;
            continue;
        }
        if !from.exists() {
            // Already missing before this ran. Not this operation's failure,
            // and not something to report as one.
            report.skipped += 1;
            continue;
        }

        let target = to.clone();
        let source = from.clone();
        let outcome = crate::runtime::spawn_blocking(move || move_file(&source, &target))
            .await
            .map_err(|e| e.to_string())?;

        match outcome {
            Ok(()) => {}
            Err(problem) => {
                report.failed += 1;
                if report.problems.len() < NAMED_PROBLEMS {
                    let name = name.to_string_lossy();
                    report.problems.push(format!("{name}: {problem}"));
                }
                // The file may still be at the destination -- `move_file`
                // reports a failed *cleanup* the same way as a failed copy.
                // Repointing anyway would be a guess, so the row is left
                // pointing at the original, which is the copy known to exist.
                continue;
            }
        }

        // Immediately, per row. See the note above on why this is not batched.
        if let Err(e) = sqlx::query("UPDATE tracks SET local_path = ? WHERE id = ?")
            .bind(to.to_string_lossy().as_ref())
            .bind(id)
            .execute(pool)
            .await
        {
            report.failed += 1;
            if report.problems.len() < NAMED_PROBLEMS {
                report.problems.push(format!("could not record the new location: {e}"));
            }
            continue;
        }

        report.moved += 1;
    }

    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("music-app-dl-dir-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dunce::canonicalize(&dir).unwrap()
    }

    fn as_library(path: &Path) -> Vec<String> {
        vec![path.to_string_lossy().into_owned()]
    }

    /// The hazard the whole check exists for.
    ///
    /// Downloads inside a library folder would have the scanner claim every
    /// downloaded file as a *separate* local track: the download library
    /// duplicated, and two rows pointing at one file. The default location
    /// avoided this by construction; once the location is a choice, only this
    /// stands between a listener and that.
    #[test]
    fn a_folder_inside_the_library_is_refused() {
        let library = dir("inside-lib");
        let inside = library.join("downloads");
        std::fs::create_dir_all(&inside).unwrap();

        let refused = check_library_overlap(inside.to_str().unwrap(), &as_library(&library));

        assert!(refused.is_err(), "a folder inside the library was allowed");
        assert!(
            refused.unwrap_err().contains("scanner"),
            "the reason should say why"
        );
    }

    /// And the other direction, which is just as bad: a downloads folder that
    /// *contains* a library folder puts the scanner underneath it either way.
    #[test]
    fn a_folder_containing_the_library_is_refused() {
        let parent = dir("contains-lib");
        let library = parent.join("music");
        std::fs::create_dir_all(&library).unwrap();

        let refused = check_library_overlap(parent.to_str().unwrap(), &as_library(&library));

        assert!(refused.is_err(), "a folder containing the library was allowed");
    }

    /// The folder being a library folder is the same hazard, and is worth its
    /// own message rather than falling through to "inside".
    #[test]
    fn the_library_folder_itself_is_refused() {
        let library = dir("is-lib");

        assert!(check_library_overlap(library.to_str().unwrap(), &as_library(&library)).is_err());
    }

    /// A sibling is not an overlap. `Music` must not swallow `Musicology`,
    /// which a plain prefix test would wrongly refuse.
    #[test]
    fn a_folder_beside_the_library_is_allowed() {
        let base = dir("sibling");
        let library = base.join("Music");
        let downloads = base.join("Musicology");
        std::fs::create_dir_all(&library).unwrap();
        std::fs::create_dir_all(&downloads).unwrap();

        assert!(
            check_library_overlap(downloads.to_str().unwrap(), &as_library(&library)).is_ok(),
            "a sibling folder was refused"
        );
    }

    /// With no library folders at all, nothing can overlap.
    #[test]
    fn any_folder_is_allowed_when_the_library_is_empty() {
        let anywhere = dir("empty-lib");

        assert!(check_library_overlap(anywhere.to_str().unwrap(), &[]).is_ok());
    }

    #[test]
    fn a_path_that_is_not_a_folder_is_refused() {
        let base = dir("not-a-folder");
        let file = base.join("a.txt");
        std::fs::write(&file, b"x").unwrap();

        assert!(check_library_overlap(file.to_str().unwrap(), &[]).is_err());
        assert!(check_library_overlap(&base.join("nope").to_string_lossy(), &[]).is_err());
    }

    /// A writable folder is one that has been written to. Anything else is a
    /// guess -- a read-only mount and a full disk both look fine from `is_dir`.
    #[test]
    fn writability_is_measured_rather_than_assumed() {
        let base = dir("writable");

        assert!(writable(&base));
        // And the probe leaves nothing behind.
        assert_eq!(std::fs::read_dir(&base).unwrap().count(), 0);
    }

    /// The choice is held as an absence rather than a resolved default, so
    /// clearing it really does go back to whatever the platform says.
    #[test]
    fn clearing_the_choice_restores_the_default() {
        let base = dir("cleared");

        let chosen = DownloadDir::default();
        assert_eq!(chosen.get(), None);

        chosen.set(Some(base.clone()));
        assert_eq!(chosen.get(), Some(base));

        chosen.set(None);
        assert_eq!(chosen.get(), None);
    }

    /// A host whose app data is invisible to the listener (Android: files/,
    /// which no file manager shows) names its own default, and every caller of
    /// `default_dir` -- the resolver, the panel's "is default", a reset --
    /// agrees on it.
    #[test]
    fn a_host_supplied_default_is_the_default() {
        let data = dir("host-default-data");
        let supplied = dir("host-default-music").join("Music");
        let paths = AppPaths::new(data).with_default_download_dir(supplied.clone());

        assert_eq!(default_dir(&paths), supplied);
    }

    /// Nothing chosen: downloads land in the host's default, created on
    /// demand like the built-in one.
    #[test]
    fn with_nothing_chosen_downloads_go_to_the_host_default() {
        let data = dir("host-default-resolve-data");
        let supplied = dir("host-default-resolve").join("Music");
        let paths = AppPaths::new(data).with_default_download_dir(supplied.clone());

        let resolved = resolve(&paths, &DownloadDir::default()).unwrap();

        assert_eq!(resolved, supplied);
        assert!(supplied.is_dir(), "created on demand");
    }

    /// The desktop supplies none and keeps its folder inside app data.
    #[test]
    fn without_a_host_default_the_app_data_folder_is_used() {
        let data = dir("no-host-default");
        let paths = AppPaths::new(data.clone());

        assert_eq!(default_dir(&paths), data.join("downloads"));
    }

    /// What the panel shows. Sizes are read, not assumed, and a folder that
    /// cannot be read is unknown rather than empty -- a zero there would read
    /// as "nothing is stored here", which is a different and wrong claim.
    #[test]
    fn a_folder_is_measured_by_what_is_in_it() {
        let base = dir("report");
        std::fs::write(base.join("a.m4a"), vec![0u8; 1000]).unwrap();
        std::fs::write(base.join("b.m4a"), vec![0u8; 2000]).unwrap();
        std::fs::create_dir_all(base.join("nested")).unwrap();

        let r = report(base.clone(), false);

        assert_eq!(r.used_bytes, Some(3000), "a directory is not a file");
        assert_eq!(r.file_count, 2);
        assert!(!r.is_default);

        let gone = report(base.join("not-here"), false);
        assert_eq!(gone.used_bytes, None, "unreadable is unknown, not zero");
        assert_eq!(gone.file_count, 0);
    }

    /// The number the feature exists for. Reported as absent rather than zero
    /// on a platform that will not answer, because a wrong zero here reads as
    /// a full disk -- exactly the thing being diagnosed.
    #[test]
    fn free_space_is_reported_for_a_real_drive() {
        let base = dir("free");

        match free_space(&base) {
            Some(free) => {
                eprintln!("free: {free} bytes ({:.1} GB)", free as f64 / 1024.0 / 1024.0 / 1024.0);
                assert!(free > 0, "a writable temp dir with no free space?");
            }
            None => eprintln!("skipped: this platform does not report free space"),
        }
    }

    /// Asked about a folder that does not exist yet, because a dialog can hand
    /// one back before anything creates it. The answer is about the volume.
    #[test]
    fn free_space_answers_for_a_folder_not_yet_created() {
        let base = dir("free-missing");
        let unborn = base.join("does").join("not").join("exist");

        assert_eq!(
            free_space(&unborn).is_some(),
            free_space(&base).is_some(),
            "the same volume should answer the same way"
        );
    }

    /// `rename` fails across volumes, which is the case this feature is for --
    /// "my drive is full" means the destination is a different drive. The copy
    /// fallback is the normal path here, not the exception.
    #[test]
    fn a_move_lands_the_file_at_the_destination() {
        let base = dir("move");
        let from = base.join("a.m4a");
        let to = base.join("moved").join("a.m4a");
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::write(&from, b"audio").unwrap();

        move_file(&from, &to).expect("the move should succeed");

        assert!(!from.exists(), "the original should be gone");
        assert_eq!(std::fs::read(&to).unwrap(), b"audio");
    }

    /// The path this feature actually takes. A full drive means the
    /// destination is a different volume, where a rename fails -- so the copy
    /// fallback is the normal case, not the exception, and it is the one a
    /// test calling `move_file` inside a temp directory never reaches.
    #[test]
    fn a_cross_volume_move_copies_and_then_removes_the_original() {
        let base = dir("copy-delete");
        let from = base.join("a.m4a");
        let to = base.join("b.m4a");
        std::fs::write(&from, b"audio").unwrap();

        copy_then_delete(&from, &to).expect("the copy should succeed");

        assert!(!from.exists(), "the original was left behind");
        assert_eq!(std::fs::read(&to).unwrap(), b"audio");
    }

    /// Whether downloads can go somewhere is asked by trying, and a chosen
    /// folder that cannot be created -- an unplugged drive, a parent replaced
    /// by a file -- is not usable. `resolve` turns that into "use the default"
    /// rather than into an error, because neither is the listener doing
    /// anything wrong.
    #[test]
    fn a_folder_that_cannot_be_created_is_not_usable() {
        let base = dir("usable");
        assert!(usable(&base.join("fresh")), "a creatable folder is usable");

        // A file where a directory would have to go.
        let blocker = base.join("blocked");
        std::fs::write(&blocker, b"not a directory").unwrap();
        assert!(
            !usable(&blocker.join("downloads")),
            "a path blocked by a file was called usable"
        );
    }

    /// The point is to reclaim space, so a move that leaves the original
    /// behind has not moved anything.
    #[test]
    fn a_move_never_leaves_the_original_behind() {
        let base = dir("move-clean");
        let from = base.join("a.m4a");
        let to = base.join("b.m4a");
        std::fs::write(&from, vec![0u8; 4096]).unwrap();

        move_file(&from, &to).unwrap();

        assert_eq!(report(base, false).file_count, 1);
    }
}

// --- the streaming cache, which is the same question again --------------

/// Where cached streamed audio is kept, when a folder has been chosen.
///
/// A second piece of state rather than a shared one, because they are genuinely
/// separate answers: downloads are things kept on purpose and belong wherever
/// there is room to keep them, while the cache is disposable and might
/// reasonably live on a fast disk instead. The same rules apply to both.
#[derive(Debug, Clone, Default)]
pub struct CacheDir(Arc<Mutex<Option<PathBuf>>>);

impl CacheDir {
    pub fn get(&self) -> Option<PathBuf> {
        self.0.lock().ok().and_then(|chosen| chosen.clone())
    }

    pub fn set(&self, path: Option<PathBuf>) {
        if let Ok(mut chosen) = self.0.lock() {
            *chosen = path;
        }
    }
}

/// The cache folder the app would use if nobody had chosen one.
pub fn default_cache_dir(paths: &AppPaths) -> PathBuf {
    paths.data_dir().join("cache").join("audio")
}

/// What a cache move did.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct CacheMove {
    pub folder: FolderReport,
    pub moved: u64,
    /// Files that could not be moved and were deleted instead.
    ///
    /// Not a failure worth stopping for: a cache entry is a copy of something
    /// the provider still has, so the cost is one re-download. Reported because
    /// "playable offline" quietly went down by this many.
    pub dropped: u64,
}

/// Reports where the cache is kept and what is there.
pub async fn cache_folder(
    paths: &AppPaths,
    cache: &crate::audio_cache::AudioCache,
) -> Result<FolderReport, String> {
    let in_use = cache.dir();
    let is_default = in_use == default_cache_dir(paths);

    crate::runtime::spawn_blocking(move || report(in_use, is_default))
        .await
        .map_err(|e| e.to_string())
}

/// Chooses where cached audio is kept, and moves what is already cached.
///
/// Unlike the download folder this moves the files as part of the change rather
/// than offering it separately. Nothing records a cached file's path, so a
/// cache left in the old folder is unreachable rather than merely misplaced --
/// see `audio_cache::relocate`. There is no useful "change it but leave them".
pub async fn set_cache_folder(
    paths: &AppPaths,
    pool: &sqlx::SqlitePool,
    chosen: &CacheDir,
    cache: &crate::audio_cache::AudioCache,
    preferences: &Preferences,
    path: Option<String>,
) -> Result<CacheMove, String> {
    // As with the download folder: saved once accepted, as chosen.
    let requested = path.clone();
    let destination = match path {
        None => {
            chosen.set(None);
            preferences.set(Setting::CacheFolder(None));
            default_cache_dir(paths)
        }
        Some(path) => {
            let library: Vec<String> = sqlx::query_scalar("SELECT path FROM library_folders")
                .fetch_all(pool)
                .await
                .map_err(|e| e.to_string())?;

            let checked = crate::runtime::spawn_blocking(move || {
                check_library_overlap(&path, &library)
            })
            .await
            .map_err(|e| e.to_string())??;

            chosen.set(Some(checked.clone()));
            preferences.set(Setting::CacheFolder(requested));
            checked
        }
    };

    let is_default = destination == default_cache_dir(paths);
    let cache = cache.clone();

    // Blocking, and off the runtime: this walks and copies a folder that can
    // hold a few hundred megabytes.
    let (moved, dropped) = {
        let destination = destination.clone();
        crate::runtime::spawn_blocking(move || {
            crate::audio_cache::relocate(&cache, &destination)
        })
        .await
        .map_err(|e| e.to_string())?
    };

    let folder = crate::runtime::spawn_blocking(move || report(destination, is_default))
        .await
        .map_err(|e| e.to_string())?;

    Ok(CacheMove {
        folder,
        moved,
        dropped,
    })
}
