use crate::providers::ProviderInfo;

#[tauri::command]
pub async fn list_providers() -> Result<Vec<ProviderInfo>, String> {
    Ok(crate::providers::catalogue())
}
