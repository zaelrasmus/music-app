import { readSetting, writeSetting } from "$lib/settings.svelte";
import { listPlaylists } from "$lib/api/playlists";
import type { Playlist } from "$lib/bindings/Playlist";
import type { PlaylistSort } from "$lib/bindings/PlaylistSort";

/**
 * `expanded` — icons and labels, and the width is the user's to set.
 * `icons`    — a narrow rail; labels appear on hover.
 * `hidden`   — gone entirely, for when the track list is the only thing wanted.
 */
export type SidebarMode = "expanded" | "icons" | "hidden";

const ORDER: SidebarMode[] = ["expanded", "icons", "hidden"];

/**
 * How the sidebar is drawn (Settings → Appearance → Sidebar icons).
 *
 * `continuity` ("Top") — the nav sits at the top in every mode, at the same x
 * and y; collapsing only clips the labels away, so the rail keeps the
 * playlists as covers.
 * `calm` ("Centered") — the rail is the nav alone, centred vertically, and a
 * mode change glides it there.
 */
export type SidebarDirection = "continuity" | "calm";

const DIRECTIONS: SidebarDirection[] = ["continuity", "calm"];

/**
 * What the expanded sidebar lists under the nav: the pinned playlists, or
 * every playlist (the pinned ones first). Top's rail has its own choice
 * (`railShow`): the pins alone, or the pins and then every other playlist.
 */
export type PlaylistShow = "pinned" | "all";

export const PLAYLIST_SHOWS: PlaylistShow[] = ["pinned", "all"];

/**
 * How the expanded sidebar orders its playlists: the core's playlist orders,
 * each in the direction it reads first, plus the order they were pinned in
 * (showing pinned only).
 */
export type PlaylistOrder = "pins" | "recent" | "plays" | "name" | "created";

export const PLAYLIST_ORDERS: PlaylistOrder[] = ["pins", "recent", "plays", "name", "created"];

const CORE_ORDERS: Record<Exclude<PlaylistOrder, "pins">, { sort: PlaylistSort; direction: "asc" | "desc" }> = {
  recent: { sort: "lastPlayed", direction: "desc" },
  plays: { sort: "mostPlayed", direction: "desc" },
  name: { sort: "name", direction: "asc" },
  created: { sort: "dateCreated", direction: "desc" },
};

/**
 * The three kinds of playlist: made by hand, imported from a provider (it has
 * a source), automatic (it fills itself from artist rules, which wins over
 * imported when a playlist has both). Read from the playlist itself, so a new
 * playlist classifies itself.
 */
export type PlaylistKind = "mine" | "imported" | "automatic";

export const PLAYLIST_KINDS: PlaylistKind[] = ["mine", "imported", "automatic"];

export const KIND_LABELS: Record<PlaylistKind, string> = {
  mine: "Made by you",
  imported: "Imported",
  automatic: "Automatic",
};

export function playlistKind(playlist: Playlist): PlaylistKind {
  if ((playlist.artistRules?.length ?? 0) > 0) return "automatic";
  if (playlist.source !== null) return "imported";
  return "mine";
}

/** The rail is sized by its icons, so this is a constant, not a preference. */
export const ICON_WIDTH = 60;

/**
 * Narrower than this and labels start truncating mid-word, which looks broken
 * rather than compact -- the rail already exists for people who want compact.
 */
export const MIN_WIDTH = 176;
export const MAX_WIDTH = 380;
export const DEFAULT_WIDTH = 236;

/** How long a mode change takes, in ms. Tuning, not a preference. */
export const DURATION = 240;

/**
 * How far below the minimum a drag has to go before it means "rail".
 *
 * Dragging past the minimum otherwise just stops dead, which feels like the
 * app has jammed. Collapsing instead treats the overshoot as intent -- but
 * only once it is unambiguous, or a slightly overshot resize would collapse a
 * sidebar the user was only trying to make small.
 */
const COLLAPSE_AT = MIN_WIDTH - 44;

class SidebarStore {
  mode = $state<SidebarMode>("expanded");
  width = $state(DEFAULT_WIDTH);
  /** True while the edge is being dragged, so transitions can be suppressed. */
  resizing = $state(false);
  /** True for one transition after a drag crossed the threshold, so that mode change still animates. */
  snapping = $state(false);
  /** The last mode that showed the sidebar: what `hidden` came from. */
  lastVisible = $state<"expanded" | "icons">("expanded");

