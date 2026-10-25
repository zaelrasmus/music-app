use std::path::{Path, PathBuf};
use std::process::Command;

use crate::paths::AppPaths;

/// Stops Windows opening a console window for a child process.
///
/// A GUI application has no console of its own, so Windows creates one for
/// every child it spawns -- a black window that appears over the UI and stays
/// for as long as the child lives. That is a flicker for a quick yt-dlp resolve
/// and a window parked on top of the app for the entire length of a track,
/// since ffmpeg runs for the whole of it.
///
/// Invisible in development, because `tauri dev` runs from a terminal the child
/// can inherit. It only appears in the built app, which is the one place it
/// matters.
///
/// A no-op off Windows, where child processes have no such notion.
pub fn quiet(command: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        /// `CREATE_NO_WINDOW`, from the Windows process-creation flags.
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}

/// External programs the app shells out to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    /// Search and stream/download resolution.
    YtDlp,
    /// Decoding. Every format and every source -- local files included, since
    /// it replaced rodio's native decoder rather than only covering for it.
    Ffmpeg,
}

impl Tool {
    fn base_name(self) -> &'static str {
        match self {
            Tool::YtDlp => "yt-dlp",
            Tool::Ffmpeg => "ffmpeg",
        }
    }
}

#[cfg(windows)]
const EXE_SUFFIX: &str = ".exe";
#[cfg(not(windows))]
const EXE_SUFFIX: &str = "";

/// What the listener is told when there is no decoder.
///
/// One message, in one place, because this is the single failure that stops
/// *everything* playing -- local files included, since ffmpeg replaced rodio's
/// native decoder rather than only covering for it.
///
/// Written for someone who has never heard of ffmpeg. The old wording pointed
/// at `src-tauri/binaries/README.md`, which is a path in our source tree: fine
/// while this could only affect an Opus file on a developer's machine, useless
/// to a listener whose whole library has gone quiet. ffmpeg is bundled, so its
/// absence means the install is damaged rather than incomplete -- and security
/// software quarantining it is the most common way that happens.
pub const NO_DECODER: &str = "Playback needs ffmpeg, which is missing from this \
     installation. It normally ships with the app, so this usually means some \
     files did not install or security software removed them. Reinstalling \
     should put it back.";

/// Whether a failure is the decoder being absent, not the track being bad.
///
/// The distinction decides what the player does next. An unplayable track is
/// worth skipping past -- the next one may be fine. A missing decoder is not:
/// every track will fail identically, so skipping only walks the queue and
/// buries the reason under two tracks that never had a chance.
pub fn is_missing_decoder(message: &str) -> bool {
    message == NO_DECODER
}

#[derive(Debug, Clone)]
pub struct Resolved {
    pub path: PathBuf,
}

/// Sub-directory of app data holding staged, updatable copies of the tools.
///
/// One constant rather than two string literals: `seed` writes here and
/// `resolve` reads here, and the two drifting apart would look exactly like
/// an update that silently never took effect.
pub(crate) const STAGED_DIR: &str = "bin";

/// Extension of the file recording which bundle the staged copy came from.
const MARKER_EXTENSION: &str = "seed";

/// Extension of the half-written copy, before it is renamed into place.
const PENDING_EXTENSION: &str = "pending";

/// What `seed` did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seed {
    /// The staged copy already came from this bundle; nothing was written.
    Unchanged,
    /// The bundled binary was copied into app data.
    Refreshed,
}

/// Stages the bundled copy of `tool` in app data, where it can update itself.
///
/// yt-dlp rewrites its own executable when it updates, which needs a writable
/// directory. The install directory is not one on Windows without elevation,
/// so a binary that only ever lives there can never be updated -- the app
/// would be stuck with whatever shipped until it is reinstalled.
///
/// Call this *before* `resolve`, not after. From the first launch onwards
/// every caller then gets the same app-data path, so a binary replaced
/// underneath is picked up by the next spawn rather than at the next launch.
///
/// Only ever staged from a bundled copy, never from PATH: a developer's own
/// yt-dlp is a fallback for running the app, not something to install into
/// the user's profile behind their back.
pub fn seed(paths: &AppPaths, tool: Tool) -> Result<Seed, String> {
    let file_name = format!("{}{EXE_SUFFIX}", tool.base_name());

    let source = bundled_candidates(tool, &file_name)
        .into_iter()
        .find(|candidate| is_executable_file(candidate))
        .ok_or_else(|| format!("No bundled {} to stage.", tool.base_name()))?;

    stage(&source, &paths.data_dir().join(STAGED_DIR).join(&file_name))
}

