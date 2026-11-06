import { hash } from "./cover";
import { library } from "./tracks";

/**
 * A fake online catalogue for the lab's Search page (S40): what YT Music,
 * YouTube and SoundCloud would answer, deterministic, so a query always
 * returns the same rows in the same order.
 *
 * Shaped after the app's search (`src/lib/provider-search.svelte.ts`,
 * read only):
 * - Three sources, two services. "YT Music" is not a provider, only another
 *   way of asking YouTube (the app's `SearchSource`): it answers songs only
 *   (the app inserts it before YouTube with `kinds: ["track"]`), with tidy
 *   titles and real durations; plain YouTube answers uploads (official
 *   videos, lyric re-uploads, a ten-hour loop, a live stream); SoundCloud
 *   answers originals, remixes and a few Go+ uploads that only stream a 30s
 *   preview (`looksLikePreview`: the duration is exactly 30s).
 * - Kinds: `SearchKind` is "track" | "playlist" | "artist". YouTube and
 *   SoundCloud answer all three: `Provider::searchable_kinds` in
 *   `src-tauri/core/src/providers.rs` lists all three for both (SoundCloud's
 *   playlists and users go through its own API, not yt-dlp). The app's
 *   comment that SoundCloud has no playlist or artist search is older than
 *   that table; S40c's "SoundCloud: no playlists or artists" follows the
 *   comment. `SOUNDCLOUD_KINDS` is the one place to change if the user
 *   wants S40c's reading.
 * - Counts: views on YouTube (both of its sources), plays on SoundCloud (the
 *   app's `countNoun`).
 *
 * Overlaps across sources, as real catalogues have: most songs are on two or
 * three sources in different shapes ("Night Drive" on YT Music, "Night Drive
 * (Official Video)" and a lyric re-upload on YouTube, the original and a
 * remix on SoundCloud); some are on one only ("Tiny Desk Concert" is a
 * YouTube video, "Basement Session #14" a SoundCloud upload), so a search
 * that finds nothing on one source finds it on another (S40d, L77). A few YT
 * Music songs are library songs (the same title and artist as one in
 * `data/tracks.ts`): their row says "In library" and Play plays the library
 * song; everything else is streamed, which the lab's player cannot do.
 *
 * Lab only (URL): `?searchError=1` makes every request fail until Retry
 * (`recover()`), for the error line (S40i); `?searchSlow=<ms>` sets the fake
 * latency (default 400 ms, S40), long enough to see the typing state.
 */

export type Provider = "youtube" | "soundcloud";
export type Source = "ytmusic" | "youtube" | "soundcloud";
export type SearchKind = "track" | "playlist" | "artist";

export const KINDS: readonly SearchKind[] = ["track", "playlist", "artist"];
export const KIND_LABELS: Record<SearchKind, string> = { track: "Songs", playlist: "Playlists", artist: "Artists" };

/** See the note above: the core's table, all three kinds. */
const SOUNDCLOUD_KINDS: readonly SearchKind[] = ["track", "playlist", "artist"];

export type SourceInfo = { id: Source; name: string; provider: Provider; kinds: readonly SearchKind[] };

/** In the app's order: YT Music inserted before YouTube (`ProviderSearchStore.sources`). */
export const SOURCES: readonly SourceInfo[] = [
	{ id: "ytmusic", name: "YT Music", provider: "youtube", kinds: ["track"] },
	{ id: "youtube", name: "YouTube", provider: "youtube", kinds: ["track", "playlist", "artist"] },
	{ id: "soundcloud", name: "SoundCloud", provider: "soundcloud", kinds: SOUNDCLOUD_KINDS },
];

export function sourceInfo(id: Source): SourceInfo {
	return SOURCES.find((s) => s.id === id)!;
}

/** The service's own name, for "Open on YouTube" and the history's notice. */
export const PROVIDER_NAMES: Record<Provider, string> = { youtube: "YouTube", soundcloud: "SoundCloud" };

