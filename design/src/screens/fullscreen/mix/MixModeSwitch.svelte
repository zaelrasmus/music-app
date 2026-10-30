<script lang="ts">
	import Disc3 from "@lucide/svelte/icons/disc-3";
	import ListMusic from "@lucide/svelte/icons/list-music";
	import MicVocal from "@lucide/svelte/icons/mic-vocal";
	import type { Component } from "svelte";
	import { fullscreen, MODE_LABELS, MODES, type FullscreenMode } from "../fullscreen.svelte";

	/**
	 * The mode switch: a frosted pill of three icons in the shell's 1 / 2 / 3
	 * order, the active one under a sliding white indicator. A tablist: Left /
	 * Right move between the tabs, the label and the shortcut show in a tooltip.
	 */
	let { panelId }: { panelId: string } = $props();

	const ICONS: Record<FullscreenMode, Component<{ class?: string }>> = {
		lyrics: MicVocal,
		queue: ListMusic,
		visualizer: Disc3,
	};

	const index = $derived(MODES.indexOf(fullscreen.mode));
	let tabs: HTMLButtonElement[] = $state([]);

	function key(event: KeyboardEvent) {
		let next: number | null = null;
		if (event.key === "ArrowRight") next = (index + 1) % MODES.length;
		else if (event.key === "ArrowLeft") next = (index - 1 + MODES.length) % MODES.length;
		else if (event.key === "Home") next = 0;
		else if (event.key === "End") next = MODES.length - 1;
		if (next === null) return;
		event.preventDefault();
		event.stopPropagation();
		fullscreen.mode = MODES[next];
		tabs[next]?.focus();
	}
</script>

<div
	role="tablist"
	aria-label="Fullscreen view"
	tabindex="-1"
	class="relative flex rounded-full border border-foreground/10 bg-background/35 p-1 shadow-[0_8px_30px_-10px_oklch(0_0_0/0.6)] backdrop-blur-xl"
	onkeydown={key}
>
	<!-- The sliding indicator. -->
	<span
		class="absolute top-1 bottom-1 left-1 w-12 rounded-full bg-foreground shadow-sm transition-transform duration-slow ease-emphasized"
		style:transform="translateX({index * 100}%)"
		aria-hidden="true"
	></span>

	{#each MODES as mode, i (mode)}
		{@const Icon = ICONS[mode]}
		{@const selected = fullscreen.mode === mode}
		<button
			bind:this={tabs[i]}
			type="button"
			role="tab"
			aria-selected={selected}
			aria-controls={panelId}
			aria-keyshortcuts={String(i + 1)}
			tabindex={selected ? 0 : -1}
			class="group/tab relative grid h-10 w-12 place-items-center rounded-full transition-colors duration-slow ease-standard focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-transparent focus-visible:outline-none {selected
				? 'text-background'
				: 'text-foreground/70 hover:text-foreground'}"
			onclick={() => (fullscreen.mode = mode)}
		>
			<Icon class="size-[18px]" />
			<span class="sr-only">{MODE_LABELS[mode]}</span>
			<!-- Tooltip: the label and its key. -->
			<span
				class="pointer-events-none absolute bottom-full mb-3 flex items-center gap-2 rounded-lg bg-popover px-2.5 py-1.5 text-xs font-medium whitespace-nowrap text-popover-foreground opacity-0 shadow-lg transition-[opacity,translate] duration-quick ease-standard translate-y-1 group-hover/tab:translate-y-0 group-hover/tab:opacity-100 group-hover/tab:delay-300 group-focus-visible/tab:translate-y-0 group-focus-visible/tab:opacity-100"
				aria-hidden="true"
			>
				{MODE_LABELS[mode]}
				<kbd class="grid min-w-5 place-items-center rounded border border-foreground/15 bg-foreground/10 px-1 font-sans text-[11px] text-muted-foreground">{i + 1}</kbd>
			</span>
		</button>
	{/each}
</div>