/// Copies `source` to `target`, unless the copy already there came from it.
///
/// Split out from `seed` because everything interesting is here and none of it
/// needs to know where app data lives.
///
/// The comparison is against the *bundle*, not against version numbers. A
/// staged copy that has since updated itself past the bundle is therefore
/// rolled back when the app is upgraded, which is deliberate: it costs at most
/// the days between the bundled build and the newest one, the update check
/// wins them straight back, and the alternative is running two yt-dlp
/// processes on every launch just to compare versions.
fn stage(source: &Path, target: &Path) -> Result<Seed, String> {
    let stamp = bundle_stamp(source)?;

    if target.is_file() {
        let marker = std::fs::read_to_string(target.with_extension(MARKER_EXTENSION));
        if marker.is_ok_and(|recorded| recorded.trim() == stamp) {
            return Ok(Seed::Unchanged);
        }
    }

    let dir = target
        .parent()
        .ok_or_else(|| "The staging path has no directory.".to_string())?;
    std::fs::create_dir_all(dir)
        .map_err(|e| format!("Could not create {}: {e}", dir.display()))?;

    // Copied beside the target and renamed, because an interrupted copy
    // straight onto the target would leave a truncated executable exactly
    // where `resolve` looks first -- worse than no staged copy at all.
    //
    // The rename fails on Windows if the target is currently running, which
    // only a second instance of the app can arrange. That is why the caller
    // treats a failure here as "carry on with what is already there".
    let pending = target.with_extension(PENDING_EXTENSION);
    std::fs::copy(source, &pending)
        .map_err(|e| format!("Could not stage {}: {e}", source.display()))?;
    std::fs::rename(&pending, target)
        .map_err(|e| format!("Could not replace {}: {e}", target.display()))?;

    // Written last. A marker missing after a successful copy costs one
    // redundant copy on the next launch; a marker written before the copy
    // would claim a binary that is not there.
    std::fs::write(target.with_extension(MARKER_EXTENSION), &stamp)
        .map_err(|e| format!("Could not record the staged version: {e}"))?;

    Ok(Seed::Refreshed)
}

/// Identifies the bundle a staged copy came from.
///
/// Length and modification time, not a hash: this runs on every launch, the
/// file is ~18 MB, and the question being asked is only "is this the same file
/// the installer put there", which a rebuild or a reinstall always changes.
fn bundle_stamp(source: &Path) -> Result<String, String> {
    let meta = std::fs::metadata(source)
        .map_err(|e| format!("Could not read {}: {e}", source.display()))?;

    let modified = meta
        .modified()
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|since| since.as_secs())
        .unwrap_or_default();

    Ok(format!("{}-{modified}", meta.len()))
}

