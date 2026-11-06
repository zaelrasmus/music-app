import { TRACK_COUNT } from "./tracks";

/** A user playlist. `trackIds` are library ids, in the playlist's own order. */
export type Playlist = {
	id: number;
	name: string;
	trackIds: number[];
	/** The playlist's own words (S36f); none when the user never wrote one. */
	description?: string;
};

/** Name, size, and where in the library its tracks are drawn from. */
const SPECS: [name: string, size: number, start: number, stride: number][] = [
	["Late night drive", 42, 9_991, 37],
	["Focus", 118, 9_970, 53],
	["Sunday morning", 23, 9_402, 11],
	["Running", 64, 8_833, 71],
	["Rainy days", 31, 9_888, 29],
	["Road trip", 87, 7_515, 83],
	["Old favourites", 56, 1_204, 97],
	["Discover", 15, 9_996, 7],
	["Kitchen radio", 74, 5_120, 61],
];

/**
 * Descriptions (S36f): a few short, one long (past two lines in the header
 * at 1440px, for "more"), the rest none ("Add a description").
 */
const DESCRIPTIONS: Record<string, string> = {
	"Late night drive": "Slow synths and empty highways, for after midnight.",
	Focus:
		"No lyrics, no surprises: long instrumental pieces that stay out of the way while you work. Started as a handful of ambient records for exam season and grew into everything that helps me think, from minimal piano and slow electronic loops to film scores with the loud parts taken out. If a song makes you look up from the screen, it does not belong here; send me the ones that do the opposite.",
	"Sunday morning": "Coffee, open windows, nowhere to be.",
	"Road trip": "Sing-alongs first, then the long quiet stretch after the border.",
};

/** Deterministic: the same playlists, with the same tracks, on every load. */
export const playlists: Playlist[] = SPECS.map(([name, size, start, stride], ix) => ({
	id: ix + 1,
	name,
	...(DESCRIPTIONS[name] ? { description: DESCRIPTIONS[name] } : {}),
	trackIds: Array.from({ length: size }, (_, i) => (((start - i * stride) % TRACK_COUNT) + TRACK_COUNT) % TRACK_COUNT),
}));
