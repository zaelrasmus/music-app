/**
 * The lab library's state (S29), after the app's `src/lib/library-view.svelte.ts`:
 * the filter text, the sort (the app's `SORT_OPTIONS` the fake data can answer)
 * and its direction, the view (flat, by artist, by album) and the tag filter
 * (included and excluded tags, Untagged, and how included tags combine).
 *
 * Unlike the app, grouping applies to the filtered, sorted list: the app's
 * grouped query takes no filters, which is why its header switched them off.
 * Bringing this to the app needs that query to take them (core change).
 *
 * What rows show (S30c, the View menu's "Show in rows"): the song's tags and
 * the sorted value, both on by default.
 *
 * Lab switches: what the title does as the list scrolls (S30a: scrolls away
 * under a pinned toolbar that carries no compact title and never changes,
 * folds as T31's did, or stays fixed), the title bar over the pages (S41b:
 * always drawn, or only once the toolbar sticks, S42a), its tone (S42b: how
 * much of the foreground the bar mixes into the window's surface, 0-8%),
 * where the pinned toolbar goes on scroll (S41c: it docks in the title bar
 * row as S32's did, or sticks under the bar; see `PageHeader.svelte`), the
 * toolbar's control height (S33a, S34a: 36, 32 or 28px,
 * the same at rest and docked) and corners (S33b, S34b: a pill, soft 10px or
 * rounded 8px), its style (S34b: outlined, or borderless fills after the
 * user's reference), its labels (S34c: Tags and View by their words, or
 * icons only), the filter (S34d: a field, or a search button that expands
 * into one), the docked name (S34e: the page's name in the docked band), how
 * tags are drawn (a neutral chip with a dot, or the app's tinted chip) and
 * whether the letter rail shows. Sort, view, row contents and switches persist
 * (`design-lab:library`); the filter text and tag filter last one visit. URL parameters for one visit,
 * for screenshots: `?libQuery=`, `&libSort=auto|title|artist|dateAdded|
 * duration|lastPlayed|playCount`, `&libDir=asc|desc`, `&libView=flat|artist|
 * album`, `&libTags=1,-5,u` (include 1, exclude 5, Untagged), `&libMatch=any|
 * all|exact`, `&libTagsOpen=1` (`&libManage=1`: on the manager),
 * `&libRowTags=1|0`, `&libRowDetail=1|0`, `&libTitle=scroll|fold|fixed`,
 * `&barPresence=always|dynamic`, `&barTone=0..8` (the Toolbar tone), `&toolbarOnScroll=bar|below`, `&libSize=36|32|28`,
 * `&libCorners=pill|soft|rounded`, `&libStyle=outline|filled`,
 * `&libLabels=full|compact`, `&libFilter=field|button`,
 * `&libDockedName=1|0`, `&libTagStyle=dot|tinted`, `&libRail=1|0`, `&libScroll=<px>` (scroll the
 * list on load).
 */

import { library, TRACK_COUNT, type Track } from "../../../data/tracks";
import { MATCHES, TagFilter } from "./tag-filter.svelte";

export { MATCHES, type TagMatch } from "./tag-filter.svelte";

export type Sort = "auto" | "title" | "artist" | "dateAdded" | "duration" | "lastPlayed" | "playCount";
export type Direction = "asc" | "desc";
export type LibraryLayout = "flat" | "artist" | "album";
export type TagStyle = "dot" | "tinted";
/**
 * What the title does as the list scrolls (S30a). Scroll: it scrolls away
 * with the rows under a pinned toolbar, so nothing changes size or place
 * (no compact title in the toolbar, L38). Fold: T31's,
 * the head shrinks while the list scrolls (the rows move twice). Fixed: it
 * never moves.
 */
export type TitleMode = "scroll" | "fold" | "fixed";
/**
 * The title bar over the pages (S41b). Always: drawn over the page at rest
 * and scrolled, the title 24px under it (S42c). Dynamic: at rest the page
 * shows through it (the bar is part of the content); it fades in only once
 * the toolbar sticks (S42a: docked in the bar, or pinned under it), never
 * merely because the page left the top. The page reaches up under the bar
 * either way.
 */
