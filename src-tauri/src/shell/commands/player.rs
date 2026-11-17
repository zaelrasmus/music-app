use tauri::State;

use music_core::device_watch::ActiveOutput;
use music_core::history::PlaySource;
use music_core::player::{OutputStatus, PlayerHandle, RepeatMode, Sleep};

/// `source` is optional, so a caller that does not say what it plays keeps
/// working: its plays are logged as unknown.
#[tauri::command]
pub async fn play_queue(
    track_ids: Vec<i64>,
    start_index: usize,
    context_name: Option<String>,
    source: Option<PlaySource>,
    player: State<'_, PlayerHandle>,
) -> Result<(), String> {
    match source {
        Some(source) => {
            music_core::player::play_queue_from(&player, track_ids, start_index, context_name, source)
                .await
        }
        None => music_core::player::play_queue(&player, track_ids, start_index, context_name).await,
    }
}

#[tauri::command]
pub async fn play_next(track_id: i64, player: State<'_, PlayerHandle>) -> Result<(), String> {
    music_core::player::play_next(&player, track_id).await
}

#[tauri::command]
pub async fn add_to_queue(track_id: i64, player: State<'_, PlayerHandle>) -> Result<(), String> {
    music_core::player::add_to_queue(&player, track_id).await
}

#[tauri::command]
pub async fn remove_from_queue(
    entry_id: u64,
    player: State<'_, PlayerHandle>,
) -> Result<(), String> {
    music_core::player::remove_from_queue(&player, entry_id).await
}

#[tauri::command]
pub async fn play_queued_entry(
    entry_id: u64,
    player: State<'_, PlayerHandle>,
) -> Result<(), String> {
    music_core::player::play_queued_entry(&player, entry_id).await
}

#[tauri::command]
pub async fn play_upcoming(offset: usize, player: State<'_, PlayerHandle>) -> Result<(), String> {
    music_core::player::play_upcoming(&player, offset).await
}

#[tauri::command]
pub async fn reorder_queue(
    entry_id: u64,
    to_index: usize,
    player: State<'_, PlayerHandle>,
) -> Result<(), String> {
    music_core::player::reorder_queue(&player, entry_id, to_index).await
}

#[tauri::command]
pub async fn clear_queue(player: State<'_, PlayerHandle>) -> Result<(), String> {
    music_core::player::clear_queue(&player).await
}

#[tauri::command]
pub async fn request_queue_state(player: State<'_, PlayerHandle>) -> Result<(), String> {
    music_core::player::request_queue_state(&player).await
}

#[tauri::command]
pub async fn request_player_state(player: State<'_, PlayerHandle>) -> Result<(), String> {
    music_core::player::request_player_state(&player).await
}

#[tauri::command]
pub async fn set_keep_abandoned(
    enabled: bool,
    player: State<'_, PlayerHandle>,
) -> Result<(), String> {
    music_core::player::set_keep_abandoned(&player, enabled).await
}

#[tauri::command]
pub async fn restore_playback(
    track_id: i64,
    position_secs: f64,
    player: State<'_, PlayerHandle>,
) -> Result<(), String> {
    music_core::player::restore_playback(&player, track_id, position_secs).await
}

#[tauri::command]
pub async fn toggle_play_pause(player: State<'_, PlayerHandle>) -> Result<(), String> {
    music_core::player::toggle_play_pause(&player).await
}

#[tauri::command]
pub async fn next_track(player: State<'_, PlayerHandle>) -> Result<(), String> {
    music_core::player::next_track(&player).await
}

#[tauri::command]
pub async fn previous_track(player: State<'_, PlayerHandle>) -> Result<(), String> {
    music_core::player::previous_track(&player).await
}

#[tauri::command]
pub async fn stop(player: State<'_, PlayerHandle>) -> Result<(), String> {
    music_core::player::stop(&player).await
}

#[tauri::command]
pub async fn set_volume(volume: f32, player: State<'_, PlayerHandle>) -> Result<(), String> {
    music_core::player::set_volume(&player, volume).await
}

#[tauri::command]
pub async fn set_muted(muted: bool, player: State<'_, PlayerHandle>) -> Result<(), String> {
    music_core::player::set_muted(&player, muted).await
}

#[tauri::command]
pub async fn set_repeat(mode: RepeatMode, player: State<'_, PlayerHandle>) -> Result<(), String> {
    music_core::player::set_repeat(&player, mode).await
}

#[tauri::command]
pub async fn set_loop_queue(on: bool, player: State<'_, PlayerHandle>) -> Result<(), String> {
    music_core::player::set_loop_queue(&player, on).await
}

#[tauri::command]
pub async fn set_volume_ceiling(db: f32, player: State<'_, PlayerHandle>) -> Result<(), String> {
    music_core::player::set_volume_ceiling(&player, db).await
}

#[tauri::command]
pub async fn set_normalize(on: bool, player: State<'_, PlayerHandle>) -> Result<(), String> {
    music_core::player::set_normalize(&player, on).await
}

#[tauri::command]
pub async fn output_status(active: State<'_, ActiveOutput>) -> Result<OutputStatus, String> {
    music_core::player::output_status(&active).await
}

#[tauri::command]
pub async fn set_output_device(
    id: Option<String>,
    player: State<'_, PlayerHandle>,
) -> Result<(), String> {
    music_core::player::set_output_device(&player, id).await
}

#[tauri::command]
pub async fn set_gapless(on: bool, player: State<'_, PlayerHandle>) -> Result<(), String> {
    music_core::player::set_gapless(&player, on).await
}

#[tauri::command]
pub async fn set_trim_silence(on: bool, player: State<'_, PlayerHandle>) -> Result<(), String> {
    music_core::player::set_trim_silence(&player, on).await
}

#[tauri::command]
pub async fn set_shuffle(shuffle: bool, player: State<'_, PlayerHandle>) -> Result<(), String> {
    music_core::player::set_shuffle(&player, shuffle).await
}

#[tauri::command]
pub async fn set_sleep_timer(
    sleep: Option<Sleep>,
    player: State<'_, PlayerHandle>,
) -> Result<(), String> {
    music_core::player::set_sleep_timer(&player, sleep).await
}

#[tauri::command]
pub async fn extend_sleep_timer(secs: f64, player: State<'_, PlayerHandle>) -> Result<(), String> {
    music_core::player::extend_sleep_timer(&player, secs).await
}

#[tauri::command]
pub async fn set_loop_points(
    points: Option<(f64, f64)>,
    player: State<'_, PlayerHandle>,
) -> Result<(), String> {
    music_core::player::set_loop_points(&player, points).await
}

#[tauri::command]
pub async fn seek(position_secs: f64, player: State<'_, PlayerHandle>) -> Result<(), String> {
    music_core::player::seek(&player, position_secs).await
}

#[tauri::command]
pub async fn set_equalizer_enabled(
    on: bool,
    player: State<'_, PlayerHandle>,
) -> Result<(), String> {
    music_core::player::set_equalizer_enabled(&player, on).await
}

#[tauri::command]
pub async fn set_equalizer_bands(
    bands: Vec<f32>,
    player: State<'_, PlayerHandle>,
) -> Result<(), String> {
    music_core::player::set_equalizer_bands(&player, bands).await
}

#[tauri::command]
pub async fn equalizer_bands() -> Vec<f32> {
    music_core::player::equalizer_bands().await
}

#[tauri::command]
pub async fn set_target_lufs(lufs: f32, player: State<'_, PlayerHandle>) -> Result<(), String> {
    music_core::player::set_target_lufs(&player, lufs).await
}
