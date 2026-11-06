<script lang="ts">
	import { analyser } from "../../../../data/analyser";
	import { fitCanvas, reducedMotion } from "../../../fullscreen/shared/motion.svelte";
	import { toDb } from "../../../fullscreen/studio/studio.svelte";
	import { onSoundFrame, soundCover, soundInk } from "./sound.svelte";

	/**
	 * Meters, Studio's `MetersPanel` turned on its side for a narrow column
	 * (S24a): an L and an R LED ladder on the same dB scale (-48 to 0), lit
	 * left to right in discrete segments, the hot end marked, a peak-hold
	 * segment that hangs 1.2 s and falls, and the held peak in small tabular
	 * figures at the end of each ladder. No scale, ticks or rack frame.
	 *
	 * - About one segment per 6px (4px lit, 2px gap, as Studio's ladder), so
	 *   a wider panel gets a finer ladder rather than fatter segments.
	 * - Mono: lit segments in the muted foreground, the hot end (from -12 dB,
	 *   Studio's hot zone) in the full foreground; no red or amber (S2).
	 * - Cover: Studio's palette as is (mid, vivid, the second hue from -12 dB,
	 *   its pale tint from -3 dB).
	 * - Unlit segments and the peak segment are always the theme's foreground
	 *   (faint, and full), so the light theme gets dark marks. The peak is
	 *   also the one segment drawn at full height (the rest are inset 2px top
	 *   and bottom): in Mono it shares the hot end's colour and would vanish
	 *   into it otherwise.
	 * - Reduced motion keeps the meters with Studio's heavier smoothing: a
	 *   meter that eases is information, not decoration.
	 * - The feed's levels fall with `active`, so a pause empties the ladders;
	 *   the canvases stop redrawing once both are empty.
	 *
	 * No props, like `SoundLevels` (the thin lines), so either can fill the
	 * Meters section; the colours come from `soundCover()`.
	 */

	const cover = $derived(soundCover());

	const FLOOR = -48;
	const PITCH = 6;
	const GAP = 2;
	/** How far the ordinary segments sit inside the ladder's height, px. */
	const INSET = 2;
	const CHANNELS = ["L", "R"] as const;

	const canvases: HTMLCanvasElement[] = $state([]);
	let figures = $state(["−∞", "−∞"]);
	/** The peaks the figures show, so a new high can be shown at once. */
	const shownPeaks = [FLOOR, FLOOR];
	const shown = [0, 0];
	const peaks = [FLOOR, FLOOR];
	const holds = [0, 0];
	let sinceFigures = 1;
	/** True once both ladders are drawn empty, so a paused tab stops redrawing. */
	let empty = false;
	/** A new colour, theme or size must redraw even empty ladders. */
	let lastLook = "";

	const frac = (db: number) => Math.min(1, Math.max(0, (db - FLOOR) / -FLOOR));
	const figure = (db: number) => (db <= FLOOR + 0.5 ? "−∞" : db.toFixed(1).replace("-", "−"));

	onSoundFrame((now, dt) => {
		const f = analyser.sample(now);
		const still = reducedMotion.current;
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

		// A new high shows at once; a falling peak updates four times a
		// second, so the figures can be read.
		sinceFigures += dt;
		if (sinceFigures > 0.25 || peaks[0] > shownPeaks[0] + 0.05 || peaks[1] > shownPeaks[1] + 0.05) {
			sinceFigures = 0;
			shownPeaks[0] = peaks[0];
			shownPeaks[1] = peaks[1];
			const next = [figure(peaks[0]), figure(peaks[1])];
			if (next[0] !== figures[0] || next[1] !== figures[1]) figures = next;
		}

		const first = canvases[0];
		if (!first) return;
		const ink = soundInk(first, cover);
		const look = `${first.clientWidth}x${first.clientHeight} ${ink.foreground} ${ink.ramp.join()}`;
		const nowEmpty = peaks[0] <= FLOOR + 0.5 && peaks[1] <= FLOOR + 0.5 && toDb(Math.max(shown[0], shown[1])) <= FLOOR;
		if (nowEmpty && empty && look === lastLook) return;
		empty = nowEmpty;
		lastLook = look;

		for (let c = 0; c < 2; c++) {
			const canvas = canvases[c];
			if (!canvas) continue;
			const fit = fitCanvas(canvas);
			if (!fit) continue;
			const { ctx, width, height } = fit;
			ctx.clearRect(0, 0, width, height);

			const count = Math.max(8, Math.floor((width + GAP) / PITCH));
			const pitch = (width + GAP) / count;
			const seg = pitch - GAP;
			const lit = frac(toDb(shown[c]));
			const held = peaks[c] > FLOOR + 0.5 ? Math.min(count - 1, Math.floor(frac(peaks[c]) * count)) : -1;

			for (let s = 0; s < count; s++) {
				const at = (s + 0.5) / count;
				const db = FLOOR + at * -FLOOR;
				ctx.globalAlpha = 1;
				if (s === held) {
					ctx.fillStyle = ink.foreground;
				} else if (at <= lit) {
					if (cover) {
						ctx.fillStyle =
							db > -3 ? `oklch(0.93 0.07 ${cover.hue2})` : db > -12 ? cover.vivid2 : at < 0.35 ? cover.mid : cover.vivid;
					} else {
						ctx.fillStyle = db > -12 ? ink.foreground : ink.ramp[0];
					}
				} else {
					ctx.fillStyle = ink.foreground;
					ctx.globalAlpha = 0.08;
				}
				ctx.beginPath();
				const inset = s === held ? 0 : INSET;
				ctx.roundRect(s * pitch, inset, seg, height - inset * 2, 1);
				ctx.fill();
			}
			ctx.globalAlpha = 1;
		}
	});
</script>

<div class="flex flex-col gap-2.5" aria-hidden="true">
	{#each CHANNELS as channel, c (channel)}
		<div class="flex items-center gap-3">
			<span class="w-3 text-[10px] font-medium text-muted-foreground">{channel}</span>
			<canvas bind:this={canvases[c]} class="ladder block min-w-0 flex-1"></canvas>
			<span class="figure text-right text-[11px] text-muted-foreground tabular-nums">{figures[c]}</span>
		</div>
	{/each}
</div>

<style>
	.ladder {
		height: 14px;
	}

	/* Wide enough for "−48.0", so the ladder does not shift as the figure changes. */
	.figure {
		width: 2.5rem;
	}
</style>
