import type { Artist } from "$lib/bindings/Artist";
import type { CatalogTrack } from "$lib/bindings/CatalogTrack";
import type { Provider } from "$lib/bindings/Provider";
import type { ProviderInfo } from "$lib/bindings/ProviderInfo";
import type { SearchResult } from "$lib/bindings/SearchResult";
import { call } from "./ipc";

// --- providers -------------------------------------------------------------

export const listProviders = () => call<ProviderInfo[]>("list_providers");

// --- youtube ---------------------------------------------------------------

export const searchProvider = (provider: Provider, query: string, limit: number | null) =>
  call<SearchResult[]>("search_provider", { provider, query, limit });
/**
 * Falls back to yt-dlp by itself when the music catalogue is unavailable.
 * Rows from the catalogue name their album (`release`); a fallback's do not.
 */
export const searchYtMusic = (query: string, limit: number | null) =>
  call<CatalogTrack[]>("search_yt_music", { query, limit });
/** Everyone credited on a track's page. Costs a full extraction. */
export const trackArtists = (url: string) => call<Artist[]>("track_artists", { url });
/** Idempotent per provider: saving the same result again returns the existing track id. */
export const saveRemoteTrack = (result: SearchResult) =>
  call<number>("save_remote_track", { result });
export const saveRemoteTracks = (results: SearchResult[]) =>
  call<number[]>("save_remote_tracks", { results });
