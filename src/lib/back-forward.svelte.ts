import { nav, type View } from "$lib/nav.svelte";
import { playlistStore } from "$lib/playlists.svelte";
import { providerSearch } from "$lib/provider-search.svelte";

/**
 * Where the user is: a view, and in Playlists the playlist open in it (null
 * for the list of playlists, and in every other view).
 */
export type Place = { view: View; playlist: number | null };

/** How many steps each way are kept. Enough for any walk back anyone makes. */
const LIMIT = 50;

function same(a: Place, b: Place) {
  return a.view === b.view && a.playlist === b.playlist;
}

/**
 * Back and forward (sidebar-navigation S3).
 *
 * A step is a change of place: another view, or opening or closing a
 * playlist. Searching, sorting, filtering and scrolling are not steps, and
 * the views keep their state, so a place comes back as it was left.
 *
 * Steps are observed, not announced: the layout hands every place it sees to
 * `record`, so re-running the open playlist's query (a filter, an edit) is
 * not a step, and going to Playlists and opening one in the same tick is one.
 * Walking the history moves `current` before applying the place, so the
 * place it leads to is already current when it is observed.
 *
 * A place whose playlist has been deleted (or is waiting to be) is skipped,
 * as is one that would not move the user, which skipping can leave behind.
 */
class BackForward {
  #current = $state.raw<Place | null>(null);
  #back = $state.raw<Place[]>([]);
  #forward = $state.raw<Place[]>([]);

  /**
   * An opened artist or playlist in search steps back to its results first,
   * whatever asks for Back: the arrow, Alt+← or the mouse's back button.
   */
  get #searchBack() {
    return nav.view === "search" && providerSearch.opened !== null;
  }

  get canBack() {
    return this.#searchBack || this.#back.some((place) => this.#reachable(place));
  }

  get canForward() {
    return this.#forward.some((place) => this.#reachable(place));
  }

  /** The place now on screen. A new one is a step, and clears forward. */
  record(place: Place) {
    const current = this.#current;
    if (current !== null && same(current, place)) return;
    this.#current = place;
    if (current === null) return;
    this.#back = [...this.#back, current].slice(-LIMIT);
    this.#forward = [];
  }

  back() {
    if (this.#searchBack) {
      providerSearch.back();
      return;
    }
    const target = this.#take(this.#back);
    if (!target || !this.#current) return;
    this.#back = target.rest;
    this.#forward = [...this.#forward, this.#current].slice(-LIMIT);
    this.#go(target.place);
  }

  forward() {
    const target = this.#take(this.#forward);
    if (!target || !this.#current) return;
    this.#forward = target.rest;
    this.#back = [...this.#back, this.#current].slice(-LIMIT);
    this.#go(target.place);
  }

  #reachable(place: Place) {
    if (this.#current !== null && same(place, this.#current)) return false;
    return place.playlist === null || playlistStore.playlists.some((p) => p.id === place.playlist);
  }

  /** The nearest reachable place off the top of a stack, and what is left under it. */
  #take(stack: Place[]) {
    for (let i = stack.length - 1; i >= 0; i--) {
      if (this.#reachable(stack[i])) return { place: stack[i], rest: stack.slice(0, i) };
    }
    return null;
  }

  #go(place: Place) {
    this.#current = place;
    nav.go(place.view);
    if (place.view !== "playlists") return;
    if (place.playlist === null) {
      if (playlistStore.openId !== null) playlistStore.close();
    } else if (playlistStore.openId !== place.playlist) {
      void playlistStore.openPlaylist(place.playlist);
    }
  }
}

export const backForward = new BackForward();
