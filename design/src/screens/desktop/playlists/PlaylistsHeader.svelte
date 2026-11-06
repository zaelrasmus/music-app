<script lang="ts">
	import ChevronDown from "@lucide/svelte/icons/chevron-down";
	import LayoutGrid from "@lucide/svelte/icons/layout-grid";
	import List from "@lucide/svelte/icons/list";
	import Plus from "@lucide/svelte/icons/plus";
	import type { Snippet } from "svelte";
	import ChoiceMenu from "../library/ChoiceMenu.svelte";
	import { pageLook, type TitleMode } from "../library/library.svelte";
	import PageHeader from "../library/PageHeader.svelte";
	import { playlistNotice } from "../playlist/notice.svelte";
	import {
		KIND_FILTER_LABELS,
		KIND_FILTERS,
		playlistsIndex,
		SORT_LABELS,
		SORTS,
		VIEWS,
		type IndexSort,
		type IndexView,
		type KindFilter,
	} from "./playlists-index.svelte";

	/**
	 * The Playlists index's head (S38a), on the shared `PageHeader`: the same
	 * title block, toolbar row, sizes, corners, style, search button,
	 * docking and docked name as the library and a playlist's page, from the
	 * same switches (`pageLook`).
	 *
	 * Title "Playlists", meta "9 playlists · 510 songs" (while narrowing,
	 * "3 of 9 playlists"). Docked (S32, S34e): "Playlists · 9" (the shown
	 * count while narrowing).
	 *
	 * The toolbar: the primary is New playlist (there is nothing to play
	 * here: Play and Shuffle belong to a list of songs), split with a ▾ for
	 * Import from YouTube / SoundCloud (fake: the notice says so). Then on
	 * the right the search button (by name), Kind (All / the sidebar's three
	 * kinds), Sort (the sidebar's orders without Pin order) and View (Grid /
	 * List, an icon in Compact labels).
	 *
	 * Interim, until `PageHeader` has an actions slot (the parent's call):
	 * `PageHeader` always draws Play and Shuffle at the row's start, so this
	 * head removes them with `display: none` (out of the tab order and the
	 * accessibility tree, not just unseen) and draws New playlist from its
	 * tools in their place: the right group is unwrapped (`display:
	 * contents`) so New playlist becomes the row's own first item (`order:
	 * -1`), at the x Play has on the library's toolbar, at rest and docked;
	 * the free space (the docked name's room) and the right group follow it
	 * as before. All of it is this head's scoped CSS (`.index-head`).
	 */
	interface Props {
		mode: TitleMode;
		collapsed?: boolean;
		/** New playlist: the field opens first in the grid or list. */
		onnew: () => void;
		children?: Snippet;
		pinHeight?: number;
		titleHeight?: number;
		dock?: { bar: number; end: number } | null;
	}

	let {
		mode,
		collapsed = false,
		onnew,
		children,
		pinHeight = $bindable(0),
		titleHeight = $bindable(0),
		dock = null,
	}: Props = $props();

	let heading = $state<HTMLElement | null>(null);
	let metaLine = $state<HTMLElement | null>(null);
	const titleEnd = $derived(metaLine ?? heading);

	const compact = $derived(pageLook.labels === "compact");
	const total = $derived(playlistsIndex.all.length);
	const shown = $derived(playlistsIndex.results.length);
	const plural = (n: number) => `${n} ${n === 1 ? "playlist" : "playlists"}`;

	const meta = $derived(
		playlistsIndex.filtering
			? `${shown} of ${plural(total)}`
			: [plural(total), `${playlistsIndex.totalSongs} ${playlistsIndex.totalSongs === 1 ? "song" : "songs"}`].join(" · "),
	);

	const docked = $derived(
		pageLook.dockedName ? { name: "Playlists", meta: String(playlistsIndex.filtering ? shown : total) } : null,
	);

	const importGroups = [
		{
			kind: "action" as const,
			label: "Import",
			options: [
				{ value: "YouTube", label: "Import from YouTube", hint: "Not wired in the lab." },
				{ value: "SoundCloud", label: "Import from SoundCloud", hint: "Not wired in the lab." },
			],
			onselect: (provider: string) =>
				playlistNotice.show({ message: `Import from ${provider} is not wired in the lab: nothing was imported` }),
		},
	];

	const kindLabel = $derived(playlistsIndex.kind === "all" ? "All kinds" : KIND_FILTER_LABELS[playlistsIndex.kind]);
	const kindGroups = $derived([
		{
			label: "Kind",
			options: KIND_FILTERS.map((k) => ({ value: k, label: KIND_FILTER_LABELS[k] })),
			value: playlistsIndex.kind,
			onselect: (v: KindFilter) => (playlistsIndex.kind = v),
		},
	]);

	const sortGroups = $derived([
		{
			label: "Sort by",
			options: SORTS.map((s) => ({ value: s, label: SORT_LABELS[s] })),
			value: playlistsIndex.sort,
			onselect: (v: IndexSort) => (playlistsIndex.sort = v),
		},
	]);

	const viewLabels: Record<IndexView, string> = { grid: "Grid", list: "List" };
	const viewGroups = $derived([
		{
			label: "View",
			options: VIEWS.map((v) => ({ value: v, label: viewLabels[v] })),
			value: playlistsIndex.view,
			onselect: (v: IndexView) => (playlistsIndex.view = v),
		},
	]);