export type Song = {
	kind: "track";
	id: string;
	source: Source;
	provider: Provider;
	title: string;
	artist: string;
	/** The artist's page on this provider (`Go to artist`). */
	artistId: string;
	/** 0 for a live stream. */
	durationSecs: number;
	/** Views (YouTube) or plays (SoundCloud). */
	plays: number;
	/** SoundCloud Go+: only a 30s snippet streams. */
	preview: boolean;
	live: boolean;
	/** The library song this result is, when it is one. */
	libraryId: number | null;
};

export type Collection = {
	kind: "playlist" | "artist";
	id: string;
	source: Source;
	provider: Provider;
	name: string;
	/** A playlist's owner; null for an artist. */
	owner: string | null;
	/** Subscribers (YouTube) or followers (SoundCloud), for an artist. */
	followers: number | null;
	songIds: string[];
};

export type Result = Song | Collection;

/** One song as it exists in the world, and where it is. */
type Work = {
	title: string;
	artist: string;
	secs: number;
	/** m: YT Music, y: YouTube, s: SoundCloud; P: SoundCloud serves a preview only. */
	on: string;
	libraryId?: number;
};

const WORKS: Work[] = [
	{ title: "Night Drive", artist: "Juniper Coast", secs: 248, on: "mys" },
	{ title: "Night Drive (Live at KEXP)", artist: "Juniper Coast", secs: 312, on: "y" },
	{ title: "Echo Chamber", artist: "Halcyon Drift", secs: 233, on: "my" },
	{ title: "Weightless", artist: "Mira Solenne", secs: 219, on: "mys" },
	{ title: "Weightless (Acoustic)", artist: "Mira Solenne", secs: 226, on: "y" },
	{ title: "Basement Session #14", artist: "Odalys", secs: 401, on: "s" },
	{ title: "Afterhours", artist: "Mount Kelso", secs: 286, on: "mys" },
	{ title: "Rain on Tin", artist: "Wren & Ash", secs: 197, on: "ms" },
	{ title: "Sunday Tape", artist: "Bruno Lys", secs: 342, on: "s" },
	{ title: "Tiny Desk Concert", artist: "The Fenwicks", secs: 905, on: "y" },
	{ title: "Coldwater", artist: "dvsk", secs: 274, on: "s" },
	{ title: "Paper Planes, Slowed", artist: "lofi archive", secs: 248, on: "y" },
	{ title: "Night Swim", artist: "Halcyon Drift", secs: 205, on: "mys" },
	{ title: "Late Night Radio", artist: "Mira Solenne", secs: 241, on: "my" },
	{ title: "Neon Night", artist: "Mount Kelso", secs: 199, on: "msP" },
	{ title: "Nightfall", artist: "Odalys", secs: 263, on: "msP" },
	{ title: "Summer Static", artist: "Juniper Coast", secs: 222, on: "mys" },
	{ title: "Driving Home", artist: "Bruno Lys", secs: 238, on: "my" },
	{ title: "Rain Check", artist: "The Fenwicks", secs: 184, on: "my" },
	{ title: "Glasshouse", artist: "Wren & Ash", secs: 251, on: "mys" },
	{ title: "Northern Lights", artist: "Halcyon Drift", secs: 287, on: "mysP" },
	{ title: "Slow Light", artist: "Juniper Coast", secs: 266, on: "ms" },
	{ title: "Lighthouse", artist: "Mira Solenne", secs: 230, on: "mys" },
	{ title: "Echoes at Night", artist: "dvsk", secs: 312, on: "s" },
	{ title: "After Midnight", artist: "The Fenwicks", secs: 214, on: "my" },
	{ title: "Drive Slow", artist: "Mount Kelso", secs: 207, on: "ys" },
	{ title: "Rainfall Tapes", artist: "Bruno Lys", secs: 1830, on: "s" },
	{ title: "Halfway Home", artist: "Odalys", secs: 244, on: "mysP" },
];

