use tauri::State;

use music_core::preferences::Preferences;
use music_core::settings::{Setting, Settings};

/// The domain settings as they are now, so a UI can draw them without having
/// kept its own copy.
#[tauri::command]
pub fn settings(preferences: State<'_, Preferences>) -> Settings {
    preferences.get()
}

#[tauri::command]
pub fn set_autoplay_radio(preferences: State<'_, Preferences>, enabled: bool) {
    preferences.set(Setting::AutoplayRadio(enabled));
}
