import * as api from "$lib/api/artist-page";
import type { ArtistOverview } from "$lib/bindings/ArtistOverview";
import type { ArtistReleases } from "$lib/bindings/ArtistReleases";
import type { ArtistSource } from "$lib/bindings/ArtistSource";
import type { ArtistTab } from "$lib/bindings/ArtistTab";
import type { ArtistTracks } from "$lib/bindings/ArtistTracks";
import type { CatalogTrack } from "$lib/bindings/CatalogTrack";
import type { Release } from "$lib/bindings/Release";
import type { ReleaseKind } from "$lib/bindings/ReleaseKind";
import type { SongSort } from "$lib/bindings/SongSort";
import type { SortBasis } from "$lib/bindings/SortBasis";
import type { SortOption } from "$lib/bindings/SortOption";
import type { TrackRelease } from "$lib/bindings/TrackRelease";
import type { Collection } from "$lib/provider-search.svelte";

export type { ArtistSource, ArtistTab, CatalogTrack, Release, SongSort, SortOption, TrackRelease };

/**
 * An online artist's page, as tabs (odd/tasks/artist-page.md S5; the
 * design, `design/artist-page/02-tabs.html`).
 *
 * The catalogue is asked first (`artistSource`), then the overview, which
 * says which tabs the artist has. Every other tab loads on its own the first
 * time it is visited, Songs straight after the overview so it is ready when
 * asked for; one that fails shows its own error and Retry, and leaves the
 * rest standing. What each tab holds, its sort and filter stay here for as
 * long as the page does, so switching tabs and opening a release from it
 * and coming back find everything as it was left.
 *
 * The page sorts the loaded songs itself: the core says which sorts this
 * provider can give, and why not where it cannot (`SortOption`).
 */

/** One tab's contents: nothing asked yet, on its way, in, or failed. */
export class Section<T> {
  status = $state<"idle" | "loading" | "ready" | "error">("idle");
  data = $state.raw<T | null>(null);
  error = $state<string | null>(null);
  /** The next page is on its way. */
  more = $state(false);
}

/** The Releases tab's own filter, when the artist has both albums and singles. */
export type ReleaseFilter = "all" | "album" | "single";

/** Songs under one release, or under none (`release` null), for By release. */
export type ReleaseGroup = { release: TrackRelease | null; tracks: CatalogTrack[] };

/** The five sorts in the menu's order. */
export const SORT_ORDER: readonly SongSort[] = ["popular", "newest", "oldest", "title", "release"];

/** The Songs tab's name on each catalogue (Tracks, Uploads), and Releases' (Albums). */
export function tabLabel(source: ArtistSource | null, tab: ArtistTab): string {
  switch (tab) {
    case "overview":
      return "Overview";
    case "songs":
      return source === "soundcloud" ? "Tracks" : source === "youtube" ? "Uploads" : "Songs";
    case "releases":
      return source === "soundcloud" ? "Albums" : "Releases";
    case "videos":
      return "Videos";
    case "playlists":
      return "Playlists";
  }
}

/** What one row of the Songs tab is called: a song, a track, an upload. */
export function songNoun(source: ArtistSource | null): string {
  return source === "soundcloud" ? "track" : source === "youtube" ? "upload" : "song";
}

export function sortLabel(source: ArtistSource | null, sort: SongSort): string {
  switch (sort) {
    case "popular":
      return source === "youtube" ? "Most viewed" : "Popular";
    case "newest":
      return "Newest";
    case "oldest":
      return "Oldest";
    case "title":
      return "A–Z";
    case "release":
      return "By release";
  }
}

/** What a sort orders by, said under its name in the menu. */
export function basisLabel(basis: SortBasis): string {
  switch (basis) {
    case "plays":
      return "by plays";
    case "views":
      return "by views";
    case "uploadDate":
      return "by upload date";
    case "approximateUploadDate":
      return "by upload date, approximate for older uploads";
    case "releaseYear":
      return "by release year";
    case "title":
      return "by title";
    case "release":
      return "grouped, newest release first";
  }
}

export function releaseKindLabel(kind: ReleaseKind): string {
  switch (kind) {
    case "album":
      return "Album";
    case "single":
      return "Single";
    case "ep":
      return "EP";
    case "playlist":
      return "Playlist";
    case "other":
      return "Release";
  }
}

