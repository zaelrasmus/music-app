import { SvelteMap, SvelteSet } from "svelte/reactivity";

/**
 * Helpers local to direction 04 "Mix": the like state, the per-track lyric
 * offset, the queue's "Ends at" clock, token motion values for
 * JavaScript-driven animation, and the FLIP glide between the split layout
 * (lyrics, queue) and the centred one (visualizer). Started as a copy of
 * Stage's helpers; nothing is imported from another direction.
 */

/** Liked track ids. Local to the lab: the app has no likes yet. */
export const liked = new SvelteSet<number>();

export function toggleLike(id: number) {
	if (liked.has(id)) liked.delete(id);
	else liked.add(id);
}

// ---- Idle -----------------------------------------------------------------

/**
 * Classes for chrome that fades when the viewer goes idle: a slow fade out
 * (2 × `duration-slow`) so it leaves quietly, a quicker one back in.
 * Asleep, it lets the pointer through; awake, it takes it back even inside a
 * `pointer-events-none` positioning wrapper.
 */
export function asleep(hidden: boolean): string {
	return hidden
		? "pointer-events-none opacity-0 transition-opacity duration-[calc(var(--transition-duration-slow)*2)] ease-standard"
		: "pointer-events-auto opacity-100 transition-opacity duration-slow ease-standard";
}

// ---- Lyric offset ---------------------------------------------------------

/**
 * Lyric offset per track id, in ms. The app stores `offsetMs` per track with
 * the LRC sign: positive means the lyrics run late and are pulled earlier,
 * so the lyric clock is `positionMs + offsetMs` and a line's audio time is
 * `atMs - offsetMs` (`src/lib/lyrics.svelte.ts`, `NUDGE_MS = 100`).
 */
export const lyricOffsets = new SvelteMap<number, number>();
export const OFFSET_STEP_MS = 100;
export const OFFSET_LIMIT_MS = 10_000;

export function offsetFor(trackId: number | null | undefined): number {
	return trackId == null ? 0 : (lyricOffsets.get(trackId) ?? 0);
}

export function nudgeOffset(trackId: number, direction: -1 | 1) {
	const next = offsetFor(trackId) + direction * OFFSET_STEP_MS;
	lyricOffsets.set(trackId, Math.max(-OFFSET_LIMIT_MS, Math.min(OFFSET_LIMIT_MS, next)));
}

/** "+0.2 s", "0.0 s", "−0.3 s" (a real minus sign). */
export function formatOffset(ms: number): string {
	if (ms === 0) return "0.0 s";
	return `${ms > 0 ? "+" : "\u2212"}${(Math.abs(ms) / 1000).toFixed(1)} s`;
}

// ---- Queue clock ----------------------------------------------------------

/** "1:15 AM". */
export function formatClock(date: Date): string {
	return date.toLocaleTimeString("en-US", { hour: "numeric", minute: "2-digit" });
}

/**
 * When the queue ends, `secs` from `now`: "at 1:15 AM", "tomorrow at
 * 5:20 PM", "in 3 days at 9:02 AM" (calendar days, not 24 h blocks).
 */
export function endsAt(now: number, secs: number): string {
	const end = new Date(now + secs * 1000);
	const days = Math.round((new Date(end).setHours(0, 0, 0, 0) - new Date(now).setHours(0, 0, 0, 0)) / 86_400_000);
	const day = days <= 0 ? "" : days === 1 ? "tomorrow " : `in ${days} days `;
	return `${day}at ${formatClock(end)}`;
}

// ---- Token motion values --------------------------------------------------

