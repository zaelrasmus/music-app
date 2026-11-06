import type { LyricsCandidate } from "../../../../data/lyrics";
import { player } from "../../../../data/player.svelte";

/**
 * The Lyrics tab's tools, kept outside the component so a tab switch does not
 * forget them: the offset and the picked lyrics per track, the romanised
 * choice, and which track the picker or a manual scroll belongs to. In memory
 * only; the app stores offset and pick per track in its database.
 *
 * Keyed by track id, so a track change resets "picker open" and "not
 * following" on its own (the app's `load` does the same), while an offset or
 * a pick is still there when the song comes round again.
 *
 * Lab-only URL parameters, for screenshots:
 * - `?lyricsTrack=<id>` plays that track if it is in the queue (9992 is the
 *   first with romanised lyrics, see `hasRomanised` in `data/lyrics.ts`).
 * - `?lyricsPicker=1` opens "Which one is this?" on the playing track.
 * - `?lyricsRomanised=1` starts on the romanised lines.
 */

/** One press of the stepper or of `[` `]`, as the app's `NUDGE_MS`. */
export const NUDGE_MS = 100;
/** The app's backend clamps too; ten seconds is far past any real intro card. */
const MAX_OFFSET_MS = 10_000;

const params = new URLSearchParams(location.search);

const forced = Number(params.get("lyricsTrack"));
if (params.has("lyricsTrack") && Number.isInteger(forced)) {
	const index = player.queue.indexOf(forced);
	if (index >= 0) player.index = index;
}

class LyricsTools {
	/**
	 * Positive pulls the lyrics earlier: the LRC `[offset:]` sign, as in the
	 * app, so `[` (earlier) adds and `]` (later) subtracts.
	 */
	#offsets = $state<Record<number, number>>({});
	#picked = $state<Record<number, LyricsCandidate>>({});

	/** Per session, as the app's `romaji`: whoever needs it for one song needs it for the next. */
	romanised = $state(params.get("lyricsRomanised") === "1");

	/** The track the picker is open over; any other track means closed. */
	#pickerFor = $state<number | null>(params.get("lyricsPicker") === "1" ? player.trackId : null);
	/** The track a manual scroll stopped following on. */
	#pausedFor = $state<number | null>(null);

	offset(trackId: number): number {
		return this.#offsets[trackId] ?? 0;
	}

	nudge(trackId: number, direction: 1 | -1) {
		const next = this.offset(trackId) + direction * NUDGE_MS;
		this.#offsets[trackId] = Math.min(Math.max(next, -MAX_OFFSET_MS), MAX_OFFSET_MS);
	}

	resetOffset(trackId: number) {
		this.#offsets[trackId] = 0;
	}

	picked(trackId: number): LyricsCandidate | undefined {
		return this.#picked[trackId];
	}

	get pickerOpen(): boolean {
		return this.#pickerFor !== null && this.#pickerFor === player.trackId;
	}

	openPicker() {
		this.#pickerFor = player.trackId;
	}

	closePicker() {
		this.#pickerFor = null;
	}

	/** Takes your word for which row is right, and goes back to the lyrics. */
	pick(trackId: number, candidate: LyricsCandidate) {
		this.#picked[trackId] = candidate;
		this.#pickerFor = null;
		this.resumeFollowing();
	}

	get following(): boolean {
		return this.#pausedFor === null || this.#pausedFor !== player.trackId;
	}

	/** The user took the wheel: stop moving the view under them until they ask. */
	scrolledManually() {
		this.#pausedFor = player.trackId;
	}

	resumeFollowing() {
		this.#pausedFor = null;
	}
}

export const lyricsTools = new LyricsTools();
