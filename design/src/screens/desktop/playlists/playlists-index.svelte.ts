/**
 * The Playlists index page's state (S38), for the lab.
 *
 * What it lists is the playlist page's per-visit states
 * (`playlistPages`, `playlist/playlist-page.svelte.ts`): a rename, a new
 * cover or a deletion made on either page shows on both, and a playlist
 * made here (New playlist) is one more state there. Deleted playlists leave
 * the index until Undo. The lab's sidebar reads the seeded data only, so it
 * shows none of these edits (S35's note, still true).
 *
 * Filters and orders are the sidebar's words: the kinds (`KIND_LABELS`) and
 * its orders without Pin order (`PlaylistOrder`, the app's `PlaylistSort`),
 * on the same fake history (`playlistFacts`). A playlist made this visit has
 * no fake history: never played, no plays, the newest.
 *
 * Saved (`design-lab:playlists`): View and Sort, as the library keeps its
 * own. URL parameters for one visit (screenshots): `?plsView=grid|list`,
 * `?plsSort=recent|plays|name|created`, `?plsKind=all|mine|imported|automatic`,
 * `?plsQuery=<text>`, `?plsNew=1` (the New playlist field open on load),
 * `?plsEmpty=1` (the seeded playlists left out, for the empty state).
 */

import { byId } from "../../../data/tracks";
import { playlistPages } from "../playlist/playlist-page.svelte";
import {
	KIND_LABELS,
	PLAYLIST_KINDS,
	playlistFacts,
	sidebar,
	type PlaylistKind,
	type PlaylistOrder,
} from "../sidebar/sidebar.svelte";

export type IndexView = "grid" | "list";
export type IndexSort = Exclude<PlaylistOrder, "pins">;
export type KindFilter = "all" | PlaylistKind;

export const VIEWS: readonly IndexView[] = ["grid", "list"];
export const SORTS: readonly IndexSort[] = ["recent", "plays", "name", "created"];
export const KIND_FILTERS: readonly KindFilter[] = ["all", ...PLAYLIST_KINDS];

export const SORT_LABELS: Record<IndexSort, string> = {
	recent: "Recently played",
	plays: "Most played",
	name: "Name",
	created: "Date created",
};

export const KIND_FILTER_LABELS: Record<KindFilter, string> = { all: "All", ...KIND_LABELS };

/** A ⋯ menu's commands, as `ChoiceMenu`'s action groups take them. */
export type MenuGroup = {
	kind: "action";
	label: string;
	options: { value: string; label: string; hint?: string; danger?: boolean }[];
	onselect: (value: string) => void;
};

/** A playlist as the index shows it. */
export type IndexItem = {
	id: number;
	name: string;
	coverSeed: string;
	kind: PlaylistKind;
	count: number;
	secs: number;
	/** Days ago; null: never played. */
	lastPlayed: number | null;
	plays: number;
	/** Days ago (a made-this-visit playlist: below every seeded one). */
	created: number;
	pinned: boolean;
	trackIds: number[];
};

/** The index's history for a playlist: the sidebar's fake one, or none for one made this visit. */
function factsOf(id: number): { lastPlayed: number | null; plays: number; created: number; kind: PlaylistKind } {
	if (playlistPages.isCreated(id)) return { lastPlayed: null, plays: 0, created: -id, kind: "mine" };
	return playlistFacts(id);
}

/** The sidebar's orders: most recent first (never played last), most played, A to Z, newest; ties to the newest, then id. */
function compare(sort: IndexSort, a: IndexItem, b: IndexItem): number {
	const tie = a.created - b.created || a.id - b.id;
	switch (sort) {
		case "recent":
			if (a.lastPlayed === null || b.lastPlayed === null) {
				return (a.lastPlayed === null ? 1 : 0) - (b.lastPlayed === null ? 1 : 0) || tie;
			}
			return a.lastPlayed - b.lastPlayed || tie;
		case "plays":
			return b.plays - a.plays || tie;
		case "name":
			return a.name.localeCompare(b.name) || a.id - b.id;
		case "created":
			return tie;
	}
}

