//! Where the app keeps its files on this machine.
//!
//! The answer depends on the platform, and the shell is what knows the
//! platform: Tauri asks the OS on the desktop, and on Android the data
//! directory comes from the app's `Context`, not from anything Tauri owns. The
//! core only needs the answer. Resolved once at startup and handed in, so no
//! domain module has to reach back into the framework to find its own files.

use std::path::{Path, PathBuf};

use crate::sidecar::{JsRuntime, Tool};

#[derive(Debug, Clone)]
pub struct AppPaths {
    data_dir: PathBuf,
    ffmpeg: Option<PathBuf>,
    yt_dlp: Option<PathBuf>,
    default_download_dir: Option<PathBuf>,
    js_runtime: Option<JsRuntime>,
}

impl AppPaths {
    pub fn new(data_dir: PathBuf) -> Self {
        Self {
            data_dir,
            ffmpeg: None,
            yt_dlp: None,
            default_download_dir: None,
            js_runtime: None,
        }
    }

    /// Where downloads go when nobody has chosen a folder.
    ///
    /// The desktop supplies none: its default sits inside app data, which a
    /// file manager can reach. Android's app data (`files/`) is invisible to
    /// every other app, so it names a folder the listener can find instead.
    /// It must not be inside a library folder, for the same reason the
    /// built-in default is not (see `download_dir::default_dir`).
    pub fn with_default_download_dir(mut self, dir: PathBuf) -> Self {
        self.default_download_dir = Some(dir);
        self
    }

    /// The host's default download folder, if it named one.
    pub fn default_download_dir(&self) -> Option<&Path> {
        self.default_download_dir.as_deref()
    }

    /// Tools the host already knows the location of.
    ///
    /// The desktop supplies none and lets `sidecar::resolve` search. Android
    /// has to: its tools live in the app's native library directory under
    /// names of their own (`libffmpeg.so`, a yt-dlp shim), where no search
    /// would look.
    pub fn with_tool_paths(mut self, ffmpeg: Option<PathBuf>, yt_dlp: Option<PathBuf>) -> Self {
        self.ffmpeg = ffmpeg;
        self.yt_dlp = yt_dlp;
        self
    }

    /// The JavaScript runtime yt-dlp should use.
    ///
    /// The desktop supplies none and leaves yt-dlp to find one itself. Android
    /// has to: youtubedl-android ships quickjs as a library-named binary in the
    /// app's native library directory, where yt-dlp would never look, and
    /// without a runtime yt-dlp's YouTube extraction is deprecated.
    pub fn with_js_runtime(mut self, runtime: JsRuntime) -> Self {
        self.js_runtime = Some(runtime);
        self
    }

    /// The host's JavaScript runtime for yt-dlp, if it named one.
    pub fn js_runtime(&self) -> Option<&JsRuntime> {
        self.js_runtime.as_ref()
    }

    /// The per-user directory the app owns: database, staged tools, caches.
    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    /// Where the host said `tool` is, if it said.
    pub fn supplied_tool(&self, tool: Tool) -> Option<&Path> {
        match tool {
            Tool::Ffmpeg => self.ffmpeg.as_deref(),
            Tool::YtDlp => self.yt_dlp.as_deref(),
        }
    }
}
