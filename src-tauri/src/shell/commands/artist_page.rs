//! The artist page's tabs, one command each so the page loads them lazily
//! and in parallel and one failing tab never fails another.

use tauri::State;

use music_core::artist_page::{ArtistOverview, ArtistReleases, ArtistSource, ArtistTracks};
use music_core::collections::Expansion;
use music_core::paths::AppPaths;
use music_core::providers::Provider;

#[tauri::command]
pub async fn artist_source(provider: Provider, url: String) -> Result<ArtistSource, String> {
    music_core::artist_page::artist_source(provider, &url).await
}

#[tauri::command]
pub async fn artist_overview(
    paths: State<'_, AppPaths>,
    source: ArtistSource,
    url: String,
) -> Result<ArtistOverview, String> {
    music_core::artist_page::artist_overview(&paths, source, &url).await
}

#[tauri::command]
pub async fn artist_songs(
    paths: State<'_, AppPaths>,
    source: ArtistSource,
    url: String,
    continuation: Option<String>,
) -> Result<ArtistTracks, String> {
    music_core::artist_page::artist_songs(&paths, source, &url, continuation).await
}

#[tauri::command]
pub async fn artist_releases(
    paths: State<'_, AppPaths>,
    source: ArtistSource,
    url: String,
    continuation: Option<String>,
) -> Result<ArtistReleases, String> {
    music_core::artist_page::artist_releases(&paths, source, &url, continuation).await
}

#[tauri::command]
pub async fn artist_videos(
    source: ArtistSource,
    url: String,
    continuation: Option<String>,
) -> Result<ArtistTracks, String> {
    music_core::artist_page::artist_videos(source, &url, continuation).await
}

#[tauri::command]
pub async fn artist_playlists(
    paths: State<'_, AppPaths>,
    source: ArtistSource,
    url: String,
    continuation: Option<String>,
) -> Result<ArtistReleases, String> {
    music_core::artist_page::artist_playlists(&paths, source, &url, continuation).await
}

#[tauri::command]
pub async fn open_release(
    paths: State<'_, AppPaths>,
    source: ArtistSource,
    id: String,
) -> Result<Expansion, String> {
    music_core::artist_page::open_release(&paths, source, id).await
}