const KEY = "design-lab:playlists";
const params = new URLSearchParams(location.search);

function saved(): Record<string, unknown> {
	try {
		const raw: unknown = JSON.parse(localStorage.getItem(KEY) ?? "{}");
		return raw && typeof raw === "object" ? (raw as Record<string, unknown>) : {};
	} catch {
		return {};
	}
}

function initial<T extends string>(param: string, key: string | null, values: readonly T[], fallback: T): T {
	return values.find((v) => v === params.get(param)) ?? (key ? values.find((v) => v === saved()[key]) : undefined) ?? fallback;
}

function save(key: string, value: string) {
	try {
		localStorage.setItem(KEY, JSON.stringify({ ...saved(), [key]: value }));
	} catch {
		// The lab keeps working without storage.
	}
}

/** `?plsEmpty=1`: the seeded playlists are left out for the visit. */
const leaveOutSeeded = params.get("plsEmpty") === "1";

class PlaylistsIndex {
	#view = $state<IndexView>(initial("plsView", "view", VIEWS, "grid"));
	#sort = $state<IndexSort>(initial("plsSort", "sort", SORTS, "recent"));
	kind = $state<KindFilter>(initial("plsKind", null, KIND_FILTERS, "all"));
	query = $state(params.get("plsQuery") ?? "");
	/** Open the New playlist field on load (screenshots); read once by the view. */
	readonly newOnLoad = params.get("plsNew") === "1";

	get view() {
		return this.#view;
	}
	set view(value: IndexView) {
		this.#view = value;
		save("view", value);
	}

	get sort() {
		return this.#sort;
	}
	set sort(value: IndexSort) {
		this.#sort = value;
		save("sort", value);
	}

	/** Every playlist still there (deleted ones leave until Undo), unfiltered, as the index shows it. */
	readonly all = $derived.by((): IndexItem[] =>
		playlistPages
			.all()
			.filter((p) => !playlistPages.isDeleted(p.id) && !(leaveOutSeeded && !playlistPages.isCreated(p.id)))
			.map((p) => {
				const facts = factsOf(p.id);
				const trackIds = playlistPages.trackIdsOf(p.id);
				return {
					id: p.id,
					name: playlistPages.nameOf(p.id),
					coverSeed: playlistPages.coverSeedOf(p.id),
					kind: facts.kind,
					count: trackIds.length,
					secs: trackIds.reduce((sum, id) => sum + byId(id).durationSecs, 0),
					lastPlayed: facts.lastPlayed,
					plays: facts.plays,
					created: facts.created,
					pinned: sidebar.isPinned(p.id),
					trackIds,
				};
			}),
	);

	readonly searching = $derived(this.query.trim() !== "");
	readonly filtering = $derived(this.searching || this.kind !== "all");

	/** What the grid or list shows: the kind, then the name search, in the sort. */
	readonly results = $derived.by(() => {
		const needle = this.query.trim().toLowerCase();
		return this.all
			.filter((p) => (this.kind === "all" || p.kind === this.kind) && (needle === "" || p.name.toLowerCase().includes(needle)))
			.sort((a, b) => compare(this.#sort, a, b));
	});

	readonly totalSongs = $derived(this.all.reduce((sum, p) => sum + p.count, 0));

	clear() {
		this.query = "";
		this.kind = "all";
	}
}

export const playlistsIndex = new PlaylistsIndex();

/** "Played today", "Played 3 days ago", "Never played". */
export function lastPlayedText(days: number | null): string {
	if (days === null) return "Never played";
	if (days < 1) return "Played today";
	if (days < 2) return "Played yesterday";
	if (days < 14) return `Played ${Math.floor(days)} days ago`;
	if (days < 60) return `Played ${Math.floor(days / 7)} weeks ago`;
	return `Played ${Math.floor(days / 30)} months ago`;
}

/** The card's line: "42 songs · Automatic". The kind's short word (Made by you, Imported, Automatic). */
export function kindWord(kind: PlaylistKind): string {
	return KIND_LABELS[kind];
}