/** Library songs the catalogue also has (YT Music; every third on YouTube, every fourth on SoundCloud). */
const LIBRARY_WORKS: Work[] = library.slice(0, 120).map((t, i) => ({
	title: t.title,
	artist: t.artist,
	secs: t.durationSecs,
	on: "m" + (i % 3 === 0 ? "y" : "") + (i % 4 === 0 ? "s" : ""),
	libraryId: t.id,
}));

/** Who re-uploads on YouTube, and who remixes on SoundCloud. */
const LYRIC_CHANNEL = "Lyric Vault";
const LOOP_CHANNEL = "Loop Station";
const REMIXER = "dvsk";

function slug(text: string): string {
	return text
		.toLowerCase()
		.replace(/[^a-z0-9]+/g, "-")
		.replace(/^-|-$/g, "");
}

/** A count with the right magnitude for a song: 4K to ~90M, the same for the same seed. */
function playsFor(seed: string, scale: number): number {
	const h = hash(seed);
	const exponent = 3.6 + ((h % 1000) / 1000) * 4.3;
	return Math.round(10 ** exponent * scale);
}

function artistId(provider: Provider, name: string): string {
	return `${provider}:a:${slug(name)}`;
}

function song(source: Source, n: number, fields: Omit<Song, "kind" | "id" | "source" | "provider" | "artistId" | "plays" | "preview" | "live" | "libraryId"> & Partial<Song>): Song {
	const provider: Provider = source === "soundcloud" ? "soundcloud" : "youtube";
	return {
		kind: "track",
		id: `${source}:t:${n}`,
		source,
		provider,
		artistId: artistId(provider, fields.artist),
		plays: playsFor(`${source}:${fields.artist}:${fields.title}`, source === "soundcloud" ? 0.08 : 1),
		preview: false,
		live: false,
		libraryId: null,
		...fields,
	};
}

/** Every song per source, in the catalogue's own order (which is also its relevance tie-break). */
function build(): Record<Source, Song[]> {
	const out: Record<Source, Song[]> = { ytmusic: [], youtube: [], soundcloud: [] };
	const push = (source: Source, fields: Parameters<typeof song>[2]) => out[source].push(song(source, out[source].length, fields));

	WORKS.forEach((w, i) => {
		if (w.on.includes("m")) push("ytmusic", { title: w.title, artist: w.artist, durationSecs: w.secs, libraryId: w.libraryId ?? null });
		if (w.on.includes("y")) {
			// An artist's own upload names itself; a live session keeps its own title.
			const official = w.title.includes("(") || w.title.includes("Session") || w.title.includes("Concert") || w.artist === "lofi archive";
			push("youtube", { title: official ? w.title : `${w.title} (Official Video)`, artist: w.artist, durationSecs: w.secs + (official ? 0 : 9) });
			if (i % 3 === 0 && !official) push("youtube", { title: `${w.artist} - ${w.title} (Lyrics)`, artist: LYRIC_CHANNEL, durationSecs: w.secs });
		}
		if (w.on.includes("s")) {
			push("soundcloud", { title: w.title, artist: w.artist, durationSecs: w.on.includes("P") ? 30 : w.secs, preview: w.on.includes("P") });
			if (i % 2 === 0 && w.artist !== REMIXER) push("soundcloud", { title: `${w.title} (${REMIXER} Remix)`, artist: REMIXER, durationSecs: w.secs + 41 });
		}
	});

	// The messy end of a plain YouTube search: a ten-hour loop and a live stream.
	push("youtube", { title: "Night Drive 10 Hours (Loop)", artist: LOOP_CHANNEL, durationSecs: 36_000 });
	push("youtube", { title: "lofi night radio · beats to drive and study to", artist: "lofi archive", durationSecs: 0, live: true, plays: 18_400 });

	LIBRARY_WORKS.forEach((w) => {
		if (w.on.includes("m")) push("ytmusic", { title: w.title, artist: w.artist, durationSecs: w.secs, libraryId: w.libraryId ?? null });
		if (w.on.includes("y")) push("youtube", { title: `${w.title} (Official Audio)`, artist: w.artist, durationSecs: w.secs + 2 });
		if (w.on.includes("s")) push("soundcloud", { title: w.title, artist: w.artist, durationSecs: w.secs });
	});

	return out;
}

