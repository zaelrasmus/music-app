<script lang="ts">
	import { analyser, WAVEFORM_SAMPLES } from "../../../data/analyser";
	import type { Palette } from "../../../data/palette";
	import { fitCanvas, onFrame, reducedMotion } from "../shared/motion.svelte";

	/**
	 * An instrumental break, drawn: one slow sine line whose swell comes from
	 * the analyser's waveform (heavily smoothed, so it breathes instead of
	 * buzzing) and whose height follows the energy. The part of the break
	 * already played is lit in the cover's colour. Paused, it settles to a
	 * low still curve. Reduced motion: the curve stays put and only its height
	 * follows the music.
	 */
	interface Props {
		palette: Palette;
		/** 0..1 through the break; the lit part. */
		progress: number;
		/** Size classes; the caller owns them. */
		class?: string;
		/** Peak height as a share of the canvas's half height. */
		swell?: number;
	}

	let { palette, progress, class: className = "h-20 w-[min(520px,60vw)]", swell = 0.8 }: Props = $props();

	let canvas = $state<HTMLCanvasElement | null>(null);
	const POINTS = 120;
	/** Smoothed per-point swell, so the line eases between frames. */
	const level = new Float32Array(POINTS);
	const ys = new Float32Array(POINTS);
	let phase = 0;

	onFrame((now, dt) => {
		if (!canvas) return;
		const fit = fitCanvas(canvas);
		if (!fit) return;
		const { ctx, width, height } = fit;
		const f = analyser.sample(now);
		const still = reducedMotion.current;
		phase += dt * (0.25 + 0.9 * f.active) * (still ? 0 : 1);

		ctx.clearRect(0, 0, width, height);
		const mid = height / 2;
		const amp = mid * swell;
		const span = Math.floor(WAVEFORM_SAMPLES / POINTS) * 3;

		for (let j = 0; j < POINTS; j++) {
			const u = j / (POINTS - 1);
			// The waveform, averaged over a wide window: only its slow swell remains.
			let sum = 0;
			const start = Math.floor(u * (WAVEFORM_SAMPLES - span));
			for (let s = 0; s < span; s++) sum += Math.abs(f.waveform[start + s]);
			const target = sum / span;
			level[j] += (target - level[j]) * Math.min(1, dt * 3);
			const envelope = Math.sin(Math.PI * u) ** 1.4;
			const height01 = 0.12 + 0.5 * f.energy + 0.9 * level[j];
			const wave = Math.sin(2 * Math.PI * (u * 1.6) - phase * 2.2) * 0.75 + Math.sin(2 * Math.PI * (u * 3.1) + phase * 1.3) * 0.25;
			ys[j] = mid + wave * envelope * amp * Math.min(height01, 1);
		}

		const path = (from: number, to: number) => {
			ctx.beginPath();
			for (let j = from; j <= to; j++) {
				const x = (j / (POINTS - 1)) * width;
				if (j === from) ctx.moveTo(x, ys[j]);
				else ctx.lineTo(x, ys[j]);
			}
		};
		const split = Math.round(Math.min(Math.max(progress, 0), 1) * (POINTS - 1));
		ctx.lineCap = "round";
		ctx.lineJoin = "round";

		// What is left of the break: a quiet line.
		path(split, POINTS - 1);
		ctx.strokeStyle = "rgb(255 255 255 / 0.22)";
		ctx.lineWidth = 2;
		ctx.stroke();

		if (split > 0) {
			// What has played: a glow, then a bright core.
			path(0, split);
			ctx.strokeStyle = palette.vividAlpha(0.35);
			ctx.lineWidth = 9;
			ctx.stroke();
			path(0, split);
			const grad = ctx.createLinearGradient(0, 0, width, 0);
			grad.addColorStop(0, palette.vivid2);
			grad.addColorStop(1, palette.vivid);
			ctx.strokeStyle = grad;
			ctx.lineWidth = 2.5;
			ctx.stroke();
			// The head of the line.
			const hx = (split / (POINTS - 1)) * width;
			ctx.beginPath();
			ctx.arc(hx, ys[split], 3.5, 0, Math.PI * 2);
			ctx.fillStyle = "rgb(255 255 255 / 0.95)";
			ctx.fill();
		}
	});
</script>

<canvas bind:this={canvas} class="block {className}" aria-hidden="true"></canvas>
