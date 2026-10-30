<script lang="ts">
	import { analyser } from "../../../data/analyser";
	import { coverSeed } from "../../../data/cover";
	import type { Palette } from "../../../data/palette";
	import { player } from "../../../data/player.svelte";
	import CoverArt from "../../shared/CoverArt.svelte";
	import { fitCanvas, onFrame, reducedMotion } from "../shared/motion.svelte";
	import type { Scene } from "./immersive.svelte";
	import { Aurora, Nebula, Pulse, type ScenePainter } from "./scenes";

	/**
	 * One scene on a full-window canvas. The view keys it by scene, so a
	 * switch cross-fades two instances. Pulse also places the cover, as a
	 * circle at the centre that bumps with each kick.
	 */
	let { scene, palette }: { scene: Scene; palette: Palette } = $props();

	let canvas = $state<HTMLCanvasElement | null>(null);
	let disc = $state<HTMLDivElement | null>(null);
	let discSize = $state(240);

	// The scene is fixed for this instance (the view keys on it).
	// svelte-ignore state_referenced_locally
	const painter: ScenePainter = scene === "aurora" ? new Aurora() : scene === "nebula" ? new Nebula() : new Pulse();

	onFrame((now, dt) => {
		if (!canvas) return;
		const fit = fitCanvas(canvas);
		if (!fit) return;
		const f = analyser.sample(now);
		if (painter instanceof Pulse) painter.coverRadius = discSize / 2;
		painter.draw({ ...fit, f, palette, dt, still: reducedMotion.current });
		if (painter instanceof Pulse && disc) {
			disc.style.transform = `translate(-50%, -50%) scale(${1 + 0.055 * painter.bump + 0.03 * f.bass})`;
		}
	});
</script>

<canvas bind:this={canvas} class="absolute inset-0 block size-full" aria-hidden="true"></canvas>

{#if scene === "pulse" && player.track}
	<div
		bind:this={disc}
		bind:clientWidth={discSize}
		style:transform="translate(-50%, -50%)"
		class="absolute top-[46%] left-1/2 aspect-square w-[min(30vh,22vw)] rounded-full shadow-[0_30px_80px_-10px_rgb(0_0_0/0.7)]"
		aria-hidden="true"
	>
		<CoverArt seed={coverSeed(player.track)} class="size-full rounded-full" />
		<!-- A thin rim and a soft sheen, so the disc reads as an object. -->
		<div
			class="absolute inset-0 rounded-full ring-1 ring-white/25 ring-inset"
			style:background-image="radial-gradient(circle at 32% 26%, rgb(255 255 255 / 0.22), transparent 46%)"
		></div>
	</div>
{/if}
