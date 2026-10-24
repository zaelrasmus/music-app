//! The player group (odd/tasks/android-app.md T6): one method per desktop
//! player command (`src-tauri/src/shell/commands/player.rs`), each calling
//! the same `music_core::player` function with the same arguments.
//!
//! Not bridged, because Android routes audio itself (speaker, wired,
//! Bluetooth through the system's output switcher) and there is no device for
//! the app to pick: `output_status` and `set_output_device`. Startup still
//! sends `SetOutputDevice(None)` through `restore::player`, which is "follow
//! the system", the only choice that exists here.
//!
//! Every method blocks the calling thread on the core's runtime, so Kotlin
//! calls them off the main thread. Failures that happen after a command was
//! accepted (a track that will not resolve) arrive as `Listener::on_error`,
//! as on desktop.

use std::future::Future;

use music_core::player::{self as core_player, PlayerCommand};

use crate::events::{LoopPoints, RepeatMode, Sleep};
use crate::{failed, Core, FfiError};

fn block_on<T>(future: impl Future<Output = Result<T, String>>) -> Result<T, FfiError> {
    music_core::runtime::handle().block_on(future).map_err(failed)
}

#[uniffi::export]
impl Core {
    // --- queue ---------------------------------------------------------------

    /// `context_name` is shown as "Next from ..."; `None` leaves it generic.
    pub fn play_queue(
        &self,
        track_ids: Vec<i64>,
        start_index: u32,
        context_name: Option<String>,
    ) -> Result<(), FfiError> {
        block_on(core_player::play_queue(
            &self.player,
            track_ids,
            start_index as usize,
            context_name,
        ))
    }

    /// Queues to the front: plays after the current track.
    pub fn play_next(&self, track_id: i64) -> Result<(), FfiError> {
        block_on(core_player::play_next(&self.player, track_id))
    }

    /// Queues to the back.
    pub fn add_to_queue(&self, track_id: i64) -> Result<(), FfiError> {
        block_on(core_player::add_to_queue(&self.player, track_id))
    }

    /// `entry_id` is a manual row's `QueueEntry::entry_id`.
    pub fn remove_from_queue(&self, entry_id: u64) -> Result<(), FfiError> {
        block_on(core_player::remove_from_queue(&self.player, entry_id))
    }

    /// Plays a queued row now, dropping whatever was queued ahead of it.
    pub fn play_queued_entry(&self, entry_id: u64) -> Result<(), FfiError> {
        block_on(core_player::play_queued_entry(&self.player, entry_id))
    }

    /// Plays the nth row of "up next", counting from zero.
    pub fn play_upcoming(&self, offset: u32) -> Result<(), FfiError> {
        block_on(core_player::play_upcoming(&self.player, offset as usize))
    }

    pub fn reorder_queue(&self, entry_id: u64, to_index: u32) -> Result<(), FfiError> {
        block_on(core_player::reorder_queue(
            &self.player,
            entry_id,
            to_index as usize,
        ))
    }

    pub fn clear_queue(&self) -> Result<(), FfiError> {
        block_on(core_player::clear_queue(&self.player))
    }

    /// Answered by `Listener::on_queue`, not by a return value.
    pub fn request_queue_state(&self) -> Result<(), FfiError> {
        block_on(core_player::request_queue_state(&self.player))
    }

    /// Answered by `Listener::on_state`, not by a return value.
    pub fn request_player_state(&self) -> Result<(), FfiError> {
        block_on(core_player::request_player_state(&self.player))
    }

    /// Whether to keep a complete copy of tracks abandoned part-way through.
    pub fn set_keep_abandoned(&self, enabled: bool) -> Result<(), FfiError> {
        block_on(core_player::set_keep_abandoned(&self.player, enabled))
    }

    /// Puts a track back at a position without playing it. `Core::new`
    /// already does this for the last session (`restore::player`).
    pub fn restore_playback(&self, track_id: i64, position_secs: f64) -> Result<(), FfiError> {
        block_on(core_player::restore_playback(
            &self.player,
            track_id,
            position_secs,
        ))
    }

    // --- transport -----------------------------------------------------------

    pub fn toggle_play_pause(&self) -> Result<(), FfiError> {
        block_on(core_player::toggle_play_pause(&self.player))
    }

