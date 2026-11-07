/**
 * The lab playlist page's state (S35), one per playlist, for the visit: the
 * page's name (renamed in place), its cover (Change cover picks another
 * gradient, fake), its songs in their own order (dragged, added, removed),
 * the filter text, its own tag filter (`TagFilter`: a playlist's tags never
 * narrow the library), the sort, an automatic playlist's artist rules and an
 * imported one's last sync. Nothing is saved: a reload starts from
 * `data/playlists.ts` again, and the sidebar keeps reading that data, so a
 * rename, a new cover or a deletion shows on this page only (the lab's
 * sidebar has no playlist store to write to).
 *
 * The Playlists index (S38f, `playlists/`) reads and changes the same
 * states (`peek`, `edit`, `nameOf`...), so the two pages always agree; it
 * also makes new, empty playlists (`create`) that only the two pages know.
 *
 * Sort (S35c), after the app's `PLAYLIST_SORT_OPTIONS` (`src/lib/sorting.ts`):
 * "Custom order" first (the playlist's own order, the only one where a row's
 * place on screen is its place in the playlist, so the only one rows can be
 * dragged in), then the library's sorts without Default.
 *
 * The "Playlist page" lab section's switches (S36, S37: every version kept
 * side by side to compare, none replaced) are `playlistLook` and `covers`
 * (`covers.svelte.ts`), saved together in `design-lab:playlist`; each has a
 * URL parameter for one visit:
 * - `?plBackdrop=off|tint|colour|blur` Backdrop (default blur, S36a; tint
 *   is S35f's Header tint, back by S37a)
 * - `?plFade=header|partway|ref1|list` Fade into list (default ref1, S37b;
 *   list is "Whole list", T39a's version, S37a; a saved "list" stays it)
 * - `?plReach=120..720` Reach into list, px below the toolbar's bottom where
 *   Reference 1 is gone (default 320, S37b)
 * - `?plCover=176|232` Cover size, px (default 176, S36e)
 * - `?plCovers=artwork|gradient` Covers (default artwork, S36g; the sidebar
 *   follows it)
 * - `?toolbarBackdrop=neutral|hint|backdrop` Toolbar backdrop (default
 *   neutral, S43b): what the toolbar's band shows of the backdrop once it is
 *   stuck (docked in the bar or pinned under it); backdrop is T39-T40's
 * - `?glowStrength=6..60` Glow strength, % of the playlist's colour at the
 *   docked cover (default 24, S43c, Hint)
 * - `?glowReach=150..400` Glow reach, px from the docked cover to where the
 *   glow is gone, sideways (default 260, S43c, Hint)
 * - `?glowSource=cover|name` Glow source (default name, S44a, Hint): the
 *   glow centred on the docked cover (S43c's), or spanning the docked
 *   name's line (cover, name, song count) and fading out Glow reach past
 *   its ends
 * - `?glowSpot=off|play|tools` Second spot (default off, S44b, Hint): a
 *   smaller glow (half the reach) behind Play or the right-hand group, in
 *   the cover's second colour (`tones.light2`)
 * - `?spotStrength=6..60` Spot strength, % of that colour at the spot's
 *   centre (default 18, S44b)
 * - `?plEmpty=1` (screenshots): the playlist opened from the URL starts
 *   empty, for the empty state (S35g)
 * The toolbar's look is the library's (`pageLook`, the "Library" lab
 * section).
 */

import { playlists, type Playlist } from "../../../data/playlists";
import { byId, library, type Track } from "../../../data/tracks";
import {
	defaultDirection,
	SORT_OPTIONS,
	sortTracks,
	type Direction,
	type Sort,
	type SortOption,
} from "../library/library.svelte";
import { TagFilter } from "../library/tag-filter.svelte";
import { playlistFacts, type PlaylistKind } from "../sidebar/sidebar.svelte";
import { initialNumber, initialPref, savePref } from "./covers.svelte";

export type PlaylistSort = "custom" | Exclude<Sort, "auto">;

export type PlaylistSortOption = Omit<SortOption, "id"> & { id: PlaylistSort };

