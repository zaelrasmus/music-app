<script lang="ts">
	import AudioLines from "@lucide/svelte/icons/audio-lines";
	import ListMusic from "@lucide/svelte/icons/list-music";
	import MicVocal from "@lucide/svelte/icons/mic-vocal";
	import Minimize2 from "@lucide/svelte/icons/minimize-2";
	import { coverSeed } from "../../../data/cover";
	import { player } from "../../../data/player.svelte";
	import CoverArt from "../../shared/CoverArt.svelte";
	import { fullscreen, MODE_LABELS, MODES, type FullscreenMode } from "../fullscreen.svelte";

	/**
	 * The left rail: a small cover, the mode tabs (labelled, with their
	 * shortcut numbers) and the exit button at the foot. A vertical tablist:
	 * Up / Down / Home / End move between tabs and select them.
	 */

	let { uid, dim }: { uid: string; dim: boolean } = $props();

	const icons = { lyrics: MicVocal, queue: ListMusic, visualizer: AudioLines } as const;
	const tabs: HTMLButtonElement[] = $state([]);

	function select(mode: FullscreenMode, focus = false) {
		fullscreen.mode = mode;
		if (focus) tabs[MODES.indexOf(mode)]?.focus();
	}

	function onkeydown(event: KeyboardEvent) {
		const i = MODES.indexOf(fullscreen.mode);
		let next: number | null = null;
		if (event.key === "ArrowDown") next = (i + 1) % MODES.length;
		else if (event.key === "ArrowUp") next = (i - 1 + MODES.length) % MODES.length;
		else if (event.key === "Home") next = 0;
		else if (event.key === "End") next = MODES.length - 1;
		if (next === null) return;
		event.preventDefault();
		event.stopPropagation();
		select(MODES[next], true);
	}
</script>

<nav
	class="relative z-10 flex min-h-0 flex-col items-center gap-5 border-r border-border/70 bg-background/45 pt-4 pb-3 transition-opacity duration-slow ease-standard"
	class:opacity-40={dim}
	aria-label="Fullscreen player"
>
	<div class="relative">
		{#if player.track}
			<CoverArt seed={coverSeed(player.track)} glyph={false} class="size-12 rounded-md ring-1 ring-white/15" />
		{:else}
			<div class="size-12 rounded-md bg-muted"></div>
		{/if}
		<span
			class="absolute -right-1 -bottom-1 size-2.5 rounded-full border-2 border-background transition-colors duration-base {player.playing
				? 'bg-[var(--vivid)]'
				: 'bg-muted-foreground'}"
			aria-hidden="true"
		></span>
	</div>

	<div role="tablist" aria-orientation="vertical" aria-label="Mode" tabindex="-1" class="flex flex-col gap-1.5" {onkeydown}>
		{#each MODES as mode, i (mode)}
			{@const Icon = icons[mode]}
			{@const active = fullscreen.mode === mode}
			<button
				bind:this={tabs[i]}
				type="button"
				role="tab"
				id="{uid}-tab-{mode}"
				aria-selected={active}
				aria-controls="{uid}-panel"
				aria-keyshortcuts={String(i + 1)}
				tabindex={active ? 0 : -1}
				title="{MODE_LABELS[mode]} ({i + 1})"
				class="tab group relative flex w-[4.25rem] flex-col items-center gap-1.5 rounded-md pt-3 pb-2.5 transition-colors duration-quick ease-standard focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none {active
					? 'bg-foreground/[0.08] text-foreground'
					: 'text-muted-foreground hover:bg-accent hover:text-foreground'}"
				data-active={active}
				onclick={() => select(mode)}
			>
				<Icon class="size-5" />
				<span class="text-[11px] leading-none font-medium">{MODE_LABELS[mode]}</span>
				<kbd
					class="absolute top-1 right-1.5 font-mono text-[9px] leading-none {active
						? 'text-foreground/80'
						: 'text-muted-foreground'}">{i + 1}</kbd
				>
			</button>
		{/each}
	</div>

	<div class="flex-1"></div>

	<button
		type="button"
		class="flex w-[4.25rem] flex-col items-center gap-1.5 rounded-md pt-2.5 pb-2 text-muted-foreground transition-colors duration-quick ease-standard hover:bg-accent hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
		aria-label="Exit fullscreen (Esc)"
		title="Exit fullscreen (Esc)"
		aria-keyshortcuts="Escape"
		onclick={() => fullscreen.exit()}
	>
		<Minimize2 class="size-[18px]" />
		<span class="text-[11px] leading-none font-medium">Exit</span>
		<kbd class="font-mono text-[9px] leading-none text-muted-foreground">Esc</kbd>
	</button>
</nav>

<style>
	/* The active tab's marker sits on the rail's own edge, like a lit key. */
	.tab::before {
		content: "";
		position: absolute;
		left: -0.5625rem;
		top: 22%;
		bottom: 22%;
		width: 3px;
		border-radius: 0 3px 3px 0;
		background: var(--vivid);
		box-shadow: 0 0 12px var(--vivid-glow);
		opacity: 0;
		transform: scaleY(0.4);
		transition:
			opacity var(--transition-duration-base) var(--ease-standard),
			transform var(--transition-duration-slow) var(--ease-emphasized);
	}

	.tab[data-active="true"]::before {
		opacity: 1;
		transform: scaleY(1);
	}
</style>
