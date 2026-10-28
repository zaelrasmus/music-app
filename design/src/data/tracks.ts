/**
 * Synthetic library, ported from `prototypes/gpui-ce/src/tracks.rs` (and its
 * Python twin `prototypes/gpui-ce/scripts/seed-tauri-library.py`), so the lab,
 * the gpui-ce prototype and the seeded Tauri bench show the same titles,
 * artists, albums and durations.
 */

export const TRACK_COUNT = 10_000;

/**
 * Rows actually rendered, newest first. The header still counts the whole
 * library; raise this to scroll further (the lab has no virtualised list).
 */
export const ROWS_SHOWN = 300;

const ADJECTIVES = [
	"Silver", "Quiet", "Electric", "Hollow", "Golden", "Distant", "Velvet", "Broken", "Midnight",
	"Paper", "Crimson", "Northern", "Slow", "Glass", "Wild", "Last",
];
const NOUNS = [
	"River", "Signal", "Harbor", "Orbit", "Summer", "Engine", "Lanterns", "Static", "Garden",
	"Satellite", "Echoes", "Highway", "Tides", "Window", "Fever", "Horizon",
];
const ARTISTS = [
	"The Low Hours",
	"Mara Vell",
	"Kite District",
	"Odd Weather",
	"Juno Park",
	"Sable & Finch",
	"Northbound",
	"Lina Kovač",
	"Glass Animals Club",
	"Theo Marsh",
	"Paper Moons",
	"Velvet Static",
	"Ines Duarte",
	"Coastline",
	"Radio Fjord",
	"Amaro",
	"The Lanterns",
	"Saskia Bloom",
	"Grey Harbor",
	"Nico Ferrante",
	"Hollow Pines",
	"Mirelle",
	"Orbit Kids",
	"Felix Aurand",
];
const ALBUM_WORDS = [
	"Nocturnes", "Field Notes", "Afterglow", "Dry Season", "Low Tide", "Blue Hour", "Small Hours",
	"Open Water", "Long Way Home", "Weathervane", "Second Light", "Underpass",
];

export type Track = {
	/** The generator index; also the insertion order (higher is newer). */
	id: number;
	title: string;
	artist: string;
	album: string;
	durationSecs: number;
};

/**
 * `mix` from tracks.rs: `usize` maths, wrapping at 64 bits. BigInt keeps it
 * exact for any index, not only the ones that happen to fit in a double.
 */
function mix(ix: number, salt: number): number {
	const product = BigInt.asUintN(64, BigInt(ix) * 2_654_435_761n);
	const sum = BigInt.asUintN(64, product + BigInt.asUintN(64, BigInt(salt) * 40_503n));
	return Number(sum >> 7n);
}

export function track(ix: number): Track {
	const adjective = ADJECTIVES[mix(ix, 1) % ADJECTIVES.length];
	const noun = NOUNS[mix(ix, 2) % NOUNS.length];
	// An album is a run of about a dozen tracks by one artist.
	const albumIx = Math.floor(ix / 12);
	const artist = ARTISTS[mix(albumIx, 3) % ARTISTS.length];
	const album = ALBUM_WORDS[mix(albumIx, 4) % ALBUM_WORDS.length];
	return {
		id: ix,
		title: `${adjective} ${noun}`,
		artist,
		album: `${album} (${1990 + (albumIx % 35)})`,
		durationSecs: 120 + (mix(ix, 5) % 240),
	};
}

/** Every track, by id. Built once; cheap enough for 10,000. */
export const allTracks: Track[] = Array.from({ length: TRACK_COUNT }, (_, ix) => track(ix));

/** Sum of every duration, for the header's "665 hr 13 min". */
export const totalSecs = allTracks.reduce((sum, t) => sum + t.durationSecs, 0);

/**
 * The library list as the app shows it by default: date added, newest first,
 * so it runs from the last id down. Capped at {@link ROWS_SHOWN}.
 */
export const library: Track[] = allTracks.slice(-ROWS_SHOWN).reverse();

export function byId(id: number): Track {
	return allTracks[id];
}
