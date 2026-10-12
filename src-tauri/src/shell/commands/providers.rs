use music_core::providers::ProviderInfo;

#[tauri::command]
pub async fn list_providers() -> Result<Vec<ProviderInfo>, String> {
    Ok(music_core::providers::catalogue())
}
