/**
 * The lab sidebar's state, after the app's `src/lib/sidebar.svelte.ts`, plus
 * the lab's own choices: which design direction draws it, which control model
 * drives it, how long a mode change takes, which playlists are pinned, how
 * the rail's playlists flyout opens, and what the expanded sidebar lists
 * (pinned or all, in which order, grouped by type or not), and when the playing
 * source's row shows its rhythm backdrop (S26). The direction is also the app's own
 * setting (Settings → Appearance → Sidebar icons: Top or Centered).
 *
 * Persisted (`design-lab:sidebar`) so a reload comes back to the same board.
 * URL parameters set a state for one visit, for screenshots:
 * `?sidebar=expanded|icons|hidden`, `&sidebarDirection=continuity|calm`,
 * `&sidebarControl=cycle|split`, `&sidebarPins=0..9` (the first N playlists),
 * `&sidebarFlyout=1` (open the flyout on load), `&sidebarShow=pinned|all`,
 * `&sidebarSort=recent|plays|name|created|pins`, `&sidebarGroup=1`,
 * `&openPlaylist=<id>` (with `view=playlists`: that playlist's page),
 * `&sidebarSpectrum=hover|always`, `&sidebarSettings=foot|list` (where Settings
 * sits), `&sidebarCache=near|always` (when the cache meter shows),
 * `&cacheUsed=0..10` (the fake cache usage in GB), `&sidebarHistory=0|1` (the
 * Recently played nav item).
 */

import { playlists, type Playlist } from "../../../data/playlists";

export type View = "library" | "search" | "playlists" | "history" | "settings";

/** `expanded`: icons, labels and playlists. `icons`: a 60px rail. `hidden`: width 0. */
export type SidebarMode = "expanded" | "icons" | "hidden";

/**
 * `continuity` (A, "Top" in Settings): the nav sits at the top in every mode,
 * at the same x and y; collapsing only clips the labels away. The rail keeps
 * the pinned playlists as covers.
 * `calm` (B, "Centered" in Settings): the rail is the nav alone, centred
 * vertically; mode changes glide it.
 */
export type SidebarDirection = "continuity" | "calm";

/**
 * `cycle`: the title bar button cycles expanded → icons → hidden (today).
 * `split`: the title bar button shows or hides; a button in the sidebar
 * collapses or expands.
 */
export type SidebarControl = "cycle" | "split";

/**
 * How the rail's Playlists icon opens the playlists flyout: resting the
 * pointer on it (a click still navigates), or a click (which then no longer
 * navigates; the flyout's footer does).
 */
export type FlyoutTrigger = "hover" | "click";

/**
 * When the playing source's row (Library, or the playing playlist) shows
 * the list row's rhythm backdrop: while the pointer is on it or it has
 * keyboard focus, or the whole time a track is loaded. Its strength is the
 * player bar's Rhythm switch; Off shows nothing either way.
 */
export type RowSpectrum = "hover" | "always";

/** What the expanded sidebar lists under the nav. The rail always shows pins. */
export type PlaylistShow = "pinned" | "all";

/**
 * The app's `PlaylistSort` (`src-tauri/core/src/playlists.rs`), in its default
 * directions, plus the sidebar's own pin order (Show = Pinned only).
 */
export type PlaylistOrder = "recent" | "plays" | "name" | "created" | "pins";

/**
 * The app's three kinds of playlist: made by hand (no source, no artist
 * rules), imported from a provider (a source), automatic (artist rules; wins
 * over imported when a playlist has both).
 */
export type PlaylistKind = "mine" | "imported" | "automatic";

export const PLAYLIST_KINDS: readonly PlaylistKind[] = ["mine", "imported", "automatic"];
export const KIND_LABELS: Record<PlaylistKind, string> = {
	mine: "Made by you",
	imported: "Imported",
	automatic: "Automatic",
};

export const SHOWS: readonly PlaylistShow[] = ["pinned", "all"];
export const ORDERS: readonly PlaylistOrder[] = ["recent", "plays", "name", "created", "pins"];