/// Finds `tool`, preferring the most up-to-date copy.
///
/// Order matters and is deliberate:
///
/// 1. **App data** -- yt-dlp breaks whenever YouTube changes, so it must be
///    updatable without reinstalling the app. A shipped sidecar lives in the
///    install directory, which is not writable without elevation on Windows,
///    so `yt-dlp -U` cannot be the update path. Writing a fresh copy into app
///    data and preferring it here is what makes updates possible at all.
/// 2. **Bundled sidecar** -- the version shipped with the app; a floor, not a
///    ceiling.
/// 3. **PATH** -- last resort so a developer with these tools installed can run
///    the app before any binaries have been staged.
///
/// Before all three: a path the host supplied (`AppPaths::with_tool_paths`),
/// which is the only way Android's tools can be found. A supplied path that is
/// gone is an error rather than a reason to search on: the host said where
/// the tool is, so anything else found would not be the tool it meant.
pub fn resolve(paths: &AppPaths, tool: Tool) -> Result<Resolved, String> {
    if let Some(supplied) = paths.supplied_tool(tool) {
        if is_executable_file(supplied) {
            return Ok(Resolved {
                path: supplied.to_path_buf(),
            });
        }
        return Err(format!(
            "Could not find {} at {}.",
            tool.base_name(),
            supplied.display()
        ));
    }

    let file_name = format!("{}{EXE_SUFFIX}", tool.base_name());

    let candidate = paths.data_dir().join(STAGED_DIR).join(&file_name);
    if is_executable_file(&candidate) {
        return Ok(Resolved { path: candidate });
    }

    for candidate in bundled_candidates(tool, &file_name) {
        if is_executable_file(&candidate) {
            return Ok(Resolved { path: candidate });
        }
    }

    if let Some(candidate) = find_on_path(&file_name) {
        return Ok(Resolved { path: candidate });
    }

    Err(format!(
        "Could not find {}. Place it in the app's bin folder, bundle it as a \
         sidecar, or install it on your PATH.",
        tool.base_name()
    ))
}

/// yt-dlp as the core runs it: where it is, and how the host wants it run.
///
/// Carried instead of a bare path wherever yt-dlp is called, so the host's
/// settings travel with it to the player and its helpers, which never see
/// `AppPaths`. `command` is the only place an extraction command is built, so
/// a new call site cannot forget them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct YtDlp {
    path: PathBuf,
    js_runtime: Option<JsRuntime>,
}

/// A JavaScript runtime the host ships for yt-dlp, which needs one to solve
/// YouTube's challenges. Only the runtimes a host actually supplies; yt-dlp
/// also knows deno, node and bun.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JsRuntime {
    /// A QuickJS binary (youtubedl-android ships one as `libqjs.so`).
    QuickJs(PathBuf),
}

impl JsRuntime {
    /// The value of yt-dlp's `--js-runtimes RUNTIME[:PATH]`.
    fn spec(&self) -> std::ffi::OsString {
        let (name, path) = match self {
            JsRuntime::QuickJs(path) => ("quickjs:", path),
        };
        let mut spec = std::ffi::OsString::from(name);
        spec.push(path);
        spec
    }
}

impl YtDlp {
    /// yt-dlp at `path`, run with nothing extra.
    pub fn at(path: PathBuf) -> Self {
        Self {
            path,
            js_runtime: None,
        }
    }

    /// Finds yt-dlp (see [`resolve`]) and takes the host's settings for it.
    pub fn resolve(paths: &AppPaths) -> Result<Self, String> {
        let found = resolve(paths, Tool::YtDlp)?;
        Ok(Self::at(found.path).with_js_runtime(paths.js_runtime().cloned()))
    }

    /// The JavaScript runtime yt-dlp is told to use. `None` leaves yt-dlp to
    /// find its own.
    pub fn with_js_runtime(mut self, runtime: Option<JsRuntime>) -> Self {
        self.js_runtime = runtime;
        self
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// A yt-dlp command carrying the host's settings, for the caller to add
    /// its own arguments to.
    ///
    /// The settings go first, so they stay options before the URL whatever
    /// the caller appends.
    pub fn command(&self) -> Command {
        let mut command = Command::new(&self.path);
        quiet(&mut command);
        if let Some(runtime) = &self.js_runtime {
            command.arg("--js-runtimes").arg(runtime.spec());
        }
        command
    }
}

/// Locations the bundled copy might live in.
///
/// `tool` is read only by the development branch below, which reconstructs the
/// triple-suffixed name; a release build derives everything from `file_name`.
#[cfg_attr(not(debug_assertions), allow(unused_variables))]
fn bundled_candidates(tool: Tool, file_name: &str) -> Vec<PathBuf> {
    let mut candidates = Vec::new();

    // Bundled: Tauri strips the target triple and drops the binary next to the
    // app executable.
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join(file_name));
        }
    }

    // Development: the staged sidecar still carries its triple suffix, and the
    // executable sits in target/debug rather than beside it.
    #[cfg(debug_assertions)]
    {
        // The core is its own package; the sidecars stay beside the Tauri app.
        let staged = Path::new(env!("CARGO_MANIFEST_DIR")).join("../binaries");
        candidates.push(staged.join(format!(
            "{}-{}{EXE_SUFFIX}",
            tool.base_name(),
            current_target_triple()
        )));
        candidates.push(staged.join(file_name));
    }

    candidates
}