  direction = $state<SidebarDirection>("continuity");
  /** The chosen list, as saved; `effectiveShow` is the one that applies. */
  playlistShow = $state<PlaylistShow>("pinned");
  /** The chosen order, as saved; `effectiveOrder` is the one that applies. */
  playlistOrder = $state<PlaylistOrder>("pins");
  /** Sections by kind in the expanded list, showing all only. */
  grouped = $state(false);
  /**
   * What Top's rail lists: the pins in pin order, or the pins and then every
   * other playlist (`allOrder`). Pinned with nothing pinned stays empty: the
   * Playlists icon's flyout has every playlist.
   */
  railShow = $state<PlaylistShow>("pinned");

  /**
   * Playlist ids in `playlistOrder`, as the core sorted them.
   *
   * Only the order: the playlists themselves come from the playlist store, so
   * a rename or a new count shows without waiting for this.
   */
  orderedIds = $state<number[]>([]);
  #orderRequest = 0;
  #snapTimer: ReturnType<typeof setTimeout> | undefined;

  /** The width the layout should actually use, whatever the mode. */
  get effectiveWidth() {
    if (this.mode === "hidden") return 0;
    if (this.mode === "icons") return ICON_WIDTH;
    return this.width;
  }

  /**
   * Pinned with nothing pinned would be an empty list, so it shows all
   * until the first pin; the choice itself is kept.
   */
  effectiveShow(hasPins: boolean): PlaylistShow {
    return this.playlistShow === "pinned" && !hasPins ? "all" : this.playlistShow;
  }

  /** Pin order exists only for the pinned list; all playlists fall back to recently played. */
  effectiveOrder(hasPins: boolean): PlaylistOrder {
    return this.effectiveShow(hasPins) === "all" && this.playlistOrder === "pins"
      ? "recent"
      : this.playlistOrder;
  }

  /** The order of a list of every playlist: the chosen one, recently played for pin order. */
  get allOrder(): Exclude<PlaylistOrder, "pins"> {
    return this.playlistOrder === "pins" ? "recent" : this.playlistOrder;
  }

  async restore() {
    const [mode, width, direction, show, order, grouped, railShow] = await Promise.all([
      readSetting<SidebarMode>("sidebarMode", "expanded"),
      readSetting<number>("sidebarWidth", DEFAULT_WIDTH),
      readSetting<SidebarDirection>("sidebarDirection", "continuity"),
      readSetting<PlaylistShow>("sidebarPlaylistShow", "pinned"),
      readSetting<PlaylistOrder>("sidebarPlaylistOrder", "pins"),
      readSetting<boolean>("sidebarPlaylistGroup", false),
      readSetting<PlaylistShow>("sidebarRailPlaylists", "pinned"),
    ]);

    // Validated rather than trusted: this file is on disk and editable, and a
    // bad value here is a sidebar the user cannot see or cannot shrink.
    this.mode = ORDER.includes(mode) ? mode : "expanded";
    if (this.mode !== "hidden") this.lastVisible = this.mode;
    this.width = clamp(Number.isFinite(width) ? width : DEFAULT_WIDTH);
    this.direction = DIRECTIONS.includes(direction) ? direction : "continuity";
    this.playlistShow = PLAYLIST_SHOWS.includes(show) ? show : "pinned";
    this.playlistOrder = PLAYLIST_ORDERS.includes(order) ? order : "pins";
    this.grouped = grouped === true;
    this.railShow = PLAYLIST_SHOWS.includes(railShow) ? railShow : "pinned";
  }

  setMode(mode: SidebarMode) {
    this.mode = mode;
    if (mode !== "hidden") this.lastVisible = mode;
    void writeSetting("sidebarMode", mode);
  }

  setDirection(direction: SidebarDirection) {
    this.direction = direction;
    void writeSetting("sidebarDirection", direction);
  }

  setPlaylistShow(show: PlaylistShow) {
    this.playlistShow = show;
    void writeSetting("sidebarPlaylistShow", show);
  }

  setPlaylistOrder(order: PlaylistOrder) {
    this.playlistOrder = order;
    void writeSetting("sidebarPlaylistOrder", order);
  }

  setGrouped(grouped: boolean) {
    this.grouped = grouped;
    void writeSetting("sidebarPlaylistGroup", grouped);
  }

  setRailShow(show: PlaylistShow) {
    this.railShow = show;
    void writeSetting("sidebarRailPlaylists", show);
  }

