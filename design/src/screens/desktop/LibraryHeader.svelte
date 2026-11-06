<script lang="ts" module>
	export { DOCK_GAP } from "./library/PageHeader.svelte";
</script>

<script lang="ts">
	import ArrowDownWideNarrow from "@lucide/svelte/icons/arrow-down-wide-narrow";
	import ArrowUpNarrowWide from "@lucide/svelte/icons/arrow-up-narrow-wide";
	import ChevronDown from "@lucide/svelte/icons/chevron-down";
	import Disc3 from "@lucide/svelte/icons/disc-3";
	import List from "@lucide/svelte/icons/list";
	import Users from "@lucide/svelte/icons/users";
	import type { Snippet } from "svelte";
	import { songs } from "../../data/format";
	import { totalSecs, TRACK_COUNT } from "../../data/tracks";
	import ActiveFilters from "./library/ActiveFilters.svelte";
	import ChoiceMenu from "./library/ChoiceMenu.svelte";
	import {
		defaultDirection,
		directional,
		libraryState,
		SORT_OPTIONS,
		sortLabel,
		type Direction,
		type LibraryLayout,
		type Sort,
		type TitleMode,
	} from "./library/library.svelte";
	import PageHeader from "./library/PageHeader.svelte";
	import TagsPopover from "./library/TagsPopover.svelte";
	import { formatLibraryTotal } from "./library/total";

	/**
	 * The library's head (S29a-c), after the app's `list-header.svelte`: the
	 * title and its meta over one toolbar row. Play and Shuffle on the left,
	 * then on the right the filter, Tags, Sort and View. Nothing is disabled
	 * by another control: grouping takes the filtered, sorted list. The
	 * active tag filters show under the row (S29e).
	 *
	 * The frame (how the title scrolls, folds or docks, S30-S32), Play,
	 * Shuffle, the filter (S34d) and the docked name (S34e) are the shared
	 * `PageHeader` (S35: the playlist page uses the same), where their notes
	 * live. This file is what only the library has: its title and meta, its
	 * Sort and View menus, and the library's tag filter.
	 *
	 * Labels (S34c): Compact leaves Tags and View their icons (View's shows
	 * the current view, Tags keeps its count badge), their names in tooltips
	 * and accessible names; Sort keeps its word, the one thing an icon cannot
	 * say. Narrow still drops Shuffle's word.
	 *
	 * Docked name (S34e): "Library · 10000 songs" (filtering: the matches),
	 * once the meta line has scrolled out.
	 *
	 * After the app: `list-header.svelte` takes one row; `search-field.svelte`
	 * becomes the compact filter with `Ctrl+F` and `/`; `sort-control.svelte`
	 * becomes the one Sort menu; the grouped switch becomes the View menu.
	 */
	interface Props {
		mode: TitleMode;
		/** Fold: the list has scrolled, fold the title away. */
		collapsed?: boolean;
		empty: boolean;
		onPlay: () => void;
		onShuffle: () => void;
		/** Scroll: the list, after the pinned toolbar (a sticky toolbar needs the rows as siblings). */
		children?: Snippet;
		/** Scroll: the pinned block's height, px. */
		pinHeight?: number;
		/** Scroll: the title block's height, px. */
		titleHeight?: number;
		/** Docking: the title bar's height and what the toolbar keeps clear at its right end, px (implies Scroll). */
		dock?: { bar: number; end: number } | null;
	}

	let {
		mode,
		collapsed = false,
		empty,
		onPlay,
		onShuffle,
		children,
		pinHeight = $bindable(0),
		titleHeight = $bindable(0),
		dock = null,
	}: Props = $props();

	let heading = $state<HTMLElement | null>(null);
	let metaLine = $state<HTMLElement | null>(null);
	/** The title's last line (the meta, else the heading): the docked name waits for it. */
	const titleEnd = $derived(metaLine ?? heading);

	const compact = $derived(libraryState.labels === "compact");

	/** The whole seeded library at rest (only some rows render), the matches while filtering. */
	const meta = $derived(
		(libraryState.filtering
			? [
					songs(libraryState.results.length),
					formatLibraryTotal(libraryState.results.reduce((sum, t) => sum + t.durationSecs, 0)),
				]
			: [songs(TRACK_COUNT), formatLibraryTotal(totalSecs)]
		).filter((m): m is string => !!m),
	);

	const docked = $derived(
		libraryState.dockedName
			? { name: "Library", meta: songs(libraryState.filtering ? libraryState.results.length : TRACK_COUNT) }
			: null,
	);

	const option = $derived(SORT_OPTIONS.find((o) => o.id === libraryState.sort)!);

	/** Sort by, then (only when the field has two directions) its own words, the natural one first. */
	const sortGroups = $derived.by(() => {
		const groups = [
			{
				label: "Sort by",
				options: SORT_OPTIONS.map((o) => ({
					value: o.id as string,
					label: sortLabel(o.id, libraryState.searching),
					hint: o.hint,
				})),
				value: libraryState.sort as string,
				onselect: (v: string) => {
					libraryState.sort = v as Sort;
				},
			},
		];
		if (directional(libraryState.sort)) {
			const natural = defaultDirection(libraryState.sort);
			const other: Direction = natural === "asc" ? "desc" : "asc";
			groups.push({
				label: "Order",
				options: [natural, other].map((d) => ({ value: d, label: d === "asc" ? option.asc : option.desc, hint: undefined })),
				value: libraryState.direction,
				onselect: (v: string) => {
					libraryState.direction = v as Direction;
				},
			});
		}
		return groups;
	});

	const layouts: { value: LibraryLayout; label: string }[] = [
		{ value: "flat", label: "Flat list" },
		{ value: "artist", label: "By artist" },
		{ value: "album", label: "By album" },
	];

	const layoutLabel = $derived(layouts.find((l) => l.value === libraryState.layout)!.label);

	/** The layout, then what rows carry (S30c): density is a matter of taste, so both stay one click away. */
	const viewGroups = $derived([
		{
			label: "View",
			options: layouts,
			value: libraryState.layout,
			onselect: (v: LibraryLayout) => (libraryState.layout = v),
		},
		{
			kind: "checkbox" as const,
			label: "Show in rows",
			options: [
				{ value: "tags", label: "Tags", checked: libraryState.showTags },
				{
					value: "detail",
					label: "Sort detail",
					checked: libraryState.showDetail,
					hint: "The sorted value (date added, last played, plays) when the row does not already show it.",
				},
			],
			ontoggle: (v: string) => {
				if (v === "tags") libraryState.showTags = !libraryState.showTags;
				else libraryState.showDetail = !libraryState.showDetail;
			},
		},
	]);
