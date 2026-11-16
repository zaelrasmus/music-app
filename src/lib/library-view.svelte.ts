import * as library from "$lib/api/library";
import { selection } from "$lib/selection.svelte";
import { toast } from "svelte-sonner";
import type { Track } from "$lib/tracks.svelte";
import { SORT_OPTIONS, type Direction, type Sort } from "$lib/sorting";
import { readSetting, writeSetting } from "$lib/settings.svelte";
import type { TagMode } from "$lib/bindings/TagMode";

/** Same reasoning as the YouTube search box — this one is local, so shorter. */
const DEBOUNCE_MS = 200;

/** One flat list, or the same rows under artist or album headings (refresh S29c). */
export type LibraryLayout = "flat" | "artist" | "album";

/** A heading and the rows under it, in display order. */
export type LibraryGroup = {
  key: string;
  title: string;
  /** By album: the album's artist. */
  subtitle: string | null;
  tracks: Track[];
};

const SORTS: readonly Sort[] = SORT_OPTIONS.map((option) => option.id);
const DIRECTIONS: readonly Direction[] = ["asc", "desc"];
export const LAYOUTS: readonly LibraryLayout[] = ["flat", "artist", "album"];

/** Default (relevance while searching, artist otherwise) has one direction only. */
export function directional(sort: Sort): boolean {
  return sort !== "auto" && sort !== "custom";
}

/**
 * The direction a field starts in when it is picked: dates and counts newest
 * or most first, because that is what anyone means by "sort by date added";
 * words A – Z.
 */
export function naturalDirection(sort: Sort): Direction {
  return sort === "dateAdded" ||
    sort === "dateUploaded" ||
    sort === "lastPlayed" ||
    sort === "playCount"
    ? "desc"
    : "asc";
}

/**
 * The letter a row files under for the letter rail: A–Z, else "#". No "The"
 * folding: the query sorts "The Beatles" under T, so the rail does too.
 */
export function letterOf(text: string | null): string {
  const first = (text ?? "")
    .trim()
    .charAt(0)
    .normalize("NFD")
    .charAt(0)
    .toUpperCase();
  return first >= "A" && first <= "Z" ? first : "#";
}

/**
 * The library view: text search, tag filtering, sort, and how the result is
 * laid out.
 *
 * Search and tag filtering are one backend query, not two lists intersected
 * here — the database does the set logic and only matching rows cross the
 * boundary. Grouping by artist or album is done here, over that same
 * filtered, sorted answer, so no control turns another off (refresh S29c).
 *
 * The sort, the layout and what rows show are device preferences, saved in
 * settings; the search and the tag filter last one visit.
 */
class LibraryViewStore {
  query = $state("");
  /** Tags a song must carry, combined by `mode`. */
  selectedTagIds = $state<number[]>([]);
  /** Tags a song must not carry, whatever the mode (refresh S29d). */
  excludedTagIds = $state<number[]>([]);
  /** Songs with no tag at all. Exclusive with included tags. */
  untagged = $state(false);
  mode = $state<TagMode>("all");

  sort = $state<Sort>("auto");
  direction = $state<Direction>("asc");
  layout = $state<LibraryLayout>("flat");

  /** What rows carry (refresh S30c, the View menu's "Show in rows"). */
  showTags = $state(true);
  /** The sorted value beside the duration, when the row does not show it already (refresh S29g). */
  showDetail = $state(true);
  /** The A–Z rail beside an alphabetical list (refresh S29h). */
  letterRail = $state(true);

  results = $state<Track[]>([]);
  loading = $state(false);

  /** Local queries are fast but still finish out of order. */
  #latestRequest = 0;
  #debounce: ReturnType<typeof setTimeout> | undefined;

  get searching() {
    return this.query.trim() !== "";
  }

  get tagFiltering() {
    return this.untagged || this.selectedTagIds.length > 0 || this.excludedTagIds.length > 0;
  }

  get filtering() {
    return this.searching || this.tagFiltering;
  }

  /**
   * By artist or album: the results under their headings, groups A – Z (Z – A
   * when sorting by artist downwards). Rows keep the query's order inside
   * each group.
   */
  groups = $derived.by((): LibraryGroup[] => {
    if (this.layout === "flat") return [];
    const byArtist = this.layout === "artist";
    const byKey = new Map<string, LibraryGroup>();
    for (const track of this.results) {
      const artist = track.artist ?? "Unknown artist";
      const key = byArtist ? artist : `${track.album ?? ""}\u0000${artist}`;
      let group = byKey.get(key);
      if (!group) {
        group = byArtist
          ? { key, title: artist, subtitle: null, tracks: [] }
          : { key, title: track.album ?? "Unknown album", subtitle: artist, tracks: [] };
        byKey.set(key, group);
      }
      group.tracks.push(track);
    }
    const down = byArtist && this.sort === "artist" && this.direction === "desc" ? -1 : 1;
    return [...byKey.values()].sort(
      (a, b) =>
        down *
        (a.title.localeCompare(b.title, undefined, { sensitivity: "base" }) ||
          a.key.localeCompare(b.key)),
    );
  });

  /** Every displayed row, in display order: the queue a row plays into. */
  shown = $derived(this.layout === "flat" ? this.results : this.groups.flatMap((g) => g.tracks));

  /**
   * What the letter rail files rows under, or null when the order is not
   * alphabetical (dates, duration, plays, relevance).
   */
  letterField = $derived.by((): "title" | "artist" | "album" | null => {
    if (this.layout === "artist") return "artist";
    if (this.layout === "album") return "album";
    if (this.sort === "title") return "title";
    if (this.sort === "artist" || (this.sort === "auto" && !this.searching)) return "artist";
    return null;
  });