export type BarPresence = "always" | "dynamic";
/**
 * Where the pinned toolbar goes as the page scrolls (S41c). In the bar: it
 * docks in the title bar row (S32), the bar grown to fit it, the title
 * scrolling away. Under the bar: it sticks below the bar, the bar keeps the
 * user's height and the Title switch (scroll, fold, fixed) applies.
 */
export type ToolbarOnScroll = "bar" | "below";
/**
 * The toolbar controls' height, px (S33a, S34a). Docked in the bar, the bar
 * is at least this plus 10px over and under (S41a), so 28 (the raised
 * panel's tabs) fills a 48px bar with the tabs' edges.
 */
export type ToolbarSize = 36 | 32 | 28;
/** The toolbar controls' corners (S33b, S34b): a full pill, soft (10px) or rounded (8px). Tag chips stay round. */
export type Corners = "pill" | "soft" | "rounded";
/**
 * The toolbar's look (S34b). Outline: T36's bordered controls on a white
 * Play. Filled (the user's reference): no borders, Play a light grey fill,
 * the rest a faint fill of the foreground, so it works in either theme.
 */
export type ToolbarStyle = "outline" | "filled";
/** Tags and View by icon and word, or (S34c) by icon only; Sort keeps its word either way. */
export type ToolbarLabels = "full" | "compact";
/** The filter as a field, or (S34d) a search button that expands leftwards into one. */
export type FilterKind = "field" | "button";

export type SortOption = { id: Sort; label: string; asc: string; desc: string; hint?: string };

/** The app's `SORT_OPTIONS` without Date uploaded (the lab has no providers). */
export const SORT_OPTIONS: SortOption[] = [
	{ id: "auto", label: "Default", asc: "Default", desc: "Default" },
	{ id: "title", label: "Title", asc: "A – Z", desc: "Z – A" },
	{ id: "artist", label: "Artist", asc: "A – Z", desc: "Z – A" },
	{ id: "dateAdded", label: "Date added", asc: "Oldest first", desc: "Newest first" },
	{ id: "duration", label: "Duration", asc: "Shortest first", desc: "Longest first" },
	{
		id: "lastPlayed",
		label: "Last played",
		asc: "Longest ago first",
		desc: "Most recent first",
		hint: "Counted after thirty seconds. Never played sorts last.",
	},
	{ id: "playCount", label: "Most played", asc: "Least first", desc: "Most first" },
];

const SORTS = SORT_OPTIONS.map((o) => o.id);
const DIRECTIONS: readonly Direction[] = ["asc", "desc"];
export const LAYOUTS: readonly LibraryLayout[] = ["flat", "artist", "album"];
const TAG_STYLES: readonly TagStyle[] = ["dot", "tinted"];
const TITLE_MODES: readonly TitleMode[] = ["scroll", "fold", "fixed"];
const BAR_PRESENCES: readonly BarPresence[] = ["always", "dynamic"];
const TOOLBAR_ON_SCROLL: readonly ToolbarOnScroll[] = ["bar", "below"];
const TOOLBAR_SIZES: readonly ToolbarSize[] = [36, 32, 28];
const CORNERS: readonly Corners[] = ["pill", "soft", "rounded"];
const TOOLBAR_STYLES: readonly ToolbarStyle[] = ["outline", "filled"];
const TOOLBAR_LABELS: readonly ToolbarLabels[] = ["full", "compact"];
const FILTER_KINDS: readonly FilterKind[] = ["field", "button"];
/**
 * The Toolbar tone (S42b, S43a): % of the foreground mixed into the surface
 * of the toolbar's band while it is pinned Under the bar, and nowhere else
 * (the bar's backdrop and the band docked In the bar keep the plain
 * surface). Saved and read from the URL as `barTone`, its T46 name.
 */
