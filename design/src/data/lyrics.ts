import { hash } from "./cover";
import type { Track } from "./tracks";

/**
 * Fake lyrics, shaped like the app's `TrackLyrics` (`src/lib/bindings`).
 *
 * What the real data can and cannot do, so a design does not promise more:
 * - Timing is per line (LRC). There is no word timing; anything that moves
 *   inside a line has to be estimated from the line's start and the next
 *   line's start (`lineProgress`).
 * - A line with empty `text` is an instrumental gap the UI draws, not skips.
 * - Unsynced lyrics have `atMs: null` on every line: a static page.
 * - Some tracks are instrumental: no lines at all.
 *
 * Every lyric below is original, written for the lab.
 */

export type LyricKind = "synced" | "unsynced" | "instrumental";

export type LyricLine = {
	/** Milliseconds from the start; null on unsynced lyrics. */
	atMs: number | null;
	/** Empty: an instrumental gap. */
	text: string;
};

export type TrackLyrics = {
	kind: LyricKind;
	lines: LyricLine[];
	/** Where they came from, for attribution: "LRCLIB", "embedded", "sidecar". */
	origin: string;
};

/** "" inside a song is an instrumental break. */
const SONGS: string[][] = [
	[
		"The streetlights hum a song I almost know",
		"Every window on this block is burning low",
		"I keep your number like a stone inside my coat",
		"Too smooth to throw, too heavy to let go",
		"",
		"So take me down to the river",
		"Where the silver runs at night",
		"I'll be the one who stays a little longer",
		"Waiting on the other side",
		"",
		"Your jacket's still hanging where you left it in the hall",
		"I talk to it sometimes, it never talks at all",
		"The kettle clicks, the radio forgets the news",
		"And every quiet room is shaped like you",
		"",
		"So take me down to the river",
		"Where the silver runs at night",
		"I'll be the one who stays a little longer",
		"Waiting on the other side",
		"",
		"And if the water knows my name",
		"Let it carry it away",
		"Let it carry it away",
		"",
		"Take me down to the river",
		"Where the silver runs at night",
	],
	[
		"Static on the line again",
		"Half a signal, half a friend",
		"Counting satellites from the roof",
		"Every one of them is proof",
		"",
		"We were electric, we were wild",
		"Running red lights for a mile",
		"Now I'm tuning in to nothing",
		"Just to hear you in the noise",
		"",
		"Morning comes in shades of grey",
		"The city doesn't need to stay",
		"Paper cups and borrowed keys",
		"Everything we said, we didn't mean",
		"",
		"We were electric, we were wild",
		"Running red lights for a mile",
		"Now I'm tuning in to nothing",
		"Just to hear you in the noise",
		"",
		"Turn it up, turn it up",
		"Till the windows start to shake",
		"Turn it up, turn it up",
		"For the both of us, for old times' sake",
	],
	[
		"Slow tide, slow tide",
		"Pull the evening to my side",
		"Golden hour on the harbor wall",
		"I don't mind if it never falls",
		"",
		"Lanterns over the water",
		"Small fires we forgot to put out",
		"I said I'd leave in the summer",
		"Now the summer's all I talk about",
		"",
		"Distant engines, hollow sound",
		"Every boat is homeward bound",
		"Salt and smoke and something sweet",
		"The tide comes up to meet my feet",
		"",
		"Lanterns over the water",
		"Small fires we forgot to put out",
		"I said I'd leave in the summer",
		"Now the summer's all I talk about",
		"",
		"Oh, oh, the night is long",
		"Oh, oh, and I belong",
		"Here, where the lanterns go out slow",
	],
	[
		"Glass in the window, frost on the glass",
		"I drew your name and watched it pass",
		"Northern weather, midnight train",
		"Every station says the same",
		"",
		"Don't wake me, don't wake me now",
		"I'm halfway home and I don't know how",
		"The fever breaks at the edge of town",
		"Don't wake me, don't wake me now",
		"",
		"Velvet coats and broken heels",
		"Nobody knows how this one feels",
		"The highway hums a lullaby",
		"For everyone who didn't say goodbye",
		"",
		"Don't wake me, don't wake me now",
		"I'm halfway home and I don't know how",
		"The fever breaks at the edge of town",
		"Don't wake me, don't wake me now",
		"",
		"Horizon, horizon",
		"Hold still while I find you",
		"Horizon, horizon",
		"I'm right behind you",
	],
];

const ORIGINS = ["LRCLIB", "embedded", "sidecar"];

/**
 * The lyrics the app would show for `track`. Most tracks are synced; a few are
 * unsynced or instrumental, so each design has to draw those states too.
 * The lab's default track (library index 2) is synced. `force` overrides the
 * kind, so a design can be checked in every state on any track.
 */
export function lyricsFor(track: Track, force?: LyricKind): TrackLyrics {
	const h = hash(`${track.artist}::${track.title}::lyrics`);
	const origin = ORIGINS[(h >>> 4) % ORIGINS.length];
	const kind: LyricKind =
		force ?? (track.id % 13 === 5 ? "instrumental" : track.id % 11 === 7 ? "unsynced" : "synced");
	if (kind === "instrumental") return { kind, lines: [], origin };

	const song = SONGS[h % SONGS.length];
	if (kind === "unsynced") {
		return { kind: "unsynced", lines: song.map((text) => ({ atMs: null, text })), origin };
	}
	return { kind: "synced", lines: schedule(song, track.durationSecs, h), origin };
}

/**
 * Spread a song over the track: an intro gap at 0, lines weighted by length
 * (a long line takes longer to sing), breaks a few seconds long, and an outro
 * with no words.
 */
function schedule(song: string[], durationSecs: number, h: number): LyricLine[] {
	const introSecs = 9 + (h % 9);
	const outroSecs = Math.min(18, durationSecs * 0.08);
	const span = Math.max(durationSecs - introSecs - outroSecs, 30);
	const weight = (text: string) => (text === "" ? 6 : 1.8 + text.length * 0.07);
	const total = song.reduce((sum, text) => sum + weight(text), 0);

	const lines: LyricLine[] = [{ atMs: 0, text: "" }];
	let at = introSecs;
	for (const text of song) {
		lines.push({ atMs: Math.round(at * 1000), text });
		at += (weight(text) / total) * span;
	}
	lines.push({ atMs: Math.round(at * 1000), text: "" });
	return lines;
}

/** The line being sung at `positionMs`: the last one that started. -1 before the first. */
export function activeLineIndex(lines: LyricLine[], positionMs: number): number {
	let active = -1;
	for (let i = 0; i < lines.length; i++) {
		const at = lines[i].atMs;
		if (at === null) return -1;
		if (at <= positionMs) active = i;
		else break;
	}
	return active;
}

/**
 * How far through line `index` the song is, 0 to 1, estimated from this line's
 * start and the next one's (LRC has no word timing). The last line runs to
 * `durationMs`.
 */
export function lineProgress(lines: LyricLine[], index: number, positionMs: number, durationMs: number): number {
	const start = lines[index]?.atMs;
	if (start === null || start === undefined) return 0;
	const end = lines[index + 1]?.atMs ?? durationMs;
	if (end <= start) return 1;
	return Math.min(Math.max((positionMs - start) / (end - start), 0), 1);
}
