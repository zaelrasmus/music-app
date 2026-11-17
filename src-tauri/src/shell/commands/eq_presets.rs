use tauri::State;

use music_core::db::Db;
use music_core::eq_presets::EqPreset;
use music_core::player::PlayerHandle;

#[tauri::command]
pub async fn list_eq_presets(db: State<'_, Db>) -> Result<Vec<EqPreset>, String> {
    music_core::eq_presets::list(&db.pool).await
}

/// A name already saved, or a built-in's, is refused rather than overwritten.
#[tauri::command]
pub async fn save_eq_preset(
    db: State<'_, Db>,
    name: String,
    gains: Vec<f64>,
) -> Result<EqPreset, String> {
    music_core::eq_presets::save(&db.pool, &name, &gains).await
}

#[tauri::command]
pub async fn rename_eq_preset(db: State<'_, Db>, id: i64, name: String) -> Result<EqPreset, String> {
    music_core::eq_presets::rename(&db.pool, id, &name).await
}

/// The current curve stays as it is, even when it is this preset's.
#[tauri::command]
pub async fn delete_eq_preset(db: State<'_, Db>, id: i64) -> Result<(), String> {
    music_core::eq_presets::delete(&db.pool, id).await
}

/// Sets the current curve to the preset's; answers with the preset.
#[tauri::command]
pub async fn apply_eq_preset(
    db: State<'_, Db>,
    player: State<'_, PlayerHandle>,
    id: i64,
) -> Result<EqPreset, String> {
    music_core::eq_presets::apply(&db.pool, &player, id).await
}
