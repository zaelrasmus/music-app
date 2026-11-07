<script lang="ts">
	import { analyser, BINS } from "../../../data/analyser";
	import { fitCanvas, onFrame, reducedMotion } from "../../fullscreen/shared/motion.svelte";
	import { adaptive } from "../adaptive.svelte";
	import { playerBar } from "../player-bar/player-bar.svelte";

	/**
	 * Soft spectrum bars behind a place outside the player bar (S25, S26):
	 * the playing track row and the playing source's sidebar row. The same look and rules as
	 * the player bar's `RhythmBackdrop`, on purpose: one rhythm language
	 * across the window. The player bar keeps its own copy, tuned to its
	 * fixed 48 bars; this one takes what differs per place as props.
	 *
	 * - Monochrome (S2): the foreground read from the theme on each frame, at
	 *   `subtle` / `strong` alpha as the player bar's "Rhythm" switch says
	 *   (`playerBar.rhythm`, S25d). Off mounts nothing. With adaptive colour
	 *   on the playing bars (S45b) the colour is `--adaptive` instead, at
	 *   `adaptive.backdropGain` times the alpha so the hue shows: both places
	 *   this draws in are the playing source's.
	 * - One bar per `pitch` px of the measured width, `minBars` to `maxBars`,
	 *   so a narrow place gets fewer bars rather than thinner ones. Each bar
	 *   averages the analyser bands under it, highs lifted (the feed's treble
	 *   is far quieter than its bass).
	 * - Fast up, slower down, times the feed's `active`: flat on pause, and no
	 *   redrawing once flat.
	 * - At most `max` of the canvas height, rising from its bottom edge; a
	 *   vertical mask in the player bar's proportions fades their tops.
	 * - Never behind text you read: every `[data-rhythm-quiet]` inside
	 *   `quiet` (default: the canvas's parent) erases the bars to 20% in its
	 *   column, with soft sides. Measured from the text itself, not the box,
	 *   so a `flex-1` label only clears the words; a column clipped out of
	 *   the canvas (a label cut off by the rail) clears nothing.
	 * - Nothing with reduced motion or while the window is hidden.
	 *
	 * The caller positions it with `class` (inside a stacking context with
	 * no background between it and the content, at `-z-10`), so it paints
	 * over the place's own fill and under every control. It never takes the
	 * pointer.
	 */

	interface Props {
		/** Positioning and size; the canvas fills what this gives it. */
		class?: string;
		/** A fixed height in px, when the class does not set one. */
		height?: number;
		/** About one bar per this many px of the measured width. */
		pitch: number;
		minBars?: number;
		maxBars?: number;
		/** The tallest a bar may get, as a share of the canvas height. */
		max: number;
		/** Alpha for Subtle and Strong. */
		subtle?: number;
		strong?: number;
		/** Where to look for `[data-rhythm-quiet]`; the canvas's parent by default. */
		quiet?: HTMLElement | null;
	}

	let { class: className = "", height, pitch, minBars = 4, maxBars = 96, max, subtle = 0.09, strong = 0.16, quiet = null }: Props = $props();

	const GAP = 3;
	const RADIUS = 4;
	/** How much of the bars is erased behind text, and the soft edge either side, px. */
	const QUIET = 0.8;
	const FEATHER = 16;

	const strength = $derived(playerBar.rhythm === "strong" ? strong : subtle);
	/** The player bar's mask (solid to 20%, clear at 58% for a 55% max) scaled to this `max`. */
	const mask = $derived(
		`linear-gradient(to top, black 0%, black ${Math.round(max * 36)}%, transparent ${Math.min(100, Math.round(max * 105))}%)`,
	);

	let canvas = $state<HTMLCanvasElement | null>(null);
	/** Sized when the bar count is known; reallocated only if it grows past it. */
	let level = new Float32Array(0);
	/** True once a flat frame is on the canvas, so a paused place stops redrawing. */
	let flat = false;
	const range = typeof document === "undefined" ? null : document.createRange();

	onFrame((now, dt) => {
		if (!canvas || document.hidden) return;
		if (reducedMotion.current) {
			if (!flat) {
				const fit = fitCanvas(canvas);
				fit?.ctx.clearRect(0, 0, fit.width, fit.height);
				level.fill(0);
				flat = true;
			}
			return;
		}

		const bars = Math.min(maxBars, Math.max(minBars, Math.round(canvas.clientWidth / pitch)));
		if (level.length !== bars) {
			// A resize changes the count; the old levels no longer line up, start low.
			level = new Float32Array(bars);
			flat = false;
		}

		const f = analyser.sample(now);
		let loudest = 0;
		for (let i = 0; i < bars; i++) {
			const from = Math.floor((i * BINS) / bars);
			const to = Math.max(from + 1, Math.floor(((i + 1) * BINS) / bars));
			let sum = 0;
			for (let b = from; b < to; b++) sum += f.bins[b];
			const x = bars > 1 ? i / (bars - 1) : 0;
			const target = Math.min(1, (sum / (to - from)) * (1 + 1.4 * x)) * f.active;
			level[i] += (target - level[i]) * Math.min(1, dt * (target > level[i] ? 18 : 4));
			loudest = Math.max(loudest, level[i]);
		}
		if (loudest < 0.002 && flat) return;

		const fit = fitCanvas(canvas);
		if (!fit) return;
		const { ctx, width, height } = fit;
		ctx.clearRect(0, 0, width, height);
		flat = loudest < 0.002;
		if (flat) return;

		const style = getComputedStyle(canvas);
		const accent = adaptive.on("playingBars") && style.getPropertyValue("--adaptive").trim();
		ctx.fillStyle = accent || style.getPropertyValue("--foreground").trim() || "white";
		ctx.globalAlpha = accent ? strength * adaptive.backdropGain : strength;
		const step = width / bars;
		const bar = Math.max(1, step - GAP);
		const top = height * max;
		ctx.beginPath();
		for (let i = 0; i < bars; i++) {
			const h = level[i] * top;
			if (h < 0.5) continue;
			// Rounded tops only; the foot runs into the place's bottom edge.
			const r = Math.min(RADIUS, h, bar / 2);
			ctx.roundRect(i * step + GAP / 2, height - h, bar, h, [r, r, 0, 0]);
		}
		ctx.fill();

		ctx.globalCompositeOperation = "destination-out";
		const origin = canvas.getBoundingClientRect();
		for (const el of (quiet ?? canvas.parentElement)?.querySelectorAll("[data-rhythm-quiet]") ?? []) {
			const box = el.getBoundingClientRect();
			if (box.width === 0) continue;
			// The words, not the box: a truncated label's text runs past it, so take the overlap.
			range?.selectNodeContents(el);
			const text = range?.getBoundingClientRect();
			const textLeft = text && text.width > 0 ? Math.max(box.left, text.left) : box.left;
			const textRight = text && text.width > 0 ? Math.min(box.right, text.right) : box.right;
			// Only what is visible on this canvas; a label clipped away clears nothing.
			const seenLeft = Math.max(textLeft, origin.left);
			const seenRight = Math.min(textRight, origin.right);
			if (seenRight <= seenLeft) continue;
			const left = seenLeft - origin.left - FEATHER;
			const right = seenRight - origin.left + FEATHER;
			const fade = ctx.createLinearGradient(left, 0, right, 0);
			const edge = Math.min(0.5, FEATHER / (right - left));
			fade.addColorStop(0, "rgba(0,0,0,0)");
			fade.addColorStop(edge, "black");
			fade.addColorStop(1 - edge, "black");
			fade.addColorStop(1, "rgba(0,0,0,0)");
			ctx.globalAlpha = QUIET;
			ctx.fillStyle = fade;
			ctx.fillRect(left, 0, right - left, height);
		}
		ctx.globalCompositeOperation = "source-over";
		ctx.globalAlpha = 1;
	});
</script>

{#if playerBar.rhythm !== "off"}
	<canvas
		bind:this={canvas}
		class="pointer-events-none {className}"
		style:height={height === undefined ? undefined : `${height}px`}
		style:mask-image={mask}
		aria-hidden="true"
	></canvas>
{/if}