    /// Play, if not already playing. Not a desktop command: the desktop's
    /// media keys send `PlayerCommand::Resume` straight to the handle
    /// (`src-tauri/src/lib.rs`), and the media session is Android's media keys.
    pub fn resume(&self) -> Result<(), FfiError> {
        self.send(PlayerCommand::Resume)
    }

    /// Pause, if not already paused. See [`Core::resume`].
    pub fn pause(&self) -> Result<(), FfiError> {
        self.send(PlayerCommand::Pause)
    }

    pub fn next_track(&self) -> Result<(), FfiError> {
        block_on(core_player::next_track(&self.player))
    }

    pub fn previous_track(&self) -> Result<(), FfiError> {
        block_on(core_player::previous_track(&self.player))
    }

    pub fn stop(&self) -> Result<(), FfiError> {
        block_on(core_player::stop(&self.player))
    }

    pub fn seek(&self, position_secs: f64) -> Result<(), FfiError> {
        block_on(core_player::seek(&self.player, position_secs))
    }

    // --- modes ---------------------------------------------------------------

    pub fn set_repeat(&self, mode: RepeatMode) -> Result<(), FfiError> {
        block_on(core_player::set_repeat(&self.player, mode.into()))
    }

    pub fn set_shuffle(&self, shuffle: bool) -> Result<(), FfiError> {
        block_on(core_player::set_shuffle(&self.player, shuffle))
    }

    /// Plays the queued tracks round and round instead of consuming them.
    pub fn set_loop_queue(&self, on: bool) -> Result<(), FfiError> {
        block_on(core_player::set_loop_queue(&self.player, on))
    }

    /// Pause after a delay or at the end of the track; `None` cancels.
    pub fn set_sleep_timer(&self, sleep: Option<Sleep>) -> Result<(), FfiError> {
        block_on(core_player::set_sleep_timer(
            &self.player,
            sleep.map(Into::into),
        ))
    }

    /// The A-B loop of the current track; `None` clears it.
    pub fn set_loop_points(&self, points: Option<LoopPoints>) -> Result<(), FfiError> {
        block_on(core_player::set_loop_points(
            &self.player,
            points.map(|p| (p.start_secs, p.end_secs)),
        ))
    }

    // --- volume and sound ----------------------------------------------------

    /// The slider position, 0..=1.
    pub fn set_volume(&self, volume: f32) -> Result<(), FfiError> {
        block_on(core_player::set_volume(&self.player, volume))
    }

    pub fn set_muted(&self, muted: bool) -> Result<(), FfiError> {
        block_on(core_player::set_muted(&self.player, muted))
    }

    /// The top of the volume slider, in decibels below unity.
    pub fn set_volume_ceiling(&self, db: f32) -> Result<(), FfiError> {
        block_on(core_player::set_volume_ceiling(&self.player, db))
    }

    pub fn set_normalize(&self, on: bool) -> Result<(), FfiError> {
        block_on(core_player::set_normalize(&self.player, on))
    }

    /// The loudness tracks are corrected towards, in LUFS.
    pub fn set_target_lufs(&self, lufs: f32) -> Result<(), FfiError> {
        block_on(core_player::set_target_lufs(&self.player, lufs))
    }

    pub fn set_gapless(&self, on: bool) -> Result<(), FfiError> {
        block_on(core_player::set_gapless(&self.player, on))
    }

    pub fn set_trim_silence(&self, on: bool) -> Result<(), FfiError> {
        block_on(core_player::set_trim_silence(&self.player, on))
    }

    pub fn set_equalizer_enabled(&self, on: bool) -> Result<(), FfiError> {
        block_on(core_player::set_equalizer_enabled(&self.player, on))
    }

    /// Every band at once, in dB, low to high.
    pub fn set_equalizer_bands(&self, bands: Vec<f32>) -> Result<(), FfiError> {
        block_on(core_player::set_equalizer_bands(&self.player, bands))
    }

    /// The band centres in Hz, low to high.
    pub fn equalizer_bands(&self) -> Vec<f32> {
        music_core::runtime::handle().block_on(core_player::equalizer_bands())
    }
}
