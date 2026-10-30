<script lang="ts">
	import { fade } from "svelte/transition";
	import type { Palette } from "../../../data/palette";
	import { player } from "../../../data/player.svelte";
	import { immersive, SCENE_LABELS } from "./immersive.svelte";
	import SceneCanvas from "./SceneCanvas.svelte";

	/**
	 * Visualizer mode: a full-window generative scene (picked in the dock)
	 * and the track's title, large, bottom-left. The title fades when the
	 * viewer goes idle, leaving only the scene. A scene switch cross-fades.
	 */
	let { idle, palette }: { idle: boolean; palette: Palette } = $props();
</script>

<div class="absolute inset-0">
	{#key immersive.scene}
		<div class="absolute inset-0" transition:fade={{ duration: 600 }}>
			<SceneCanvas scene={immersive.scene} {palette} />
		</div>
	{/key}

	{#if player.track}
		<!-- A scrim keeps the title readable over the brightest frame. -->
		<div
			class="pointer-events-none absolute bottom-0 left-0 h-[60%] w-[70%] transition-opacity duration-slow ease-standard"
			class:opacity-0={idle}
			style:background-image="radial-gradient(ellipse 80% 70% at 0% 100%, rgb(0 0 0 / 0.6), transparent 70%)"
			aria-hidden="true"
		></div>
		<div
			class="pointer-events-none absolute bottom-[124px] left-12 flex max-w-[min(56rem,60%)] flex-col gap-2 transition-[opacity,translate] ease-standard {idle
				? 'translate-y-2 opacity-0 duration-[900ms]'
				: 'duration-slow'}"
		>
			<span class="text-xs font-semibold tracking-[0.18em] text-muted-foreground uppercase">
				{SCENE_LABELS[immersive.scene]}
			</span>
			<h2
				class="line-clamp-2 text-[clamp(44px,5.6vw,96px)] leading-[0.95] font-bold tracking-[-0.035em] text-balance [text-shadow:0_2px_30px_rgb(0_0_0/0.45)]"
			>
				{player.track.title}
			</h2>
			<p class="truncate text-[clamp(16px,1.4vw,22px)] font-medium text-foreground/80">
				{player.track.artist} <span class="text-muted-foreground">· {player.track.album}</span>
			</p>
		</div>
	{/if}
</div>
