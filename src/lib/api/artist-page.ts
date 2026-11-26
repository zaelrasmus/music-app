import type { ArtistOverview } from "$lib/bindings/ArtistOverview";
import type { ArtistReleases } from "$lib/bindings/ArtistReleases";
import type { ArtistSource } from "$lib/bindings/ArtistSource";
import type { ArtistTracks } from "$lib/bindings/ArtistTracks";
import type { Expansion } from "$lib/bindings/Expansion";
import type { Provider } from "$lib/bindings/Provider";
import { call } from "./ipc";

// --- the artist page, one command per tab ------------------------------------
//
// Ask for the source first, then every tab in parallel: each loads on its
// own, and one that fails leaves the others standing. `continuation` is the
// previous page's, `null` for the first.

/** Which catalogue the artist's URL is read from (YouTube Music, SoundCloud or a plain channel). */
export const artistSource = (provider: Provider, url: string) =>
  call<ArtistSource>("artist_source", { provider, url });
/** The header, the tabs this artist has, and a few of everything. */
export const artistOverview = (source: ArtistSource, url: string) =>
  call<ArtistOverview>("artist_overview", { source, url });
/** Songs (Tracks, Uploads), with the sorts the provider can give. */
export const artistSongs = (source: ArtistSource, url: string, continuation: string | null) =>
  call<ArtistTracks>("artist_songs", { source, url, continuation });
/** Releases (Albums on SoundCloud), newest first where dated. */
export const artistReleases = (source: ArtistSource, url: string, continuation: string | null) =>
  call<ArtistReleases>("artist_releases", { source, url, continuation });
/** YouTube Music only. */
export const artistVideos = (source: ArtistSource, url: string, continuation: string | null) =>
  call<ArtistTracks>("artist_videos", { source, url, continuation });
/** SoundCloud and YouTube channels only. */
export const artistPlaylists = (source: ArtistSource, url: string, continuation: string | null) =>
  call<ArtistReleases>("artist_playlists", { source, url, continuation });
/** A release or playlist card, opened like `expandCollection` opens a playlist. */
export const openRelease = (source: ArtistSource, id: string) =>
  call<Expansion>("open_release", { source, id });