/**
 * Fake history and kind for the lab's playlists, which have none: fixed
 * arithmetic on the id, so every order differs and all three kinds appear.
 * `lastPlayed` and `created` are days ago; `null` means never played.
 */
export function playlistFacts(id: number): {
	lastPlayed: number | null;
	plays: number;
	created: number;
	kind: PlaylistKind;
} {
	return {
		lastPlayed: id === 4 || id === 8 ? null : (id * 37) % 29,
		plays: ((id * 53) % 47) + 3,
		created: ((id * 61) % 113) + id * 7,
		kind: id === 8 || id === 9 ? "automatic" : id === 2 || id === 6 ? "imported" : "mine",
	};
}

/**
 * The app's orders: most recently played first (never played last), most
 * played first, name A to Z, newest first. Ties fall to the newest, then id.
 */
function compare(order: Exclude<PlaylistOrder, "pins">, a: Playlist, b: Playlist): number {
	const fa = playlistFacts(a.id);
	const fb = playlistFacts(b.id);
	const tie = fa.created - fb.created || a.id - b.id;
	switch (order) {
		case "recent":
			if (fa.lastPlayed === null || fb.lastPlayed === null) {
				return (fa.lastPlayed === null ? 1 : 0) - (fb.lastPlayed === null ? 1 : 0) || tie;
			}
			return fa.lastPlayed - fb.lastPlayed || tie;
		case "plays":
			return fb.plays - fa.plays || tie;
		case "name":
			return a.name.localeCompare(b.name) || a.id - b.id;
		case "created":
			return tie;
	}
}

export const MODES: readonly SidebarMode[] = ["expanded", "icons", "hidden"];
export const DIRECTIONS: readonly SidebarDirection[] = ["continuity", "calm"];
export const CONTROLS: readonly SidebarControl[] = ["cycle", "split"];
export const FLYOUT_TRIGGERS: readonly FlyoutTrigger[] = ["hover", "click"];
export const ROW_SPECTRUMS: readonly RowSpectrum[] = ["hover", "always"];

/**
 * Where Settings sits (S39a): `foot` (default) is the sidebar's foot, where
 * the cache meter used to be, so the nav lists only places to go and the
 * one place to configure stays put at the bottom in every mode; `list` is
 * the nav item it was before, kept for comparison.
 */
export type SettingsPlace = "foot" | "list";
export const SETTINGS_PLACES: readonly SettingsPlace[] = ["foot", "list"];

/**
 * When the cache meter shows (S39b): `near` (default) only once the cache is
 * close to full (`CACHE_NEAR_FULL`), since a reading nobody acts on is noise
 * beside Settings, which holds it anyway; `always` is the meter as it was.
 */
export type CacheShow = "near" | "always";
export const CACHE_SHOWS: readonly CacheShow[] = ["near", "always"];

/** The lab's fake cache: the app's default limit, and a plausible reading. */
export const CACHE_LIMIT_GB = 10;
const DEFAULT_CACHE_USED_GB = 3.4;
/** The share of the limit from which `near` shows the meter. */
export const CACHE_NEAR_FULL = 0.9;

/** The lab's default pins, in the order they were pinned. */
const DEFAULT_PINS = [1, 2, 3, 5];

/** The app's constants (`sidebar.svelte.ts`). */
export const ICON_WIDTH = 60;
export const MIN_WIDTH = 176;
export const MAX_WIDTH = 380;
export const DEFAULT_WIDTH = 236;
/** A drag this far below the minimum means "rail". */
const COLLAPSE_AT = MIN_WIDTH - 44;

export const MIN_DURATION = 120;
export const MAX_DURATION = 500;
const DEFAULT_DURATION = 240;

const KEY = "design-lab:sidebar";

type Saved = {
	mode?: SidebarMode;
	lastVisible?: "expanded" | "icons";
	direction?: SidebarDirection;
	control?: SidebarControl;
	duration?: number;
	width?: number;
	pins?: number[];
	flyoutOpensOn?: FlyoutTrigger;
	show?: PlaylistShow;
	sort?: PlaylistOrder;
	grouped?: boolean;
	rowSpectrum?: RowSpectrum;
	settingsPlace?: SettingsPlace;
	cacheShow?: CacheShow;
	cacheUsed?: number;
	history?: boolean;
};