const SONGS = build();
const songIndex = new Map<string, Song>(Object.values(SONGS).flatMap((list) => list.map((s) => [s.id, s] as const)));

/** Playlists per provider: name, owner, how many songs. */
const PLAYLIST_SPECS: Record<Provider, [name: string, owner: string, size: number][]> = {
	youtube: [
		["Night Drive · synthwave for the road", "Retro Lounge", 24],
		["Late night lofi", "lofi archive", 30],
		["Rainy night jazz", "Café Cinema", 18],
		["Summer 2026 hits", "Topline", 26],
		["Echo Chamber (Full Album)", "Halcyon Drift", 9],
		["Tiny Desk favourites", "The Fenwicks", 12],
		["Night owls · indie mix", "Kite District", 20],
	],
	soundcloud: [
		["night shift", "dvsk", 14],
		["Late night selects", "Odalys", 16],
		["rain tapes", "Wren & Ash", 10],
		["Summer edits", "Mount Kelso", 12],
		["Basement sessions", "Odalys", 8],
	],
};

function buildCollections(): Collection[] {
	const out: Collection[] = [];
	for (const provider of ["youtube", "soundcloud"] as const) {
		const pool = SONGS[provider];
		// A playlist holds songs: no ten-hour loop, no live stream.
		const listable = pool.filter((s) => !s.live && s.durationSecs < 3600);
		PLAYLIST_SPECS[provider].forEach(([name, owner, size], i) => {
			// Songs whose words the name shares first, then a deterministic spread of the rest.
			const words = name.toLowerCase().split(/[^a-z]+/).filter((w) => w.length > 3);
			const related = listable.filter((s) => words.some((w) => s.title.toLowerCase().includes(w)) || s.artist === owner);
			const rest = listable.filter((s) => !related.includes(s)).sort((a, b) => hash(`${name}${a.id}`) - hash(`${name}${b.id}`));
			out.push({
				kind: "playlist",
				id: `${provider}:p:${i}`,
				source: provider,
				provider,
				name,
				owner,
				followers: null,
				songIds: [...related, ...rest].slice(0, size).map((s) => s.id),
			});
		});

		// A YouTube artist's page holds their YT Music songs and their own uploads (not the official copies of the same songs),
		// so "Go to artist" from a YT Music row always lands on a page.
		const songsPool =
			provider === "youtube" ? [...SONGS.ytmusic, ...pool.filter((s) => !/\(Official (Video|Audio)\)$/.test(s.title))] : pool;
		const names = [...new Set(songsPool.map((s) => s.artist))];
		for (const name of names) {
			out.push({
				kind: "artist",
				id: artistId(provider, name),
				source: provider,
				provider,
				name,
				owner: null,
				followers: playsFor(`${provider}:followers:${name}`, provider === "soundcloud" ? 0.02 : 0.05),
				songIds: songsPool
					.filter((s) => s.artist === name)
					.sort((a, b) => b.plays - a.plays)
					.map((s) => s.id),
			});
		}
	}
	return out;
}

const COLLECTIONS = buildCollections();
const collectionIndex = new Map(COLLECTIONS.map((c) => [c.id, c] as const));

/** Most results a search returns: the app asks for 25. */
const LIMIT = 25;

function tokens(query: string): string[] {
	return query.toLowerCase().split(/\s+/).filter(Boolean);
}

function matches(text: string, words: string[]): boolean {
	const hay = text.toLowerCase();
	return words.every((w) => hay.includes(w));
}

