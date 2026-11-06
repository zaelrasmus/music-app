<script lang="ts">
	import { onMount } from "svelte";
	import { useLabControls } from "../../../lab/controls.svelte";
	import { Section, Segmented, Toggle, type Option } from "../../../lab/ui";
	import {
		libraryState,
		type Corners,
		type FilterKind,
		type TagStyle,
		type TitleMode,
		type ToolbarLabels,
		type ToolbarSize,
		type ToolbarStyle,
	} from "./library.svelte";

	/*
	 * The lab panel's "Library" section (S29, S30a): what the title does as
	 * the list scrolls (scrolls away under a pinned toolbar, folds as T31's
	 * did, or stays fixed; the "Title bar" section's Toolbar on scroll, In
	 * the bar, makes it Scrolls away), the toolbar's control height and corners (S33, S34a), its style, labels,
	 * filter and docked name (S34b-e), how tags are drawn in rows and filters (a neutral
	 * chip with a colour dot, or the app's tinted chip), and whether the
	 * letter rail shows. Renders nothing in the window itself.
	 */

	const titleModes: Option<TitleMode>[] = [
		{ value: "scroll", label: "Scrolls away" },
		{ value: "fold", label: "Folds" },
		{ value: "fixed", label: "Fixed" },
	];

	/** Segmented takes strings; the size is a number of px. */
	const toolbarSizes: Option<`${ToolbarSize}`>[] = [
		{ value: "36", label: "36" },
		{ value: "32", label: "32" },
		{ value: "28", label: "28" },
	];

	const corners: Option<Corners>[] = [
		{ value: "pill", label: "Pill" },
		{ value: "soft", label: "Soft" },
		{ value: "rounded", label: "Rounded" },
	];

	const toolbarStyles: Option<ToolbarStyle>[] = [
		{ value: "outline", label: "Outline" },
		{ value: "filled", label: "Filled" },
	];

	const labelModes: Option<ToolbarLabels>[] = [
		{ value: "full", label: "Full" },
		{ value: "compact", label: "Compact" },
	];

	const filterKinds: Option<FilterKind>[] = [
		{ value: "field", label: "Field" },
		{ value: "button", label: "Button" },
	];

	const tagStyles: Option<TagStyle>[] = [
		{ value: "dot", label: "Dot" },
		{ value: "tinted", label: "Tinted" },
	];

	const controls = useLabControls();
	onMount(() => controls.set(section));
</script>

{#snippet section()}
	<Section title="Library">
		<Segmented label="Title" options={titleModes} bind:value={() => libraryState.titleMode, (v) => (libraryState.titleMode = v)} />
		<p class="hint">Scrolls away keeps the toolbar pinned and the rows still; Folds shrinks the head while scrolling. With the toolbar docking In the bar (Title bar section), the title always scrolls away.</p>
		<Segmented
			label="Toolbar size"
			options={toolbarSizes}
			bind:value={() => `${libraryState.toolbarSize}`, (v) => (libraryState.toolbarSize = Number(v) as ToolbarSize)}
		/>
		<Segmented label="Corners" options={corners} bind:value={() => libraryState.corners, (v) => (libraryState.corners = v)} />
		<p class="hint">Controls' height in px, the same at rest and docked (docked in the bar, the bar is at least the size plus 10px over and under: 48px at 28, the raised panel tabs' edges). Corners: Pill, Soft 10px, Rounded 8px; tag chips stay round.</p>
		<Segmented label="Style" options={toolbarStyles} bind:value={() => libraryState.toolbarStyle, (v) => (libraryState.toolbarStyle = v)} />
		<Segmented label="Labels" options={labelModes} bind:value={() => libraryState.labels, (v) => (libraryState.labels = v)} />
		<Segmented label="Filter" options={filterKinds} bind:value={() => libraryState.filter, (v) => (libraryState.filter = v)} />
		<Toggle label="Docked name" bind:checked={() => libraryState.dockedName, (v) => (libraryState.dockedName = v)} />
		<p class="hint">Filled: no borders, a grey Play. Compact: Tags and View by icon (Sort keeps its word). Button: a search button that opens leftwards into the field (Ctrl+F, /). Docked name: "Library · songs" in the docked band once the title has scrolled out.</p>
		<Segmented label="Tag chips" options={tagStyles} bind:value={() => libraryState.tagStyle, (v) => (libraryState.tagStyle = v)} />
		<Toggle label="Letter rail" bind:checked={() => libraryState.letterRail, (v) => (libraryState.letterRail = v)} />
		<p class="hint">The rail shows when the list runs by title, artist or album, past 30 rows. Tags and sort detail in rows live in the View menu.</p>
	</Section>
{/snippet}

<style>
	.hint {
		margin: 0;
		color: var(--lab-fg-muted);
	}
</style>
