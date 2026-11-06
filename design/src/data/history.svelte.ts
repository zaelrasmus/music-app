import { player } from "./player.svelte";
import { byId, library } from "./tracks";

/**
 * The lab's library-wide listening history (S39d): every play across the
 * app, newest first, not this queue's own past. Library songs by id, and
 * songs streamed from YouTube or SoundCloud that were never saved (title,
 * artist and provider only, since they have no library row).
 *
 * Why: the panel's "Recently played" is now the whole history (no cap, no
 * "See all" page), so it has to hold what the user actually heard,
 * streamed songs included. The real core does not record that yet: it must
 * record every play, streamed or not, before the app can show this
 * (`odd/later.md`, "Queue history is library-wide").
 *
 * Fake and deterministic: about 120 plays over the last ten days, laid out
 * from the load time so the day groups always read the same. The player's
 * own played tracks (`player.played`) are prepended live, timed back from
 * now, so playing in the lab adds to "Today". `clear()` hides everything
 * up to now (`undoClear()` brings it back); `saveToLibrary()` only marks a
 * streamed entry saved, nothing is added to the library.
 */

export type Provider = "YouTube" | "SoundCloud";

export type LibraryPlay = { kind: "library"; key: string; playedAt: number; trackId: number };
export type StreamPlay = {
	kind: "stream";
	key: string;
	playedAt: number;
	title: string;
	artist: string;
	provider: Provider;
	durationSecs: number;
	/** Lab only: "Save to library" was chosen. */
	saved: boolean;
};
export type HistoryEntry = LibraryPlay | StreamPlay;

export type DayGroup = "Today" | "Yesterday" | "This week" | "Earlier";
export const DAY_GROUPS: readonly DayGroup[] = ["Today", "Yesterday", "This week", "Earlier"];

const STREAMED: { title: string; artist: string; provider: Provider; durationSecs: number }[] = [
	{ title: "Night Drive (Live at KEXP)", artist: "Juniper Coast", provider: "YouTube", durationSecs: 312 },
	{ title: "Paper Planes, Slowed", artist: "lofi archive", provider: "YouTube", durationSecs: 248 },
	{ title: "Basement Session #14", artist: "Odalys", provider: "SoundCloud", durationSecs: 401 },
	{ title: "Afterhours Edit", artist: "Mount Kelso", provider: "SoundCloud", durationSecs: 286 },
	{ title: "Rain on Tin (demo)", artist: "Wren & Ash", provider: "SoundCloud", durationSecs: 197 },
	{ title: "Echo Chamber (Official Video)", artist: "Halcyon Drift", provider: "YouTube", durationSecs: 233 },
	{ title: "Sunday Tape", artist: "Bruno Lys", provider: "SoundCloud", durationSecs: 342 },
	{ title: "Weightless (Acoustic)", artist: "Mira Solenne", provider: "YouTube", durationSecs: 219 },
	{ title: "Tiny Desk Concert", artist: "The Fenwicks", provider: "YouTube", durationSecs: 905 },
	{ title: "Coldwater Remix", artist: "dvsk", provider: "SoundCloud", durationSecs: 274 },
];

/** Plays per day, today first: 120 in all. */
const PER_DAY = [6, 14, 12, 9, 15, 11, 13, 10, 16, 14];

const DAY_MS = 86_400_000;

/** A small integer hash, so the same index always picks the same song. */
function pick(ix: number, salt: number): number {
	let h = Math.imul(ix + 1, 2_654_435_761) ^ Math.imul(salt + 7, 40_503);
	h ^= h >>> 15;
	h = Math.imul(h, 0x2c1b3c6d);
	h ^= h >>> 12;
	return h >>> 0;
}

function startOfDay(ms: number): number {
	const d = new Date(ms);
	d.setHours(0, 0, 0, 0);
	return d.getTime();
}