/** A title that starts with the query first, then one that holds it, then the rest; catalogue order breaks ties. */
function score(text: string, query: string): number {
	const hay = text.toLowerCase();
	const q = query.toLowerCase().trim();
	return hay.startsWith(q) ? 0 : hay.includes(q) ? 1 : 2;
}

function rank<T>(items: T[], text: (item: T) => string, query: string): T[] {
	return items
		.map((item, i) => ({ item, i, s: score(text(item), query) }))
		.sort((a, b) => a.s - b.s || a.i - b.i)
		.map((x) => x.item);
}

/** What one request would return, at once (the store adds the latency). */
function answer(source: Source, kind: SearchKind, query: string): Result[] {
	const words = tokens(query);
	if (words.length === 0) return [];
	const provider = sourceInfo(source).provider;

	if (kind === "track") {
		const found = SONGS[source].filter((s) => matches(`${s.title} ${s.artist}`, words));
		return rank(found, (s) => s.title, query).slice(0, LIMIT);
	}
	if (kind === "playlist") {
		const found = COLLECTIONS.filter((c) => c.kind === "playlist" && c.provider === provider && matches(`${c.name} ${c.owner}`, words));
		return rank(found, (c) => c.name, query).slice(0, LIMIT);
	}
	// Artists: by name first, then those with a song that matches (a search for a song finds its artist).
	const artists = COLLECTIONS.filter((c) => c.kind === "artist" && c.provider === provider);
	const byName = artists.filter((a) => matches(a.name, words));
	const bySong = artists.filter((a) => !byName.includes(a) && a.songIds.some((id) => matches(songIndex.get(id)!.title, words)));
	return [...rank(byName, (a) => a.name, query), ...bySong].slice(0, LIMIT);
}

const params = new URLSearchParams(location.search);
let failing = params.get("searchError") === "1";
const slow = Number(params.get("searchSlow"));
/** The fake network's answer time, ms (S40: ~400). */
export const LATENCY_MS = Number.isFinite(slow) && slow > 0 ? slow : 400;

/** Retry: the fake network answers again (`?searchError=1` held it down until now). */
export function recover() {
	failing = false;
}

/** One request to one source for one kind (S40a), answered after `LATENCY_MS`. */
export async function search(source: Source, kind: SearchKind, query: string): Promise<Result[]> {
	await new Promise((resolve) => setTimeout(resolve, LATENCY_MS));
	if (failing) {
		throw new Error(`${sourceInfo(source).name} did not answer in time`);
	}
	if (!sourceInfo(source).kinds.includes(kind)) return [];
	return answer(source, kind, query);
}

export function songById(id: string): Song | undefined {
	return songIndex.get(id);
}

export function collectionById(id: string): Collection | undefined {
	return collectionIndex.get(id);
}

/** Any result by id (`?searchOpen=`). */
export function resultById(id: string): Result | undefined {
	return songIndex.get(id) ?? collectionIndex.get(id);
}

/** A collection's songs, in its order. */
export function songsOf(collection: Collection): Song[] {
	return collection.songIds.map((id) => songIndex.get(id)!).filter(Boolean);
}

/** The seed the covers derive from: a song's like a library song's (`coverSeed`), a collection's its own. */
export function resultSeed(result: Result): string {
	return result.kind === "track" ? `${result.artist}::${result.title}` : `${result.provider}::${result.kind}::${result.name}`;
}

/** 1.5M rather than 1535000969: the app's `formatCount`. */
export function formatCount(count: number): string {
	if (count < 1_000) return `${count}`;
	if (count < 1_000_000) return `${(count / 1_000).toFixed(1).replace(/\.0$/, "")}K`;
	if (count < 1_000_000_000) return `${(count / 1_000_000).toFixed(1).replace(/\.0$/, "")}M`;
	return `${(count / 1_000_000_000).toFixed(1).replace(/\.0$/, "")}B`;
}

/** Views on YouTube, plays on SoundCloud (the app's `countNoun`). */
export function countNoun(provider: Provider): string {
	return provider === "soundcloud" ? "plays" : "views";
}
