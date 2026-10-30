<script lang="ts">
	import AudioLines from "@lucide/svelte/icons/audio-lines";
	import { analyser } from "../../../data/analyser";
	import { coverSeed } from "../../../data/cover";
	import { paletteFor } from "../../../data/palette";
	import { player } from "../../../data/player.svelte";
	import { fullscreen } from "../fullscreen.svelte";
	import { fitCanvas, onFrame, reducedMotion } from "../shared/motion.svelte";

	/**
	 * The lyric sheet's empty state for a track with no words: a blank
	 * staff with the music running through it as a slow trace, a short note,
	 * and a way to the visualizer.
	 */

	let canvas = $state<HTMLCanvasElement | null>(null);
	const palette = $derived(paletteFor(player.track ? coverSeed(player.track) : ""));
	/** Low-passed copy of the band levels: a slow, calm line. */
	const smooth = new Float32Array(64);

	onFrame((now, dt) => {
		if (!canvas) return;
		const fit = fitCanvas(canvas);
		if (!fit) return;
		const { ctx, width: w, height: h } = fit;
		ctx.clearRect(0, 0, w, h);

		// Five staff lines.
		const gap = h / 6;
		ctx.fillStyle = "oklch(1 0 0 / 0.07)";
		for (let i = 1; i <= 5; i++) ctx.fillRect(0, Math.round(i * gap), w, 1);

		const f = analyser.sample(now);
		const rate = reducedMotion.current ? 1.5 : 5;
		for (let i = 0; i < 64; i++) smooth[i] += (f.bins[i] - smooth[i]) * Math.min(1, dt * rate);

		const line = ctx.createLinearGradient(0, 0, w, 0);
		line.addColorStop(0, palette.vividAlpha(0));
		line.addColorStop(0.2, palette.vivid);
		line.addColorStop(0.8, palette.vivid2);
		line.addColorStop(1, palette.vivid2Alpha(0));

		ctx.lineWidth = 2;
		ctx.strokeStyle = line;
		ctx.beginPath();
		const t = now / 1000;
		for (let x = 0; x <= w; x += 4) {
			const u = x / w;
			const level = smooth[Math.min(63, Math.floor(u * 40))];
			const y = h / 2 - Math.sin(u * 14 + t * (reducedMotion.current ? 0.4 : 1.2)) * level * h * 0.38;
			if (x === 0) ctx.moveTo(x, y);
			else ctx.lineTo(x, y);
		}
		ctx.stroke();
	});
</script>

<div class="grid min-h-0 flex-1 place-items-center px-8">
	<div class="flex w-full max-w-[34rem] flex-col items-center gap-5 text-center">
		<canvas bind:this={canvas} class="h-24 w-full" aria-hidden="true"></canvas>
		<div class="flex flex-col items-center gap-2">
			<span class="font-mono text-[10.5px] tracking-[0.16em] text-muted-foreground uppercase">No vocals</span>
			<h2 class="text-2xl font-semibold tracking-tight text-foreground">Instrumental</h2>
			<p class="max-w-[26rem] text-sm text-muted-foreground">
				This track has no words to show. The sheet stays blank while it plays.
			</p>
		</div>
		<button
			type="button"
			class="flex h-9 items-center gap-2 rounded-md border border-border px-3.5 text-sm font-medium text-foreground transition-colors duration-quick ease-standard hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
			onclick={() => (fullscreen.mode = "visualizer")}
		>
			<AudioLines class="size-4" />
			Open the visualizer
			<kbd class="ml-1 font-mono text-[10px] text-muted-foreground">3</kbd>
		</button>
	</div>
</div>