</script>

{#snippet title()}
	<h1 bind:this={heading} class="heading truncate text-[28px] leading-[1.15] font-bold tracking-[-0.02em]">Playlists</h1>
	<p bind:this={metaLine} class="mt-1 truncate text-[13px] text-muted-foreground">{meta}</p>
{/snippet}

{#snippet tools()}
	<div class="new-split">
		<button type="button" class="new-main" onclick={onnew}>
			<Plus class="size-4" />
			<!-- Not `.label`: the page's primary keeps its word in a narrow head, as Play does. -->
			New playlist
		</button>
		<ChoiceMenu label="Import a playlist" groups={importGroups} align="start" width={208} square>
			{#snippet trigger()}
				<ChevronDown class="size-3.5" />
			{/snippet}
		</ChoiceMenu>
	</div>

	<ChoiceMenu label="Kind: {kindLabel}" groups={kindGroups} width={176}>
		{#snippet trigger()}
			<span>{kindLabel}</span>
			<ChevronDown class="size-3.5 text-muted-foreground" />
		{/snippet}
	</ChoiceMenu>

	<ChoiceMenu label="Sort: {SORT_LABELS[playlistsIndex.sort]}" groups={sortGroups} width={192}>
		{#snippet trigger()}
			<span>{SORT_LABELS[playlistsIndex.sort]}</span>
			<ChevronDown class="size-3.5 text-muted-foreground" />
		{/snippet}
	</ChoiceMenu>

	<ChoiceMenu label="View: {viewLabels[playlistsIndex.view]}" groups={viewGroups} width={160} square={compact}>
		{#snippet trigger()}
			{#if playlistsIndex.view === "grid"}
				<LayoutGrid class="size-4" />
			{:else}
				<List class="size-4" />
			{/if}
			{#if !compact}
				<span class="label">{viewLabels[playlistsIndex.view]}</span>
				<ChevronDown class="size-3.5 text-muted-foreground" />
			{/if}
		{/snippet}
	</ChoiceMenu>
{/snippet}

<div class="index-head">
	<PageHeader
		{mode}
		{collapsed}
		empty={false}
		onPlay={() => {}}
		onShuffle={() => {}}
		label="Playlists"
		filterLabel="Search playlists"
		bind:query={playlistsIndex.query}
		{title}
		watch={titleEnd}
		{docked}
		{tools}
		{dock}
		bind:pinHeight
		bind:titleHeight
	>
		{@render children?.()}
	</PageHeader>
</div>

<style>
	/* Holds the sticky band and the rows (it spans the list, so the band stays pinned). */
	.index-head {
		display: contents;
	}

	/* A spacing below 0 (the raised panel's row, `--head-top` from the head) moves the heading only. */
	.heading {
		margin-top: min(var(--head-top, 0px), 0px);
	}

	/* Interim (see above): no Play and Shuffle here; New playlist takes their place. */
	.index-head :global(.toolbar > div:has(> button.primary)) {
		display: none;
	}

	.index-head :global(.toolbar > div.min-w-0:last-child) {
		display: contents;
	}

	.new-split {
		order: -1;
		display: flex;
		flex-shrink: 0;
		align-items: center;
		gap: 1px;
	}

	/* The page's primary, as Play: the theme's white, its corners and size; the ▾ shares the shape. */
	.new-main {
		display: inline-flex;
		height: var(--lib-control);
		align-items: center;
		gap: 8px;
		border-radius: var(--lib-radius) 0 0 var(--lib-radius);
		background: var(--lib-primary);
		padding-inline: var(--lib-pad);
		color: var(--lib-primary-fg);
		font-size: 13px;
		font-weight: 500;
		white-space: nowrap;
		transition: opacity 120ms var(--ease-standard);
	}

	.new-split :global(.pill) {
		min-width: 0;
		width: calc(var(--lib-control) - 4px);
		border: none;
		border-radius: 0 var(--lib-radius) var(--lib-radius) 0;
		background: var(--lib-primary);
		padding: 0;
		color: var(--lib-primary-fg);
		transition: opacity 120ms var(--ease-standard);
	}

	.new-main:hover,
	.new-split :global(.pill:hover),
	.new-split :global(.pill.open) {
		background: var(--lib-primary);
		opacity: 0.9;
	}

	.new-main:focus-visible {
		outline: none;
		box-shadow: 0 0 0 2px var(--ring);
	}
</style>