/** A card's second line: what it is, its year, how many tracks when the provider says. */
export function releaseLine(release: Release): string {
  const parts: string[] = [releaseKindLabel(release.kind)];
  if (release.year !== null) parts.push(String(release.year));
  if (release.trackCount !== null) {
    parts.push(`${release.trackCount} ${release.trackCount === 1 ? "track" : "tracks"}`);
  }
  return parts.join(" · ");
}

/** Every sort from both pages: one either page can give is offered. */
function mergeSorts(before: SortOption[], after: SortOption[]): SortOption[] {
  return SORT_ORDER.flatMap((sort) => {
    const a = before.find((o) => o.sort === sort);
    const b = after.find((o) => o.sort === sort);
    if (!a || !b) return a ?? b ?? [];
    const available = a.available || b.available;
    return [{ ...b, available, reason: available ? null : (b.reason ?? a.reason) }];
  });
}

/** Without the rows already there: a page boundary can repeat one. */
function appendNew<T>(list: T[], next: T[], key: (item: T) => string): T[] {
  const seen = new Set(list.map(key));
  return [...list, ...next.filter((item) => !seen.has(key(item)))];
}

/** When a song came out, for Newest and Oldest: its release's year on YouTube Music, its upload elsewhere. */
function dateOf(source: ArtistSource | null, track: CatalogTrack): number | null {
  if (source === "youtubeMusic") return track.release?.year ?? null;
  return track.uploadedAt;
}

/** Stable, the unknown last whichever way it runs. */
function sortBy(tracks: CatalogTrack[], value: (t: CatalogTrack) => number | null, descending: boolean) {
  return tracks
    .map((track, i) => ({ track, i, v: value(track) }))
    .sort((a, b) => {
      if (a.v === null || b.v === null) return a.v === b.v ? a.i - b.i : a.v === null ? 1 : -1;
      return (descending ? b.v - a.v : a.v - b.v) || a.i - b.i;
    })
    .map((x) => x.track);
}

const collator = new Intl.Collator(undefined, { sensitivity: "base", numeric: true });

/** Grouped under each release, the newest release first; the songs on none last. */
function groupByRelease(tracks: CatalogTrack[]): ReleaseGroup[] {
  const groups = new Map<string, ReleaseGroup>();
  const loose: CatalogTrack[] = [];
  for (const track of tracks) {
    if (!track.release) {
      loose.push(track);
      continue;
    }
    const group = groups.get(track.release.id);
    if (group) group.tracks.push(track);
    else groups.set(track.release.id, { release: track.release, tracks: [track] });
  }
  const ordered = [...groups.values()]
    .map((group, i) => ({ group, i }))
    .sort((a, b) => {
      const ya = a.group.release?.year ?? null;
      const yb = b.group.release?.year ?? null;
      if (ya === yb) return a.i - b.i;
      if (ya === null) return 1;
      if (yb === null) return -1;
      return yb - ya || a.i - b.i;
    })
    .map((x) => x.group);
  if (loose.length > 0) ordered.push({ release: null, tracks: loose });
  return ordered;
}

export class ArtistPage {
  /** What was clicked: the page's identity for the whole of its life, and its header until the overview says more. */
  readonly collection: Collection;

  source = $state<ArtistSource | null>(null);
  overview = $state.raw<ArtistOverview | null>(null);
  /** The source or the overview could not be loaded: nothing else can be asked. */
  error = $state<string | null>(null);

  tab = $state<ArtistTab>("overview");

  songs = new Section<ArtistTracks>();
  releases = new Section<ArtistReleases>();
  playlists = new Section<ArtistReleases>();
  videos = new Section<ArtistTracks>();

  /** The sort picked; one this list cannot give falls back (`sort`). */
  sortChoice = $state<SongSort | null>(null);
  /** The Songs tab's filter. */
  filter = $state("");
  releaseFilter = $state<ReleaseFilter>("all");

  /** Each tab's scroll when it was left, px. */
  tabScroll: Partial<Record<ArtistTab, number>> = {};
  /** The page's scroll when a release was opened from it, for Back; null once restored. */
  scroll: number | null = null;
  /** What opened that release (`data-focus-key`), focused again on Back. */
  returnFocus: string | null = null;

  /** Told about every track that arrives, so their rows can say whether they are in the library. */
  #arrived: (tracks: CatalogTrack[]) => void;
  /** Bumped on Retry, so an answer to the attempt before cannot land. */
  #attempt = 0;

  constructor(collection: Collection, arrived: (tracks: CatalogTrack[]) => void) {
    this.collection = collection;
    this.#arrived = arrived;
  }

