<script lang="ts">
	import AudioLines from "@lucide/svelte/icons/audio-lines";
	import { analyser } from "../../../data/analyser";
	import { fullscreen } from "../fullscreen.svelte";
	import { onFrame, reducedMotion } from "../shared/motion.svelte";

	/**
	 * Lyrics pane for a track without words: seven bars that move with the
	 * music (slow and smoothed with reduced motion, still when paused), a
	 * heading, one line of copy and a way into the visualizer.
	 */
	const BARS = 7;
	/** Bins sampled, spread over the lows and mids where most of the energy is. */
	const SOURCES = [1, 4, 8, 13, 19, 26, 34];
	let bars: HTMLSpanElement[] = $state([]);
	const levels = new Float32Array(BARS);

	onFrame((now, dt) => {
		const f = analyser.sample(now);
		const rate = reducedMotion.current ? 2 : 14;
		for (let i = 0; i < BARS; i++) {
			const target = 0.16 + 0.84 * Math.min(1, f.bins[SOURCES[i]] * 2.2);
			levels[i] += (target - levels[i]) * Math.min(1, dt * rate);
			// Height, not scaleY: the pills keep their round ends.
			bars[i]?.style.setProperty("height", `${(levels[i] * 100).toFixed(2)}%`);
		}
	});
</script>

<div class="flex h-full flex-col items-center justify-center text-center">
	<div class="flex h-24 items-center gap-2" aria-hidden="true">
		{#each Array.from({ length: BARS }, (_, i) => i) as i (i)}
			<span
				bind:this={bars[i]}
				class="block h-[16%] w-2.5 rounded-full bg-foreground/85"
			></span>
		{/each}
	</div>
	<h3 class="mt-8 text-3xl font-bold tracking-tight">Instrumental</h3>
	<p class="mt-2 max-w-sm text-base text-muted-foreground">No words in this one. Just listen, or let the visualizer draw it.</p>
	<button
		type="button"
		class="mt-7 inline-flex h-10 items-center gap-2 rounded-full border border-foreground/15 bg-foreground/8 px-4 text-sm font-medium transition-colors duration-quick ease-standard hover:bg-foreground/14 focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
		onclick={() => (fullscreen.mode = "visualizer")}
	>
		<AudioLines class="size-4" />
		Open the visualizer
		<kbd class="grid min-w-5 place-items-center rounded border border-foreground/15 px-1 font-sans text-[11px] text-muted-foreground">3</kbd>
	</button>
</div>
