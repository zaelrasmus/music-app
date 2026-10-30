<script lang="ts">
	import Minimize2 from "@lucide/svelte/icons/minimize-2";
	import { untrack } from "svelte";
	import { fade } from "svelte/transition";
	import { coverSeed } from "../../../data/cover";
	import { lyricsFor } from "../../../data/lyrics";
	import { paletteFor } from "../../../data/palette";
	import { player } from "../../../data/player.svelte";
	import { fullscreen } from "../fullscreen.svelte";
	import { reducedMotion } from "../shared/motion.svelte";
	import MixBackdrop from "./MixBackdrop.svelte";
	import MixControls from "./MixControls.svelte";
	import MixHalo from "./MixHalo.svelte";
	import MixHero from "./MixHero.svelte";
	import MixLyrics from "./MixLyrics.svelte";
	import MixModeSwitch from "./MixModeSwitch.svelte";
	import MixOffset from "./MixOffset.svelte";
	import MixQueue from "./MixQueue.svelte";
	import { asleep, flipPlay, flipSnapshot, tokenDuration, tokenEasing, type FlipSnapshot } from "./mix.svelte";

	/**
	 * Direction 04 "Mix": the one to build into the app. Stage's layout,
	 * lyrics and queue, with Immersive's idle fade, Studio's "Ends at" line
	 * and lyric offset, and a plain Halo.
	 *
	 * Lyrics and queue: a split layout, the player column on the left
	 * (cover, title, seek, transport, volume) vertically centred, the mode's
	 * pane on the right with the mode switch at its bottom centre (in lyrics,
	 * the lyric offset sits at the same height on the pane's left edge).
	 * Visualizer: the column glides to the centre, the cover grows into a
	 * plain circle, the bars draw around it, the mode switch sits above the
	 * seek. Exit is bottom-right in every mode.
	 *
	 * The glide is FLIP (mix.svelte.ts): positions are snapshot before the
	 * DOM switches layout and every `[data-flip]` element animates from there.
	 *
	 * Idle (lyrics and visualizer; never in the queue, where you are working
	 * with the list): transport, volume, mode switch, lyric offset and exit
	 * fade out slowly; the visualizer also lets the seek go. The cover, title
	 * and lyrics stay. Nothing fades while a control has keyboard focus, and
	 * the shell does not go idle while the pointer rests on the chrome
	 * (`data-keep-awake`).
	 *
	 * Always dark: the backdrop is a dark tint of the cover in either lab
	 * theme, so the root pins `data-theme="dark"` to keep the tokens' text
	 * colours readable over it.
	 */
	let { idle }: { idle: boolean } = $props();

	const PANEL_ID = "mix-fullscreen-panel";

	const seed = $derived(player.track ? coverSeed(player.track) : "untitled");
	const palette = $derived(paletteFor(seed));
	const centred = $derived(fullscreen.mode === "visualizer");
	const synced = $derived(
		player.track !== null &&
			lyricsFor(player.track, fullscreen.lyricsState === "auto" ? undefined : fullscreen.lyricsState).kind === "synced",
	);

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

	function onfocusin(event: FocusEvent) {
		keyboardFocus = (event.target as HTMLElement | null)?.matches?.(":focus-visible") ?? false;
	}

	const glide = "duration-[calc(var(--transition-duration-slow)*2)] ease-emphasized motion-reduce:duration-0";
</script>

<div
	class="mix relative size-full overflow-hidden bg-background text-foreground"
	class:centred
	data-theme="dark"
	data-idle={idle}
	style:container-type="size"
	{onfocusin}
	onfocusout={() => (keyboardFocus = false)}
