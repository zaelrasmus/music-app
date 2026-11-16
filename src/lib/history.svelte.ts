import * as library from "$lib/api/library";
import { on } from "$lib/api/ipc";
import { toast } from "svelte-sonner";
import type { Play } from "$lib/bindings/Play";
import type { Track } from "$lib/tracks.svelte";

export type { Play };

/**
 * How many recent tracks to show.
 *
 * A display choice rather than a storage one: a play is recorded on the track
 * row itself, so nothing is discarded by showing fewer. Fifty covers a few
 * days of listening and still scrolls sensibly; a few hundred would be more
 * than anyone reads.
 */
const HISTORY_LIMIT = 50;

/** The Queue tab's Recently played: the newest plays, then "See all" (refresh S9). */
export const RECENT_PLAYS = 20;

/** Search's "Played from search" reads this many plays to find its songs. */
const SEARCH_PLAYS = 100;

/** The history page's page size; the next is read as the list nears its end. */
const PAGE = 100;

/**
 * Recently played tracks, local and streamed together, and the per-play log
 * behind the history (migration 0031).
 *
 * `tracks` is one row per track, newest play first, as before: the fullscreen
 * queue and the menus read it. `recent`, `fromSearch` and `plays` are the log,
 * one row per play: the Queue tab's newest, the plays whose source is search,
 * and the history page's pages (filtered by `matching`).
 *
 * Reloaded rather than appended to as tracks play: the backend decides when a
 * listen counts, and mirroring that rule here would be two places to get it
 * wrong. It says so with `player-played`, after the row is written.
 */
class HistoryStore {
  tracks = $state<Track[]>([]);
  recent = $state<Play[]>([]);
  fromSearch = $state<Play[]>([]);

  /** The history page's plays, newest first, as far as it has scrolled. */
  plays = $state<Play[]>([]);
  /** No older play is left to read for the page. */
  exhausted = $state(false);
  /** The page's search, over title and artist; trimmed by the core. */
  matching = $state("");
  /** The page has read at least once (a reload keeps how far it got). */
  #paging = false;
  /** Drops an answer a newer read has overtaken. */
  #generation = 0;
  #loadingMore = false;
  #listening: Promise<unknown> | null = null;

  async load() {
    this.#listen();
    try {
      const [tracks, recent, fromSearch] = await Promise.all([
        library.recentlyPlayed(HISTORY_LIMIT),
        library.playHistory(RECENT_PLAYS, null, null, null),
        library.playHistory(SEARCH_PLAYS, null, "search", null),
      ]);
      this.tracks = tracks;
      this.recent = recent;
      this.fromSearch = fromSearch;
    } catch (e) {
      toast.error(String(e));
    }
    if (this.#paging) await this.reloadPlays();
  }

  /**
   * Reads the page's plays from the newest again. `keep` reads as many as it
   * held, so a new play arriving does not lose the scroll; a new search
   * starts from one page.
   */
  async reloadPlays(keep = true) {
    this.#paging = true;
    const generation = ++this.#generation;
    const want = keep ? Math.max(PAGE, this.plays.length) : PAGE;
    try {
      const plays = await library.playHistory(want, null, null, this.matching || null);
      if (generation !== this.#generation) return;
      this.plays = plays;
      this.exhausted = plays.length < want;
    } catch (e) {
      toast.error(String(e));
    }
  }

  /** The page closed: new plays stop rereading its pages. What it held stays for its return. */
  stopPaging() {
    this.#paging = false;
  }

  /** The next page, after the oldest play shown. */
  async loadMore() {
    const last = this.plays.at(-1);
    if (this.exhausted || this.#loadingMore || !last) return;
    this.#loadingMore = true;
    const generation = this.#generation;
    try {
      const page = await library.playHistory(PAGE, last.id, null, this.matching || null);
      if (generation !== this.#generation) return;
      this.plays = [...this.plays, ...page];
      this.exhausted = page.length < PAGE;
    } catch (e) {
      toast.error(String(e));
    } finally {
      this.#loadingMore = false;
    }
  }

  /**
   * Empties the log. Cannot be undone, so the page asks first. Play counts
   * and last played are stats, not history, and stay.
   */
  async clear() {
    try {
      await library.clearPlayHistory();
    } catch (e) {
      toast.error(String(e));
    }
    this.plays = [];
    await this.load();
  }

  /** Once, for the app's life, as the store itself lives. */
  #listen() {
    this.#listening ??= on("player-played", () => void this.load());
  }
}

export const historyStore = new HistoryStore();
