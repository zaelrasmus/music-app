import { SvelteSet } from "svelte/reactivity";
import {
	collectionById,
	KIND_LABELS,
	recover,
	resultById,
	search,
	sourceInfo,
	SOURCES,
	songsOf,
	type Collection,
	type Result,
	type SearchKind,
	type Source,
} from "../../../data/catalogue";
import { history, type StreamPlay } from "../../../data/history.svelte";

/**
 * The Search page's state (S40), after the app's `ProviderSearchStore`
 * (`src/lib/provider-search.svelte.ts`, read only), with S40's changes.
 *
 * One source and one kind at a time, one request per search (S40a, L77): no
 * "All" sources, no merged kinds, no top result. Switching the source keeps
 * the query and reruns it there (S40b); a kind the source cannot answer
 * falls back to Songs, as the app's `setProvider` does, and its chip stays
 * in place, disabled (S40c).
 *
 * Typing (S40i): the app's debounce (`DEBOUNCE_MS`, 450 ms), then one
 * request; only the newest request writes (the app's `#latestRequest`).
 * While a search is pending or in flight, what was on screen stays, dimmed,
 * with a spinner in the field (`busy`): the app cleared its results on every
 * source or kind switch, which flashed an empty page for the seconds a
 * search takes. Clearing the field abandons anything in flight, as the app
 * does.
 *
 * Cache (S40e): every answer is kept for the visit by source + kind + query,
 * so switching back is instant (no latency, no spinner).
 *
 * Opened results (S40g): a playlist or artist opens as its own page; the
 * results and their scroll position are kept (`resultsScroll`), so Back
 * returns to exactly the list that was left (the app kept the results too,
 * `openCollection`, but its Back read "Back to playlists").
 *
 * Before typing (S40h): recent searches (this visit's, removable; seeded so
 * the lab's first visit is not empty) and "Played from search", the
 * streamed plays in the listening history (`data/history.svelte.ts`), never
 * saved to the library.
 *
 * Library (S40f, j): playing never files a result (the app's `playResult`
 * comment: an audition is not a decision to keep it); "+" is the explicit
 * gesture (`addToLibrary`), lab state only: the library list does not
 * change.
 *
 * Remembered: the source (`design-lab:search`). URL for screenshots:
 * `?searchQuery=`, `?searchSource=ytmusic|youtube|soundcloud`,
 * `?searchKind=track|playlist|artist`, `?searchOpen=<result id>` (after the
 * search answers), `?searchError=1` and `?searchSlow=<ms>` (`catalogue.ts`).
 */

/** The app's `DEBOUNCE_MS`: a few more characters cancel the previous attempt. */
export const DEBOUNCE_MS = 450;

const KEY = "design-lab:search";
const SOURCE_IDS = SOURCES.map((s) => s.id);
const KIND_IDS: readonly SearchKind[] = ["track", "playlist", "artist"];

function savedSource(): Source | null {
	try {
		const raw = JSON.parse(localStorage.getItem(KEY) ?? "{}") as { source?: unknown };
		return SOURCE_IDS.includes(raw.source as Source) ? (raw.source as Source) : null;
	} catch {
		return null;
	}
}

function cacheKey(source: Source, kind: SearchKind, query: string): string {
	return `${source}|${kind}|${query.trim().toLowerCase()}`;
}

/** What the list shows: the answer to one request. */
export type Answer = { source: Source; kind: SearchKind; query: string; results: Result[] };

/** An opened playlist or artist (S40g). */
export type Opened = { collection: Collection; query: string };

const SEEDED_RECENTS = ["juniper coast", "tiny desk", "rain", "lofi"];

class SearchState {
	source = $state<Source>("ytmusic");
	kind = $state<SearchKind>("track");
	/** The field's text. */
	query = $state("");
	/** The answer on screen (null: nothing searched yet, or the field was cleared). */
	answer = $state<Answer | null>(null);
	/** Debounce running: the next request is coming. */
	pending = $state(false);
	/** A request in flight. */
	loading = $state(false);
	error = $state<string | null>(null);
	opened = $state<Opened | null>(null);
	/** The results' scroll when a page was opened, px. */
	resultsScroll = 0;
	recents = $state<string[]>([...SEEDED_RECENTS]);
	/** Songs added with "+" this visit (lab: the library list does not change). */
	added = new SvelteSet<string>();
	/** Playlists and artists saved this visit. */
	saved = new SvelteSet<string>();
	/** `?searchOpen=`: opened once its search has answered. */
	openOnLoad: string | null = null;

	#cache = new Map<string, Result[]>();
	#latest = 0;
	#debounce: ReturnType<typeof setTimeout> | undefined;

	constructor() {
		const params = new URLSearchParams(location.search);
		const source = params.get("searchSource") as Source | null;
		this.source = source && SOURCE_IDS.includes(source) ? source : (savedSource() ?? "ytmusic");
		const kind = params.get("searchKind") as SearchKind | null;
		if (kind && KIND_IDS.includes(kind) && this.info.kinds.includes(kind)) this.kind = kind;
		this.openOnLoad = params.get("searchOpen");
		const query = params.get("searchQuery");
		if (query) {
			this.query = query;
			void this.run();
		} else if (this.openOnLoad) {
			// A result opened on its own: its page, with no list behind it.
			const result = resultById(this.openOnLoad);
			if (result && result.kind !== "track") this.opened = { collection: result, query: "" };
			this.openOnLoad = null;
		}
	}

