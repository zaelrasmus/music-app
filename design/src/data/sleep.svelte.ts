import { player } from "./player.svelte";

/**
 * A fake sleep timer, after the app's `src/lib/sleep.svelte.ts` (and its
 * backend): pause after so many minutes, at the end of this track, or (new,
 * L28) at the end of the queue.
 *
 * The app's backend owns the deadline and pauses; here this store does both,
 * on the wall clock like the app's (the countdown runs while paused too: a
 * timer that stops counting when the music does would never fire for someone
 * who paused and fell asleep). The two "end of" choices are not durations:
 * they wait for the fake player's natural end and pause there instead of
 * advancing (`player.endHook`). A skip or a seek moves that end, which is the
 * point.
 *
 * Soft ending (L28): over the last `FADE_SECS` the player's volume slides
 * down to nothing, then playback pauses and the volume comes back, so the
 * next play is not silent. A cancel, "+5 min" or a seek back out of the
 * window restores it at once. The fake has no audio, so the volume slider is
 * what shows the fade; the real one needs the core (REPLICATION.md).
 *
 * Not saved: a timer that survived a reload would pause a session that never
 * asked for it. `?sleep=15|end|queue` arms one for one visit, for screenshots.
 */

/** The app's choices, in minutes: a nap at the bottom, an album at the top. */
export const SLEEP_MINUTES = [5, 10, 15, 30, 45, 60, 90] as const;

/** How long the soft ending lasts. Long enough not to be noticed as a cut. */
export const FADE_SECS = 30;

/** What "+5 min" adds. */
export const EXTEND_MINUTES = 5;

export type SleepMode = "off" | "minutes" | "end-of-track" | "end-of-queue";

/** Fine enough for a fade that reads as smooth on the volume slider. */
const TICK_MS = 250;

class FakeSleep {
	mode = $state<SleepMode>("off");
	/** The minutes chosen, while `mode` is "minutes" ("+5 min" adds to it). */
	minutes = $state<number | null>(null);
	/** Whole seconds left, while `mode` is "minutes". */
	remainingSecs = $state(0);
	/** True during the soft ending. */
	fading = $state(false);

	#deadline = 0;
	#ticker: ReturnType<typeof setInterval> | null = null;
	/** The volume before the fade began; what comes back after it. */
	#fadeFrom: number | null = null;

	get armed(): boolean {
		return this.mode !== "off";
	}

	/** Seconds until playback stops, for every mode (0 when off). Reactive. */
	get secondsLeft(): number {
		switch (this.mode) {
			case "minutes":
				return this.remainingSecs;
			case "end-of-track":
				return Math.max(0, player.durationSecs - player.positionSecs);
			case "end-of-queue":
				return player.remainingSecs;
			default:
				return 0;
		}
	}

	setMinutes(minutes: number) {
		this.#arm("minutes");
		this.minutes = minutes;
		this.#deadline = Date.now() + minutes * 60_000;
		this.remainingSecs = minutes * 60;
	}

	setEndOfTrack() {
		this.#arm("end-of-track");
	}

	setEndOfQueue() {
		this.#arm("end-of-queue");
	}

	/** "+5 min": minutes mode only; lifts the timer out of a fade it was in. */
	extend(minutes: number = EXTEND_MINUTES) {
		if (this.mode !== "minutes") return;
		this.#deadline += minutes * 60_000;
		this.minutes = (this.minutes ?? 0) + minutes;
		this.#tick();
	}

	cancel() {
		this.#stop();
		this.#restore();
		this.mode = "off";
		this.minutes = null;
		this.remainingSecs = 0;
	}

	/** Called by the fake player when a track ends on its own: true pauses it there. */
	trackEnded(): boolean {
		const last = player.index >= player.queue.length - 1;
		if (this.mode === "end-of-track" || (this.mode === "end-of-queue" && last)) {
			this.cancel();
			return true;
		}
		return false;
	}

	#arm(mode: SleepMode) {
		// A new choice replaces the old one, fade included.
		this.cancel();
		this.mode = mode;
		this.#ticker = setInterval(() => this.#tick(), TICK_MS);
	}

	#tick() {
		// Exact seconds for the fade, whole seconds for the countdown.
		const left = this.mode === "minutes" ? Math.max(0, (this.#deadline - Date.now()) / 1000) : this.secondsLeft;
		if (this.mode === "minutes") {
			this.remainingSecs = Math.ceil(left);
			if (left <= 0) {
				player.pause();
				this.cancel();
				return;
			}
		}
		// The "end of" modes only move while playing; a paused fade holds its level.
		const counting = this.mode === "minutes" || player.playing;
		if (left <= FADE_SECS && counting) {
			if (this.#fadeFrom === null) this.#fadeFrom = player.volume;
			this.fading = true;
			player.volume = this.#fadeFrom * (left / FADE_SECS);
		} else if (left > FADE_SECS) {
			this.#restore();
		}
	}

	#restore() {
		if (this.#fadeFrom !== null) player.volume = this.#fadeFrom;
		this.#fadeFrom = null;
		this.fading = false;
	}

	#stop() {
		if (this.#ticker === null) return;
		clearInterval(this.#ticker);
		this.#ticker = null;
	}
}

/** `5:00`, or `0:07` (the app's); hours as `1:05:00`. */
export function formatCountdown(secs: number): string {
	const total = Math.max(0, Math.ceil(secs));
	const h = Math.floor(total / 3600);
	const m = Math.floor((total % 3600) / 60);
	const s = String(total % 60).padStart(2, "0");
	return h > 0 ? `${h}:${String(m).padStart(2, "0")}:${s}` : `${m}:${s}`;
}

export const sleep = new FakeSleep();

player.endHook = () => sleep.trackEnded();

// `?sleep=`: see the header.
{
	const value = new URLSearchParams(location.search).get("sleep");
	if (value === "end") sleep.setEndOfTrack();
	else if (value === "queue") sleep.setEndOfQueue();
	else if (value !== null && /^\d+$/.test(value) && Number(value) > 0) sleep.setMinutes(Number(value));
}

// A hot reload of this module must not leave the old countdown ticking or hooked.
import.meta.hot?.dispose(() => {
	sleep.cancel();
	player.endHook = null;
});
