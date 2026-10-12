use tauri::State;

use music_core::preferences::Preferences;
use music_core::autoplay::{Radio, RadioStatus};
use music_core::settings::Settings;

/// The domain settings as they are now, so a UI can draw them without having
/// kept its own copy.
#[tauri::command]
pub fn settings(preferences: State<'_, Preferences>) -> Settings {
    preferences.get()
}

#[tauri::command]
pub fn set_autoplay_radio(radio: State<'_, Radio>, enabled: bool) {
    radio.set_enabled(enabled);
}

/// What autoplay is doing right now, for a panel that opens after the last
/// `radio-status` event went out.
#[tauri::command]
pub fn radio_status(radio: State<'_, Radio>) -> RadioStatus {
    radio.status()
}