/// The staged binary, without app paths to resolve it from.
///
/// Tests that exercise a real sidecar have no Tauri app to ask, and the
/// alternative -- reaching for whatever `ffmpeg` is on PATH -- would quietly
/// test a different binary from the one that ships.
///
/// Deliberately *not* `#[cfg(test)]`. The integration tests in `tests/`
/// compile against this crate as an ordinary dependency, where a `cfg(test)`
/// item is invisible -- and they need this more than the unit tests do: since
/// ffmpeg became the only decoder, any test that plays audio at all has to
/// hand the player a real one.
#[doc(hidden)]
pub fn staged_for_tests(tool: Tool) -> Option<std::path::PathBuf> {
    let file_name = format!("{}{EXE_SUFFIX}", tool.base_name());
    // The core is its own package; the sidecars stay beside the Tauri app.
    let staged = Path::new(env!("CARGO_MANIFEST_DIR")).join("../binaries");

    bundled_candidates(tool, &file_name)
        .into_iter()
        // The staged copies again, unconditionally. `bundled_candidates` only
        // looks here in a debug build, and a test binary lives in
        // `target/<profile>/deps` where nothing is staged beside it -- so
        // without this a `--release` test run finds no sidecar at all.
        .chain([
            staged.join(format!(
                "{}-{}{EXE_SUFFIX}",
                tool.base_name(),
                current_target_triple()
            )),
            staged.join(&file_name),
        ])
        .find(|path| path.exists())
}

/// The triple Tauri uses when naming staged sidecars.
fn current_target_triple() -> &'static str {
    // Set by build.rs; falls back to the host triple this crate was built for.
    option_env!("TAURI_ENV_TARGET_TRIPLE").unwrap_or(DEFAULT_TRIPLE)
}

#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
const DEFAULT_TRIPLE: &str = "x86_64-pc-windows-msvc";
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
const DEFAULT_TRIPLE: &str = "aarch64-apple-darwin";
#[cfg(all(target_os = "macos", target_arch = "x86_64"))]
const DEFAULT_TRIPLE: &str = "x86_64-apple-darwin";
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
const DEFAULT_TRIPLE: &str = "x86_64-unknown-linux-gnu";
#[cfg(all(target_os = "android", target_arch = "x86_64"))]
const DEFAULT_TRIPLE: &str = "x86_64-linux-android";
#[cfg(all(target_os = "android", target_arch = "aarch64"))]
const DEFAULT_TRIPLE: &str = "aarch64-linux-android";

fn is_executable_file(path: &Path) -> bool {
    path.is_file()
}

fn find_on_path(file_name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join(file_name))
        .find(|candidate| is_executable_file(candidate))
}

// --- commands ----------------------------------------------------------

/// Whether playback is possible at all, for the UI to say so up front.
///
/// Worth a command of its own because the alternative is discovering it by
/// pressing play: the library lists, the playlists open, the settings work,
/// and then every track fails. Asking once at launch lets the app say what is
/// wrong while the listener is still looking at a screen that seems fine.
#[derive(Debug, Clone, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct DecoderStatus {
    /// False means nothing will play, whatever is clicked.
    pub present: bool,
    /// Shown only in the failure case, where "which ffmpeg?" is the first
    /// question anyone debugging this will ask.
    pub path: Option<String>,
    /// The same words the player would use, so the banner and the error a
    /// listener sees after pressing play cannot drift apart.
    pub message: Option<String>,
}