	get info() {
		return sourceInfo(this.source);
	}

	/** Pending or in flight: dim what is shown, spin in the field (S40i). */
	get busy(): boolean {
		return this.pending || this.loading;
	}

	/** Nothing typed: the start (S40h). */
	get blank(): boolean {
		return this.query.trim() === "";
	}

	canSearch(source: Source, kind: SearchKind): boolean {
		return sourceInfo(source).kinds.includes(kind);
	}

	/** Why a kind's chip is disabled, for its tooltip (S40c). */
	whyNot(kind: SearchKind): string {
		const elsewhere = SOURCES.filter((s) => s.kinds.includes(kind)).map((s) => s.name);
		return `${this.info.name} searches ${this.info.kinds.map((k) => KIND_LABELS[k].toLowerCase()).join(" and ")} only. ${KIND_LABELS[kind]}: ${elsewhere.join(" or ")}.`;
	}

	/** The other sources that can answer this kind, for "Try …" (S40d). */
	get alternatives(): Source[] {
		return SOURCES.filter((s) => s.id !== this.source && s.kinds.includes(this.kind)).map((s) => s.id);
	}

	/** Every keystroke: the app's debounce, then one request. */
	type(query: string) {
		this.query = query;
		clearTimeout(this.#debounce);
		this.error = null;
		if (query.trim() === "") {
			// Abandon anything in flight, so late results cannot refill a field just cleared.
			this.#latest++;
			this.pending = false;
			this.loading = false;
			this.answer = null;
			return;
		}
		// Instant when the cache already has it (S40e).
		if (this.#cache.has(cacheKey(this.source, this.kind, query))) {
			this.pending = false;
			void this.run();
			return;
		}
		this.pending = true;
		this.#debounce = setTimeout(() => {
			this.pending = false;
			void this.run();
		}, DEBOUNCE_MS);
	}

	/** Enter: no debounce. */
	runNow() {
		clearTimeout(this.#debounce);
		this.pending = false;
		void this.run();
	}

	/** Switching keeps the query and reruns it there (S40b); an unanswerable kind falls back to Songs (the app's `setProvider`). */
	setSource(source: Source) {
		if (source === this.source) return;
		this.source = source;
		try {
			localStorage.setItem(KEY, JSON.stringify({ source }));
		} catch {
			// Remembering is best effort.
		}
		if (!this.info.kinds.includes(this.kind)) this.kind = "track";
		this.opened = null;
		this.runNow();
	}

	setKind(kind: SearchKind) {
		if (kind === this.kind || !this.canSearch(this.source, kind)) return;
		this.kind = kind;
		this.opened = null;
		this.runNow();
	}

	/** Retry after an error: the fake network answers again. */
	retry() {
		recover();
		this.runNow();
	}

	/** A recent search, run again where it is now. */
	useRecent(query: string) {
		this.query = query;
		this.runNow();
	}

	removeRecent(query: string) {
		this.recents = this.recents.filter((q) => q !== query);
	}

	#remember(query: string) {
		const q = query.trim().toLowerCase();
		this.recents = [q, ...this.recents.filter((r) => r !== q)].slice(0, 8);
	}

	async run() {
		const query = this.query;
		if (query.trim() === "") return;
		const { source, kind } = this;
		const key = cacheKey(source, kind, query);
		const request = ++this.#latest;
		this.error = null;

		const cached = this.#cache.get(key);
		if (cached) {
			this.loading = false;
			this.answer = { source, kind, query, results: cached };
			this.#afterAnswer(query);
			return;
		}

		this.loading = true;
		try {
			const results = await search(source, kind, query);
			if (request !== this.#latest) return;
			this.#cache.set(key, results);
			this.answer = { source, kind, query, results };
			this.#afterAnswer(query);
		} catch (e) {
			if (request !== this.#latest) return;
			this.error = e instanceof Error ? e.message : String(e);
			this.answer = null;
		} finally {
			// Only the newest request owns the spinner.
			if (request === this.#latest) this.loading = false;
		}
	}

	#afterAnswer(query: string) {
		this.#remember(query);
		if (this.openOnLoad) {
			const result = resultById(this.openOnLoad);
			this.openOnLoad = null;
			if (result && result.kind !== "track") this.opened = { collection: result, query };
		}
	}

	/** From the results (their scroll kept for Back) or from an opened page (Back still returns to the results). */
	open(collection: Collection, scroll: number) {
		if (!this.opened) this.resultsScroll = scroll;
		this.opened = { collection, query: this.query };
	}

	/** Go to artist (a song's ⋯): their page, the results kept behind it. */
	openArtist(artistId: string, scroll: number) {
		const artist = collectionById(artistId);
		if (artist) this.open(artist, scroll);
	}

	back() {
		this.opened = null;
	}

	/** "Played from search": the history's streamed plays, newest first, one row per song (S40h). */
	get playedFromSearch(): StreamPlay[] {
		const seen = new Set<string>();
		const out: StreamPlay[] = [];
		for (const entry of history.entries) {
			if (entry.kind !== "stream") continue;
			const key = `${entry.provider}|${entry.title}`;
			if (seen.has(key)) continue;
			seen.add(key);
			out.push(entry);
			if (out.length === 8) break;
		}
		return out;
	}
}

export const searchState = new SearchState();

export { songsOf };
