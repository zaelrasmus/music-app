import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { toast } from "svelte-sonner";
import { readSetting, writeSetting } from "$lib/settings.svelte";
import { trackStore } from "$lib/tracks.svelte";
import { cacheStore } from "$lib/cache.svelte";

/** What the backend says about the folder downloads are kept in. */
export type FolderReport = {
  path: string;
  isDefault: boolean;
  /** Null when the folder cannot be read — unknown, not empty. */
  usedBytes: number | null;
  fileCount: number;
  /** Null when the platform will not say. */
  freeBytes: number | null;
};

/** What a move actually managed to do. */
export type MoveReport = {
  moved: number;
  skipped: number;
  failed: number;
  problems: string[];
};

/** Bytes as a person reads them. */
export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  const units = ["KB", "MB", "GB", "TB"];
  let value = bytes / 1024;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit += 1;
  }
  return `${value < 10 ? value.toFixed(1) : Math.round(value)} ${units[unit]}`;
}

/**
 * Where downloaded tracks are kept.
 *
 * The setting lives in `settings.json` and is pushed to the backend on
 * startup, which is the shape every device-local preference here uses — the
 * store plugin is a frontend API, so the frontend is the only thing that can
 * read one. See the module notes in `download_dir.rs`.
 */
class DownloadFolderStore {
  /** What the backend reports about the folder in use. */
  folder = $state<FolderReport | null>(null);
  /** A folder change or a move is running. */
  busy = $state(false);
  /** The result of the last move, until the panel is left. */
  lastMove = $state<MoveReport | null>(null);

  /**
   * Whether the drive is tight enough to be worth pointing at.
   *
   * The whole feature exists because a disk filled up, and the useful moment
   * to say so is before the download that fails rather than after.
   */
  readonly low = $derived(
    this.folder?.freeBytes !== null &&
      this.folder?.freeBytes !== undefined &&
      this.folder.freeBytes < 2 * 1024 * 1024 * 1024,
  );

  /**
   * Tells the backend where downloads go, then reads back what it made of it.
   *
   * The sole owner of that command at startup: the backend begins with no
   * choice at all, so anything that skipped this would silently write to the
   * default folder.
   */
  async restore() {
    const saved = await readSetting<string | null>("downloadFolder", null);

    try {
      this.folder = await invoke<FolderReport>("set_download_folder", { path: saved });
    } catch (e) {
      // A saved folder that has gone — an unplugged drive — must not stop the
      // app knowing where downloads are. Falling back to the default is what
      // the backend does anyway; this just makes the panel agree.
      console.debug("could not restore the download folder", e);
      await this.refresh();
      if (saved) {
        toast(`Downloads are going to the default folder: ${String(e)}`);
      }
    }
  }

  async refresh() {
    try {
      this.folder = await invoke<FolderReport>("download_folder");
    } catch (e) {
      console.debug("could not read the download folder", e);
    }
  }

  /** Opens the native picker and adopts what comes back. */
  async choose() {
    const picked = await open({ directory: true, multiple: false });
    if (typeof picked !== "string") return;

    await this.#apply(picked);
  }

  /** Back to the folder inside the app's own data directory. */
  async useDefault() {
    await this.#apply(null);
  }