pub fn decoder_status(paths: &AppPaths) -> DecoderStatus {
    match resolve(paths, Tool::Ffmpeg) {
        Ok(found) => DecoderStatus {
            present: true,
            path: Some(found.path.display().to_string()),
            message: None,
        },
        Err(_) => DecoderStatus {
            present: false,
            path: None,
            message: Some(NO_DECODER.to_string()),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tool_names_do_not_carry_an_extension() {
        // The extension is added once, in one place; baking it into the name
        // would double it up on Windows.
        assert_eq!(Tool::YtDlp.base_name(), "yt-dlp");
        assert_eq!(Tool::Ffmpeg.base_name(), "ffmpeg");
    }

    #[test]
    fn a_missing_binary_is_not_found_on_path() {
        assert!(find_on_path("definitely-not-a-real-binary-xyzzy").is_none());
    }

    /// An app data directory with a staged yt-dlp in it, freshly made.
    fn data_dir_with_staged_yt_dlp(name: &str) -> (PathBuf, PathBuf) {
        let dir = std::env::temp_dir().join(format!("music-app-resolve-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        let staged = dir.join(STAGED_DIR).join(format!("yt-dlp{EXE_SUFFIX}"));
        std::fs::create_dir_all(staged.parent().unwrap()).unwrap();
        std::fs::write(&staged, b"staged").unwrap();
        (dir, staged)
    }

    /// A host that knows where its tools are (Android: inside the app's
    /// native library directory, under names of its own) is believed before
    /// any search -- including over a staged copy, which would otherwise win.
    #[test]
    fn a_tool_path_the_host_supplied_wins() {
        let (dir, _staged) = data_dir_with_staged_yt_dlp("supplied");
        let supplied = dir.join("libytdlpshim.so");
        std::fs::write(&supplied, b"shim").unwrap();

        let paths = AppPaths::new(dir).with_tool_paths(None, Some(supplied.clone()));

        assert_eq!(resolve(&paths, Tool::YtDlp).unwrap().path, supplied);
    }

    /// Falling back would hide a broken install behind whatever else happens
    /// to be lying around, so the supplied path is named instead.
    #[test]
    fn a_supplied_tool_that_is_gone_is_reported_not_searched_past() {
        let (dir, _staged) = data_dir_with_staged_yt_dlp("supplied-gone");
        let supplied = dir.join("libytdlpshim.so");

        let paths = AppPaths::new(dir).with_tool_paths(None, Some(supplied.clone()));
        let error = resolve(&paths, Tool::YtDlp).unwrap_err();

        assert!(error.contains("yt-dlp"), "got: {error}");
        assert!(error.contains(&supplied.display().to_string()), "got: {error}");
    }

    /// The desktop supplies nothing, and keeps its order: the staged copy.
    #[test]
    fn without_a_supplied_path_the_staged_copy_is_used() {
        let (dir, staged) = data_dir_with_staged_yt_dlp("not-supplied");

        let paths = AppPaths::new(dir.clone());
        assert_eq!(resolve(&paths, Tool::YtDlp).unwrap().path, staged);

        // Supplying only the other tool changes nothing for this one.
        let paths = AppPaths::new(dir.clone()).with_tool_paths(Some(dir.join("ffmpeg")), None);
        assert_eq!(resolve(&paths, Tool::YtDlp).unwrap().path, staged);
    }

    /// The arguments a command was built with, as strings.
    fn args_of(command: &Command) -> Vec<String> {
        command
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect()
    }

    /// Android's yt-dlp has no JS runtime of its own to find, so the host names
    /// youtubedl-android's quickjs. It goes first, ahead of the caller's own
    /// arguments, so it is an option before the URL whatever the caller adds.
    /// The host gives only the binary; the `RUNTIME:PATH` form is yt-dlp's.
    #[test]
    fn a_supplied_js_runtime_is_passed_to_yt_dlp() {
        let yt_dlp = YtDlp::at(PathBuf::from("yt-dlp"))
            .with_js_runtime(Some(JsRuntime::QuickJs(PathBuf::from("/app/lib/libqjs.so"))));

        let mut command = yt_dlp.command();
        command.args(["-J", "https://www.youtube.com/watch?v=x"]);

        assert_eq!(command.get_program(), "yt-dlp");
        assert_eq!(
            args_of(&command),
            [
                "--js-runtimes",
                "quickjs:/app/lib/libqjs.so",
                "-J",
                "https://www.youtube.com/watch?v=x"
            ]
        );
    }

    /// The desktop supplies none and keeps yt-dlp's own runtime search.
    #[test]
    fn without_a_js_runtime_yt_dlp_gets_only_the_callers_arguments() {
        let mut command = YtDlp::at(PathBuf::from("yt-dlp")).command();
        command.args(["-J", "https://www.youtube.com/watch?v=x"]);

        assert_eq!(args_of(&command), ["-J", "https://www.youtube.com/watch?v=x"]);
    }

    /// Resolving through `AppPaths` carries both halves of what the host said.
    #[test]
    fn yt_dlp_resolved_from_app_paths_carries_the_hosts_js_runtime() {
        let (dir, staged) = data_dir_with_staged_yt_dlp("js-runtime");

        let paths = AppPaths::new(dir.clone())
            .with_js_runtime(JsRuntime::QuickJs(PathBuf::from("/app/lib/libqjs.so")));
        let yt_dlp = YtDlp::resolve(&paths).unwrap();
        assert_eq!(yt_dlp.path(), staged);
        assert_eq!(
            args_of(&yt_dlp.command()),
            ["--js-runtimes", "quickjs:/app/lib/libqjs.so"]
        );

        let yt_dlp = YtDlp::resolve(&AppPaths::new(dir)).unwrap();
        assert!(args_of(&yt_dlp.command()).is_empty());
    }

    /// A source bundle and an empty staging directory, both freshly made.
    fn bundle(name: &str, bytes: &[u8]) -> (PathBuf, PathBuf) {
        let dir = std::env::temp_dir().join(format!("music-app-seed-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let source = dir.join("bundled-yt-dlp");
        std::fs::write(&source, bytes).unwrap();

        (source, dir.join(STAGED_DIR).join("yt-dlp"))
    }

    #[test]
    fn staging_copies_the_bundle_into_a_directory_that_does_not_exist_yet() {
        let (source, target) = bundle("first-run", b"bundled");

        assert_eq!(stage(&source, &target), Ok(Seed::Refreshed));
        assert_eq!(std::fs::read(&target).unwrap(), b"bundled");
    }

    #[test]
    fn staging_the_same_bundle_twice_writes_once() {
        let (source, target) = bundle("unchanged", b"bundled");
        stage(&source, &target).unwrap();

        // Stands in for a self-update: whatever is at the target now, the
        // second launch must leave it alone. Comparing lengths or timestamps
        // would only prove the file was not *changed*, not that it was never
        // rewritten with identical bytes.
        std::fs::write(&target, b"updated-itself").unwrap();

        assert_eq!(stage(&source, &target), Ok(Seed::Unchanged));
        assert_eq!(
            std::fs::read(&target).unwrap(),
            b"updated-itself",
            "an unchanged bundle must not overwrite a newer staged copy"
        );
    }

    #[test]
    fn a_changed_bundle_replaces_the_staged_copy() {
        let (source, target) = bundle("upgrade", b"bundled");
        stage(&source, &target).unwrap();

        // What installing a new version of the app does.
        std::fs::write(&source, b"bundled-but-newer").unwrap();

        assert_eq!(stage(&source, &target), Ok(Seed::Refreshed));
        assert_eq!(std::fs::read(&target).unwrap(), b"bundled-but-newer");
    }

    #[test]
    fn a_staged_copy_with_no_marker_is_staged_again() {
        let (source, target) = bundle("no-marker", b"bundled");
        stage(&source, &target).unwrap();
        std::fs::remove_file(target.with_extension(MARKER_EXTENSION)).unwrap();

        assert_eq!(
            stage(&source, &target),
            Ok(Seed::Refreshed),
            "an unexplained binary is not evidence of anything, and re-staging \
             costs one copy"
        );
    }

    #[test]
    fn staging_leaves_nothing_half_written_behind() {
        let (source, target) = bundle("pending", b"bundled");
        stage(&source, &target).unwrap();

        assert!(
            !target.with_extension(PENDING_EXTENSION).exists(),
            "the copy is renamed into place, not left beside it"
        );
    }
}
