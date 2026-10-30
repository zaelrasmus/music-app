<script lang="ts">
	import Minimize2 from "@lucide/svelte/icons/minimize-2";
	import { onMount, untrack } from "svelte";
	import { fade } from "svelte/transition";
	import { coverSeed } from "../../../data/cover";
	import { paletteFor } from "../../../data/palette";
	import { player } from "../../../data/player.svelte";
	import { fullscreen, type LyricsState } from "../fullscreen.svelte";
	import { reducedMotion } from "../shared/motion.svelte";
	import StageBackdrop from "./StageBackdrop.svelte";
	import StageControls from "./StageControls.svelte";
	import StageHalo from "./StageHalo.svelte";
	import StageHero from "./StageHero.svelte";
	import StageLyrics from "./StageLyrics.svelte";
	import StageModeSwitch from "./StageModeSwitch.svelte";
	import StageQueue from "./StageQueue.svelte";
	import { flipPlay, flipSnapshot, tokenDuration, tokenEasing, type FlipSnapshot } from "./stage.svelte";

	/**
	 * Direction 01 "Stage": the references, refined.
	 *
	 * Lyrics and queue: a split layout, the player column on the left
	 * (cover, title, seek, transport, volume) vertically centred, the mode's
	 * pane on the right with the mode switch at its bottom centre. Visualizer:
	 * the column glides to the centre and the cover grows into a disc, the
	 * halo draws around it, the mode switch sits above the seek. Exit is
	 * bottom-right in every mode.
	 *
	 * The glide is FLIP (stage.svelte.ts): positions are snapshot before the
	 * DOM switches layout and every `[data-flip]` element animates from there.
	 * Idle (lyrics, visualizer): transport, volume, mode switch and exit fade;
	 * the visualizer also lets the seek go. Never while a control has
	 * keyboard focus.
	 *
	 * Always dark: the backdrop is a dark tint of the cover in either lab
	 * theme, so the root pins `data-theme="dark"` to keep the tokens' text
	 * colours readable over it.
	 */
	let { idle }: { idle: boolean } = $props();

	const PANEL_ID = "stage-fullscreen-panel";

	const seed = $derived(player.track ? coverSeed(player.track) : "untitled");
	const palette = $derived(paletteFor(seed));
	const centred = $derived(fullscreen.mode === "visualizer");

	let layout = $state<HTMLElement | null>(null);
	let disc = $state<HTMLElement | null>(null);
	let controlsHeight = $state(0);
	let keyboardFocus = $state(false);

	const sleeping = $derived(idle && fullscreen.mode !== "queue" && !keyboardFocus);

	// FLIP: snapshot before the DOM changes layout, play once it has.
	let snapshot: FlipSnapshot | null = null;
	$effect.pre(() => {
		void centred;
		untrack(() => {
			if (layout) snapshot = flipSnapshot(layout);
		});
	});
	$effect(() => {
		void centred;
		untrack(() => {
			const before = snapshot;
			snapshot = null;
			if (before)
				flipPlay(before, {
					duration: tokenDuration("slow") * 2,
					easing: tokenEasing("emphasized"),
					reduced: reducedMotion.current,
				});
		});
	});

	/*
	 * Screenshot hooks for this direction, read once (headless shots cannot
	 * use the lab panel): `stage-lyrics=synced|unsynced|instrumental` forces
	 * the lyrics state, `stage-track=<queue index>` starts another track,
	 * `stage-empty=1` clears Up next, `stage-then=<mode>` switches mode after
	 * `stage-delay` ms (default 900), to catch the glide mid-way.
	 */
	onMount(() => {
		const params = new URLSearchParams(location.search);
		const lyrics = params.get("stage-lyrics");
		if (lyrics === "synced" || lyrics === "unsynced" || lyrics === "instrumental") fullscreen.lyricsState = lyrics as LyricsState;
		const at = Number(params.get("stage-track"));
		if (params.has("stage-track") && Number.isInteger(at)) {
			const playing = player.playing;
			player.jumpTo(at);
			player.seek(Number(params.get("stage-at") ?? 40));
			if (!playing) player.pause();
		}
		if (params.get("stage-empty") === "1") player.clearUpNext();
		const then = params.get("stage-then");
		if (then === "lyrics" || then === "queue" || then === "visualizer") {
			const timer = setTimeout(() => (fullscreen.mode = then), Number(params.get("stage-delay") ?? 900));
			return () => clearTimeout(timer);
		}
	});

	function onfocusin(event: FocusEvent) {
		keyboardFocus = (event.target as HTMLElement | null)?.matches?.(":focus-visible") ?? false;
	}

	const glide = "duration-[calc(var(--transition-duration-slow)*2)] ease-emphasized motion-reduce:duration-0";
</script>

<div
	class="stage relative size-full overflow-hidden bg-background text-foreground"
	class:centred
	data-theme="dark"
	data-idle={idle}
	style:container-type="size"
	{onfocusin}
	onfocusout={() => (keyboardFocus = false)}
