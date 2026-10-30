<script lang="ts">
	import { analyser, BINS } from "../../../data/analyser";
	import { coverSeed } from "../../../data/cover";
	import { paletteFor } from "../../../data/palette";
	import { player } from "../../../data/player.svelte";
	import { fitCanvas, onFrame, reducedMotion } from "../shared/motion.svelte";
	import RackPanel from "./RackPanel.svelte";
	import { formatHz, hzAt, xOfHz } from "./studio.svelte";

	/**
	 * Spectrum analyser: the analyser's 64 log-spaced bands as bars on a
	 * linear amplitude axis with a dB grid, peak-hold caps that hang and
	 * then fall, and a soft envelope behind the bars. Reduced motion adds
	 * heavier smoothing and slower caps.
	 */

	let { expanded, onToggle }: { expanded: boolean; onToggle: () => void } = $props();

	const DB_LINES = [0, -6, -12, -18];
	const FREQS = [60, 250, 1000, 4000, 12000];

	let canvas = $state<HTMLCanvasElement | null>(null);
	let readout = $state("—");
	const palette = $derived(paletteFor(player.track ? coverSeed(player.track) : ""));

	const level = new Float32Array(BINS);
	const peak = new Float32Array(BINS);
	const hold = new Float32Array(BINS);
	let sinceReadout = 0;

	onFrame((now, dt) => {
		if (!canvas) return;
		const fit = fitCanvas(canvas);
		if (!fit) return;
		const { ctx, width, height } = fit;
		const still = reducedMotion.current;
		const f = analyser.sample(now);

		let loudest = 0;
		for (let i = 0; i < BINS; i++) {
			level[i] += (f.bins[i] - level[i]) * Math.min(1, dt * (still ? 3.5 : 40));
			if (level[i] >= peak[i]) {
				peak[i] = level[i];
				hold[i] = still ? 1.2 : 0.7;
			} else if ((hold[i] -= dt) < 0) {
				peak[i] = Math.max(level[i], peak[i] - dt * (still ? 0.18 : 0.5));
			}
			if (level[i] > level[loudest]) loudest = i;
		}

		const padL = 34;
		const padR = 14;
		const padT = 14;
		const padB = 22;
		const w = Math.max(1, width - padL - padR);
		const h = Math.max(1, height - padT - padB);
		ctx.clearRect(0, 0, width, height);

		// dB grid on the linear amplitude axis.
		ctx.font = "10px ui-monospace, 'Cascadia Code', Consolas, monospace";
		ctx.textBaseline = "middle";
		ctx.textAlign = "right";
		for (const db of DB_LINES) {
			const y = Math.round(padT + h * (1 - Math.pow(10, db / 20))) + 0.5;
			ctx.fillStyle = db === 0 ? "oklch(1 0 0 / 0.14)" : "oklch(1 0 0 / 0.07)";
			ctx.fillRect(padL, y, w, 1);
			ctx.fillStyle = "oklch(0.63 0 0)";
			ctx.fillText(db === 0 ? "0 dB" : String(db), padL - 6, y);
		}

		// Frequency marks.
		ctx.textAlign = "center";
		ctx.textBaseline = "alphabetic";
		for (const hz of FREQS) {
			const x = Math.round(padL + xOfHz(hz) * w) + 0.5;
			ctx.fillStyle = "oklch(1 0 0 / 0.06)";
			ctx.fillRect(x, padT, 1, h);
			ctx.fillStyle = "oklch(0.63 0 0)";
			ctx.fillText(hz >= 1000 ? `${hz / 1000}k` : String(hz), x, height - 6);
		}

		const slot = w / BINS;
		const gap = slot > 7 ? 2 : 1;
		const bar = Math.max(1, slot - gap);

		// The envelope: a smooth glow behind the bars.
		const glow = ctx.createLinearGradient(0, padT, 0, padT + h);
		glow.addColorStop(0, palette.vividAlpha(0.24));
		glow.addColorStop(1, palette.vividAlpha(0));
		ctx.beginPath();
		ctx.moveTo(padL, padT + h);
		for (let i = 0; i < BINS; i++) {
			const x = padL + (i + 0.5) * slot;
			const y = padT + h * (1 - Math.min(1, level[i] * 1.06));
			if (i === 0) ctx.lineTo(padL, y);
			const nx = padL + (i + 1.5) * slot;
			const ny = padT + h * (1 - Math.min(1, level[Math.min(BINS - 1, i + 1)] * 1.06));
			ctx.quadraticCurveTo(x, y, (x + nx) / 2, (y + ny) / 2);
		}
		ctx.lineTo(padL + w, padT + h);
		ctx.closePath();
		ctx.fillStyle = glow;
		ctx.fill();

		const fill = ctx.createLinearGradient(0, padT + h, 0, padT);
		fill.addColorStop(0, palette.mid);
		fill.addColorStop(0.55, palette.vivid);
		fill.addColorStop(1, palette.vivid2);
		ctx.fillStyle = fill;
		for (let i = 0; i < BINS; i++) {
			const bh = Math.max(1, level[i] * h);
			ctx.fillRect(padL + i * slot + gap / 2, padT + h - bh, bar, bh);
		}

		ctx.fillStyle = "oklch(0.96 0 0 / 0.9)";
		for (let i = 0; i < BINS; i++) {
			if (peak[i] < 0.01) continue;
			ctx.fillRect(padL + i * slot + gap / 2, Math.round(padT + h - peak[i] * h) - 3, bar, 2);
		}

		sinceReadout += dt;
		if (sinceReadout > 0.25) {
			sinceReadout = 0;
			readout = level[loudest] > 0.02 ? `Peak ${formatHz(hzAt((loudest + 0.5) / BINS))}` : "—";
		}
	});
</script>

<RackPanel id="spectrum" title="Spectrum" meta="64 bands · 20 Hz – 20 kHz · peak hold" {readout} {expanded} {onToggle}>
	<canvas bind:this={canvas} class="absolute inset-0 h-full w-full" aria-hidden="true"></canvas>
</RackPanel>
