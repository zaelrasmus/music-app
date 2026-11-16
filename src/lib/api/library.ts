import type { ArtistGroup } from "$lib/bindings/ArtistGroup";
import type { ArtistLink } from "$lib/bindings/ArtistLink";
import type { Direction } from "$lib/bindings/Direction";
import type { FileTags } from "$lib/bindings/FileTags";
import type { FolderGroup } from "$lib/bindings/FolderGroup";
import type { LibraryFolder } from "$lib/bindings/LibraryFolder";
import type { Play } from "$lib/bindings/Play";
import type { PlayKind } from "$lib/bindings/PlayKind";
import type { Provider } from "$lib/bindings/Provider";
import type { ScanSummary } from "$lib/bindings/ScanSummary";
import type { Sort } from "$lib/bindings/Sort";
import type { Tag } from "$lib/bindings/Tag";
import type { TagMode } from "$lib/bindings/TagMode";
import type { Track } from "$lib/bindings/Track";
import type { TrackEdit } from "$lib/bindings/TrackEdit";
import type { TrackProposal } from "$lib/bindings/TrackProposal";
import type { TrackTag } from "$lib/bindings/TrackTag";
import { call } from "./ipc";

// --- tracks ----------------------------------------------------------------

export const listTracks = () => call<Track[]>("list_tracks");
export const trackDetails = (trackId: number) => call<Track | null>("track_details", { trackId });
export const recentlyPlayed = (limit: number | null) =>
  call<Track[]>("recently_played", { limit });
/**
 * The per-play history, newest first: `limit` plays older than `before` (the
 * last play the caller holds; `null` for the newest), of one `source` and
 * matching a title or artist when given. The cursor is the play's time and id,
 * so a play gone since it was read still marks where the next page starts.
 */
export const playHistory = (
  limit: number,
  before: Pick<Play, "playedAt" | "id"> | null,
  source: PlayKind | null,
  matching: string | null,
) =>
  call<Play[]>("play_history", {
    limit,
    beforePlayedAt: before?.playedAt ?? null,
    beforeId: before?.id ?? null,
    source,
    matching,
  });
/** Empties the history; play counts and last played stay. Returns how many plays it held. */
export const clearPlayHistory = () => call<number>("clear_play_history");
export const artistLink = (trackId: number) => call<ArtistLink>("artist_link", { trackId });
export const setInLibrary = (trackId: number, inLibrary: boolean) =>
  call("set_in_library", { trackId, inLibrary });
/** Returns how many rows changed. */
export const setManyInLibrary = (trackIds: number[], inLibrary: boolean) =>
  call<number>("set_many_in_library", { trackIds, inLibrary });
/** `null` when a scan is already running. Progress arrives as `scan-progress`. */
export const rescanLibrary = () => call<ScanSummary | null>("rescan_library");
export const trackFileTags = (trackId: number) =>
  call<FileTags | null>("track_file_tags", { trackId });
export const updateTrackMetadata = (
  trackId: number,
  title: string,
  artist: string | null,
  album: string | null,
) => call("update_track_metadata", { trackId, title, artist, album });
/** Returns how many rows changed. */
export const setManyArtists = (trackIds: number[], artist: string | null) =>
  call<number>("set_many_artists", { trackIds, artist });
/** Which of these provider ids are already saved as tracks. */
export const filedRemoteIds = (provider: Provider, remoteIds: string[]) =>
  call<string[]>("filed_remote_ids", { provider, remoteIds });

// --- covers ----------------------------------------------------------------

/** The folder cover files are served from, for the asset protocol. */
export const coverDir = () => call<string>("cover_dir");
export const setPlaylistCover = (playlistId: number, path: string) =>
  call("set_playlist_cover", { playlistId, path });
export const clearPlaylistCover = (playlistId: number) =>
  call("clear_playlist_cover", { playlistId });

// --- search ----------------------------------------------------------------

/**
 * Text search and tag filtering in one query; `null` search matches everything.
 * `excludeTagIds` leaves out songs carrying any of them; `untagged` keeps only
 * songs with no tag (included tags then do not count).
 */
export const queryLibrary = (
  search: string | null,
  tagIds: number[],
  mode: TagMode | null,
  sort: Sort | null,
  direction: Direction | null,
  excludeTagIds: number[] = [],
  untagged = false,
) =>
  call<Track[]>("query_library", { search, tagIds, mode, sort, direction, excludeTagIds, untagged });
export const groupTracksByArtist = () => call<ArtistGroup[]>("group_tracks_by_artist");

// --- tags ------------------------------------------------------------------

/** Creates the tag by name when it does not exist yet. */
export const assignTag = (trackId: number, name: string) =>
  call<Tag>("assign_tag", { trackId, name });
/** A tag with no song yet; a name already taken returns that tag. */
export const createTag = (name: string) => call<Tag>("create_tag", { name });
export const removeTagFromTrack = (trackId: number, tagId: number) =>
  call("remove_tag_from_track", { trackId, tagId });
export const listTags = () => call<Tag[]>("list_tags");
export const listTrackTags = () => call<TrackTag[]>("list_track_tags");
export const renameTag = (tagId: number, name: string) =>
  call<Tag>("rename_tag", { tagId, name });
export const setTagColor = (tagId: number, color: string | null) =>
  call<Tag>("set_tag_color", { tagId, color });
export const listTagColors = () => call<string[]>("list_tag_colors");
export const deleteTag = (tagId: number) => call("delete_tag", { tagId });

// --- infer -----------------------------------------------------------------

export const untaggedFolders = () => call<FolderGroup[]>("untagged_folders");
export const folderProposals = (folder: string) =>
  call<TrackProposal[]>("folder_proposals", { folder });
/** Returns how many rows changed. */
export const applyTrackDetails = (edits: TrackEdit[]) =>
  call<number>("apply_track_details", { edits });

// --- library folders -------------------------------------------------------

export const addLibraryFolder = (path: string) =>
  call<LibraryFolder>("add_library_folder", { path });
export const listLibraryFolders = () => call<LibraryFolder[]>("list_library_folders");
export const removeLibraryFolder = (id: number) => call("remove_library_folder", { id });
