<script lang="ts">
	import { analyser, BINS, eqPlace } from "../../../../data/analyser";
	import { CENTRES } from "../../../../data/equalizer.svelte";
	import { fitCanvas } from "../../../fullscreen/shared/motion.svelte";
	import { adaptive } from "../../adaptive.svelte";
	import { onSoundFrame, soundAdaptive, soundInk } from "./sound.svelte";

	/**
	 * The spectrum behind the equalizer's curve, the only spectrum in the
	 * Sound stack (S28c: the separate Spectrum section repeated it). Studio's
	 * `SpectrumPanel` look as the old section had it, bars with peak-hold
	 * caps, but laid on the equalizer's band axis and toned down so the curve
	 * stays the thing you read:
	 *
	 * - Each bar is a pair of the analyser's 64 log-spaced bands, placed by
	 *   `eqPlace`, so a bar sits under the EQ point that moves it (the fake
	 *   feed already follows the EQ, `data/analyser.ts`). Bands below 31.5 Hz
	 *   or above 16 kHz fall partly off the edges, as on the curve's axis.
	 * - Highs are lifted (×1 to ×2) as in the player bar's backdrop: the
	 *   feed's treble is far quieter than its bass.
	 * - Our own ballistics (fast attack, slow release) times `active`, so it
	 *   breathes with the beat and settles on pause; it stops redrawing once
	 *   flat. Caps hang 0.7 s, then fall.
	 * - Every slot keeps a faint 3px stub, so a silent spectrum still reads as
	 *   one and the area does not jump when the music starts.
	 * - Bars stop at `REACH` of the height, so the loudest lows never sit on a
	 *   +12 dB point.
	 *
	 * The theme's foreground at low alpha: the lab's Cover colour tints the
	 * curve only (S2). With adaptive colour on Sound (S45b) it is
	 * `--adaptive` instead, read each frame so it follows the crossfade, at
	 * `adaptive.backdropGain` times the alphas so the hue shows. The host
	 * leaves this out under reduced motion; it fills its positioned parent.
	 */

	const PAIRS = BINS / 2;
	const GAP = 3;
	const STUB = 3;
	const ATTACK = 18;
	const RELEASE = 4;
	const HOLD = 0.7;
	const FALL = 0.5;
	const REACH = 0.85;
	/** Stronger than T29's 8% texture, still well under the curve's full line. */
	const BAR_ALPHA = 0.11;
	const CAP_ALPHA = 0.3;
	const STUB_ALPHA = 0.06;

	let canvas = $state<HTMLCanvasElement | null>(null);
	const level = new Float32Array(PAIRS);
	const peak = new Float32Array(PAIRS);
	const hold = new Float32Array(PAIRS);
	/** True once a flat frame is drawn, so a paused spectrum stops redrawing. */
	let flat = false;
	/** A new theme or size must redraw even a flat spectrum. */
	let lastLook = "";

	onSoundFrame((now, dt) => {
		if (!canvas) return;
		const f = analyser.sample(now);
		let loudest = 0;
		for (let i = 0; i < PAIRS; i++) {
			const target = Math.min(1, ((f.bins[2 * i] + f.bins[2 * i + 1]) / 2) * (1 + i / (PAIRS - 1))) * f.active;
			level[i] += (target - level[i]) * Math.min(1, dt * (target > level[i] ? ATTACK : RELEASE));
			if (level[i] >= peak[i]) {
				peak[i] = level[i];
				hold[i] = HOLD;
			} else if ((hold[i] -= dt) < 0) {
				peak[i] = Math.max(level[i], peak[i] - dt * FALL);
			}
			loudest = Math.max(loudest, peak[i]);
		}
		const accent = soundAdaptive() && getComputedStyle(canvas).getPropertyValue("--adaptive").trim();
		const ink = accent || soundInk(canvas, null).foreground;
		const gain = accent ? adaptive.backdropGain : 1;
		const look = `${canvas.clientWidth}x${canvas.clientHeight} ${ink} ${gain}`;
		const nowFlat = loudest < 0.004;
		if (nowFlat && flat && look === lastLook) return;
		flat = nowFlat;
		lastLook = look;

		const fit = fitCanvas(canvas);
		if (!fit) return;
		const { ctx, width, height } = fit;
		ctx.clearRect(0, 0, width, height);

		// One band slot on the curve's axis is width / 10; a pair of feed bands spans this much of it.
		const slot = (width / CENTRES.length) * 2 * (eqPlace(1) - eqPlace(0));
		const bar = Math.max(1, slot - GAP);
		const radius = Math.min(bar / 2, 3);
		const room = height * REACH - 4;
		const left = (i: number) => ((eqPlace(2 * i + 0.5) + 0.5) / CENTRES.length) * width - bar / 2;

		ctx.fillStyle = ink;
		ctx.globalAlpha = STUB_ALPHA * gain;
		ctx.beginPath();
		for (let i = 0; i < PAIRS; i++) ctx.roundRect(left(i), height - STUB, bar, STUB, STUB / 2);
		ctx.fill();

		ctx.globalAlpha = BAR_ALPHA * gain;
		ctx.beginPath();
		for (let i = 0; i < PAIRS; i++) {
			const h = level[i] * room;
			if (h < STUB) continue;
			ctx.roundRect(left(i), height - h, bar, h, Math.min(radius, h / 2));
		}
		ctx.fill();

		ctx.globalAlpha = CAP_ALPHA * gain;
		ctx.beginPath();
		for (let i = 0; i < PAIRS; i++) {
			const h = peak[i] * room;
			if (h < STUB + 2) continue;
			ctx.roundRect(left(i), Math.round(height - h) - 3, bar, 2, 1);
		}
		ctx.fill();
		ctx.globalAlpha = 1;
	});
</script>

<canvas bind:this={canvas} class="absolute inset-0 block size-full" aria-hidden="true"></canvas>
