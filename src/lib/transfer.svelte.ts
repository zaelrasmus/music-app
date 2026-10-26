import * as transfer from "$lib/api/transfer";
import { open, save } from "@tauri-apps/plugin-dialog";
import { toast } from "svelte-sonner";
import { trackStore } from "$lib/tracks.svelte";
import { playlistStore } from "$lib/playlists.svelte";

import type { ExportSummary } from "$lib/bindings/ExportSummary";
import type { ImportSummary } from "$lib/bindings/ImportSummary";

const FILTERS = [{ name: "Music app export", extensions: ["musicapp"] }];

function plural(count: number, one: string, many: string) {
  return `${count} ${count === 1 ? one : many}`;
}

/**
 * A playlist name as a file name.
 *
 * The save dialog reads its default as a path, so "AC/DC" would land in a
 * folder called "AC". Only the characters no file system accepts are swapped.
 */
function fileName(name: string) {
  const safe = name.replace(/[<>:"/\\|?*\u0000-\u001f]/g, "-").trim();
  return `${safe === "" ? "playlist" : safe}.musicapp`;
}

function exported(summary: ExportSummary) {
  let message = `Exported ${plural(summary.tracks, "track", "tracks")} and ${plural(
    summary.playlists,
    "playlist",
    "playlists",
  )}.`;
  if (summary.skippedLocal > 0) {
    message += ` ${plural(summary.skippedLocal, "local file was", "local files were")} left out.`;
  }
  return message;
}

function imported(summary: ImportSummary) {
  return `Imported ${plural(summary.tracksAdded, "new track", "new tracks")} (${
    summary.tracksUpdated
  } already here) and ${plural(summary.playlistsCreated, "new playlist", "new playlists")} (${
    summary.playlistsReplaced
  } replaced).`;
}

/**
 * Moving the library between devices as a `.musicapp` file.
 *
 * A cancelled dialog is not an outcome, so it says nothing. The core's errors
 * are already sentences meant for the user and are shown as they come.
 */
class TransferStore {
  busy = $state(false);

  async exportLibrary() {
    const path = await save({ defaultPath: "music-library.musicapp", filters: FILTERS });
    if (path === null) return;
    await this.#run(async () => {
      toast.success(exported(await transfer.exportLibrary(path)));
    });
  }

  async exportPlaylist(playlistId: number, name: string) {
    const path = await save({ defaultPath: fileName(name), filters: FILTERS });
    if (path === null) return;
    await this.#run(async () => {
      toast.success(exported(await transfer.exportPlaylist(playlistId, path)));
    });
  }

  async importFile() {
    const picked = await open({ multiple: false, directory: false, filters: FILTERS });
    if (typeof picked !== "string") return;
    await this.#run(async () => {
      const summary = await transfer.importLibraryFile(picked);
      toast.success(imported(summary));
      // Everything that lists tracks or playlists ran its query before the
      // import. A replaced playlist keeps its id, so an open one reopens.
      await trackStore.load();
      await playlistStore.load();
      if (playlistStore.open) await playlistStore.openPlaylist(playlistStore.open.playlist.id);
    });
  }

  async #run(work: () => Promise<void>) {
    this.busy = true;
    try {
      await work();
    } catch (e) {
      toast.error(String(e));
    } finally {
      this.busy = false;
    }
  }
}

export const transferStore = new TransferStore();
