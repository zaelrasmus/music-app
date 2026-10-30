<script lang="ts">
	import { analyser, WAVEFORM_SAMPLES } from "../../../data/analyser";
	import { coverSeed } from "../../../data/cover";
	import { paletteFor } from "../../../data/palette";
	import { player } from "../../../data/player.svelte";
	import { fitCanvas, onFrame, reducedMotion } from "../shared/motion.svelte";
	import RackPanel from "./RackPanel.svelte";

	/**
	 * Oscilloscope: the waveform on a graticule, triggered on a rising zero
	 * crossing so it stands still like a real scope, drawn into a phosphor
	 * layer that fades instead of clearing (persistence). Reduced motion
	 * redraws the trace a few times a second and lets the phosphor blend
	 * between them.
	 */

	let { expanded, onToggle }: { expanded: boolean; onToggle: () => void } = $props();

	const WINDOW = 256;
	let canvas = $state<HTMLCanvasElement | null>(null);
	let readout = $state("—");
	const palette = $derived(paletteFor(player.track ? coverSeed(player.track) : ""));

	const trail = document.createElement("canvas");
	const trace = new Float32Array(WINDOW);
	let sinceTrace = 1;
	let sinceReadout = 0;

	onFrame((now, dt) => {
		if (!canvas) return;
		const fit = fitCanvas(canvas);
		if (!fit) return;
		const { ctx, width, height } = fit;
		const still = reducedMotion.current;
		const f = analyser.sample(now);

		if (trail.width !== canvas.width || trail.height !== canvas.height) {
			trail.width = canvas.width;
			trail.height = canvas.height;
		}
		const tctx = trail.getContext("2d");
		if (!tctx) return;
		const ratio = canvas.width / Math.max(1, width);
		tctx.setTransform(ratio, 0, 0, ratio, 0, 0);

		// Trigger: the first rising zero crossing in the first half.
		sinceTrace += dt;
		const fresh = !still || sinceTrace > 0.18;
		if (fresh) {
			sinceTrace = 0;
			let start = 0;
			for (let s = 1; s < WAVEFORM_SAMPLES - WINDOW; s++) {
				if (f.waveform[s - 1] < 0 && f.waveform[s] >= 0) {
					start = s;
					break;
				}
			}
			for (let s = 0; s < WINDOW; s++) trace[s] = f.waveform[start + s];
		}

		// Phosphor: fade what is there, then draw the new trace on top.
		tctx.globalCompositeOperation = "destination-out";
		tctx.fillStyle = `oklch(0 0 0 / ${still ? 0.08 : 0.26})`;
		tctx.fillRect(0, 0, width, height);
		tctx.globalCompositeOperation = "source-over";

		const padX = 12;
		const padY = 12;
		const w = width - padX * 2;
		const h = height - padY * 2;
		const mid = padY + h / 2;
		const amp = h * 0.44;

		if (fresh) {
			tctx.save();
			tctx.lineWidth = 1.6;
			tctx.lineJoin = "round";
			tctx.strokeStyle = palette.vivid;
			tctx.shadowColor = palette.vividAlpha(0.8);
			tctx.shadowBlur = 8;
			tctx.beginPath();
			for (let s = 0; s < WINDOW; s++) {
				const x = padX + (s / (WINDOW - 1)) * w;
				const y = mid - trace[s] * amp;
				if (s === 0) tctx.moveTo(x, y);
				else tctx.lineTo(x, y);
			}
			tctx.stroke();
			tctx.restore();
		}

		ctx.clearRect(0, 0, width, height);
		// Graticule: 10 x 8 divisions, a centre cross with minor ticks.
		ctx.fillStyle = "oklch(1 0 0 / 0.05)";
		for (let i = 0; i <= 10; i++) ctx.fillRect(Math.round(padX + (i / 10) * w), padY, 1, h);
		for (let j = 0; j <= 8; j++) ctx.fillRect(padX, Math.round(padY + (j / 8) * h), w, 1);
		ctx.fillStyle = "oklch(1 0 0 / 0.14)";
		ctx.fillRect(padX, Math.round(mid), w, 1);
		ctx.fillRect(Math.round(padX + w / 2), padY, 1, h);
		for (let i = 0; i <= 50; i++) ctx.fillRect(Math.round(padX + (i / 50) * w), Math.round(mid) - 2, 1, 5);
		for (let j = 0; j <= 40; j++) ctx.fillRect(Math.round(padX + w / 2) - 2, Math.round(padY + (j / 40) * h), 5, 1);

		ctx.drawImage(trail, 0, 0, width, height);

		sinceReadout += dt;
		if (sinceReadout > 0.25) {
			sinceReadout = 0;
			let lo = 0;
			let hi = 0;
			for (let s = 0; s < WINDOW; s++) {
				lo = Math.min(lo, trace[s]);
				hi = Math.max(hi, trace[s]);
			}
			readout = `Vpp ${(hi - lo).toFixed(2)}`;
		}
	});
</script>

<RackPanel id="scope" title="Scope" meta="Trig ↑ 0 · 256 smp" {readout} {expanded} {onToggle}>
	<canvas bind:this={canvas} class="absolute inset-0 h-full w-full" aria-hidden="true"></canvas>
</RackPanel>
