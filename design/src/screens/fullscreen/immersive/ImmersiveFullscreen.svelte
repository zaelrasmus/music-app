<script lang="ts">
	import { cubicIn, cubicOut } from "svelte/easing";
	import { coverSeed } from "../../../data/cover";
	import { paletteFor } from "../../../data/palette";
	import { player } from "../../../data/player.svelte";
	import PlayingBars from "../../shared/PlayingBars.svelte";
	import { fullscreen, MODE_LABELS } from "../fullscreen.svelte";
	import { reducedMotion } from "../shared/motion.svelte";
	import Backdrop from "./Backdrop.svelte";
	import Dock from "./Dock.svelte";
	import LyricsView from "./LyricsView.svelte";
	import QueueView from "./QueueView.svelte";
	import { applyShotParams } from "./shot-params";
	import VisualizerView from "./VisualizerView.svelte";

	/**
	 * Direction 02 "Immersive": the content is the screen. No permanent
	 * column: each mode fills the window over a blurred, drifting blow-up of
	 * the cover, and all the controls live in one floating glass dock that
	 * slides away when the viewer goes idle. A small "Playing from" label sits
	 * top-left and hides with it.
	 *
	 * Always dark, whatever the lab theme: the backdrop is a dark wash of the
	 * cover, so the tokens resolve in their dark values here (`data-theme`).
	 * The window's controls keep the top-right corner; nothing is drawn there.
	 */
	let { idle }: { idle: boolean } = $props();

	const panelId = $props.id();
	// Before the views mount, so a forced state is their first state (no transition).
	applyShotParams();
	const palette = $derived(paletteFor(player.track ? coverSeed(player.track) : "untitled"));
	const depth = $derived(fullscreen.mode === "visualizer" ? 1 : fullscreen.mode === "queue" ? 0.35 : 0);

	/** Mode change: the new view rises a little out of a soft blur; the old one just fades. */
	function enter(_node: Element) {
		const still = reducedMotion.current;
		return {
			duration: 420,
			delay: 80,
			easing: cubicOut,
			css: (t: number) =>
				still ? `opacity: ${t}` : `opacity: ${t}; transform: translateY(${(1 - t) * 14}px)`,
		};
	}

	function leave(_node: Element) {
		return { duration: 160, easing: cubicIn, css: (t: number) => `opacity: ${t}` };
	}
</script>

<div data-theme="dark" class="relative h-full w-full overflow-hidden bg-background text-foreground" data-idle={idle}>
	<Backdrop {depth} />

	<div id={panelId} role="tabpanel" aria-label={MODE_LABELS[fullscreen.mode]} class="absolute inset-0">
		{#key fullscreen.mode}
			<div class="absolute inset-0" in:enter out:leave>
				{#if fullscreen.mode === "lyrics"}
					<LyricsView {idle} {palette} />
				{:else if fullscreen.mode === "queue"}
					<QueueView {palette} />
				{:else}
					<VisualizerView {idle} {palette} />
				{/if}
			</div>
		{/key}
	</div>

	<!-- Where the music comes from. Top-left: the top-right belongs to the window controls. -->
	<p
		class="pointer-events-none absolute top-5 left-6 flex items-center gap-2 text-[11px] font-semibold tracking-[0.16em] text-muted-foreground uppercase transition-[opacity,translate] duration-slow ease-standard {idle
			? '-translate-y-1 opacity-0'
			: ''}"
	>
		<PlayingBars animate={player.playing} class="text-foreground" />
		<span>Playing from <span class="text-foreground">{player.contextName}</span></span>
	</p>

	<Dock {idle} {palette} {panelId} />
</div>
