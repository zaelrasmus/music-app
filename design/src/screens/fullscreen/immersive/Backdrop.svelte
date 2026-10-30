<script lang="ts">
	import { fade } from "svelte/transition";
	import { coverGradient, coverSeed } from "../../../data/cover";
	import { paletteFor } from "../../../data/palette";
	import { player } from "../../../data/player.svelte";
	import { reducedMotion } from "../shared/motion.svelte";

	/**
	 * The room the content sits in: the cover blown up far past the window,
	 * heavily blurred, drifting in a slow Ken Burns pan, under a dark wash of
	 * its own colours. Opaque, so the library never shows through. A track
	 * change cross-fades to the new cover. `depth` darkens it further (the
	 * visualizer wants a near-black stage, lyrics want a tinted one).
	 */
	let { depth = 0 }: { depth?: number } = $props();

	const uid = $props.id();
	const seed = $derived(player.track ? coverSeed(player.track) : "untitled");
	const palette = $derived(paletteFor(seed));
</script>

<div class="absolute inset-0 overflow-hidden bg-[oklch(0.09_0_0)]" aria-hidden="true">
	{#key seed}
		<div class="absolute inset-0" transition:fade={{ duration: 900 }}>
			<div
				class="cover absolute top-1/2 left-1/2 aspect-square w-[max(170vw,170vh)] rounded-full"
				class:drift={!reducedMotion.current}
				style:background-image={coverGradient(seed)}
			></div>
			<!-- The wash: the cover's own deep tone, then black toward the edges. -->
			<div class="absolute inset-0 opacity-80" style:background-color={palette.deep}></div>
			<div
				class="absolute inset-0"
				style:background-image="radial-gradient(ellipse 70% 60% at 30% 35%, {palette.vividAlpha(0.16)}, transparent 70%), radial-gradient(ellipse 60% 55% at 75% 70%, {palette.vivid2Alpha(0.14)}, transparent 70%)"
			></div>
		</div>
	{/key}
	<div
		class="absolute inset-0 bg-black transition-opacity duration-slow ease-standard"
		style:opacity={0.18 + depth * 0.5}
	></div>
	<!-- Vignette, heavier at the bottom where the dock and the titles sit. -->
	<div
		class="absolute inset-0"
		style:background-image="radial-gradient(ellipse 120% 90% at 50% 40%, transparent 45%, rgb(0 0 0 / 0.55) 100%), linear-gradient(to bottom, rgb(0 0 0 / 0.25), transparent 22%, transparent 62%, rgb(0 0 0 / 0.55))"
	></div>
	<!-- Grain keeps the huge blur from banding. -->
	<svg class="absolute inset-0 size-full opacity-[0.06] mix-blend-overlay">
		<filter id="{uid}-grain">
			<feTurbulence type="fractalNoise" baseFrequency="0.9" numOctaves="2" stitchTiles="stitch" />
		</filter>
		<rect width="100%" height="100%" filter="url(#{uid}-grain)" />
	</svg>
</div>

<style>
	.cover {
		filter: blur(90px) saturate(1.25);
		transform: translate(-50%, -50%) scale(1.15);
	}

	.drift {
		animation: ken-burns 48s ease-in-out infinite alternate;
	}

	@keyframes ken-burns {
		0% {
			transform: translate(-54%, -47%) scale(1.1) rotate(0deg);
		}
		50% {
			transform: translate(-47%, -52%) scale(1.28) rotate(8deg);
		}
		100% {
			transform: translate(-51%, -55%) scale(1.18) rotate(-6deg);
		}
	}
</style>
