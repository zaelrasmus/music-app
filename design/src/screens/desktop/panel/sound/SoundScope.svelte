<script lang="ts">
	import { analyser, WAVEFORM_SAMPLES } from "../../../../data/analyser";
	import { fitCanvas } from "../../../fullscreen/shared/motion.svelte";
	import { onSoundFrame, soundCover, soundInk } from "./sound.svelte";

	/**
	 * Scope, Studio's `ScopePanel` cleaned for a narrow column (S24a): the
	 * feed's waveform, triggered on a rising zero crossing so it stands still
	 * like a real scope, drawn into a phosphor layer that fades instead of
	 * clearing, so the last few traces linger behind the new one. A faint
	 * centre line and nothing else (no graticule, ticks or Vpp readout).
	 *
	 * - Mono: the trace in the theme's foreground, its trails the same colour
	 *   at the alpha the phosphor has left them. Cover: Studio's vivid trace
	 *   and glow.
	 * - The feed's waveform is scaled by `active`, so a pause settles it to a
	 *   flat line on the centre; once the trails have faded it stops redrawing.
	 * - The tab leaves it out with reduced motion (as the spectrum), so it has
	 *   no still mode of its own.
	 */

	const WINDOW = 256;
	/** Share of the phosphor erased each frame: Studio's persistence. */
	const DECAY = 0.26;
	const PAD_Y = 6;

	const cover = $derived(soundCover());

	let canvas = $state<HTMLCanvasElement | null>(null);
	const trail = document.createElement("canvas");
	const trace = new Float32Array(WINDOW);
	/** Seconds the trace has been flat, so a paused scope can stop once the trails are gone. */
	let flatFor = 0;
	/** A new colour, theme or size must redraw, and starts a clean phosphor. */
	let lastLook = "";

	onSoundFrame((now, dt) => {
		if (!canvas) return;
		const f = analyser.sample(now);

		let start = 0;
		for (let s = 1; s < WAVEFORM_SAMPLES - WINDOW; s++) {
			if (f.waveform[s - 1] < 0 && f.waveform[s] >= 0) {
				start = s;
				break;
			}
		}
		let loudest = 0;
		for (let s = 0; s < WINDOW; s++) {
			trace[s] = f.waveform[start + s];
			loudest = Math.max(loudest, Math.abs(trace[s]));
		}
		flatFor = loudest < 0.002 ? flatFor + dt : 0;

		const ink = soundInk(canvas, cover);
		const look = `${canvas.clientWidth}x${canvas.clientHeight} ${ink.foreground} ${cover?.vivid ?? ""}`;
		const changed = look !== lastLook;
		if (flatFor > 1 && !changed) return;
		lastLook = look;

		const fit = fitCanvas(canvas);
		if (!fit) return;
		const { ctx, width, height } = fit;
		const tctx = trail.getContext("2d");
		if (!tctx) return;
		if (changed || trail.width !== canvas.width || trail.height !== canvas.height) {
			trail.width = canvas.width;
			trail.height = canvas.height;
		}
		const ratio = canvas.width / Math.max(1, width);
		tctx.setTransform(ratio, 0, 0, ratio, 0, 0);

		// Phosphor: fade what is there, then draw the new trace on top.
		tctx.globalCompositeOperation = "destination-out";
		tctx.fillStyle = `rgba(0, 0, 0, ${DECAY})`;
		tctx.fillRect(0, 0, width, height);
		tctx.globalCompositeOperation = "source-over";

		const mid = height / 2;
		const amp = height / 2 - PAD_Y;
		tctx.save();
		tctx.lineWidth = 1.5;
		tctx.lineJoin = "round";
		tctx.strokeStyle = cover ? cover.vivid : ink.foreground;
		if (cover) {
			tctx.shadowColor = cover.vividAlpha(0.8);
			tctx.shadowBlur = 8;
		}
		tctx.beginPath();
		for (let s = 0; s < WINDOW; s++) {
			const x = (s / (WINDOW - 1)) * width;
			const y = mid - trace[s] * amp;
			if (s === 0) tctx.moveTo(x, y);
			else tctx.lineTo(x, y);
		}
		tctx.stroke();
		tctx.restore();

		ctx.clearRect(0, 0, width, height);
		ctx.fillStyle = ink.foreground;
		ctx.globalAlpha = 0.1;
		ctx.fillRect(0, Math.round(mid), width, 1);
		ctx.globalAlpha = 1;
		ctx.drawImage(trail, 0, 0, width, height);
	});
</script>

<canvas bind:this={canvas} class="scope block w-full" aria-hidden="true"></canvas>

<style>
	.scope {
		height: 72px;
	}
</style>
