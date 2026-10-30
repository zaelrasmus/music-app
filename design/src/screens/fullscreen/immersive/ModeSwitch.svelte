<script lang="ts">
	import AudioLines from "@lucide/svelte/icons/audio-lines";
	import ListMusic from "@lucide/svelte/icons/list-music";
	import MicVocal from "@lucide/svelte/icons/mic-vocal";
	import { fullscreen, MODE_LABELS, MODES, type FullscreenMode } from "../fullscreen.svelte";
	import Tip from "./Tip.svelte";

	/**
	 * The three modes as tabs in the dock. A lit pill slides under the active
	 * one. Arrow keys move between tabs and switch (the tab pattern), Home and
	 * End jump to the ends; 1 / 2 / 3 work from anywhere (the shell).
	 */
	let { panelId }: { panelId: string } = $props();

	const icons = { lyrics: MicVocal, queue: ListMusic, visualizer: AudioLines };
	const tabs: (HTMLButtonElement | null)[] = $state([null, null, null]);
	const index = $derived(MODES.indexOf(fullscreen.mode));

	function select(mode: FullscreenMode, focus = false) {
		fullscreen.mode = mode;
		if (focus) tabs[MODES.indexOf(mode)]?.focus();
	}

	function key(event: KeyboardEvent) {
		let next: number | null = null;
		if (event.key === "ArrowRight") next = (index + 1) % MODES.length;
		else if (event.key === "ArrowLeft") next = (index - 1 + MODES.length) % MODES.length;
		else if (event.key === "Home") next = 0;
		else if (event.key === "End") next = MODES.length - 1;
		if (next === null) return;
		event.preventDefault();
		event.stopPropagation();
		select(MODES[next], true);
	}
</script>

<div
	role="tablist"
	aria-label="View"
	tabindex="-1"
	class="relative flex shrink-0 items-center rounded-full bg-foreground/[0.06] p-1"
	onkeydown={key}
>
	<span
		class="absolute top-1 left-1 size-8 rounded-full bg-foreground/90 shadow-[0_2px_10px_rgb(0_0_0/0.35)] transition-transform duration-slow ease-emphasized"
		style:transform="translateX({index * 2.25}rem)"
		aria-hidden="true"
	></span>
	{#each MODES as mode, i (mode)}
		{@const Icon = icons[mode]}
		{@const selected = fullscreen.mode === mode}
		<button
			bind:this={tabs[i]}
			type="button"
			role="tab"
			aria-selected={selected}
			aria-controls={panelId}
			aria-label={MODE_LABELS[mode]}
			aria-keyshortcuts={String(i + 1)}
			tabindex={selected ? 0 : -1}
			class="group/tip relative grid size-8 place-items-center rounded-full transition-colors duration-quick ease-standard focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-transparent focus-visible:outline-none {i >
			0
				? 'ml-1'
				: ''} {selected ? 'text-background' : 'text-muted-foreground hover:text-foreground'}"
			onclick={() => select(mode)}
		>
			<Icon class="size-4" />
			<Tip label={MODE_LABELS[mode]} keys={[String(i + 1)]} />
		</button>
	{/each}
</div>