export const BAR_TONE_RANGE = { min: 0, max: 8 } as const;

/** Each corner style's radius, px (999: a pill at any height). Rounded was 6px until S34b. */
export const CORNER_RADIUS: Record<Corners, number> = { pill: 999, soft: 10, rounded: 8 };

/**
 * The controls' side padding per size, px: Play, Shuffle and Clear filters
 * (`pad`), the Tags, Sort and View pills and the filter field's icon
 * (`start`, `end`: the chevron side). Scaled with the height (36/32/28),
 * text 13px and icons 16px at every size, so only the air around them
 * shrinks.
 */
export const TOOLBAR_PADDING: Record<ToolbarSize, { pad: number; start: number; end: number }> = {
	36: { pad: 16, start: 12, end: 10 },
	32: { pad: 14, start: 11, end: 9 },
	28: { pad: 12, start: 10, end: 8 },
};

/** "Default" is artist order at rest and relevance while filtering (the app's `sortLabel`). */
export function sortLabel(sort: Sort, searching: boolean): string {
	if (sort !== "auto") return SORT_OPTIONS.find((o) => o.id === sort)!.label;
	return searching ? "Best match" : "Artist";
}

/** Default and its relevance have one direction only. */
export function directional(sort: Sort): boolean {
	return sort !== "auto";
}

/** Dates start newest first, as the app's sort menu does. */
export function defaultDirection(sort: Sort): Direction {
	return sort === "dateAdded" || sort === "lastPlayed" || sort === "playCount" ? "desc" : "asc";
}

/**
 * Fake history per song: days since added (newest id = today), hours since
 * last played (null: never) and plays.
 */
export function facts(track: Track): { addedDays: number; playedHours: number | null; plays: number } {
	const age = TRACK_COUNT - 1 - track.id;
	const seed = (track.id * 2_654_435_761) % 1_000_003;
	const never = seed % 5 === 0;
	return {
		addedDays: Math.floor(age * 1.7),
		playedHours: never ? null : (seed % 2_000) / 3,
		plays: never ? 0 : (seed % 83) + 1,
	};
}

/** "Today", "3 days ago", "5 months ago". */
export function ago(days: number): string {
	if (days < 1) return "Today";
	if (days < 2) return "Yesterday";
	if (days < 14) return `${Math.floor(days)} days ago`;
	if (days < 60) return `${Math.floor(days / 7)} weeks ago`;
	if (days < 730) return `${Math.floor(days / 30)} months ago`;
	return `${Math.floor(days / 365)} years ago`;
}

/**
 * The sorted value, when the row does not already show it (title, artist and
 * duration are on every row; Default is artist order).
 */
export function sortValue(track: Track, sort: Sort): { text: string; title: string } | null {
	const f = facts(track);
	switch (sort) {
		case "dateAdded":
			return { text: ago(f.addedDays), title: `Added ${ago(f.addedDays).toLowerCase()}` };
		case "lastPlayed": {
			if (f.playedHours === null) return { text: "Never", title: "Never played" };
			const text = f.playedHours < 1 ? "Just now" : f.playedHours < 24 ? `${Math.floor(f.playedHours)} hr ago` : ago(f.playedHours / 24);
			return { text, title: `Last played ${text.toLowerCase()}` };
		}
		case "playCount":
			return { text: `${f.plays} ${f.plays === 1 ? "play" : "plays"}`, title: `Played ${f.plays} times` };
		default:
			return null;
	}
}

/** The letter a row files under for the letter rail: A–Z, else "#". */
export function letterOf(text: string): string {
	const first = text
		.trim()
		.replace(/^the\s+/i, "")
		.charAt(0)
		.normalize("NFD")
		.charAt(0)
		.toUpperCase();
	return first >= "A" && first <= "Z" ? first : "#";
}

/**
 * Two songs in a field's natural order (A–Z, newest, most recent, most
 * plays); ties fall to the newest. Shared with the playlist page (S35c),
 * whose sorts other than Custom order are the library's.
 */
