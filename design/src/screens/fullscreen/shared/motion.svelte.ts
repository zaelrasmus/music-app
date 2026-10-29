import { onDestroy } from "svelte";
import { MediaQuery } from "svelte/reactivity";

/**
 * Small helpers every fullscreen direction shares: an animation-frame loop,
 * the reduced-motion preference, and an idle watcher for chrome that hides.
 */

/** True when the OS asks for less motion. Reactive. */
export const reducedMotion = new MediaQuery("(prefers-reduced-motion: reduce)");

/**
 * Call `draw(now, dt)` on every animation frame while the component lives.
 * Call during component initialisation. `dt` is in seconds, capped at 0.1.
 */
export function onFrame(draw: (now: number, dt: number) => void) {
	let handle = 0;
	let last = 0;
	const loop = (now: number) => {
		const dt = last === 0 ? 1 / 60 : Math.min((now - last) / 1000, 0.1);
		last = now;
		draw(now, dt);
		handle = requestAnimationFrame(loop);
	};
	handle = requestAnimationFrame(loop);
	onDestroy(() => cancelAnimationFrame(handle));
}

/**
 * Size a canvas to its CSS box at the device pixel ratio and return its 2D
 * context scaled so drawing uses CSS pixels. Call at the start of each frame;
 * it only reallocates when the box changes.
 */
export function fitCanvas(canvas: HTMLCanvasElement): { ctx: CanvasRenderingContext2D; width: number; height: number } | null {
	const ctx = canvas.getContext("2d");
	if (!ctx) return null;
	const ratio = Math.min(window.devicePixelRatio || 1, 2);
	const width = canvas.clientWidth;
	const height = canvas.clientHeight;
	const w = Math.max(1, Math.round(width * ratio));
	const h = Math.max(1, Math.round(height * ratio));
	if (canvas.width !== w || canvas.height !== h) {
		canvas.width = w;
		canvas.height = h;
	}
	ctx.setTransform(ratio, 0, 0, ratio, 0, 0);
	return { ctx, width, height };
}

/**
 * `idle` turns true after `ms` without pointer movement, a key or a wheel
 * inside the fullscreen player, and false on the next one. Used for chrome that
 * hides while you watch. Never idle while a control inside has focus from the
 * keyboard or the pointer is over an element marked `data-keep-awake`.
 */
export class Idle {
	idle = $state(false);
	#timer: ReturnType<typeof setTimeout> | null = null;
	#ms: number;
	#hold = false;

	constructor(ms = 2600) {
		this.#ms = ms;
	}

	/** Bind to the root: `onpointermove={idle.poke}` and the like. */
	poke = (event?: Event) => {
		const target = event?.target as HTMLElement | null;
		this.#hold = Boolean(target?.closest?.("[data-keep-awake]"));
		this.idle = false;
		if (this.#timer !== null) clearTimeout(this.#timer);
		if (this.#hold) return;
		this.#timer = setTimeout(() => (this.idle = true), this.#ms);
	};

	stop() {
		if (this.#timer !== null) clearTimeout(this.#timer);
		this.#timer = null;
		this.idle = false;
	}
}
