<script lang="ts">
	import { analyser } from "../../../data/analyser";
	import { coverSeed } from "../../../data/cover";
	import { paletteFor } from "../../../data/palette";
	import { player } from "../../../data/player.svelte";
	import { fitCanvas, onFrame, reducedMotion } from "../shared/motion.svelte";
	import RackPanel from "./RackPanel.svelte";
	import { toDb } from "./studio.svelte";

	/**
	 * Stereo meters: L and R as segmented LED ladders on a dB scale
	 * (-48 to 0), the hot end in a lighter tint, a peak-hold line that hangs
	 * for a moment and falls, and the held peak in figures over each bar.
	 */

	let { expanded, onToggle }: { expanded: boolean; onToggle: () => void } = $props();

	const FLOOR = -48;
	const TICKS = [0, -3, -6, -12, -18, -24, -36, -48];

	let canvas = $state<HTMLCanvasElement | null>(null);
	let readout = $state("—");
	const palette = $derived(paletteFor(player.track ? coverSeed(player.track) : ""));

	const shown = [0, 0];
	const peaks = [FLOOR, FLOOR];
	const holds = [0, 0];
	let sinceReadout = 0;

	const frac = (db: number) => Math.min(1, Math.max(0, (db - FLOOR) / -FLOOR));

	onFrame((now, dt) => {
		if (!canvas) return;
		const fit = fitCanvas(canvas);
		if (!fit) return;
		const { ctx, width, height } = fit;
		const still = reducedMotion.current;
		const f = analyser.sample(now);

		const levels = [f.left, f.right];
		for (let c = 0; c < 2; c++) {
			shown[c] += (levels[c] - shown[c]) * Math.min(1, dt * (still ? 4 : 30));
			const db = toDb(shown[c]);
			if (db >= peaks[c]) {
				peaks[c] = db;
				holds[c] = 1.2;
			} else if ((holds[c] -= dt) < 0) {
				peaks[c] = Math.max(db, peaks[c] - dt * (still ? 6 : 14));
			}
		}

		ctx.clearRect(0, 0, width, height);
		const top = 30;
		const bottom = height - 24;
		const h = Math.max(1, bottom - top);
		const barW = Math.min(30, Math.max(14, width * 0.14));
		const scaleW = 34;
		const total = barW * 2 + scaleW;
		const left = Math.round((width - total) / 2);
		const xs = [left, left + barW + scaleW];

		// Scale between the bars.
		ctx.font = "10px ui-monospace, 'Cascadia Code', Consolas, monospace";
		ctx.textAlign = "center";
		ctx.textBaseline = "middle";
		let lastLabel = -Infinity;
		for (const t of TICKS) {
			const y = Math.round(bottom - frac(t) * h) + 0.5;
			// Skip a label that would touch the one above it (short panels).
			if (y - lastLabel >= 12) {
				ctx.fillStyle = "oklch(0.63 0 0)";
				ctx.fillText(String(t), left + barW + scaleW / 2, y);
				lastLabel = y;
			}
			ctx.fillStyle = "oklch(1 0 0 / 0.16)";
			ctx.fillRect(left + barW + 3, y, 4, 1);
			ctx.fillRect(left + barW + scaleW - 7, y, 4, 1);
		}

		const seg = 4;
		const pitch = 6;
		const count = Math.floor(h / pitch);
		for (let c = 0; c < 2; c++) {
			const lit = frac(toDb(shown[c]));
			const x = xs[c];
			for (let s = 0; s < count; s++) {
				const at = (s + 0.5) / count;
				const db = FLOOR + at * -FLOOR;
				const y = bottom - (s + 1) * pitch + (pitch - seg);
				if (at <= lit) {
					ctx.fillStyle =
						db > -3 ? `oklch(0.93 0.07 ${palette.hue2})` : db > -12 ? palette.vivid2 : at < 0.35 ? palette.mid : palette.vivid;
				} else {
					ctx.fillStyle = "oklch(1 0 0 / 0.06)";
				}
				ctx.fillRect(x, y, barW, seg);
			}

			// Peak hold.
			if (peaks[c] > FLOOR + 0.5) {
				const y = Math.round(bottom - frac(peaks[c]) * h);
				ctx.fillStyle = "oklch(0.97 0 0)";
				ctx.fillRect(x - 2, y - 1, barW + 4, 2);
			}

			ctx.fillStyle = "oklch(0.97 0 0)";
			ctx.font = "11px ui-monospace, 'Cascadia Code', Consolas, monospace";
			ctx.fillText(peaks[c] <= FLOOR + 0.5 ? "−∞" : peaks[c].toFixed(1).replace("-", "−"), x + barW / 2, top - 14);
			ctx.fillStyle = "oklch(0.63 0 0)";
			ctx.font = "10px ui-monospace, 'Cascadia Code', Consolas, monospace";
			ctx.fillText(c === 0 ? "L" : "R", x + barW / 2, bottom + 13);
		}

		sinceReadout += dt;
		if (sinceReadout > 0.25) {
			sinceReadout = 0;
			const p = Math.max(peaks[0], peaks[1]);
			readout = p <= FLOOR + 0.5 ? "−∞ dB" : `${p.toFixed(1).replace("-", "−")} dB`;
		}
	});
</script>

<RackPanel id="meters" title="Meters" meta="dBFS · hold 1.2 s" {readout} {expanded} {onToggle}>
	<canvas bind:this={canvas} class="absolute inset-0 h-full w-full" aria-hidden="true"></canvas>
</RackPanel>