export function compareTracks(sort: Sort, a: Track, b: Track): number {
	const fa = facts(a);
	const fb = facts(b);
	const tie = b.id - a.id;
	switch (sort) {
		case "auto":
			return a.artist.localeCompare(b.artist) || a.title.localeCompare(b.title) || tie;
		case "title":
			return a.title.localeCompare(b.title) || tie;
		case "artist":
			return a.artist.localeCompare(b.artist) || a.title.localeCompare(b.title) || tie;
		case "dateAdded":
			return fa.addedDays - fb.addedDays || tie;
		case "duration":
			return a.durationSecs - b.durationSecs || tie;
		case "lastPlayed":
			return (fa.playedHours ?? Infinity) - (fb.playedHours ?? Infinity) || tie;
		case "playCount":
			return fb.plays - fa.plays || tie;
	}
}

/**
 * Sort in place by a field and direction: the comparator's natural order, or
 * reversed; never-played stays last either way.
 */
export function sortTracks(tracks: Track[], sort: Sort, direction: Direction): Track[] {
	const natural = defaultDirection(sort);
	const flip = directional(sort) && direction !== natural ? -1 : 1;
	return tracks.sort((a, b) => {
		if (sort === "lastPlayed") {
			const na = facts(a).playedHours === null;
			const nb = facts(b).playedHours === null;
			if (na !== nb) return na ? 1 : -1;
		}
		return flip * compareTracks(sort, a, b);
	});
}

export type Group = { key: string; title: string; subtitle: string | null; tracks: Track[] };

const KEY = "design-lab:library";

type Saved = {
	sort?: Sort;
	direction?: Direction;
	layout?: LibraryLayout;
	titleMode?: TitleMode;
	barPresence?: BarPresence;
	barTone?: number;
	toolbarOnScroll?: ToolbarOnScroll;
	toolbarSize?: ToolbarSize;
	corners?: Corners;
	toolbarStyle?: ToolbarStyle;
	labels?: ToolbarLabels;
	filter?: FilterKind;
	dockedName?: boolean;
	showTags?: boolean;
	showDetail?: boolean;
	tagStyle?: TagStyle;
	letterRail?: boolean;
};

function oneOf<T extends string>(allowed: readonly T[], value: unknown): T | undefined {
	return typeof value === "string" && allowed.includes(value as T) ? (value as T) : undefined;
}

function size(value: unknown): ToolbarSize | undefined {
	const n = typeof value === "string" ? Number(value) : value;
	return TOOLBAR_SIZES.find((s) => s === n);
}

function tone(value: unknown): number | undefined {
	const n = typeof value === "string" && value !== "" ? Number(value) : value;
	return typeof n === "number" && Number.isInteger(n) && n >= BAR_TONE_RANGE.min && n <= BAR_TONE_RANGE.max ? n : undefined;
}

function flag(value: string | null): boolean | undefined {
	if (value === "1" || value === "true") return true;
	if (value === "0" || value === "false") return false;
	return undefined;
}

function read(): Saved {
	try {
		const raw: unknown = JSON.parse(localStorage.getItem(KEY) ?? "{}");
		if (typeof raw !== "object" || raw === null) return {};
		const saved = raw as Record<string, unknown>;
		const bool = (v: unknown) => (typeof v === "boolean" ? v : undefined);
		return {
			sort: oneOf(SORTS, saved.sort),
			direction: oneOf(DIRECTIONS, saved.direction),
			layout: oneOf(LAYOUTS, saved.layout),
			// T31 saved a boolean: collapse off was a fixed title.
			titleMode: oneOf(TITLE_MODES, saved.titleMode) ?? (saved.collapseTitle === false ? "fixed" : undefined),
			barPresence: oneOf(BAR_PRESENCES, saved.barPresence),
			barTone: tone(saved.barTone),
			toolbarOnScroll: oneOf(TOOLBAR_ON_SCROLL, saved.toolbarOnScroll),
			// Saved before S34 (no style yet): T36's defaults were saved with any change, so take S34's new ones.
			toolbarSize: saved.toolbarStyle === undefined ? undefined : size(saved.toolbarSize),
			corners: saved.toolbarStyle === undefined ? undefined : oneOf(CORNERS, saved.corners),
			toolbarStyle: oneOf(TOOLBAR_STYLES, saved.toolbarStyle),
			labels: oneOf(TOOLBAR_LABELS, saved.labels),
			filter: oneOf(FILTER_KINDS, saved.filter),
			dockedName: bool(saved.dockedName),
			showTags: bool(saved.showTags),
			showDetail: bool(saved.showDetail),
			tagStyle: oneOf(TAG_STYLES, saved.tagStyle),
			letterRail: bool(saved.letterRail),
		};
	} catch {
		return {};
	}
}