/** The app's `PLAYLIST_SORT_OPTIONS`: Custom order, then the library's without Default. */
export const PLAYLIST_SORT_OPTIONS: PlaylistSortOption[] = [
	{
		id: "custom",
		label: "Custom order",
		asc: "As arranged",
		desc: "As arranged",
		hint: "The order you put them in. Drag to rearrange: only here, because under any other sort a row's place on screen is not its place in the playlist.",
	},
	...SORT_OPTIONS.filter((o) => o.id !== "auto").map((o) => ({ ...o, id: o.id as PlaylistSort })),
];

/** Custom order has one direction only. */
export function playlistDirectional(sort: PlaylistSort): boolean {
	return sort !== "custom";
}

/** Where an imported playlist came from: the app's providers, fixed per id. */
export type Provider = "YouTube" | "SoundCloud";

export function providerOf(id: number): Provider {
	return id % 3 === 0 ? "SoundCloud" : "YouTube";
}

/** The small line over the name (S35a): what kind of playlist this is, in words. */
export function kindLabel(id: number, kind: PlaylistKind = playlistFacts(id).kind): string {
	if (kind === "imported") return `Imported from ${providerOf(id)}`;
	if (kind === "automatic") return "Automatic";
	return "Playlist";
}

/** Songs in the lab library by an artist, newest first (what "+ Add artist" fills from). */
function libraryByArtist(artist: string): Track[] {
	return library.filter((t) => t.artist === artist);
}

/** Every artist the lab library has, A–Z: the choices for "+ Add artist". */
export const ARTISTS: string[] = [...new Set(library.map((t) => t.artist))].sort((a, b) => a.localeCompare(b));

export class PlaylistPage {
	readonly id: number;
	readonly kind: PlaylistKind;
	readonly data: Playlist;

	name = $state("");
	/** The playlist's description (S36f), "" for none. */
	description = $state("");
	/** The cover's seed: the data's name (as the sidebar draws it), or another after Change cover. */
	coverSeed = $state("");
	/** The playlist's songs, in its own (custom) order. */
	trackIds = $state<number[]>([]);
	/** Automatic: the artists it fills from. */
	artists = $state<string[]>([]);
	/** Imported: hours since the last sync; syncing while the fake one runs. */
	syncedHours = $state(0);
	syncing = $state(false);
	/** Delete playlist, until Undo. */
	deleted = $state(false);

	query = $state("");
	readonly tags = new TagFilter();
	#sort = $state<PlaylistSort>("custom");
	direction = $state<Direction>("asc");

	constructor(data: Playlist) {
		this.id = data.id;
		this.data = data;
		this.kind = playlistFacts(data.id).kind;
		this.name = data.name;
		this.description = data.description ?? "";
		this.coverSeed = data.name;
		this.trackIds = [...data.trackIds];
		if (this.kind === "automatic") this.artists = [...new Set(data.trackIds.map((id) => byId(id).artist))];
		this.syncedHours = 30 + data.id * 7;
	}