>
	<StageBackdrop {palette} {seed} />

	{#if centred}
		<div class="absolute inset-0" transition:fade={{ duration: tokenDuration("slow") * 2 }}>
			<StageHalo {disc} {palette} />
		</div>
	{/if}

	<!-- A soft scrim behind the lyrics or queue pane keeps text over bright blobs at AA. -->
	<div
		class="pointer-events-none absolute inset-y-0 right-0 w-[64%] bg-gradient-to-l from-black/22 via-black/10 to-transparent transition-opacity duration-slow ease-standard {centred
			? 'opacity-0'
			: 'opacity-100'}"
		aria-hidden="true"
	></div>

	<div bind:this={layout} class="absolute inset-0">
		<!-- The player column. -->
		<section
			class="column absolute flex flex-col justify-center"
			aria-label="Player"
		>
			<!-- One structure in both layouts, so the same nodes glide (FLIP) and the halo keeps its disc. -->
			<div class="flex min-h-0 justify-center {centred ? 'flex-1 items-center' : ''}">
				<StageHero {palette} {centred} bind:disc />
			</div>
			<!-- Where the mode switch sits in the visualizer; drawn by the root so it can glide. -->
			<div class="shrink-0 {centred ? 'h-[4.5rem]' : 'h-[clamp(1.25rem,3.5cqh,2.25rem)]'}" aria-hidden="true"></div>
			<div bind:clientHeight={controlsHeight} class="flex shrink-0 justify-center">
				<StageControls {centred} hidden={sleeping} hideSeek={sleeping && centred} />
			</div>
		</section>

		<!-- The mode's pane. -->
		{#if !centred}
			<div
				id={PANEL_ID}
				class="pane absolute"
				role="tabpanel"
				aria-label={fullscreen.mode === "lyrics" ? "Lyrics" : "Queue"}
				transition:fade={{ duration: tokenDuration("base") }}
			>
				{#key fullscreen.mode}
					<div class="absolute inset-0" in:fade={{ duration: tokenDuration("slow"), delay: tokenDuration("quick") }}>
						{#if fullscreen.mode === "lyrics"}
							<StageLyrics {palette} />
						{:else}
							<StageQueue />
						{/if}
					</div>
				{/key}
			</div>
		{:else}
			<div id={PANEL_ID} class="sr-only" role="tabpanel" aria-label="Visualizer">
				A visualizer drawn around the cover from the music.
			</div>
		{/if}
	</div>

	<!-- Mode switch: bottom centre of the pane, or above the seek in the visualizer. -->
	<div
		class="switch absolute z-10 -translate-x-1/2 transition-[left,bottom,opacity] {glide} {sleeping
			? 'pointer-events-none opacity-0'
			: 'opacity-100'}"
		style:--stage-controls-h="{controlsHeight}px"
	>
		<StageModeSwitch panelId={PANEL_ID} />
	</div>

	<!-- Exit. -->
	<button
		type="button"
		class="absolute right-[var(--stage-pad-x)] bottom-[calc(var(--stage-pad-b)+3px)] z-10 grid size-11 place-items-center rounded-full text-foreground/70 transition-[opacity,background-color,color] duration-slow ease-standard hover:bg-foreground/10 hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none {sleeping
			? 'pointer-events-none opacity-0'
			: 'opacity-100'}"
		aria-label="Exit fullscreen (Esc)"
		title="Exit fullscreen (Esc)"
		onclick={() => fullscreen.exit()}
	>
		<Minimize2 class="size-5" />
	</button>
</div>

<style>
	.stage {
		--stage-pad-x: clamp(2rem, 5.5cqw, 6rem);
		--stage-pad-t: calc(var(--lab-titlebar-height, 0px) + clamp(1rem, 3cqh, 2.5rem));
		--stage-pad-b: clamp(1.25rem, 3.5cqh, 2.5rem);
		--stage-gap: clamp(2.5rem, 6cqw, 7rem);
		/* The switch's own height plus the space above it. */
		--stage-switch-zone: 4.25rem;
		--stage-cover: min(42cqh, 29cqw);
	}

	.stage.centred {
		--stage-cover: min(44cqh, 36cqw, calc(100cqh - 27rem));
	}

	.column {
		top: var(--stage-pad-t);
		bottom: var(--stage-pad-b);
		left: var(--stage-pad-x);
		width: var(--stage-cover);
	}

	.centred .column {
		left: var(--stage-pad-x);
		right: var(--stage-pad-x);
		width: auto;
		align-items: center;
	}

	.pane {
		top: var(--stage-pad-t);
		bottom: calc(var(--stage-pad-b) + var(--stage-switch-zone));
		left: calc(var(--stage-pad-x) + var(--stage-cover) + var(--stage-gap));
		right: var(--stage-pad-x);
	}

	/* Centre of the pane: halfway between its left edge and the right padding. */
	.switch {
		left: calc((var(--stage-cover) + var(--stage-gap) + 100cqw) / 2);
		bottom: var(--stage-pad-b);
	}

	.centred .switch {
		left: 50%;
		bottom: calc(var(--stage-pad-b) + var(--stage-controls-h) + 0.75rem);
	}
</style>
