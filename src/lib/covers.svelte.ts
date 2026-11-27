import * as library from "$lib/api/library";
import { upgradeTrackCover } from "$lib/api/covers";
import { SvelteMap } from "svelte/reactivity";
import { convertFileSrc } from "@tauri-apps/api/core";
import { on } from "$lib/api/ipc";

/** Fired when a saved remote track's artwork has finished downloading. */
export type CoverReady = { trackId: number; coverKey: string };

/**
 * Resolves a cover key to something an `<img>` can load.
 *
 * The directory is fetched once and every URL is built from it here, rather
 * than asking the backend per image. A list of five hundred rows would
 * otherwise be five hundred IPC round trips, each returning a base64 copy of a
 * file the webview could have read directly.
 *
 * `convertFileSrc` produces an `asset:` URL, which only resolves for paths
 * inside the scope declared in `tauri.conf.json` -- the covers directory and
 * nothing else. That scope is the security boundary; this file is only
 * convenience on top of it.
 */
class CoverStore {
  /** Absolute path to the covers directory. Empty until `load` resolves. */
  #dir = $state("");

  /** Tracks whose cover upgrade has been asked for this session. */
  #asked = new Set<number>();

  /** Upgraded keys by track id, ahead of the lists that reload on `cover-ready`. */
  #upgraded = new SvelteMap<number, string>();

  async load() {
    if (this.#dir !== "") return;
    try {
      this.#dir = await library.coverDir();
    } catch (e) {
      // Not fatal: every caller falls back to generated artwork, so the app
      // simply looks the way it did before covers existed.
      console.debug("could not resolve the cover directory", e);
    }
  }

  /**
   * The URL for a key, or null when there is nothing to show.
   *
   * Null is the normal case for a track with no embedded art, so callers treat
   * it as "draw the generated cover" rather than as an error.
   */
  url(key: string | null | undefined): string | null {
    if (!key || this.#dir === "") return null;
    // A forward slash even on Windows: the OS accepts it, and it keeps this
    // from being the one line that would have to change elsewhere.
    return convertFileSrc(`${this.#dir}/${key}`);
  }

  /**
   * The key to draw for a track: its upgraded cover once one has landed this
   * session, else the key the caller has.
   *
   * The lists catch up on `cover-ready`, but a view holding a row it fetched
   * by id would keep the old key until something reloaded it.
   */
  latest(trackId: number | null, key: string | null | undefined): string | null {
    return (trackId !== null ? this.#upgraded.get(trackId) : undefined) ?? key ?? null;
  }

  /**
   * Asks the core for a sharper stored cover, for a large view showing a
   * saved provider track (one with a stored cover and a thumbnail URL).
   *
   * The stored cover stays on screen meanwhile; the core downloads, keeps
   * the larger copy only when it is strictly larger, and stores it so it is
   * used offline too. Once per track per session; any failure is silent.
   */
  upgrade(trackId: number | null, track: { coverKey: string | null; remoteThumbnailUrl: string | null; source: string }) {
    if (trackId === null || !track.coverKey || !track.remoteThumbnailUrl || track.source === "local") return;
    if (this.#asked.has(trackId)) return;
    this.#asked.add(trackId);
    void upgradeTrackCover(trackId)
      .then((key) => {
        if (key) this.#upgraded.set(trackId, key);
      })
      .catch((e) => console.debug("cover upgrade failed", e));
  }

  /**
   * Notifies when a track's artwork lands.
   *
   * Saving a remote track returns before its thumbnail has been fetched --
   * deliberately, because saving is on the path to *playing* and a picture is
   * not worth waiting for. This is how the row catches up afterwards.
   *
   * The caller decides what to refresh rather than this store reaching into
   * four list stores it has no other reason to know about.
   */
  async listenForCovers(onReady: (event: CoverReady) => void) {
    return on("cover-ready", onReady);
  }
}

export const covers = new CoverStore();