const params = new URLSearchParams(location.search);

/** `?libTags=1,-5,u`: include 1, exclude 5, Untagged. */
function tagsFromUrl(): { include: number[]; exclude: number[]; untagged: boolean } {
	const include: number[] = [];
	const exclude: number[] = [];
	let untagged = false;
	for (const part of (params.get("libTags") ?? "").split(",")) {
		if (part === "u") untagged = true;
		else if (/^-?\d+$/.test(part)) {
			const id = Number(part);
			if (id < 0) exclude.push(-id);
			else if (id > 0) include.push(id);
		}
	}
	return { include, exclude, untagged };
}

const saved = read();
const fromTags = tagsFromUrl();
const sortFromUrl = oneOf(SORTS, params.get("libSort"));
const initialSort: Sort = sortFromUrl ?? saved.sort ?? "dateAdded";
/** A sort from the URL starts in its own natural order, not the saved one of another field. */
const initialDirection: Direction =
	oneOf(DIRECTIONS, params.get("libDir")) ??
	(sortFromUrl ? defaultDirection(sortFromUrl) : saved.direction) ??
	defaultDirection(initialSort);

/**
 * The tag filter is the shared `TagFilter` (the playlist page has its own,
 * S35b), seeded from the URL.
 */
class LibraryState extends TagFilter {
	constructor() {
		super({ ...fromTags, match: oneOf(MATCHES, params.get("libMatch")) });
	}

	query = $state(params.get("libQuery") ?? "");
	#sort = $state<Sort>(initialSort);
	#direction = $state<Direction>(initialDirection);
	#layout = $state<LibraryLayout>(oneOf(LAYOUTS, params.get("libView")) ?? saved.layout ?? "flat");

	/** Open the tags popover on load (screenshots). */
	readonly tagsOpenOnLoad = params.get("libTagsOpen") === "1";
	readonly manageOnLoad = params.get("libManage") === "1";
	readonly scrollOnLoad = Number(params.get("libScroll") ?? 0) || 0;