  setQuery(query: string) {
    this.query = query;
    clearTimeout(this.#debounce);
    this.#debounce = setTimeout(() => this.refresh(), DEBOUNCE_MS);
  }

  /** Click: include, or back to nothing. Including ends Untagged and takes the tag out of the left-out ones. */
  toggleTag(tagId: number) {
    const included = this.selectedTagIds.includes(tagId);
    this.excludedTagIds = this.excludedTagIds.filter((id) => id !== tagId);
    this.selectedTagIds = included
      ? this.selectedTagIds.filter((id) => id !== tagId)
      : [...this.selectedTagIds, tagId];
    if (!included) this.untagged = false;
    this.refresh();
  }

  /** Right-click, the minus button or `-`: leave out, or back to nothing. */
  toggleExclude(tagId: number) {
    const excluded = this.excludedTagIds.includes(tagId);
    this.selectedTagIds = this.selectedTagIds.filter((id) => id !== tagId);
    this.excludedTagIds = excluded
      ? this.excludedTagIds.filter((id) => id !== tagId)
      : [...this.excludedTagIds, tagId];
    this.refresh();
  }

  /** Untagged leaves no tag to include, so it clears the included ones. */
  toggleUntagged() {
    this.untagged = !this.untagged;
    if (this.untagged) this.selectedTagIds = [];
    this.refresh();
  }

  /**
   * Restores the saved order and layout.
   *
   * A device preference, like volume -- it says how you like to look at your
   * library, not anything about the library itself, so it lives in settings
   * rather than the database. A stale or foreign value falls back to the
   * default rather than reaching the query.
   */
  async restore() {
    const [sort, direction, layout, showTags, showDetail, letterRail] = await Promise.all([
      readSetting<Sort>("librarySort", "auto"),
      readSetting<Direction>("librarySortDirection", "asc"),
      readSetting<LibraryLayout>("libraryLayout", "flat"),
      readSetting<boolean>("libraryShowTags", true),
      readSetting<boolean>("libraryShowDetail", true),
      readSetting<boolean>("libraryLetterRail", true),
    ]);
    this.sort = SORTS.includes(sort) ? sort : "auto";
    this.direction = DIRECTIONS.includes(direction) ? direction : "asc";
    this.layout = LAYOUTS.includes(layout) ? layout : "flat";
    this.showTags = typeof showTags === "boolean" ? showTags : true;
    this.showDetail = typeof showDetail === "boolean" ? showDetail : true;
    this.letterRail = typeof letterRail === "boolean" ? letterRail : true;
    await this.refresh();
  }

  setSort(sort: Sort, direction: Direction) {
    this.sort = sort;
    this.direction = direction;
    void writeSetting("librarySort", sort);
    void writeSetting("librarySortDirection", direction);
    void this.refresh();
  }

  /** Picks a field in its natural direction (or keeps the current one when it is already picked). */
  pickSort(sort: Sort) {
    if (sort === this.sort) return;
    this.setSort(sort, naturalDirection(sort));
  }

  /** Flips the current field without leaving it. */
  toggleDirection() {
    this.setSort(this.sort, this.direction === "asc" ? "desc" : "asc");
  }

  setLayout(layout: LibraryLayout) {
    this.layout = layout;
    void writeSetting("libraryLayout", layout);
  }

  toggleShowTags() {
    this.showTags = !this.showTags;
    void writeSetting("libraryShowTags", this.showTags);
  }

  toggleShowDetail() {
    this.showDetail = !this.showDetail;
    void writeSetting("libraryShowDetail", this.showDetail);
  }

  toggleLetterRail() {
    this.letterRail = !this.letterRail;
    void writeSetting("libraryLetterRail", this.letterRail);
  }

  setMode(mode: TagMode) {
    this.mode = mode;
    if (this.selectedTagIds.length > 0) this.refresh();
  }

  clearTags() {
    if (!this.tagFiltering) return;
    this.selectedTagIds = [];
    this.excludedTagIds = [];
    this.untagged = false;
    this.refresh();
  }

  /** A deleted tag leaves the filter with it. */
  dropTag(tagId: number) {
    if (!this.selectedTagIds.includes(tagId) && !this.excludedTagIds.includes(tagId)) return;
    this.selectedTagIds = this.selectedTagIds.filter((id) => id !== tagId);
    this.excludedTagIds = this.excludedTagIds.filter((id) => id !== tagId);
    this.refresh();
  }

  clearFilters() {
    this.query = "";
    this.selectedTagIds = [];
    this.excludedTagIds = [];
    this.untagged = false;
    this.refresh();
  }

  async refresh() {
    const request = ++this.#latestRequest;
    this.loading = true;

    try {
      const results = await library.queryLibrary(
        this.query.trim() === "" ? null : this.query,
        this.selectedTagIds,
        this.mode,
        this.sort,
        this.direction,
        this.excludedTagIds,
        this.untagged,
      );
      if (request !== this.#latestRequest) return;
      this.results = results;

      // Rows that survived the reload keep their selection; the rest cannot
      // be acted on any more, and "12 selected" must never mean twelve rows
      // nobody can see.
      selection.retain(results.map((track) => track.id));
    } catch (e) {
      if (request !== this.#latestRequest) return;
      toast.error(String(e));
    } finally {
      if (request === this.#latestRequest) this.loading = false;
    }
  }
}

export const libraryView = new LibraryViewStore();