</script>

{#snippet title()}
	<h1 bind:this={heading} class="heading truncate text-[28px] leading-[1.15] font-bold tracking-[-0.02em]">Library</h1>
	{#if meta.length > 0}
		<p bind:this={metaLine} class="mt-1 truncate text-[13px] text-muted-foreground">{meta.join(" · ")}</p>
	{/if}
{/snippet}

{#snippet tools()}
	<TagsPopover {compact} />

	<ChoiceMenu label="Sort: {sortLabel(libraryState.sort, libraryState.searching)}" groups={sortGroups}>
		{#snippet trigger()}
			{#if directional(libraryState.sort)}
				{#if libraryState.direction === "desc"}
					<ArrowDownWideNarrow class="size-4 text-muted-foreground" />
				{:else}
					<ArrowUpNarrowWide class="size-4 text-muted-foreground" />
				{/if}
			{/if}
			<!-- Both words in one cell, the other one hidden: Default reads Artist at rest and
			     Best match while filtering, and the pill keeps the wider one's width either way. -->
			<span class="sort-word">
				{#each [false, true] as searching (searching)}
					<span class:unseen={searching !== libraryState.searching} aria-hidden={searching !== libraryState.searching}>
						{sortLabel(libraryState.sort, searching)}
					</span>
				{/each}
			</span>
			<ChevronDown class="size-3.5 text-muted-foreground" />
		{/snippet}
	</ChoiceMenu>

	<ChoiceMenu label="View: {layoutLabel}" groups={viewGroups} width={176} square={compact}>
		{#snippet trigger()}
			{#if libraryState.layout === "artist"}
				<Users class="size-4" />
			{:else if libraryState.layout === "album"}
				<Disc3 class="size-4" />
			{:else}
				<List class="size-4" />
			{/if}
			{#if !compact}
				<span class="label">{layoutLabel}</span>
				<ChevronDown class="size-3.5 text-muted-foreground" />
			{/if}
		{/snippet}
	</ChoiceMenu>
{/snippet}

{#snippet filters()}
	<ActiveFilters />
{/snippet}

<PageHeader
	{mode}
	{collapsed}
	{empty}
	{onPlay}
	{onShuffle}
	label="Library"
	filterLabel="Filter library"
	bind:query={libraryState.query}
	{title}
	watch={titleEnd}
	{docked}
	{tools}
	strip={libraryState.tagFiltering ? filters : undefined}
	{dock}
	bind:pinHeight
	bind:titleHeight
>
	{@render children?.()}
</PageHeader>

<style>
	/* A spacing below 0 (the raised panel's row, S30b, `--head-top` from the head) moves the heading only, never the toolbar. */
	.heading {
		margin-top: min(var(--head-top, 0px), 0px);
	}

	.sort-word {
		display: grid;
	}

	.sort-word > span {
		grid-area: 1 / 1;
	}

	.unseen {
		visibility: hidden;
	}
</style>