	#titleMode = $state<TitleMode>(oneOf(TITLE_MODES, params.get("libTitle")) ?? saved.titleMode ?? "scroll");
	#barPresence = $state<BarPresence>(oneOf(BAR_PRESENCES, params.get("barPresence")) ?? saved.barPresence ?? "always");
	#barTone = $state(tone(params.get("barTone")) ?? saved.barTone ?? 3);
	#toolbarOnScroll = $state<ToolbarOnScroll>(
		oneOf(TOOLBAR_ON_SCROLL, params.get("toolbarOnScroll")) ?? saved.toolbarOnScroll ?? "bar",
	);
	#toolbarSize = $state<ToolbarSize>(size(params.get("libSize")) ?? saved.toolbarSize ?? 28);
	#corners = $state<Corners>(oneOf(CORNERS, params.get("libCorners")) ?? saved.corners ?? "rounded");
	#toolbarStyle = $state<ToolbarStyle>(oneOf(TOOLBAR_STYLES, params.get("libStyle")) ?? saved.toolbarStyle ?? "filled");
	#labels = $state<ToolbarLabels>(oneOf(TOOLBAR_LABELS, params.get("libLabels")) ?? saved.labels ?? "compact");
	#filter = $state<FilterKind>(oneOf(FILTER_KINDS, params.get("libFilter")) ?? saved.filter ?? "button");
	#dockedName = $state(flag(params.get("libDockedName")) ?? saved.dockedName ?? true);
	#showTags = $state(flag(params.get("libRowTags")) ?? saved.showTags ?? true);
	#showDetail = $state(flag(params.get("libRowDetail")) ?? saved.showDetail ?? true);
	#tagStyle = $state<TagStyle>(oneOf(TAG_STYLES, params.get("libTagStyle")) ?? saved.tagStyle ?? "dot");
	#letterRail = $state(flag(params.get("libRail")) ?? saved.letterRail ?? true);

	get sort() {
		return this.#sort;
	}
	set sort(value: Sort) {
		if (value !== this.#sort) this.#direction = defaultDirection(value);
		this.#sort = value;
		this.#save();
	}
	get direction() {
		return this.#direction;
	}
	set direction(value: Direction) {
		this.#direction = value;
		this.#save();
	}
	get layout() {
		return this.#layout;
	}
	set layout(value: LibraryLayout) {
		this.#layout = value;
		this.#save();
	}
	get titleMode() {
		return this.#titleMode;
	}
	set titleMode(value: TitleMode) {
		this.#titleMode = value;
		this.#save();
	}
	get barPresence() {
		return this.#barPresence;
	}
	set barPresence(value: BarPresence) {
		this.#barPresence = value;
		this.#save();
	}
	get barTone() {
		return this.#barTone;
	}
	set barTone(value: number) {
		this.#barTone = value;
		this.#save();
	}
	get toolbarOnScroll() {
		return this.#toolbarOnScroll;
	}
	set toolbarOnScroll(value: ToolbarOnScroll) {
		this.#toolbarOnScroll = value;
		this.#save();
	}
	get toolbarSize() {
		return this.#toolbarSize;
	}
	set toolbarSize(value: ToolbarSize) {
		this.#toolbarSize = value;
		this.#save();
	}
	get corners() {
		return this.#corners;
	}
	set corners(value: Corners) {
		this.#corners = value;
		this.#save();
	}
	get toolbarStyle() {
		return this.#toolbarStyle;
	}
	set toolbarStyle(value: ToolbarStyle) {
		this.#toolbarStyle = value;
		this.#save();
	}
	get labels() {
		return this.#labels;
	}
	set labels(value: ToolbarLabels) {
		this.#labels = value;
		this.#save();
	}
	get filter() {
		return this.#filter;
	}
	set filter(value: FilterKind) {
		this.#filter = value;
		this.#save();
	}
	get dockedName() {
		return this.#dockedName;
	}
	set dockedName(value: boolean) {
		this.#dockedName = value;
		this.#save();
	}
	get showTags() {
		return this.#showTags;
	}
	set showTags(value: boolean) {
		this.#showTags = value;
		this.#save();
	}
	get showDetail() {
		return this.#showDetail;
	}
	set showDetail(value: boolean) {
		this.#showDetail = value;
		this.#save();
	}
	get tagStyle() {
		return this.#tagStyle;
	}
	set tagStyle(value: TagStyle) {
		this.#tagStyle = value;
		this.#save();
	}
	get letterRail() {
		return this.#letterRail;
	}
	set letterRail(value: boolean) {
		this.#letterRail = value;
		this.#save();
	}

	#save() {
		const data: Saved = {
			sort: this.#sort,
			direction: this.#direction,
			layout: this.#layout,
			titleMode: this.#titleMode,
			barPresence: this.#barPresence,
			barTone: this.#barTone,
			toolbarOnScroll: this.#toolbarOnScroll,
			toolbarSize: this.#toolbarSize,
			corners: this.#corners,
			toolbarStyle: this.#toolbarStyle,
			labels: this.#labels,
			filter: this.#filter,
			dockedName: this.#dockedName,
			showTags: this.#showTags,
			showDetail: this.#showDetail,
			tagStyle: this.#tagStyle,
			letterRail: this.#letterRail,
		};
		try {
			localStorage.setItem(KEY, JSON.stringify(data));
		} catch {
			// The lab keeps working without storage.
		}
	}

	readonly searching = $derived(this.query.trim() !== "");
	readonly filtering = $derived(this.searching || this.tagFiltering);

	clearAll() {
		this.clearTags();
		this.query = "";
	}

	/**
	 * The flat list: filtered by text and tags, then sorted. Comparators are
	 * written for the field's natural order (A–Z, newest, most recent, most
	 * plays); the other direction reverses them. Never-played stays last.
	 */
	readonly results = $derived.by(() => {
		const needle = this.query.trim().toLowerCase();
		const matches = library.filter(
			(t) =>
				(needle === "" || t.title.toLowerCase().includes(needle) || t.artist.toLowerCase().includes(needle)) &&
				this.passesTags(t.id),
		);
		if (this.#sort === "auto" && needle !== "") {
			// Best match: titles, then artists, starting with the text.
			const rank = (t: Track) =>
				t.title.toLowerCase().startsWith(needle) ? 0 : t.artist.toLowerCase().startsWith(needle) ? 1 : 2;
			return matches.sort((a, b) => rank(a) - rank(b) || compareTracks(this.#sort, a, b));
		}
		return sortTracks(matches, this.#sort, this.#direction);
	});

	/** By artist or album: the same rows, grouped; groups A–Z (Z–A when sorting that field down). */
	readonly groups = $derived.by((): Group[] => {
		if (this.#layout === "flat") return [];
		const byKey = new Map<string, Group>();
		for (const track of this.results) {
			const key = this.#layout === "artist" ? track.artist : `${track.album}\u0000${track.artist}`;
			let group = byKey.get(key);
			if (!group) {
				group =
					this.#layout === "artist"
						? { key, title: track.artist, subtitle: null, tracks: [] }
						: { key, title: track.album, subtitle: track.artist, tracks: [] };
				byKey.set(key, group);
			}
			group.tracks.push(track);
		}
		const down = this.#layout === "artist" && this.#sort === "artist" && this.#direction === "desc" ? -1 : 1;
		return [...byKey.values()].sort((a, b) => down * (a.title.localeCompare(b.title) || a.key.localeCompare(b.key)));
	});

	/** Every displayed row, in display order: the queue a row plays into. */
	readonly shown = $derived(this.#layout === "flat" ? this.results : this.groups.flatMap((g) => g.tracks));

	/**
	 * What the letter rail files rows under, or null when the order is not
	 * alphabetical (by date, duration, plays, or relevance).
	 */
	readonly letterField = $derived.by((): "title" | "artist" | "album" | null => {
		if (this.#layout === "artist") return "artist";
		if (this.#layout === "album") return "album";
		if (this.#sort === "title") return "title";
		if (this.#sort === "artist" || (this.#sort === "auto" && !this.searching)) return "artist";
		return null;
	});
}

export const libraryState = new LibraryState();

/**
 * The pages' look (S35): the library's head and toolbar switches (title
 * mode, the title bar's presence and tone and where the toolbar goes on scroll, size, corners, style, labels, filter, docked name, tag
 * chips) are every page's,
 * so the playlist page reads them here and the "Library" lab section (the
 * "Title bar" section for the S41 and S42 ones) sets them. Saved with the library's own state (`design-lab:library`), where
 * they started; the shared page parts (`PageFrame`, `PageHeader`) read only
 * this view of it.
 */
export type PageLook = Pick<
	LibraryState,
	| "titleMode"
	| "barPresence"
	| "barTone"
	| "toolbarOnScroll"
	| "toolbarSize"
	| "corners"
	| "toolbarStyle"
	| "labels"
	| "filter"
	| "dockedName"
	| "tagStyle"
>;

export const pageLook: PageLook = libraryState;
