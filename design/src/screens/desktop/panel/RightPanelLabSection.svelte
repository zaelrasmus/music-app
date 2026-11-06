<script lang="ts">
	import { onMount } from "svelte";
	import { useLabControls } from "../../../lab/controls.svelte";
	import { Section, Segmented, Slider, Toggle, type Option } from "../../../lab/ui";
	import LabButton from "../../../stages/desktop/LabButton.svelte";
	import {
		MIN_MAIN_MAX,
		MIN_MAIN_MIN,
		QUIET_TINT_MAX,
		rightPanel,
		TAB_LABELS,
		type LyricsBackdrop,
		type MetersStyle,
		type PanelBehaviour,
		type PanelFrame,
		type PanelTab,
		type SoundColour,
		type SoundPlace,
	} from "./right-panel.svelte";

	/*
	 * The lab panel's "Right panel" section: docked, floating or hybrid, open
	 * or not, which tab, and hybrid's threshold, with a line saying which one
	 * applies at the window's current size. Renders nothing in the window.
	 */

	const behaviours: Option<PanelBehaviour>[] = [
		{ value: "docked", label: "Docked" },
		{ value: "floating", label: "Floating" },
		{ value: "hybrid", label: "Hybrid" },
	];

	/** The docked panel's look; floating is always a card. */
	const frames: Option<PanelFrame>[] = [
		{ value: "region", label: "Region" },
		{ value: "card", label: "Card" },
	];

	/** What sits behind the Lyrics tab; a candidate Settings → Appearance choice. */
	const backdrops: Option<LyricsBackdrop>[] = [
		{ value: "spotlight", label: "Spotlight" },
		{ value: "mono", label: "Mono" },
		{ value: "cover", label: "Cover" },
		{ value: "plain", label: "Plain" },
	];

	/** The Sound tab's lit parts: monochrome (S2) or Studio's cover palette. */
	const soundColours: Option<SoundColour>[] = [
		{ value: "mono", label: "Mono" },
		{ value: "cover", label: "Cover" },
	];

	/** Where Sound lives (S24c): its own tab, or a collapsible section in Details. */
	const soundPlaces: Option<SoundPlace>[] = [
		{ value: "tab", label: "Own tab" },
		{ value: "details", label: "In Details" },
	];

	/** The Meters section (S24d): Studio's LED ladders or the two thin lines, never both. */
	const metersStyles: Option<MetersStyle>[] = [
		{ value: "segments", label: "Segments" },
		{ value: "lines", label: "Lines" },
	];

	/** The visible tabs only: no "Sound" choice while it lives in Details. */
	const tabs = $derived<Option<PanelTab>[]>(rightPanel.tabs.map((tab) => ({ value: tab, label: TAB_LABELS[tab] })));

	const controls = useLabControls();
	onMount(() => controls.set(section));
</script>

{#snippet section()}
	<Section title="Right panel">
		<Segmented label="Behaviour" options={behaviours} bind:value={() => rightPanel.behaviour, (v) => (rightPanel.behaviour = v)} />
		<Segmented label="Panel frame" options={frames} bind:value={() => rightPanel.frame, (v) => (rightPanel.frame = v)} />
		<Segmented
			label="Lyrics background"
			options={backdrops}
			bind:value={() => rightPanel.lyricsBackdrop, (v) => (rightPanel.lyricsBackdrop = v)}
		/>
		<Segmented
			label="Sound colour"
			options={soundColours}
			bind:value={() => rightPanel.soundColour, (v) => (rightPanel.soundColour = v)}
		/>
		<Segmented label="Sound" options={soundPlaces} bind:value={() => rightPanel.soundPlace, (v) => (rightPanel.soundPlace = v)} />
		<Segmented label="Meters" options={metersStyles} bind:value={() => rightPanel.meters, (v) => (rightPanel.meters = v)} />
		<Slider
			label="Queue/Details tint"
			min={0}
			max={QUIET_TINT_MAX}
			unit="%"
			bind:value={() => rightPanel.quietTint, (v) => (rightPanel.quietTint = v)}
		/>
		<Toggle
			label="Reaches the title bar"
			bind:checked={() => rightPanel.reachTop, (v) => (rightPanel.reachTop = v)}
		/>
		<Toggle label="Open" bind:checked={() => rightPanel.open, (v) => (rightPanel.open = v)} />
		<Segmented label="Tab" options={tabs} bind:value={() => rightPanel.tab, (v) => (rightPanel.tab = v)} />
		<Slider
			label="Min content width"
			min={MIN_MAIN_MIN}
			max={MIN_MAIN_MAX}
			step={10}
			unit="px"
			bind:value={() => rightPanel.minMain, (v) => (rightPanel.minMain = v)}
		/>
		<p class="hint">
			Currently {rightPanel.floatingNow ? "floating" : "docked"}{rightPanel.behaviour === "hybrid"
				? ` (hybrid: docks while the view keeps ${rightPanel.minMain}px)`
				: ""}. Ctrl+Alt+B shows or hides it.
		</p>
		<div class="row">
			<LabButton onclick={() => rightPanel.resetWidth()} title="Width 320px">Reset width</LabButton>
		</div>
	</Section>
{/snippet}

<style>
	.hint {
		margin: 0;
		color: var(--lab-fg-muted);
	}

	.row {
		display: flex;
		gap: 6px;
	}
</style>
