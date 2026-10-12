use tauri::State;

use crate::collections::{Collection, Expansion};
use crate::paths::AppPaths;
use crate::providers::{Provider, SearchKind};

#[tauri::command]
pub async fn search_collections(
    paths: State<'_, AppPaths>,
    provider: Provider,
    kind: SearchKind,
    query: String,
) -> Result<Vec<Collection>, String> {
    crate::collections::search(&paths, provider, kind, query).await
}

#[tauri::command]
pub async fn expand_collection(
    paths: State<'_, AppPaths>,
    provider: Provider,
    kind: SearchKind,
    url: String,
) -> Result<Expansion, String> {
    crate::collections::expand_collection(&paths, provider, kind, url).await
}

#[tauri::command]
pub fn max_expanded_tracks() -> u32 {
    crate::collections::max_expanded_tracks()
}