/** One listening session a day, its last play ending before `endAt`. */
function generate(now: number): HistoryEntry[] {
	const entries: HistoryEntry[] = [];
	let ix = 0;
	let last = -1;
	PER_DAY.forEach((count, day) => {
		// Today's session ends two hours ago (room for the live plays); past days end in the evening.
		const end = day === 0 ? now - 2 * 3_600_000 : startOfDay(now) - (day - 1) * DAY_MS - (2 + (pick(day, 9) % 4)) * 3_600_000;
		let at = end;
		for (let n = 0; n < count; n++, ix++) {
			const streamed = pick(ix, 1) % 4 === 0;
			if (streamed) {
				const song = STREAMED[pick(ix, 2) % STREAMED.length];
				entries.push({ kind: "stream", key: `h${ix}`, playedAt: at, saved: false, ...song });
				at -= song.durationSecs * 1000;
			} else {
				// Never the same song twice in a row.
				let slot = pick(ix, 3) % library.length;
				if (library[slot].id === last) slot = (slot + 1) % library.length;
				const track = library[slot];
				last = track.id;
				entries.push({ kind: "library", key: `h${ix}`, playedAt: at, trackId: track.id });
				at -= track.durationSecs * 1000;
			}
		}
	});
	return entries;
}

/** Which heading a play sits under, by calendar day. */
export function dayGroup(playedAt: number, now = Date.now()): DayGroup {
	const days = Math.round((startOfDay(now) - startOfDay(playedAt)) / DAY_MS);
	return days <= 0 ? "Today" : days === 1 ? "Yesterday" : days < 7 ? "This week" : "Earlier";
}

export function entryTitle(entry: HistoryEntry): string {
	return entry.kind === "library" ? byId(entry.trackId).title : entry.title;
}

export function entryArtist(entry: HistoryEntry): string {
	return entry.kind === "library" ? byId(entry.trackId).artist : entry.artist;
}

/** Where `clear()` drew the line in the live queue: its positions before `index` stay hidden. */
type ClearMark = { queue: number[]; index: number };

class ListeningHistory {
	#past = $state<HistoryEntry[]>(generate(Date.now()));
	#cleared = $state(false);
	#mark = $state<ClearMark | null>(null);

	/** True right after `clear()`, until `undoClear()`; the view's Undo strip reads it. */
	get cleared(): boolean {
		return this.#cleared;
	}

	/**
	 * The player's played tracks as "Today" plays, timed back from now by
	 * duration. `played` is newest first: entry i is queue position index - 1 - i.
	 */
	#live = $derived.by((): (LibraryPlay & { queueIndex: number })[] => {
		let at = Date.now() - player.positionSecs * 1000;
		const mark = this.#mark;
		return player.played
			.map((track, i) => {
				at -= track.durationSecs * 1000;
				return { kind: "library" as const, key: `live-${player.index - 1 - i}-${track.id}`, playedAt: at, trackId: track.id, queueIndex: player.index - 1 - i };
			})
			.filter((entry) => !mark || mark.queue !== player.queue || entry.queueIndex >= mark.index);
	});

	/** Every play shown, newest first. Live entries carry their queue position for `jumpTo`. */
	entries = $derived<(HistoryEntry & { queueIndex?: number })[]>(
		this.#cleared ? this.#live : [...this.#live, ...this.#past],
	);

	/** Hide every play so far. The past is kept for `undoClear()`; the lab has nothing to delete. */
	clear() {
		this.#cleared = true;
		this.#mark = { queue: player.queue, index: player.index };
	}

	undoClear() {
		this.#cleared = false;
		this.#mark = null;
	}

	/** Lab only: marks a streamed play saved; the library itself does not change. */
	saveToLibrary(entry: HistoryEntry) {
		if (entry.kind !== "stream") return;
		const found = this.#past.find((e) => e.key === entry.key);
		if (found?.kind === "stream") found.saved = true;
	}
}

export const history = new ListeningHistory();
