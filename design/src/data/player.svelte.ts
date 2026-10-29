import { byId, library, type Track } from "./tracks";

/**
 * A fake player. One instance drives every screen (desktop, mini player,
 * phone), so they stay in sync the way the real app's windows do. Nothing
 * plays: the position ticks on a timer while "playing".
 */

export type Repeat = "off" | "all" | "one";

/** "Previous" restarts the track once it is this far in, like most players. */
const RESTART_AFTER_SECS = 3;
const TICK_MS = 250;

class FakePlayer {
	/** The list being played from, as track ids in display order. */
	queue = $state<number[]>(library.map((t) => t.id));
	/** Shown as "Next from …". */
	contextName = $state("your library");
	/** Position in `queue`; -1 when nothing is loaded. */
	index = $state(2);
	playing = $state(false);
	positionSecs = $state(47);
	shuffle = $state(false);
	repeat = $state<Repeat>("off");
	/** 0 to 1. */
	volume = $state(0.7);
	muted = $state(false);

	trackId = $derived<number | null>(this.index >= 0 ? (this.queue[this.index] ?? null) : null);
	track = $derived<Track | null>(this.trackId === null ? null : byId(this.trackId));
	durationSecs = $derived(this.track?.durationSecs ?? 0);
	/** 0 to 1, for progress bars. */
	progress = $derived(this.durationSecs > 0 ? Math.min(this.positionSecs / this.durationSecs, 1) : 0);
	/** The next few tracks, for a queue view. */
	upNext = $derived(this.queue.slice(this.index + 1, this.index + 21).map(byId));
	/** Tracks already played from this list, most recent first. */
	played = $derived(this.queue.slice(Math.max(0, this.index - 20), Math.max(0, this.index)).reverse().map(byId));
	/** Seconds left in this list: the rest of this track plus everything after it. */
	remainingSecs = $derived(
		this.queue.slice(this.index + 1).reduce((sum, id) => sum + byId(id).durationSecs, 0) +
			Math.max(this.durationSecs - this.positionSecs, 0),
	);

	#timer: ReturnType<typeof setInterval> | null = null;
	#lastTick = 0;

	isCurrent(id: number): boolean {
		return this.trackId === id;
	}

	/** Start `ids` at `index`, as clicking a row does. */
	playQueue(ids: number[], index: number, contextName = "your library") {
		this.queue = ids;
		this.contextName = contextName;
		this.#load(index);
		this.play();
	}

	play() {
		if (this.trackId === null) return;
		this.playing = true;
		this.#startTimer();
	}

	pause() {
		this.playing = false;
		this.#stopTimer();
	}

	togglePlayPause() {
		if (this.playing) this.pause();
		else this.play();
	}

	seek(secs: number) {
		this.positionSecs = Math.min(Math.max(secs, 0), this.durationSecs);
	}

	next() {
		if (this.queue.length === 0) return;
		if (this.shuffle && this.queue.length > 1) {
			let pick = this.index;
			while (pick === this.index) pick = Math.floor(Math.random() * this.queue.length);
			this.#load(pick);
			return;
		}
		if (this.index + 1 < this.queue.length) {
			this.#load(this.index + 1);
		} else if (this.repeat === "all") {
			this.#load(0);
		} else {
			// The end of the list: stop on the last track, as the app does.
			this.pause();
			this.positionSecs = 0;
		}
	}

	previous() {
		if (this.positionSecs > RESTART_AFTER_SECS || this.index <= 0) {
			this.positionSecs = 0;
			return;
		}
		this.#load(this.index - 1);
	}

	/** Play the queue entry at `index` (a click on a queue row). */
	jumpTo(index: number) {
		if (index < 0 || index >= this.queue.length) return;
		this.#load(index);
		this.play();
	}

	/** Remove the queue entry at `index`; never the one playing. */
	removeAt(index: number) {
		if (index === this.index || index < 0 || index >= this.queue.length) return;
		this.queue = this.queue.filter((_, i) => i !== index);
		if (index < this.index) this.index -= 1;
	}

	/** Move the entry at `from` to `to` (drag to reorder), keeping the playing track playing. */
	move(from: number, to: number) {
		if (from === to || from < 0 || to < 0 || from >= this.queue.length || to >= this.queue.length) return;
		const playing = this.trackId;
		const next = this.queue.filter((_, i) => i !== from);
		next.splice(to, 0, this.queue[from]);
		this.queue = next;
		if (playing !== null) this.index = next.indexOf(playing);
	}

	/** Put the entry at `index` right after the playing track. */
	playNext(index: number) {
		if (index <= this.index) return;
		this.move(index, this.index + 1);
	}

	/** Drop everything after the playing track. */
	clearUpNext() {
		this.queue = this.queue.slice(0, this.index + 1);
	}

	toggleShuffle() {
		this.shuffle = !this.shuffle;
	}

	/** Off, all, one: the app's order. */
	cycleRepeat() {
		this.repeat = this.repeat === "off" ? "all" : this.repeat === "all" ? "one" : "off";
	}

	setVolume(value: number) {
		this.volume = Math.min(Math.max(value, 0), 1);
		if (this.volume > 0) this.muted = false;
	}

	toggleMute() {
		this.muted = !this.muted;
	}

	#load(index: number) {
		this.index = index;
		this.positionSecs = 0;
	}

	#startTimer() {
		if (this.#timer !== null) return;
		this.#lastTick = performance.now();
		this.#timer = setInterval(() => this.#tick(), TICK_MS);
	}

	#stopTimer() {
		if (this.#timer === null) return;
		clearInterval(this.#timer);
		this.#timer = null;
	}

	#tick() {
		const now = performance.now();
		const elapsed = (now - this.#lastTick) / 1000;
		this.#lastTick = now;
		const next = this.positionSecs + elapsed;
		if (next < this.durationSecs) {
			this.positionSecs = next;
		} else if (this.repeat === "one") {
			this.positionSecs = 0;
		} else {
			this.next();
		}
	}
}

export const player = new FakePlayer();

// A hot reload of this module must not leave the old timer ticking.
import.meta.hot?.dispose(() => player.pause());
