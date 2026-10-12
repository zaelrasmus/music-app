import * as libraryApi from "$lib/api/library";
import { open } from "@tauri-apps/plugin-dialog";
import { trackStore } from "$lib/tracks.svelte";

import type { LibraryFolder } from "$lib/bindings/LibraryFolder";
export type { LibraryFolder } from "$lib/bindings/LibraryFolder";

/**
 * Library folder state.
 *
 * A module-level singleton is safe here: `ssr = false` in +layout.ts means
 * there is no server, so the usual "shared across requests" hazard of
 * module-level $state cannot occur.
 */
class LibraryStore {
  folders = $state<LibraryFolder[]>([]);
  loading = $state(false);
  /** Last failure, shown inline. Cleared on the next successful action. */
  error = $state<string | null>(null);

  async load() {
    this.loading = true;
    try {
      this.folders = await libraryApi.listLibraryFolders();
      this.error = null;
    } catch (e) {
      this.error = String(e);
    } finally {
      this.loading = false;
    }
  }

  /**
   * Opens the native picker, then persists the choice. No-op if cancelled.
   *
   * Scans immediately afterwards so a newly added folder's tracks appear
   * without the user having to press Rescan.
   */
  async addFromPicker() {
    const picked = await open({ directory: true, title: "Add music folder" });
    if (picked === null) return;

    try {
      const folder = await libraryApi.addLibraryFolder(picked);
      this.folders.push(folder);
      this.error = null;
      await trackStore.rescan();
    } catch (e) {
      this.error = String(e);
    }
  }

  async remove(id: number) {
    try {
      await libraryApi.removeLibraryFolder(id);
      this.folders = this.folders.filter((f) => f.id !== id);
      this.error = null;
      // Its tracks are now 'missing' rather than deleted, so the list changed.
      await trackStore.load();
    } catch (e) {
      this.error = String(e);
    }
  }
}

export const library = new LibraryStore();
