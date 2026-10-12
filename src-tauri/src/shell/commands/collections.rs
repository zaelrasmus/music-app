use tauri::State;

use music_core::collections::{Collection, Expansion};
use music_core::paths::AppPaths;
use music_core::providers::{Provider, SearchKind};

#[tauri::command]
pub async fn search_collections(
    paths: State<'_, AppPaths>,
    provider: Provider,
    kind: SearchKind,
    query: String,
) -> Result<Vec<Collection>, String> {
    music_core::collections::search(&paths, provider, kind, query).await
}

#[tauri::command]
pub async fn expand_collection(
    paths: State<'_, AppPaths>,
    provider: Provider,
    kind: SearchKind,
    url: String,
) -> Result<Expansion, String> {
    music_core::collections::expand_collection(&paths, provider, kind, url).await
}

#[tauri::command]
pub fn max_expanded_tracks() -> u32 {
    music_core::collections::max_expanded_tracks()
}