	get sort() {
		return this.#sort;
	}
	set sort(value: PlaylistSort) {
		if (value !== this.#sort && value !== "custom") this.direction = defaultDirection(value);
		this.#sort = value;
	}

	readonly custom = $derived(this.#sort === "custom");
	readonly searching = $derived(this.query.trim() !== "");
	readonly filtering = $derived(this.searching || this.tags.tagFiltering);

	/** The playlist's songs, in its own order. */
	readonly tracks = $derived(this.trackIds.map(byId));
	readonly totalSecs = $derived(this.tracks.reduce((sum, t) => sum + t.durationSecs, 0));

	/** What the list shows: filtered by text and tags, in custom order or sorted. */
	readonly results = $derived.by(() => {
		const needle = this.query.trim().toLowerCase();
		const matches = this.tracks.filter(
			(t) =>
				(needle === "" || t.title.toLowerCase().includes(needle) || t.artist.toLowerCase().includes(needle)) &&
				this.tags.passesTags(t.id),
		);
		return this.#sort === "custom" ? matches : sortTracks(matches, this.#sort, this.direction);
	});

	has(trackId: number): boolean {
		return this.trackIds.includes(trackId);
	}

	/** Custom order: put a song before another (null: at the end). */
	move(trackId: number, beforeId: number | null) {
		if (trackId === beforeId) return;
		const rest = this.trackIds.filter((id) => id !== trackId);
		const at = beforeId === null ? rest.length : rest.indexOf(beforeId);
		rest.splice(at < 0 ? rest.length : at, 0, trackId);
		this.trackIds = rest;
	}

	/** Alt+Up / Alt+Down: one place up or down in the playlist's own order. */
	nudge(trackId: number, by: -1 | 1) {
		const from = this.trackIds.indexOf(trackId);
		const to = from + by;
		if (from < 0 || to < 0 || to >= this.trackIds.length) return;
		const next = [...this.trackIds];
		[next[from], next[to]] = [next[to], next[from]];
		this.trackIds = next;
	}

	add(trackId: number) {
		if (!this.has(trackId)) this.trackIds = [...this.trackIds, trackId];
	}

	/** The removed song and where it stood, for Undo. */
	lastRemoved = $state<{ id: number; at: number } | null>(null);

	remove(trackId: number) {
		const at = this.trackIds.indexOf(trackId);
		if (at < 0) return;
		this.trackIds = this.trackIds.filter((id) => id !== trackId);
		this.lastRemoved = { id: trackId, at };
	}

	undoRemove() {
		const removed = this.lastRemoved;
		if (!removed || this.has(removed.id)) return;
		const next = [...this.trackIds];
		next.splice(Math.min(removed.at, next.length), 0, removed.id);
		this.trackIds = next;
		this.lastRemoved = null;
	}

	/** Screenshots: the empty state. */
	removeAll() {
		this.trackIds = [];
	}

	/** Automatic: stop filling from an artist, so their songs leave. */
	removeArtist(artist: string) {
		this.artists = this.artists.filter((a) => a !== artist);
		this.trackIds = this.trackIds.filter((id) => byId(id).artist !== artist);
	}

	/** Automatic: fill from another artist, so their songs in the library join (at the end). */
	addArtist(artist: string) {
		if (this.artists.includes(artist)) return;
		this.artists = [...this.artists, artist];
		const have = new Set(this.trackIds);
		this.trackIds = [...this.trackIds, ...libraryByArtist(artist).map((t) => t.id).filter((id) => !have.has(id))];
	}

	/** Imported: a fake sync, a second of spinning, then "synced just now". */
	sync() {
		if (this.syncing) return;
		this.syncing = true;
		setTimeout(() => {
			this.syncing = false;
			this.syncedHours = 0;
		}, 1200);
	}

	/** Change cover (fake): another gradient from the same name. */
	changeCover() {
		const n = Number(/#(\d+)$/.exec(this.coverSeed)?.[1] ?? 0) + 1;
		this.coverSeed = `${this.data.name}#${n}`;
	}

	/** Describe: trimmed; empty clears it (the header then offers "Add a description"). */
	describe(value: string) {
		this.description = value.trim();
	}

	/** Rename: trimmed, never empty (the caller refuses empty). */
	rename(value: string): boolean {
		const name = value.trim();
		if (name === "") return false;
		this.name = name;
		return true;
	}
}

/** "synced 2 days ago", "synced just now". */
export function syncedAgo(hours: number): string {
	if (hours < 1) return "synced just now";
	if (hours < 24) return `synced ${Math.floor(hours)} hr ago`;
	const days = Math.floor(hours / 24);
	return `synced ${days === 1 ? "yesterday" : `${days} days ago`}`;
}

const params = new URLSearchParams(location.search);
const emptyOnLoad = params.get("plEmpty") === "1" ? Number(params.get("openPlaylist")) : null;

const pages = new Map<number, PlaylistPage>();

/**
 * Playlists made on the Playlists index (S38d) for the visit, after the
 * seeded ones: empty, made by you. The sidebar does not list them (it reads
 * `data/playlists.ts`), but the index does and their page opens.
 */
const created = $state<Playlist[]>([]);
/**
 * Bumped when the index makes a page state outside a visit (`edit`,
 * `create`), so its reads (`peek`, `nameOf`...) see the new one. `get`
 * never bumps: the playlist page calls it while deriving, where writing
 * state is not allowed.
 */
let made = $state(0);

function dataOf(id: number): Playlist | undefined {
	return playlists.find((p) => p.id === id) ?? created.find((p) => p.id === id);
}

/**
 * One page state per playlist, made on first visit and kept for the session.
 * The index (S38f) reads the same states, so a rename, a new cover or a
 * deletion on either page shows on both.
 */
export const playlistPages = {
	get(id: number): PlaylistPage | undefined {
		let page = pages.get(id);
		if (!page) {
			const data = dataOf(id);
			if (!data) return undefined;
			page = new PlaylistPage(data);
			if (id === emptyOnLoad) page.removeAll();
			pages.set(id, page);
		}
		return page;
	},

	/** The page state if one was made, without making it (reactive to `edit` and `create`). */
	peek(id: number): PlaylistPage | undefined {
		void made;
		return pages.get(id);
	},

	/** From an event handler: the page state to change, made if needed and announced to readers. */
	edit(id: number): PlaylistPage | undefined {
		const known = pages.has(id);
		const page = this.get(id);
		if (page && !known) made++;
		return page;
	},

	/** Every playlist the visit knows: the seeded ones, then those made on the index. */
	all(): Playlist[] {
		return [...playlists, ...created];
	},

	/** Made on the index this visit (no fake history: never played, newest). */
	isCreated(id: number): boolean {
		return created.some((p) => p.id === id);
	},

	/** The name as either page shows it: the page state's, else the data's. */
	nameOf(id: number): string {
		return this.peek(id)?.name ?? dataOf(id)?.name ?? "";
	},

	/** The cover's seed: Change cover's, else the data's name (as the sidebar draws it). */
	coverSeedOf(id: number): string {
		return this.peek(id)?.coverSeed ?? dataOf(id)?.name ?? "";
	},

	/** Its songs in its own order: the page's after edits, else the data's. */
	trackIdsOf(id: number): number[] {
		return this.peek(id)?.trackIds ?? dataOf(id)?.trackIds ?? [];
	},

	isDeleted(id: number): boolean {
		return this.peek(id)?.deleted ?? false;
	},

	/** New playlist (S38d): an empty one, made by you, for the visit; its page state, ready. */
	create(name: string): PlaylistPage {
		const id = Math.max(...this.all().map((p) => p.id)) + 1;
		created.push({ id, name: name.trim(), trackIds: [] });
		return this.edit(id)!;
	},
};

export type Backdrop = "off" | "tint" | "colour" | "blur";
export type Fade = "header" | "partway" | "ref1" | "list";
export type CoverSize = "176" | "232";
const BACKDROPS: readonly Backdrop[] = ["off", "tint", "colour", "blur"];
const FADES: readonly Fade[] = ["header", "partway", "ref1", "list"];
/** Reach into list (Reference 1), px: its range and default (S37b). */
export const REACH_MIN = 120;
export const REACH_MAX = 720;
const COVER_SIZES: readonly CoverSize[] = ["176", "232"];
/**
 * What the toolbar's band shows of the backdrop once it is stuck (S43b).
 * Neutral: none of it, the plain surface (and the Toolbar tone under the
 * bar). Hint: the same, with a soft glow of the playlist's colour behind
 * the docked cover (S43c). Backdrop: the band's copy of the backdrop
 * (T39-T40), kept to compare.
 */
export type ToolbarBackdrop = "neutral" | "hint" | "backdrop";
const TOOLBAR_BACKDROPS: readonly ToolbarBackdrop[] = ["neutral", "hint", "backdrop"];
/** Hint's glow (S43c): strength, % of the colour at the cover, and reach, px; ranges and defaults. */
export const GLOW_STRENGTH = { min: 6, max: 60, initial: 24 } as const;
export const GLOW_REACH = { min: 150, max: 400, initial: 260 } as const;
/** What the glow is centred on (S44a): the docked cover, or the docked name's whole line. */
export type GlowSource = "cover" | "name";
const GLOW_SOURCES: readonly GlowSource[] = ["cover", "name"];
/** The second spot (S44b): none, behind Play, or behind the right-hand group; its strength's range and default. */
export type GlowSpot = "off" | "play" | "tools";
const GLOW_SPOTS: readonly GlowSpot[] = ["off", "play", "tools"];
export const SPOT_STRENGTH = { min: 6, max: 60, initial: 18 } as const;

class PlaylistLook {
	#backdrop = $state<Backdrop>(initialPref("plBackdrop", "backdrop", BACKDROPS, "blur"));
	#fade = $state<Fade>(initialPref("plFade", "fade", FADES, "ref1"));
	#reach = $state(initialNumber("plReach", "reach", REACH_MIN, REACH_MAX, 320));
	#coverSize = $state<CoverSize>(initialPref("plCover", "coverSize", COVER_SIZES, "176"));
	#toolbarBackdrop = $state<ToolbarBackdrop>(
		initialPref("toolbarBackdrop", "toolbarBackdrop", TOOLBAR_BACKDROPS, "neutral"),
	);
	#glowStrength = $state(
		initialNumber("glowStrength", "glowStrength", GLOW_STRENGTH.min, GLOW_STRENGTH.max, GLOW_STRENGTH.initial),
	);
	#glowReach = $state(initialNumber("glowReach", "glowReach", GLOW_REACH.min, GLOW_REACH.max, GLOW_REACH.initial));
	#glowSource = $state<GlowSource>(initialPref("glowSource", "glowSource", GLOW_SOURCES, "name"));
	#glowSpot = $state<GlowSpot>(initialPref("glowSpot", "glowSpot", GLOW_SPOTS, "off"));
	#spotStrength = $state(
		initialNumber("spotStrength", "spotStrength", SPOT_STRENGTH.min, SPOT_STRENGTH.max, SPOT_STRENGTH.initial),
	);

