//! The app-wide group (odd/tasks/android-app.md T11): one method per desktop
//! command in `src-tauri/src/shell/commands/{covers,settings,sidecar}.rs`
//! that v1 needs (D1): the cover folder and playlist covers, the saved
//! settings and whether anything can play. Each calls the same `music_core`
//! function with the same arguments; records copy the core's types field by
//! field, destructured so a new core field fails the build here rather than
//! going missing. The radio commands the desktop keeps in `settings.rs` are
//! in `discover` (T9).
//!
//! The startup cover sweep is wired in `Core::new`, as in the desktop's
//! composition root.
//!
//! The playlist cover methods block the calling thread on the core's runtime
//! (database and disk), so Kotlin calls them off the main thread.

use std::future::Future;

use music_core::{covers, settings, sidecar};

use crate::events::RepeatMode;
use crate::{failed, Core, FfiError};

fn block_on<T>(future: impl Future<Output = Result<T, String>>) -> Result<T, FfiError> {
    music_core::runtime::handle().block_on(future).map_err(failed)
}

// --- records -----------------------------------------------------------------

/// `music_core::settings::Resume`: where the last session left off.
#[derive(uniffi::Record)]
pub struct Resume {
    pub track_id: i64,
    pub position_secs: f64,
}

impl From<settings::Resume> for Resume {
    fn from(r: settings::Resume) -> Self {
        let settings::Resume {
            track_id,
            position_secs,
        } = r;
        Self {
            track_id,
            position_secs,
        }
    }
}

/// `music_core::settings::Settings`: every domain preference, with its value
/// or its default.
#[derive(uniffi::Record)]
pub struct Settings {
    /// Linear gain, 0 to 1.
    pub volume: f32,
    pub muted: bool,
    pub repeat: RepeatMode,
    pub shuffle: bool,
    pub volume_ceiling_db: f64,
    pub normalize_loudness: bool,
    pub target_lufs: f64,
    pub gapless: bool,
    pub trim_silence: bool,
    /// `None` follows the system default device.
    pub output_device: Option<String>,
    /// `None` is the flat curve.
    pub equalizer_gains: Option<Vec<f64>>,
    pub equalizer_enabled: bool,
    pub keep_abandoned: bool,
    pub audio_cache_limit_bytes: u64,
    /// `None` is the default folder.
    pub download_folder: Option<String>,
    /// `None` is the default folder.
    pub cache_folder: Option<String>,
    pub autoplay_radio: bool,
    pub resume: Option<Resume>,
}

impl From<settings::Settings> for Settings {
    fn from(s: settings::Settings) -> Self {
        let settings::Settings {
            volume,
            muted,
            repeat,
            shuffle,
            volume_ceiling_db,
            normalize_loudness,
            target_lufs,
            gapless,
            trim_silence,
            output_device,
            equalizer_gains,
            equalizer_enabled,
            keep_abandoned,
            audio_cache_limit_bytes,
            download_folder,
            cache_folder,
            autoplay_radio,
            resume,
        } = s;
        Self {
            volume,
            muted,
            repeat: repeat.into(),
            shuffle,
            volume_ceiling_db,
            normalize_loudness,
            target_lufs,
            gapless,
            trim_silence,
            output_device,
            equalizer_gains,
            equalizer_enabled,
            keep_abandoned,
            audio_cache_limit_bytes,
            download_folder,
            cache_folder,
            autoplay_radio,
            resume: resume.map(Into::into),
        }
    }
}

/// `music_core::sidecar::DecoderStatus`: whether ffmpeg is there, so a
/// screen can say nothing will play before the listener presses play.
#[derive(uniffi::Record)]
pub struct DecoderStatus {
    /// False means nothing will play, whatever is pressed.
    pub present: bool,
    pub path: Option<String>,
    /// The same words the player would use.
    pub message: Option<String>,
}

impl From<sidecar::DecoderStatus> for DecoderStatus {
    fn from(d: sidecar::DecoderStatus) -> Self {
        let sidecar::DecoderStatus {
            present,
            path,
            message,
        } = d;
        Self {
            present,
            path,
            message,
        }
    }
}

#[uniffi::export]
impl Core {
    // --- covers (commands/covers.rs) ------------------------------------------

    /// Where cover files live; a cover key names a file in it.
    pub fn cover_dir(&self) -> String {
        covers::cover_dir(&self.covers)
    }

    /// Copies the image at `path` into the cover store and makes it the
    /// playlist's artwork.
    pub fn set_playlist_cover(&self, playlist_id: i64, path: String) -> Result<(), FfiError> {
        block_on(covers::set_playlist_cover(&self.pool, &self.covers, playlist_id, path))
    }

    /// Drops the playlist's artwork; the file is left for the next sweep.
    pub fn clear_playlist_cover(&self, playlist_id: i64) -> Result<(), FfiError> {
        block_on(covers::clear_playlist_cover(&self.pool, playlist_id))
    }

    // --- settings (commands/settings.rs) --------------------------------------

    /// The domain settings as they are now.
    pub fn settings(&self) -> Settings {
        self.preferences.get().into()
    }

    // --- sidecar (commands/sidecar.rs) ----------------------------------------

    /// Whether ffmpeg can be found, so whether anything can play.
    pub fn decoder_status(&self) -> DecoderStatus {
        sidecar::decoder_status(&self.paths).into()
    }
}