  /**
   * Asks the core for `order`. Recently and most played are the core's to
   * know, so every order goes the same way rather than half of them locally;
   * pin order is on each playlist already. A failure keeps the order it had:
   * it is a hint, not content.
   */
  async loadOrder(order: PlaylistOrder) {
    if (order === "pins") return;
    const request = ++this.#orderRequest;
    const { sort, direction } = CORE_ORDERS[order];
    try {
      const listed = await listPlaylists(sort, direction);
      if (request === this.#orderRequest) this.orderedIds = listed.map((p) => p.id);
    } catch {
      // The list keeps the order it had.
    }
  }

  /**
   * What a list shows, in order: the pinned playlists first (in pin order or
   * `order`), then, showing all, the rest by `order`, or by the loaded core
   * order for pin order (Top's rail showing all). Grouped (all only), the
   * same within each kind, kinds in `PLAYLIST_KINDS` order and empty ones
   * left out; ungrouped is one section with no kind. A playlist the core's
   * order does not know yet goes last.
   */
  sections(
    playlists: Playlist[],
    show: PlaylistShow,
    order: PlaylistOrder,
    grouped: boolean,
  ): { kind: PlaylistKind | null; items: Playlist[] }[] {
    const rank = new Map(this.orderedIds.map((id, index) => [id, index]));
    // Infinity - Infinity is NaN, which is falsy: two unranked playlists fall through to the next key.
    const byRank = (a: Playlist, b: Playlist) =>
      (rank.get(a.id) ?? Infinity) - (rank.get(b.id) ?? Infinity) || a.id - b.id;
    const sorted = [...playlists].sort((a, b) =>
      order === "pins" ? (a.pinPosition ?? Infinity) - (b.pinPosition ?? Infinity) || byRank(a, b) : byRank(a, b),
    );
    const section = (subset: (playlist: Playlist) => boolean) => [
      ...sorted.filter((playlist) => playlist.pinned && subset(playlist)),
      ...(show === "all" ? sorted.filter((playlist) => !playlist.pinned && subset(playlist)) : []),
    ];
    if (show === "pinned" || !grouped) return [{ kind: null, items: section(() => true) }];
    return PLAYLIST_KINDS.map((kind) => ({
      kind,
      items: section((playlist) => playlistKind(playlist) === kind),
    })).filter((group) => group.items.length > 0);
  }

  /** Cycles expanded → icons → hidden → expanded. */
  cycle() {
    const next = ORDER[(ORDER.indexOf(this.mode) + 1) % ORDER.length];
    this.setMode(next);
  }

  /**
   * Brings the sidebar back from wherever it is.
   *
   * `hidden` is the one mode with no visible affordance of its own, so
   * something outside it has to be able to undo it.
   */
  reveal() {
    if (this.mode === "hidden") this.setMode("expanded");
  }

  /**
   * Live during a drag: clamped, and not yet a decision.
   *
   * The width is not persisted until the drag ends, but a *mode* change is
   * written immediately. A collapse mid-drag would otherwise be lost if the
   * drag ended in a way that never reached `commit` -- and "the sidebar came
   * back after a restart" is a worse bug than one redundant write.
   */
  drag(width: number) {
    if (width < COLLAPSE_AT) {
      if (this.mode !== "icons") this.#snap("icons");
      return;
    }
    // Dragging back out of the rail restores the sidebar rather than requiring
    // the user to let go and reach for the toggle.
    if (this.mode !== "expanded") this.#snap("expanded");
    this.width = clamp(width);
  }

  /** The drag ended. Now it is worth writing down. */
  commit() {
    this.resizing = false;
    void writeSetting("sidebarMode", this.mode);
    void writeSetting("sidebarWidth", this.width);
  }

  reset() {
    this.width = DEFAULT_WIDTH;
    this.mode = "expanded";
    this.lastVisible = "expanded";
    void writeSetting("sidebarMode", this.mode);
    void writeSetting("sidebarWidth", this.width);
  }

  /** A mode change in the middle of a drag, which still animates. */
  #snap(mode: SidebarMode) {
    this.setMode(mode);
    this.snapping = true;
    clearTimeout(this.#snapTimer);
    this.#snapTimer = setTimeout(() => (this.snapping = false), DURATION);
  }
}

function clamp(width: number) {
  return Math.min(Math.max(Math.round(width), MIN_WIDTH), MAX_WIDTH);
}

export const sidebar = new SidebarStore();