  /** The page's own description of itself over the row that led here, field by field. */
  get header(): Collection {
    const c = this.collection;
    const a = this.overview?.artist;
    if (!a) return c;
    return {
      ...c,
      title: a.title || c.title,
      followerCount: a.followerCount ?? c.followerCount,
      thumbnailUrl: a.thumbnailUrl ?? c.thumbnailUrl,
      itemCount: a.itemCount ?? c.itemCount,
    };
  }

  /** What every tab command takes: the overview's URL, the clicked one before it. */
  get url() {
    return this.overview?.artist.url ?? this.collection.url;
  }

  get loading() {
    return this.overview === null && this.error === null;
  }

  /** The tabs the overview reports, Overview alone before it arrives. */
  readonly tabs = $derived<ArtistTab[]>(this.overview?.tabs.map((t) => t.tab) ?? ["overview"]);

  /** How much is behind a tab: the provider's count, else what has loaded once there is no more. */
  count(tab: ArtistTab): number | null {
    const told = this.overview?.tabs.find((t) => t.tab === tab)?.count ?? null;
    if (told !== null) return told;
    const section = this.section(tab);
    const data = section?.data;
    if (!data || section.status !== "ready" || data.continuation !== null) return null;
    return "tracks" in data ? data.tracks.length : data.releases.length;
  }

  section(tab: ArtistTab): Section<ArtistTracks> | Section<ArtistReleases> | null {
    switch (tab) {
      case "songs":
        return this.songs;
      case "releases":
        return this.releases;
      case "playlists":
        return this.playlists;
      case "videos":
        return this.videos;
      default:
        return null;
    }
  }

  /** The overview's error for a section of it, if that section failed. */
  sectionError(tab: ArtistTab): string | null {
    return this.overview?.errors.find((e) => e.tab === tab)?.message ?? null;
  }

  /** The source, then the overview, then Songs in the background, and the tab on screen. */
  async open() {
    const attempt = ++this.#attempt;
    this.error = null;
    try {
      const source = this.source ?? (await api.artistSource(this.collection.provider, this.collection.url));
      if (attempt !== this.#attempt) return;
      this.source = source;
      const overview = await api.artistOverview(source, this.collection.url);
      if (attempt !== this.#attempt) return;
      this.overview = overview;
      this.#arrived([...overview.popular, ...overview.videos, ...(overview.latestTrack ? [overview.latestTrack] : [])]);
    } catch (e) {
      if (attempt !== this.#attempt) return;
      this.error = String(e);
      return;
    }
    if (!this.tabs.includes(this.tab)) this.tab = "overview";
    if (this.tabs.includes("songs")) void this.load("songs");
    if (this.tab !== "overview") void this.load(this.tab);
  }

  /** Again, after the source or the overview failed. */
  retry() {
    void this.open();
  }

  /** Shows a tab, loading it the first time. */
  select(tab: ArtistTab) {
    if (!this.tabs.includes(tab)) return;
    this.tab = tab;
    void this.load(tab);
  }

  /** A tab's first page, once: a tab already in, or on its way, is left as it is. */
  async load(tab: ArtistTab) {
    const section = this.section(tab);
    const source = this.source;
    if (!section || !source || this.overview === null) return;
    if (section.status === "loading" || section.status === "ready") return;

    section.status = "loading";
    section.error = null;
    try {
      const data = await this.#fetch(tab, source, null);
      (section as Section<ArtistTracks | ArtistReleases>).data = data;
      section.status = "ready";
      if ("tracks" in data) this.#arrived(data.tracks);
    } catch (e) {
      section.error = String(e);
      section.status = "error";
    }
  }

  /** Again, after a tab failed. */
  retryTab(tab: ArtistTab) {
    const section = this.section(tab);
    if (!section || section.status !== "error") return;
    section.status = "idle";
    void this.load(tab);
  }

  /** The page after the last one, appended. */
  async loadMore(tab: ArtistTab) {
    const section = this.section(tab);
    const source = this.source;
    const before = section?.data;
    if (!section || !source || !before?.continuation || section.more) return;

    section.more = true;
    try {
      const next = await this.#fetch(tab, source, before.continuation);
      if ("tracks" in next && "tracks" in before) {
        this.#trackSection(tab).data = {
          ...next,
          tracks: appendNew(before.tracks, next.tracks, (t) => t.remoteUrl),
          sorts: mergeSorts(before.sorts, next.sorts),
        };
        this.#arrived(next.tracks);
      } else if ("releases" in next && "releases" in before) {
        (section as Section<ArtistReleases>).data = {
          ...next,
          releases: appendNew(before.releases, next.releases, (r) => r.id),
        };
      }
    } catch (e) {
      // The pages already in stay; the button stays to try again.
      section.error = String(e);
    } finally {
      section.more = false;
    }
  }

  #trackSection(tab: ArtistTab) {
    return tab === "videos" ? this.videos : this.songs;
  }

  #fetch(tab: ArtistTab, source: ArtistSource, continuation: string | null) {
    const url = this.url;
    switch (tab) {
      case "songs":
        return api.artistSongs(source, url, continuation);
      case "videos":
        return api.artistVideos(source, url, continuation);
      case "releases":
        return api.artistReleases(source, url, continuation);
      default:
        return api.artistPlaylists(source, url, continuation);
    }
  }