/** A CSS `cubic-bezier(...)` as a function of time, 0..1 to 0..1. */
export function cubicBezier(x1: number, y1: number, x2: number, y2: number): (x: number) => number {
	const cx = 3 * x1;
	const bx = 3 * (x2 - x1) - cx;
	const ax = 1 - cx - bx;
	const cy = 3 * y1;
	const by = 3 * (y2 - y1) - cy;
	const ay = 1 - cy - by;
	const sampleX = (t: number) => ((ax * t + bx) * t + cx) * t;
	const sampleY = (t: number) => ((ay * t + by) * t + cy) * t;
	return (x: number) => {
		if (x <= 0) return 0;
		if (x >= 1) return 1;
		// x(t) is monotonic for valid curves: bisection is exact enough and never diverges.
		let lo = 0;
		let hi = 1;
		for (let i = 0; i < 22; i++) {
			const mid = (lo + hi) / 2;
			if (sampleX(mid) < x) lo = mid;
			else hi = mid;
		}
		return sampleY((lo + hi) / 2);
	};
}

function rootVar(name: string): string {
	return getComputedStyle(document.documentElement).getPropertyValue(name).trim();
}

/** A token easing (`--ease-emphasized`) as its CSS string, with a fallback. */
export function tokenEasing(name: "standard" | "decelerate" | "accelerate" | "emphasized"): string {
	return rootVar(`--ease-${name}`) || "cubic-bezier(0.2, 0, 0, 1)";
}

/** A token easing as a function, for scroll tweens. */
export function tokenEasingFn(name: "standard" | "decelerate" | "accelerate" | "emphasized"): (x: number) => number {
	const match = tokenEasing(name).match(/cubic-bezier\(([^)]+)\)/);
	const [x1, y1, x2, y2] = match ? match[1].split(",").map(Number) : [0.2, 0, 0, 1];
	return cubicBezier(x1, y1, x2, y2);
}

/** A token duration (`--transition-duration-slow`) in milliseconds. */
export function tokenDuration(name: "control" | "quick" | "base" | "slow"): number {
	const value = parseFloat(rootVar(`--transition-duration-${name}`));
	return Number.isFinite(value) ? value : 200;
}

// ---- FLIP glide -----------------------------------------------------------

/**
 * FLIP for the layout switch. `flipSnapshot` records where every
 * `[data-flip]` element is drawn now (mid-animation included);
 * `flipPlay`, after the DOM changed, animates each one from there to its new
 * place. `data-flip="scale"` also scales (covers, the title);
 * `data-flip="size"` animates its width too (the seek bar, whose track must
 * not stretch); anything else only moves, measured by its centre so a width
 * change does not skew it.
 */
export type FlipSnapshot = Map<HTMLElement, DOMRect>;

export function flipSnapshot(root: HTMLElement): FlipSnapshot {
	const map: FlipSnapshot = new Map();
	for (const el of root.querySelectorAll<HTMLElement>("[data-flip]")) map.set(el, el.getBoundingClientRect());
	return map;
}

export function flipPlay(before: FlipSnapshot, options: { duration: number; easing: string; reduced: boolean }) {
	for (const [el, from] of before) {
		if (!el.isConnected) continue;
		for (const animation of el.getAnimations()) if (animation.id === "mix-flip") animation.cancel();
		if (options.reduced) {
			el.animate([{ opacity: 0 }, { opacity: 1 }], {
				duration: tokenDuration("base"),
				easing: tokenEasing("standard"),
				id: "mix-flip",
			});
			continue;
		}
		const to = el.getBoundingClientRect();
		if (to.width === 0 || to.height === 0) continue;
		const dx = from.left + from.width / 2 - (to.left + to.width / 2);
		const dy = from.top + from.height / 2 - (to.top + to.height / 2);
		const scale = el.dataset.flip === "scale" ? from.width / to.width : 1;
		const sized = el.dataset.flip === "size" && Math.abs(from.width - to.width) >= 0.5;
		if (Math.abs(dx) < 0.5 && Math.abs(dy) < 0.5 && Math.abs(scale - 1) < 0.005 && !sized) continue;
		const first: Keyframe = { transform: `translate(${dx}px, ${dy}px) scale(${scale})` };
		const last: Keyframe = { transform: "none" };
		if (sized) {
			first.width = `${from.width}px`;
			last.width = `${to.width}px`;
		}
		el.animate([first, last], {
			duration: options.duration,
			easing: options.easing,
			id: "mix-flip",
		});
	}
}
