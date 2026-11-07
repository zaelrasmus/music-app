<script lang="ts">
	import { onMount } from "svelte";
	import { useLabControls } from "../../lab/controls.svelte";
	import { Section, Segmented, Slider, type Option } from "../../lab/ui";
	import { TITLEBAR_RANGE } from "../../stages/desktop/chrome";
	import { desktop } from "../../stages/desktop/desktop-settings.svelte";
	import { titlebar } from "../../stages/desktop/titlebar.svelte";
	import { BAR_TONE_RANGE, libraryState, type BarPresence, type ToolbarOnScroll } from "./library/library.svelte";
	import { rightPanel, type PanelPlace } from "./panel/right-panel.svelte";

	/*
	 * The lab panel's "Title bar" section (S41): the bar's height (the stage
	 * draws it at this height, or taller while a toolbar docked in it needs
	 * more), whether it is drawn over the pages always or only once their
	 * toolbar sticks (S42a), where the pinned toolbar goes on scroll and the
	 * Toolbar tone of its band pinned under the bar (S42b, S43a), and whether the right
	 * panel runs up into the bar or sits under it as a card. Replaces the
	 * stage's title bar style and size, the Library section's Toolbar switch
	 * and the Right panel section's Panel frame and Reaches the title bar
	 * (S41e). Renders nothing in the window.
	 */

	const presences: Option<BarPresence>[] = [
		{ value: "always", label: "Always" },
		{ value: "dynamic", label: "Dynamic" },
	];

	const onScroll: Option<ToolbarOnScroll>[] = [
		{ value: "bar", label: "In the bar" },
		{ value: "below", label: "Under the bar" },
	];

	const places: Option<PanelPlace>[] = [
		{ value: "bar", label: "In the bar" },
		{ value: "card", label: "Card below" },
	];

	const controls = useLabControls();
	onMount(() => controls.set(section));
</script>

{#snippet section()}
	<Section title="Title bar">
		<Slider
			label="Height"
			min={TITLEBAR_RANGE.min}
			max={TITLEBAR_RANGE.max}
			unit="px"
			bind:value={() => desktop.prefs.titlebarHeight, (v) => desktop.set("titlebarHeight", v)}
		/>
		{#if titlebar.grown}
			<p class="hint">Grown to {titlebar.height} px to fit the toolbar.</p>
		{/if}
		<Segmented
			label="Title bar"
			options={presences}
			bind:value={() => libraryState.barPresence, (v) => (libraryState.barPresence = v)}
		/>
		<p class="hint">Always: the bar is drawn over the page at rest and scrolled, the title 24 px under it. Dynamic: at rest the page shows through it; it fades in once the toolbar sticks (docked in the bar, or pinned under it).</p>
		<Segmented
			label="Toolbar on scroll"
			options={onScroll}
			bind:value={() => libraryState.toolbarOnScroll, (v) => (libraryState.toolbarOnScroll = v)}
		/>
		<p class="hint">In the bar: the toolbar docks in the bar's row (the title scrolls away; the bar grows to fit the toolbar). Under the bar: it sticks below the bar, and the Library section's Title applies.</p>
		<Slider
			label="Toolbar tone"
			min={BAR_TONE_RANGE.min}
			max={BAR_TONE_RANGE.max}
			unit="%"
			bind:value={() => libraryState.barTone, (v) => (libraryState.barTone = v)}
		/>
		<p class="hint">Under the bar only: how much of the foreground the toolbar's band mixes into the page's surface while it is pinned under the bar. The title bar and a toolbar docked in the bar keep the plain window surface.</p>
		<Segmented label="Right panel" options={places} bind:value={() => rightPanel.place, (v) => (rightPanel.place = v)} />
		<p class="hint">In the bar: the docked panel runs up to the window top, its tabs in the bar's row. Card below: a card under the bar. Floating is always a card.</p>
	</Section>
{/snippet}

<style>
	.hint {
		margin: 0;
		color: var(--lab-fg-muted);
	}
</style>
