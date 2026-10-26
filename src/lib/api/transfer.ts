import type { ExportSummary } from "$lib/bindings/ExportSummary";
import type { ImportSummary } from "$lib/bindings/ImportSummary";
import { call } from "./ipc";

// --- library transfer ------------------------------------------------------

/** Writes every remote track and every playlist to `path`. Local files are left out. */
export const exportLibrary = (path: string) => call<ExportSummary>("export_library", { path });
export const exportPlaylist = (playlistId: number, path: string) =>
  call<ExportSummary>("export_playlist", { playlistId, path });
/** Merges the file into this library. Never deletes anything. */
export const importLibraryFile = (path: string) =>
  call<ImportSummary>("import_library_file", { path });