/** Known playlist ids only, each once, in the given order. */
function validPins(ids: unknown[]): number[] {
	const known = new Set(playlists.map((p) => p.id));
	return [...new Set(ids.filter((id): id is number => typeof id === "number" && known.has(id)))];
}

function read(): Saved {
	try {
		const raw: unknown = JSON.parse(localStorage.getItem(KEY) ?? "{}");
		if (typeof raw !== "object" || raw === null) return {};
		const saved = raw as Record<string, unknown>;
		const number = (value: unknown) => (typeof value === "number" && Number.isFinite(value) ? value : undefined);
		return {
			mode: MODES.includes(saved.mode as SidebarMode) ? (saved.mode as SidebarMode) : undefined,
			lastVisible: saved.lastVisible === "icons" || saved.lastVisible === "expanded" ? saved.lastVisible : undefined,
			direction: DIRECTIONS.includes(saved.direction as SidebarDirection)
				? (saved.direction as SidebarDirection)
				: undefined,
			control: CONTROLS.includes(saved.control as SidebarControl) ? (saved.control as SidebarControl) : undefined,
			duration: number(saved.duration),
			width: number(saved.width),
			pins: Array.isArray(saved.pins) ? validPins(saved.pins) : undefined,
			flyoutOpensOn: FLYOUT_TRIGGERS.includes(saved.flyoutOpensOn as FlyoutTrigger)
				? (saved.flyoutOpensOn as FlyoutTrigger)
				: undefined,
			show: SHOWS.includes(saved.show as PlaylistShow) ? (saved.show as PlaylistShow) : undefined,
			sort: ORDERS.includes(saved.sort as PlaylistOrder) ? (saved.sort as PlaylistOrder) : undefined,
			grouped: typeof saved.grouped === "boolean" ? saved.grouped : undefined,
			rowSpectrum: ROW_SPECTRUMS.includes(saved.rowSpectrum as RowSpectrum)
				? (saved.rowSpectrum as RowSpectrum)
				: undefined,
			settingsPlace: SETTINGS_PLACES.includes(saved.settingsPlace as SettingsPlace)
				? (saved.settingsPlace as SettingsPlace)
				: undefined,
			cacheShow: CACHE_SHOWS.includes(saved.cacheShow as CacheShow) ? (saved.cacheShow as CacheShow) : undefined,
			cacheUsed: number(saved.cacheUsed),
			history: typeof saved.history === "boolean" ? saved.history : undefined,
		};
	} catch {
		return {};
	}
}

function fromUrl<T extends string>(name: string, allowed: readonly T[]): T | undefined {
	const value = new URLSearchParams(location.search).get(name) as T | null;
	return value !== null && allowed.includes(value) ? value : undefined;
}

/** `?sidebarPins=N`: the first N playlists, for one visit. */
function pinsFromUrl(): number[] | undefined {
	const raw = new URLSearchParams(location.search).get("sidebarPins");
	if (raw === null || !/^\d+$/.test(raw)) return undefined;
	return playlists.slice(0, Number(raw)).map((p) => p.id);
}

/** `?openPlaylist=<id>`: a known playlist's id, for one visit. */
function openPlaylistFromUrl(): number | null {
	const id = Number(new URLSearchParams(location.search).get("openPlaylist"));
	return playlists.some((p) => p.id === id) ? id : null;
}

function clamp(value: number, min: number, max: number) {
	return Math.min(Math.max(Math.round(value), min), max);
}

/** `?cacheUsed=N`: GB, one decimal, within the limit. */
function cacheUsedFromUrl(): number | undefined {
	const raw = new URLSearchParams(location.search).get("cacheUsed");
	return raw !== null && /^\d+(\.\d+)?$/.test(raw) ? Number(raw) : undefined;
}