>
	<MixBackdrop {palette} {seed} />

	{#if centred}
		<div class="absolute inset-0" transition:fade={{ duration: tokenDuration("slow") * 2 }}>
			<MixHalo {disc} {palette} />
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
		<section class="column absolute flex flex-col justify-center" aria-label="Player">
			<!-- One structure in both layouts, so the same nodes glide (FLIP) and the halo keeps its cover. -->
			<div class="flex min-h-0 justify-center {centred ? 'flex-1 items-center' : ''}">
				<MixHero {centred} bind:disc />
			</div>
			<!-- Where the mode switch sits in the visualizer; drawn by the root so it can glide. -->
			<div class="shrink-0 {centred ? 'h-[4.5rem]' : 'h-[clamp(1.25rem,3.5cqh,2.25rem)]'}" aria-hidden="true"></div>
			<div bind:clientHeight={controlsHeight} class="flex shrink-0 justify-center">
				<MixControls {centred} hidden={sleeping} hideSeek={sleeping && centred} />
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
							<MixLyrics {palette} />
						{:else}
							<MixQueue />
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

	<!-- Lyric offset: bottom-left of the lyrics pane, level with the mode switch. -->
	{#if fullscreen.mode === "lyrics" && synced}
		<div class="offset pointer-events-none absolute z-10" data-keep-awake transition:fade={{ duration: tokenDuration("base") }}>
			<div class={asleep(sleeping)}>
				<MixOffset />
			</div>
		</div>
	{/if}

	<!-- Mode switch: bottom centre of the pane, or above the seek in the visualizer. -->
	<div
		class="switch pointer-events-none absolute z-10 -translate-x-1/2 transition-[left,bottom] {glide}"
		style:--mix-controls-h="{controlsHeight}px"
		data-keep-awake
	>
		<div class={asleep(sleeping)}>
			<MixModeSwitch panelId={PANEL_ID} />
		</div>
	</div>

	<!-- Exit. -->
	<div class="absolute right-[var(--mix-pad-x)] bottom-[calc(var(--mix-pad-b)+3px)] z-10 {asleep(sleeping)}" data-keep-awake>
		<button
			type="button"
			class="grid size-11 place-items-center rounded-full text-foreground/70 transition-[background-color,color] duration-quick ease-standard hover:bg-foreground/10 hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
			aria-label="Exit fullscreen (Esc)"
			title="Exit fullscreen (Esc)"
			onclick={() => fullscreen.exit()}
		>
			<Minimize2 class="size-5" />
		</button>
	</div>
</div>

<style>
	.mix {
		--mix-pad-x: clamp(2rem, 5.5cqw, 6rem);
		--mix-pad-t: calc(var(--lab-titlebar-height, 0px) + clamp(1rem, 3cqh, 2.5rem));
		--mix-pad-b: clamp(1.25rem, 3.5cqh, 2.5rem);
		--mix-gap: clamp(2.5rem, 6cqw, 7rem);
		/* The switch's own height plus the space above it. */
		--mix-switch-zone: 4.25rem;
		--mix-cover: min(42cqh, 29cqw);
	}

	.mix.centred {
		--mix-cover: min(44cqh, 36cqw, calc(100cqh - 27rem));
	}

	.column {
		top: var(--mix-pad-t);
		bottom: var(--mix-pad-b);
		left: var(--mix-pad-x);
		width: var(--mix-cover);
	}

	.centred .column {
		left: var(--mix-pad-x);
		right: var(--mix-pad-x);
		width: auto;
		align-items: center;
	}

	.pane {
		top: var(--mix-pad-t);
		bottom: calc(var(--mix-pad-b) + var(--mix-switch-zone));
		left: calc(var(--mix-pad-x) + var(--mix-cover) + var(--mix-gap));
		right: var(--mix-pad-x);
	}

	/* The pane's left edge; centred on the switch's 48px row. */
	.offset {
		left: calc(var(--mix-pad-x) + var(--mix-cover) + var(--mix-gap));
		bottom: calc(var(--mix-pad-b) + 6px);
	}

	/* Centre of the pane: halfway between its left edge and the right padding. */
	.switch {
		left: calc((var(--mix-cover) + var(--mix-gap) + 100cqw) / 2);
		bottom: var(--mix-pad-b);
	}

	.centred .switch {
		left: 50%;
		bottom: calc(var(--mix-pad-b) + var(--mix-controls-h) + 0.75rem);
	}
</style>
