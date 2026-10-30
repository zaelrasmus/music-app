import { SvelteSet } from "svelte/reactivity";

/**
 * Helpers local to direction 01 "Stage": the like state, token motion values
 * for JavaScript-driven animation, and the FLIP glide between the split
 * layout (lyrics, queue) and the centred one (visualizer).
 */

/** Liked track ids. Local to the lab: the app has no likes yet. */
export const liked = new SvelteSet<number>();

export function toggleLike(id: number) {
	if (liked.has(id)) liked.delete(id);
	else liked.add(id);
}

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

/** A token easing as a function, for scroll tweens and canvas motion. */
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
		for (const animation of el.getAnimations()) if (animation.id === "stage-flip") animation.cancel();
		if (options.reduced) {
			el.animate([{ opacity: 0 }, { opacity: 1 }], {
				duration: tokenDuration("base"),
				easing: tokenEasing("standard"),
				id: "stage-flip",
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
			id: "stage-flip",
		});
	}
}
