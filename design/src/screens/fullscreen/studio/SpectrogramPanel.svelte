<script lang="ts">
	import { analyser, BINS } from "../../../data/analyser";
	import { coverSeed } from "../../../data/cover";
	import { paletteFor } from "../../../data/palette";
	import { player } from "../../../data/player.svelte";
	import { fitCanvas, onFrame, reducedMotion } from "../shared/motion.svelte";
	import RackPanel from "./RackPanel.svelte";
	import { paletteRamp, xOfHz } from "./studio.svelte";

	/**
	 * Spectrogram: a waterfall of the bands over the last seconds, low
	 * frequencies at the bottom, now on the right, coloured through a map
	 * built from the cover palette. The history is a small offscreen
	 * buffer (one column per step, one row per band) scaled up smoothly.
	 * It scrolls at a speed times `active`, so a pause slows it to a stop
	 * like a tape; reduced motion scrolls three times slower.
	 */

	let { expanded, onToggle }: { expanded: boolean; onToggle: () => void } = $props();

	const COLUMNS = 240;
	const FREQS = [60, 250, 1000, 4000, 12000];

	let canvas = $state<HTMLCanvasElement | null>(null);
	const palette = $derived(paletteFor(player.track ? coverSeed(player.track) : ""));
	const ramp = $derived(paletteRamp(palette));
	/** Seconds the waterfall holds; longer when motion is reduced (it scrolls slower). */
	let span = $state(5);

	const buffer = document.createElement("canvas");
	buffer.width = COLUMNS;
	buffer.height = BINS;
	const bctx = buffer.getContext("2d");
	const column = new ImageData(1, BINS);
	let pending = 0;

	onFrame((now, dt) => {
		if (!canvas || !bctx) return;
		const fit = fitCanvas(canvas);
		if (!fit) return;
		const { ctx, width, height } = fit;
		const f = analyser.sample(now);
		const still = reducedMotion.current;
		const rate = still ? 16 : 48;
		if (Math.round(COLUMNS / rate) !== span) span = Math.round(COLUMNS / rate);

		pending += dt * rate * f.active;
		while (pending >= 1) {
			pending -= 1;
			bctx.globalCompositeOperation = "copy";
			bctx.drawImage(buffer, -1, 0);
			bctx.globalCompositeOperation = "source-over";
			for (let i = 0; i < BINS; i++) {
				const v = Math.min(1, Math.pow(f.bins[i], 0.75) * 1.05);
				const k = Math.min(255, Math.floor(v * 255)) * 4;
				const o = (BINS - 1 - i) * 4;
				column.data[o] = ramp[k];
				column.data[o + 1] = ramp[k + 1];
				column.data[o + 2] = ramp[k + 2];
				column.data[o + 3] = ramp[k + 3];
			}
			bctx.putImageData(column, COLUMNS - 1, 0);
		}

		const padL = 34;
		const padR = 14;
		const padT = 12;
		const padB = 22;
		const w = Math.max(1, width - padL - padR);
		const h = Math.max(1, height - padT - padB);
		ctx.clearRect(0, 0, width, height);
		ctx.imageSmoothingEnabled = true;
		ctx.imageSmoothingQuality = "high";
		ctx.drawImage(buffer, padL, padT, w, h);

		ctx.font = "10px ui-monospace, 'Cascadia Code', Consolas, monospace";
		ctx.textAlign = "right";
		ctx.textBaseline = "middle";
		let lastLabel = Infinity;
		for (const hz of FREQS) {
			const y = Math.round(padT + h * (1 - xOfHz(hz))) + 0.5;
			ctx.fillStyle = "oklch(1 0 0 / 0.08)";
			ctx.fillRect(padL, y, w, 1);
			if (lastLabel - y < 12) continue;
			ctx.fillStyle = "oklch(0.63 0 0)";
			ctx.fillText(hz >= 1000 ? `${hz / 1000}k` : String(hz), padL - 6, y);
			lastLabel = y;
		}

		// Time axis: one mark per second, now on the right.
		ctx.textAlign = "center";
		ctx.textBaseline = "alphabetic";
		for (let s = 0; s <= span; s++) {
			const x = Math.round(padL + w - (s / span) * w) + 0.5;
			ctx.fillStyle = "oklch(1 0 0 / 0.14)";
			ctx.fillRect(x, padT + h, 1, 4);
			if (s === 0 || s === span || (span > 6 && s % 5 === 0) || (span <= 6 && s % 1 === 0)) {
				ctx.fillStyle = "oklch(0.63 0 0)";
				ctx.fillText(s === 0 ? "now" : `−${s} s`, Math.min(Math.max(x, padL + 14), padL + w - 12), height - 6);
			}
		}
	});
</script>

<RackPanel id="spectrogram" title="Spectrogram" meta="Waterfall · cover colour map" readout="{span} s" {expanded} {onToggle}>
	<canvas bind:this={canvas} class="absolute inset-0 h-full w-full" aria-hidden="true"></canvas>
</RackPanel>
