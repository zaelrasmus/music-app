import type { AddOutcome } from "$lib/bindings/AddOutcome";
import type { Collection } from "$lib/bindings/Collection";
import type { Direction } from "$lib/bindings/Direction";
import type { Expansion } from "$lib/bindings/Expansion";
import type { LibraryArtist } from "$lib/bindings/LibraryArtist";
import type { Playlist } from "$lib/bindings/Playlist";
import type { PlaylistDetail } from "$lib/bindings/PlaylistDetail";
import type { PlaylistSort } from "$lib/bindings/PlaylistSort";
import type { Provider } from "$lib/bindings/Provider";
import type { SearchKind } from "$lib/bindings/SearchKind";
import type { Sort } from "$lib/bindings/Sort";
import type { TagMode } from "$lib/bindings/TagMode";
import { call } from "./ipc";

// --- playlists -------------------------------------------------------------

export const createPlaylist = (name: string) => call<Playlist>("create_playlist", { name });
/** Its tracks are saved but deliberately not filed in the library. */
export const importPlaylist = (
  name: string,
  source: Provider,
  sourceUrl: string,
  trackIds: number[],
) => call<Playlist>("import_playlist", { name, source, sourceUrl, trackIds });
export const renamePlaylist = (playlistId: number, name: string) =>
  call("rename_playlist", { playlistId, name });
/** Trimmed; empty clears it. Longer than 300 characters is refused. */
export const setPlaylistDescription = (playlistId: number, description: string) =>
  call("set_playlist_description", { playlistId, description });
export const deletePlaylist = (playlistId: number) => call("delete_playlist", { playlistId });
/** Appends to the sidebar's pins; a playlist already pinned stays where it is. */
export const pinPlaylist = (playlistId: number) => call("pin_playlist", { playlistId });
/** The pins after it close up. */
export const unpinPlaylist = (playlistId: number) => call("unpin_playlist", { playlistId });
export const listPlaylists = (sort: PlaylistSort | null, direction: Direction | null) =>
  call<Playlist[]>("list_playlists", { sort, direction });
export const getPlaylist = (
  playlistId: number,
  search: string | null,
  tagIds: number[] | null,
  mode: TagMode | null,
  sort: Sort | null,
  direction: Direction | null,
) =>
  call<PlaylistDetail>("get_playlist", { playlistId, search, tagIds, mode, sort, direction });
/** Idempotent: tracks already present come back as `skipped`. */
export const addTracksToPlaylist = (playlistId: number, trackIds: number[]) =>
  call<AddOutcome>("add_tracks_to_playlist", { playlistId, trackIds });
export const removeTrackFromPlaylist = (playlistId: number, trackId: number) =>
  call("remove_track_from_playlist", { playlistId, trackId });
export const reorderPlaylistTrack = (playlistId: number, trackId: number, newPosition: number) =>
  call("reorder_playlist_track", { playlistId, trackId, newPosition });
export const listLibraryArtists = () => call<LibraryArtist[]>("list_library_artists");
export const addPlaylistArtistRule = (playlistId: number, label: string) =>
  call<Playlist>("add_playlist_artist_rule", { playlistId, label });
export const removePlaylistArtistRule = (playlistId: number, artistKey: string) =>
  call<Playlist>("remove_playlist_artist_rule", { playlistId, artistKey });
/** Files every track of the playlist in the library; returns how many were newly filed. */
export const addPlaylistToLibrary = (playlistId: number) =>
  call<number>("add_playlist_to_library", { playlistId });
/** Bumps the playlist's "last played" for the grid's ordering. */
export const markPlaylistPlayed = (playlistId: number) =>
  call("mark_playlist_played", { playlistId });

// --- collections -----------------------------------------------------------

export const searchCollections = (provider: Provider, kind: SearchKind, query: string) =>
  call<Collection[]>("search_collections", { provider, kind, query });
export const expandCollection = (provider: Provider, kind: SearchKind, url: string) =>
  call<Expansion>("expand_collection", { provider, kind, url });
/** The most tracks `expand_collection` will return for one collection. */
export const maxExpandedTracks = () => call<number>("max_expanded_tracks");
