import type { Activity } from "$lib/bindings/Activity";
import type { CacheMove } from "$lib/bindings/CacheMove";
import type { FolderReport } from "$lib/bindings/FolderReport";
import type { MoveReport } from "$lib/bindings/MoveReport";
import { call } from "./ipc";

// --- downloaded files ------------------------------------------------------

export const deleteDownload = (trackId: number) => call("delete_download", { trackId });

// --- folders ---------------------------------------------------------------

export const downloadFolder = () => call<FolderReport>("download_folder");
/** `null` goes back to the default folder. Files already there are not moved. */
export const setDownloadFolder = (path: string | null) =>
  call<FolderReport>("set_download_folder", { path });
/** Moves existing downloads into the folder now in use. */
export const moveDownloads = () => call<MoveReport>("move_downloads");
export const cacheFolder = () => call<FolderReport>("cache_folder");
/** `null` goes back to the default folder. The cache moves with it. */
export const setCacheFolder = (path: string | null) =>
  call<CacheMove>("set_cache_folder", { path });

// --- the download queue ----------------------------------------------------

/** Changes arrive as `download-activity`; this is the state right now. */
export const downloadActivity = () => call<Activity>("download_activity");
/** Returns once queued, not once on disk. */
export const downloadTrack = (trackId: number) => call("download_track", { trackId });
/** Returns how many tracks were queued. */
export const downloadPlaylist = (playlistId: number) =>
  call<number>("download_playlist", { playlistId });
export const cancelDownload = (jobId: number) => call("cancel_download", { jobId });
export const clearFinishedDownloads = () => call("clear_finished_downloads");