  async #apply(path: string | null) {
    this.busy = true;
    try {
      // Persisted only once the backend has accepted it. Writing the setting
      // first would leave a rejected folder — one inside the library, one that
      // cannot be written to — restored on the next launch.
      this.folder = await invoke<FolderReport>("set_download_folder", { path });
      await writeSetting("downloadFolder", path);
      this.lastMove = null;
    } catch (e) {
      toast.error(String(e));
    } finally {
      this.busy = false;
    }
  }

  /**
   * Moves everything already downloaded into the folder now in use.
   *
   * Separate from choosing one, because it is the part that can take minutes
   * and half-fail. Nothing is lost either way: each file is copied before the
   * original is removed, and each row is repointed the moment its own file
   * lands, so an interruption leaves every track playable.
   */
  async moveExisting() {
    this.busy = true;
    try {
      const report = await invoke<MoveReport>("move_downloads");
      this.lastMove = report;
      await this.refresh();

      // The rows now point somewhere else, and the library list is holding the
      // old paths.
      await trackStore.load();

      if (report.failed > 0) {
        toast.error(`Moved ${report.moved}, but ${report.failed} could not be moved.`);
      } else if (report.moved > 0) {
        toast.success(`Moved ${report.moved} ${report.moved === 1 ? "file" : "files"}.`);
      } else {
        toast("Everything was already there.");
      }
    } catch (e) {
      toast.error(String(e));
    } finally {
      this.busy = false;
    }
  }
}

export const downloadFolder = new DownloadFolderStore();

/** What changing the cache folder did, files included. */
export type CacheMove = {
  folder: FolderReport;
  moved: number;
  dropped: number;
};

/**
 * Where cached streamed audio is kept.
 *
 * The same question as the download folder and deliberately a separate answer:
 * downloads are kept on purpose and want room, while the cache is disposable
 * and might reasonably live on a faster disk.
 *
 * One real difference in behaviour: changing this **moves the cached files with
 * it**, as part of the change rather than as a second button. Nothing records a
 * cached file's path, so a cache left behind is unreachable rather than
 * misplaced — every one of those tracks would silently stop being playable
 * offline while its bytes stayed on the drive you were trying to free.
 */
class CacheFolderStore {
  folder = $state<FolderReport | null>(null);
  busy = $state(false);
  /** What the last change moved, until the panel is left. */
  lastMove = $state<CacheMove | null>(null);

  readonly low = $derived(
    this.folder?.freeBytes !== null &&
      this.folder?.freeBytes !== undefined &&
      this.folder.freeBytes < 2 * 1024 * 1024 * 1024,
  );

  /** Tells the backend where the cache goes, then reads back what it made of it. */
  async restore() {
    const saved = await readSetting<string | null>("cacheFolder", null);
    if (saved === null) {
      // Nothing chosen: the backend is already using the default, and asking it
      // to "change" to the default would walk and re-copy the whole cache on
      // every launch.
      await this.refresh();
      return;
    }

    try {
      const result = await invoke<CacheMove>("set_cache_folder", { path: saved });
      this.folder = result.folder;
    } catch (e) {
      console.debug("could not restore the cache folder", e);
      await this.refresh();
      toast(`The streaming cache is using its default folder: ${String(e)}`);
    }
  }

  async refresh() {
    try {
      this.folder = await invoke<FolderReport>("cache_folder");
    } catch (e) {
      console.debug("could not read the cache folder", e);
    }
  }

  async choose() {
    const picked = await open({ directory: true, multiple: false });
    if (typeof picked !== "string") return;
    await this.#apply(picked);
  }

  async useDefault() {
    await this.#apply(null);
  }

  async #apply(path: string | null) {
    this.busy = true;
    try {
      const result = await invoke<CacheMove>("set_cache_folder", { path });
      this.folder = result.folder;
      this.lastMove = result;

      // Persisted only once the backend has accepted it, so a rejected folder
      // is not restored on the next launch.
      await writeSetting("cacheFolder", path);

      // "Playable offline" is a per-track badge, and it just changed for
      // however many files could not come along.
      if (result.dropped > 0) {
        await cacheStore.refresh();
        toast(
          `Moved ${result.moved} cached ${result.moved === 1 ? "file" : "files"}; ` +
            `${result.dropped} had to be dropped and will download again.`,
        );
      } else if (result.moved > 0) {
        toast.success(`Moved ${result.moved} cached ${result.moved === 1 ? "file" : "files"}.`);
      }
    } catch (e) {
      toast.error(String(e));
    } finally {
      this.busy = false;
    }
  }
}

export const cacheFolder = new CacheFolderStore();
