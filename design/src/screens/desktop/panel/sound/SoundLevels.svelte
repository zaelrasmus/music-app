<script lang="ts">
	import { analyser } from "../../../../data/analyser";
	import { reducedMotion } from "../../../fullscreen/shared/motion.svelte";
	import { toDb } from "../../../fullscreen/studio/studio.svelte";
	import { onSoundFrame } from "./sound.svelte";

	/**
	 * Levels, Studio's `MetersPanel` turned on its side for a narrow column:
	 * two thin L/R bars on the same dB scale (-48 to 0), each with a peak-hold
	 * tick that hangs 1.2 s and falls. No LED segments, scale or figures.
	 * Reduced motion keeps them, with Studio's heavier smoothing: a meter that
	 * eases is information, not decoration.
	 *
	 * Fill from the tab (`--sound-fill`: the muted foreground in Mono, Studio's
	 * gradient in Cover); the tick is always the foreground.
	 */

	const FLOOR = -48;
	const CHANNELS = ["L", "R"] as const;

	const fills: HTMLSpanElement[] = $state([]);
	const ticks: HTMLSpanElement[] = $state([]);
	const shown = [0, 0];
	const peaks = [FLOOR, FLOOR];
	const holds = [0, 0];

	const frac = (db: number) => Math.min(1, Math.max(0, (db - FLOOR) / -FLOOR));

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
			fills[c]?.style.setProperty("--level", frac(db).toFixed(4));
			ticks[c]?.style.setProperty("--level", frac(peaks[c]).toFixed(4));
			ticks[c]?.style.setProperty("opacity", peaks[c] > FLOOR + 0.5 ? "1" : "0");
		}
	});
</script>

<div class="flex flex-col gap-2.5" aria-hidden="true">
	{#each CHANNELS as channel, c (channel)}
		<div class="flex items-center gap-3">
			<span class="w-3 text-[10px] font-medium text-muted-foreground">{channel}</span>
			<div class="track relative h-1 flex-1 rounded-full">
				<span bind:this={fills[c]} class="fill absolute inset-0 rounded-full"></span>
				<span bind:this={ticks[c]} class="tick absolute rounded-full bg-foreground opacity-0"></span>
			</div>
		</div>
	{/each}
</div>

<style>
	.track {
		background: color-mix(in srgb, var(--foreground) 9%, transparent);
	}

	/* The fill keeps its gradient across the whole track and is cut, not squeezed. */
	.fill {
		--level: 0;
		background: var(--sound-fill);
		clip-path: inset(0 calc((1 - var(--level)) * 100%) 0 0 round 999px);
	}

	/* Taller than the track, so the held peak reads at a glance. */
	.tick {
		--level: 0;
		top: -4px;
		bottom: -4px;
		width: 2px;
		left: calc(var(--level) * 100% - 1px);
	}
</style>
