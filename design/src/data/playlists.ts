import { TRACK_COUNT } from "./tracks";

/** A user playlist. `trackIds` are library ids, in the playlist's own order. */
export type Playlist = {
	id: number;
	name: string;
	trackIds: number[];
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

/** Deterministic: the same playlists, with the same tracks, on every load. */
export const playlists: Playlist[] = SPECS.map(([name, size, start, stride], ix) => ({
	id: ix + 1,
	name,
	trackIds: Array.from({ length: size }, (_, i) => (((start - i * stride) % TRACK_COUNT) + TRACK_COUNT) % TRACK_COUNT),
}));
