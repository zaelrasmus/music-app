<script lang="ts">
	import AudioLines from "@lucide/svelte/icons/audio-lines";
	import type { Palette } from "../../../data/palette";
	import { player } from "../../../data/player.svelte";
	import { fullscreen } from "../fullscreen.svelte";
	import GapWave from "./GapWave.svelte";

	/**
	 * An instrumental track: no lyrics to show, so the music itself takes the
	 * stage: a wide breathing wave lit up to where the song is, a word, and
	 * a way into the visualizer.
	 */
	let { palette }: { palette: Palette } = $props();
</script>

<div class="absolute inset-0 grid place-items-center pb-24">
	<div class="flex flex-col items-center gap-6 text-center">
		<GapWave {palette} progress={player.progress} swell={0.95} class="h-36 w-[min(760px,72vw)]" />
		<div class="flex flex-col items-center gap-2">
			<h2 class="text-[clamp(36px,4vw,60px)] leading-none font-bold tracking-[-0.03em]">Instrumental</h2>
			<p class="text-base text-muted-foreground">No words on this one. Let it play.</p>
		</div>
		<button
			type="button"
			class="mt-2 flex h-10 items-center gap-2 rounded-full border border-border bg-foreground/[0.06] px-4 text-sm font-medium transition-colors duration-quick ease-standard hover:bg-foreground/12 focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
			onclick={() => (fullscreen.mode = "visualizer")}
		>
			<AudioLines class="size-4" />
			Open the visualizer
			<kbd class="ml-1 grid h-5 min-w-5 place-items-center rounded border border-border px-1 font-sans text-[11px] text-muted-foreground">3</kbd>
		</button>
	</div>
</div>