/** GB to one decimal, between none and the limit. */
function clampCache(value: number): number {
	return Math.min(Math.max(Math.round(value * 10) / 10, 0), CACHE_LIMIT_GB);
}

/** `?name=1|0`, or nothing. */
function flagFromUrl(name: string): boolean | undefined {
	const value = new URLSearchParams(location.search).get(name);
	return value === "1" ? true : value === "0" ? false : undefined;
}

class LabSidebar {
	#saved: Saved = read();

	#mode = $state<SidebarMode>(fromUrl("sidebar", MODES) ?? this.#saved.mode ?? "expanded");
	/** What the split model's show brings back. */
	#lastVisible = $state<"expanded" | "icons">(
		this.#mode === "hidden" ? (this.#saved.lastVisible ?? "expanded") : this.#mode,
	);
	#direction = $state<SidebarDirection>(fromUrl("sidebarDirection", DIRECTIONS) ?? this.#saved.direction ?? "continuity");
	#control = $state<SidebarControl>(fromUrl("sidebarControl", CONTROLS) ?? this.#saved.control ?? "cycle");
	#duration = $state(clamp(this.#saved.duration ?? DEFAULT_DURATION, MIN_DURATION, MAX_DURATION));
	#width = $state(clamp(this.#saved.width ?? DEFAULT_WIDTH, MIN_WIDTH, MAX_WIDTH));
	#pins = $state<number[]>(pinsFromUrl() ?? this.#saved.pins ?? DEFAULT_PINS);
	#flyoutOpensOn = $state<FlyoutTrigger>(this.#saved.flyoutOpensOn ?? "hover");
	#show = $state<PlaylistShow>(fromUrl("sidebarShow", SHOWS) ?? this.#saved.show ?? "pinned");
	#sort = $state<PlaylistOrder>(fromUrl("sidebarSort", ORDERS) ?? this.#saved.sort ?? "pins");
	#grouped = $state<boolean>(
		new URLSearchParams(location.search).has("sidebarGroup")
			? new URLSearchParams(location.search).get("sidebarGroup") === "1"
			: (this.#saved.grouped ?? false),
	);
	#rowSpectrum = $state<RowSpectrum>(fromUrl("sidebarSpectrum", ROW_SPECTRUMS) ?? this.#saved.rowSpectrum ?? "hover");
	#settingsPlace = $state<SettingsPlace>(
		fromUrl("sidebarSettings", SETTINGS_PLACES) ?? this.#saved.settingsPlace ?? "foot",
	);
	#cacheShow = $state<CacheShow>(fromUrl("sidebarCache", CACHE_SHOWS) ?? this.#saved.cacheShow ?? "near");
	#cacheUsed = $state(clampCache(cacheUsedFromUrl() ?? this.#saved.cacheUsed ?? DEFAULT_CACHE_USED_GB));
	#history = $state<boolean>(flagFromUrl("sidebarHistory") ?? this.#saved.history ?? false);

	/** Asked for with `?sidebarFlyout=1` (icons mode only); read once by the sidebar. */
	readonly flyoutOnLoad = new URLSearchParams(location.search).get("sidebarFlyout") === "1";

	/** True while the edge is dragged: width follows the pointer without a transition. */
	resizing = $state(false);
	/** True for one transition after a drag crossed the threshold, so that mode change still animates. */
	snapping = $state(false);
	#snapTimer = 0;

	/** The playlist opened from the sidebar, if any. */
	openPlaylist = $state<number | null>(openPlaylistFromUrl());

	get mode(): SidebarMode {
		return this.#mode;
	}

	set mode(value: SidebarMode) {
		this.#mode = value;
		if (value !== "hidden") this.#lastVisible = value;
		this.#save({ mode: value, lastVisible: this.#lastVisible });
	}

	/** The last mode that showed the sidebar; where `hidden` came from. */
	get lastVisible(): "expanded" | "icons" {
		return this.#lastVisible;
	}

	get direction(): SidebarDirection {
		return this.#direction;
	}

	set direction(value: SidebarDirection) {
		this.#direction = value;
		this.#save({ direction: value });
	}

	get control(): SidebarControl {
		return this.#control;
	}

	set control(value: SidebarControl) {
		this.#control = value;
		this.#save({ control: value });
	}

	/** Pinned playlist ids, in the order they were pinned. */
	get pins(): readonly number[] {
		return this.#pins;
	}

	isPinned(id: number): boolean {
		return this.#pins.includes(id);
	}

	/** Pin at the end, or unpin. */
	togglePin(id: number) {
		this.#pins = this.isPinned(id) ? this.#pins.filter((pin) => pin !== id) : [...this.#pins, id];
		this.#save({ pins: this.#pins });
	}

	/**
	 * The lab's slider: keep the first N pins, or pin more playlists (in the
	 * data's order) until there are N.
	 */
	get pinCount(): number {
		return this.#pins.length;
	}

	set pinCount(value: number) {
		const n = clamp(value, 0, playlists.length);
		const kept = this.#pins.slice(0, n);
		const more = playlists.map((p) => p.id).filter((id) => !kept.includes(id));
		this.#pins = [...kept, ...more.slice(0, n - kept.length)];
		this.#save({ pins: this.#pins });
	}

	get flyoutOpensOn(): FlyoutTrigger {
		return this.#flyoutOpensOn;
	}

	set flyoutOpensOn(value: FlyoutTrigger) {
		this.#flyoutOpensOn = value;
		this.#save({ flyoutOpensOn: value });
	}

	/** Expanded only: pinned playlists, or every playlist. */
	get show(): PlaylistShow {
		return this.#show;
	}

	set show(value: PlaylistShow) {
		this.#show = value;
		this.#save({ show: value });
	}

	/** The chosen order, as saved; `effectiveSort` is the one that applies. */
	get sort(): PlaylistOrder {
		return this.#sort;
	}

	set sort(value: PlaylistOrder) {
		this.#sort = value;
		this.#save({ sort: value });
	}

	/** Pin order exists only for the pinned list; all playlists fall back to recently played. */
	get effectiveSort(): PlaylistOrder {
		return this.#show === "all" && this.#sort === "pins" ? "recent" : this.#sort;
	}

	/** Show = All only: sections by kind. */
	get grouped(): boolean {
		return this.#grouped;
	}

	set grouped(value: boolean) {
		this.#grouped = value;
		this.#save({ grouped: value });
	}

	/** When the playing source's row shows its rhythm backdrop. */
	get rowSpectrum(): RowSpectrum {
		return this.#rowSpectrum;
	}

	set rowSpectrum(value: RowSpectrum) {
		this.#rowSpectrum = value;
		this.#save({ rowSpectrum: value });
	}

	/** Settings in the sidebar's foot or in the nav list. */
	get settingsPlace(): SettingsPlace {
		return this.#settingsPlace;
	}

	set settingsPlace(value: SettingsPlace) {
		this.#settingsPlace = value;
		this.#save({ settingsPlace: value });
	}

	/** The cache meter only near full, or always. */
	get cacheShow(): CacheShow {
		return this.#cacheShow;
	}

	set cacheShow(value: CacheShow) {
		this.#cacheShow = value;
		this.#save({ cacheShow: value });
	}

	/** The fake cache usage, GB (the lab has no cache). */
	get cacheUsed(): number {
		return this.#cacheUsed;
	}

	set cacheUsed(value: number) {
		this.#cacheUsed = clampCache(value);
		this.#save({ cacheUsed: this.#cacheUsed });
	}

	/** Close enough to the limit that the meter is worth a glance. */
	get cacheNearFull(): boolean {
		return this.#cacheUsed / CACHE_LIMIT_GB >= CACHE_NEAR_FULL;
	}

	/**
	 * The "Recently played" nav item (S39c). Off by default: the right
	 * panel's Queue → Recently played is the full history now, so a second
	 * way in from the sidebar repeats it.
	 */
	get history(): boolean {
		return this.#history;
	}

	set history(value: boolean) {
		this.#history = value;
		this.#save({ history: value });
	}

	/**
	 * What a list shows, in order: pinned first (in pin order or `order`),
	 * then, for `all`, the rest by `order`. Grouped, the same within each kind,
	 * kinds in `PLAYLIST_KINDS` order and empty ones left out.
	 */
	list(
		show: PlaylistShow,
		order: PlaylistOrder,
		grouped = false,
	): { kind: PlaylistKind | null; items: { playlist: Playlist; pinned: boolean }[] }[] {
		const byId = new Map(playlists.map((p) => [p.id, p]));
		const pinnedList = this.#pins.map((id) => byId.get(id)).filter((p) => p !== undefined);
		const sorted = (list: Playlist[]) => (order === "pins" ? list : [...list].sort((a, b) => compare(order, a, b)));
		const section = (subset: (p: Playlist) => boolean) => [
			...sorted(pinnedList.filter(subset)).map((playlist) => ({ playlist, pinned: true })),
			...(show === "all"
				? sorted(playlists.filter((p) => !this.isPinned(p.id) && subset(p))).map((playlist) => ({ playlist, pinned: false }))
				: []),
		];
		if (show === "pinned" || !grouped) return [{ kind: null, items: section(() => true) }];
		return PLAYLIST_KINDS.map((kind) => ({ kind, items: section((p) => playlistFacts(p.id).kind === kind) })).filter(
			(group) => group.items.length > 0,
		);
	}

	/** Mode-change transition length in ms. */
	get duration(): number {
		return this.#duration;
	}

	set duration(value: number) {
		this.#duration = clamp(value, MIN_DURATION, MAX_DURATION);
		this.#save({ duration: this.#duration });
	}

	/** The expanded width, the user's to set. */
	get width(): number {
		return this.#width;
	}

	/** The width the layout uses, whatever the mode. */
	get effectiveWidth(): number {
		if (this.#mode === "hidden") return 0;
		if (this.#mode === "icons") return ICON_WIDTH;
		return this.#width;
	}

	/** What the title bar button (and Ctrl+B) does next, for its label. */
	get titleAction(): string {
		if (this.#control === "split") return this.#mode === "hidden" ? "Show sidebar" : "Hide sidebar";
		return { expanded: "Collapse to icons", icons: "Hide sidebar", hidden: "Show sidebar" }[this.#mode];
	}

	/** The title bar button, and Ctrl+B. */
	titleButton() {
		if (this.#control === "cycle") {
			this.mode = MODES[(MODES.indexOf(this.#mode) + 1) % MODES.length];
		} else {
			this.mode = this.#mode === "hidden" ? this.#lastVisible : "hidden";
		}
	}

	/** The split model's in-sidebar button: expanded ↔ icons. */
	toggleCollapsed() {
		this.mode = this.#mode === "expanded" ? "icons" : "expanded";
	}

	/** Live during a drag, with the pointer's distance from the sidebar's left edge. */
	drag(width: number) {
		if (width < COLLAPSE_AT) {
			if (this.#mode !== "icons") this.#snap("icons");
			return;
		}
		// Dragging back out of the rail restores the sidebar without letting go.
		if (this.#mode !== "expanded") this.#snap("expanded");
		this.#width = clamp(width, MIN_WIDTH, MAX_WIDTH);
	}

	/** The drag ended. */
	commit() {
		this.resizing = false;
		this.#save({ width: this.#width });
	}

	reset() {
		this.#width = DEFAULT_WIDTH;
		this.mode = "expanded";
		this.#save({ width: this.#width });
	}

	#snap(mode: SidebarMode) {
		this.mode = mode;
		this.snapping = true;
		clearTimeout(this.#snapTimer);
		this.#snapTimer = window.setTimeout(() => (this.snapping = false), this.#duration);
	}

	#save(patch: Saved) {
		this.#saved = { ...this.#saved, ...patch };
		try {
			localStorage.setItem(KEY, JSON.stringify(this.#saved));
		} catch {
			// Private mode or storage full: the choice still applies for this visit.
		}
	}
}

export const sidebar = new LabSidebar();