  // --- Songs: sorted and filtered, as shown and as played ------------------

  readonly sorts = $derived<SortOption[]>(this.songs.data?.sorts ?? []);

  /** The sort in force: the one picked when this list can give it, else Popular, the list's own order, A–Z. */
  readonly sort = $derived.by<SongSort>(() => {
    const can = (sort: SongSort | null) => sort !== null && this.sorts.some((o) => o.sort === sort && o.available);
    if (can(this.sortChoice)) return this.sortChoice!;
    const order = this.songs.data?.order ?? null;
    for (const sort of ["popular", order, "title"] as const) if (can(sort)) return sort!;
    return order ?? "popular";
  });

  /** The songs the filter leaves, in the order they came: its words in the title, the release or the artist. */
  readonly #filtered = $derived.by(() => {
    const tracks = this.songs.data?.tracks ?? [];
    const words = this.filter.toLowerCase().split(/\s+/).filter(Boolean);
    if (words.length === 0) return tracks;
    return tracks.filter((t) => {
      const text = `${t.title} ${t.release?.title ?? ""} ${t.channel ?? ""}`.toLowerCase();
      return words.every((w) => text.includes(w));
    });
  });

  /** By release: the groups on screen, null for every other sort. */
  readonly groups = $derived<ReleaseGroup[] | null>(
    this.sort === "release" ? groupByRelease(this.#filtered) : null,
  );

  /** The songs exactly as the list shows them, which is the order Play and a row's play follow. */
  readonly shown = $derived.by<CatalogTrack[]>(() => {
    const tracks = this.#filtered;
    switch (this.sort) {
      case "popular":
        return sortBy(tracks, (t) => t.viewCount, true);
      case "newest":
        return sortBy(tracks, (t) => dateOf(this.source, t), true);
      case "oldest":
        return sortBy(tracks, (t) => dateOf(this.source, t), false);
      case "title":
        return [...tracks].sort((a, b) => collator.compare(a.title, b.title));
      case "release":
        return (this.groups ?? []).flatMap((g) => g.tracks);
    }
  });

  get filtering() {
    return this.filter.trim() !== "";
  }

  setSort(sort: SongSort) {
    if (this.sorts.some((o) => o.sort === sort && o.available)) this.sortChoice = sort;
  }

  /** A release the page knows as a card, for a By release head's cover and kind. */
  releaseById(id: string): Release | null {
    const all = [...(this.releases.data?.releases ?? []), ...(this.overview?.releases ?? [])];
    return all.find((r) => r.id === id) ?? null;
  }

  /** The Releases tab's cards through its filter; the filter only when there is something to tell apart. */
  readonly releaseCards = $derived.by(() => {
    const all = this.releases.data?.releases ?? [];
    const albums = all.filter((r) => r.kind === "album");
    const singles = all.filter((r) => r.kind === "single" || r.kind === "ep");
    const split = albums.length > 0 && singles.length > 0;
    const shown = !split || this.releaseFilter === "all" ? all : this.releaseFilter === "album" ? albums : singles;
    return { all, albums, singles, split, shown };
  });

  /** Every track this page holds, for asking which are in the library. */
  get tracks(): CatalogTrack[] {
    const o = this.overview;
    return [
      ...(o?.popular ?? []),
      ...(o?.videos ?? []),
      ...(o?.latestTrack ? [o.latestTrack] : []),
      ...(this.songs.data?.tracks ?? []),
      ...(this.videos.data?.tracks ?? []),
    ];
  }
}
