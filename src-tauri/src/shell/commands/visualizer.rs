use tauri::ipc::Channel;
use tauri::State;

use music_core::visualizer::VisualizerFrame;

use crate::shell::visualizer::VisualizerSession;

/// Streams frames into `on_frame` until `visualizer_stop`, a later start, or
/// the window going away.
#[tauri::command]
pub async fn visualizer_start(
    on_frame: Channel<VisualizerFrame>,
    session: State<'_, VisualizerSession>,
) -> Result<(), String> {
    session.start(on_frame)
}

#[tauri::command]
pub async fn visualizer_stop(session: State<'_, VisualizerSession>) -> Result<(), String> {
    session.stop();
    Ok(())
}
