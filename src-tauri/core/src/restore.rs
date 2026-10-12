//! Putting the saved settings back when the app starts.
//!
//! This used to be the frontend's job: each store read its own saved value
//! and pushed it at launch. It belongs here, because every shell needs the
//! same answer and none of them should have to know the order it must arrive
//! in. Restoring goes through the very paths a listener's change takes, so a
//! restored setting is clamped and checked exactly like a new one -- and since
//! those paths save what they apply, restoring an unchanged value writes
//! nothing back.

use std::sync::Arc;

use sqlx::SqlitePool;
use tokio::sync::watch;

use crate::audio_cache::{self, AudioCache};
use crate::download_dir::{self, CacheDir, DownloadDir};
use crate::paths::AppPaths;
use crate::player::{PlayerCommand, PlayerHandle};
use crate::preferences::Preferences;
use crate::settings::Settings;

pub use crate::equalizer::BAND_COUNT;

/// Sends the player its saved settings. Returns how many commands were sent,
/// each of which the player answers with one state emission.
///
/// Volume goes before mute: changing the volume unmutes, so the other order
/// would bring back a muted player unmuted.
pub fn player(player: &PlayerHandle, settings: &Settings) -> Result<usize, String> {
    let mut commands = vec![
        PlayerCommand::SetVolume(settings.volume),
        PlayerCommand::SetMuted(settings.muted),
        PlayerCommand::SetRepeat(settings.repeat),
        PlayerCommand::SetShuffle(settings.shuffle),
        PlayerCommand::SetVolumeCeiling(settings.volume_ceiling_db as f32),
        PlayerCommand::SetNormalize(settings.normalize_loudness),
        PlayerCommand::SetTargetLufs(settings.target_lufs as f32),
        PlayerCommand::SetGapless(settings.gapless),
        PlayerCommand::SetTrimSilence(settings.trim_silence),
        // Sent even when `None`, so "follow the system" is a choice that is
        // actually made rather than whatever the audio thread started with.
        PlayerCommand::SetOutputDevice(settings.output_device.clone()),
    ];
    if let Some(curve) = equalizer_curve(settings) {
        commands.push(PlayerCommand::SetEqualizerBands(curve));
    }
    commands.push(PlayerCommand::SetEqualizerEnabled(settings.equalizer_enabled));
    commands.push(PlayerCommand::SetKeepAbandoned(settings.keep_abandoned));
    // Last, so the track comes back on the device and at the level it was
    // left with rather than being rebuilt a moment later.
    if let Some(resume) = &settings.resume {
        commands.push(PlayerCommand::Restore {
            track_id: resume.track_id,
            position_secs: resume.position_secs,
        });
    }

    let sent = commands.len();
    for command in commands {
        player.send(command)?;
    }
    Ok(sent)
}

/// The saved equaliser curve, if there is one that fits.
///
/// `None` for no saved curve, because the engine already starts flat, and for
/// a curve with the wrong number of bands: gains are applied band by band, so
/// one saved for another layout would land on the wrong frequencies.
pub fn equalizer_curve(settings: &Settings) -> Option<Vec<f32>> {
    settings
        .equalizer_gains
        .as_ref()
        .filter(|gains| gains.len() == BAND_COUNT)
        .map(|gains| gains.iter().map(|&gain| gain as f32).collect())
}

/// Whether [`storage`] has finished putting the saved folders back.
///
/// The folder restore runs in the background -- a saved folder on a network
/// share can take seconds to answer, and the window should not wait for it --
/// so anything that asks which folder is in use, or changes it, waits on this
/// first. Asked too early, "which download folder?" gets the default and
/// reads as if the saved one were gone; changed too early, the restore
/// finishing afterwards would undo the listener's choice.
#[derive(Clone)]
pub struct StorageRestored(Arc<watch::Sender<bool>>);

impl Default for StorageRestored {
    fn default() -> Self {
        Self(Arc::new(watch::channel(false).0))
    }
}

impl StorageRestored {
    /// Returns once the restore has finished, at once if it already has.
    pub async fn wait(&self) {
        let mut done = self.0.subscribe();
        // Only fails if the sender is gone, which the `Arc` here rules out.
        let _ = done.wait_for(|finished| *finished).await;
    }

    fn mark(&self) {
        self.0.send_replace(true);
    }
}

/// Puts back the cache limit and the chosen download and cache folders.
///
/// Never fails. A saved folder that cannot be used -- an unplugged drive is
/// the usual reason -- leaves the default in use and the saved choice in
/// place, so it is used again once the drive is back. A shell that wants to
/// say so can compare the saved setting with the folder in use.
pub async fn storage(
    paths: &AppPaths,
    pool: &SqlitePool,
    preferences: &Preferences,
    downloads: &DownloadDir,
    cache_dir: &CacheDir,
    cache: &AudioCache,
    restored: &StorageRestored,
) {
    let settings = preferences.get();

    audio_cache::set_audio_cache_limit(cache, preferences, settings.audio_cache_limit_bytes);

    if settings.download_folder.is_some() {
        if let Err(e) = download_dir::set_download_folder(
            paths,
            pool,
            downloads,
            preferences,
            settings.download_folder.clone(),
        )
        .await
        {
            eprintln!("downloads are going to the default folder: {e}");
        }
    }

    // Only a folder that was actually chosen. "Moving" to the default would
    // walk and re-copy the whole cache on every launch.
    if settings.cache_folder.is_some() {
        if let Err(e) = download_dir::set_cache_folder(
            paths,
            pool,
            cache_dir,
            cache,
            preferences,
            settings.cache_folder.clone(),
        )
        .await
        {
            eprintln!("the streaming cache is using its default folder: {e}");
        }
    }

    // Whatever happened above is the answer now, including a fallback.
    restored.mark();
}