	get backdrop() {
		return this.#backdrop;
	}
	set backdrop(value: Backdrop) {
		this.#backdrop = value;
		savePref("backdrop", value);
	}

	get fade() {
		return this.#fade;
	}
	set fade(value: Fade) {
		this.#fade = value;
		savePref("fade", value);
	}

	get reach() {
		return this.#reach;
	}
	set reach(value: number) {
		this.#reach = value;
		savePref("reach", String(value));
	}

	get coverSize() {
		return this.#coverSize;
	}
	set coverSize(value: CoverSize) {
		this.#coverSize = value;
		savePref("coverSize", value);
	}

	get toolbarBackdrop() {
		return this.#toolbarBackdrop;
	}
	set toolbarBackdrop(value: ToolbarBackdrop) {
		this.#toolbarBackdrop = value;
		savePref("toolbarBackdrop", value);
	}

	get glowStrength() {
		return this.#glowStrength;
	}
	set glowStrength(value: number) {
		this.#glowStrength = value;
		savePref("glowStrength", String(value));
	}

	get glowReach() {
		return this.#glowReach;
	}
	set glowReach(value: number) {
		this.#glowReach = value;
		savePref("glowReach", String(value));
	}

	get glowSource() {
		return this.#glowSource;
	}
	set glowSource(value: GlowSource) {
		this.#glowSource = value;
		savePref("glowSource", value);
	}

	get glowSpot() {
		return this.#glowSpot;
	}
	set glowSpot(value: GlowSpot) {
		this.#glowSpot = value;
		savePref("glowSpot", value);
	}

	get spotStrength() {
		return this.#spotStrength;
	}
	set spotStrength(value: number) {
		this.#spotStrength = value;
		savePref("spotStrength", String(value));
	}
}

/** The playlist page's own lab switches (S36, S37); Covers is `covers` (`covers.svelte.ts`), shared with the sidebar. */
export const playlistLook = new PlaylistLook();
