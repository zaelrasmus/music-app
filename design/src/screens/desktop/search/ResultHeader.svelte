<script lang="ts">
	import ArrowLeft from "@lucide/svelte/icons/arrow-left";
	import Check from "@lucide/svelte/icons/check";
	import Ellipsis from "@lucide/svelte/icons/ellipsis";
	import Plus from "@lucide/svelte/icons/plus";
	import type { Snippet } from "svelte";
	import { formatCount, PROVIDER_NAMES, resultSeed, songsOf, type Collection } from "../../../data/catalogue";
	import { formatTotal, songs } from "../../../data/format";
	import ChoiceMenu from "../library/ChoiceMenu.svelte";
	import { pageLook, type TitleMode } from "../library/library.svelte";
	import PageHeader from "../library/PageHeader.svelte";
	import { playlistCover } from "../playlist/covers.svelte";
	import { openOn, playCollection, toggleSaved } from "./actions";
	import { searchState } from "./search.svelte";

	/**
	 * An opened playlist or artist result (S40g), in the playlist page's
	 * design (`playlist/PlaylistHeader.svelte`, read only: it takes a
	 * library playlist, with rename, description and kinds a result does not
	 * have), on the same `PageHeader`: the cover (176px, round for an
	 * artist, the lab's generated artwork as the playlist pages'), a kind
	 * label ("Playlist on YouTube"), the name, the meta ("by Retro Lounge ·
	 * 24 songs · 1 hr 32 min"; an artist: "1.2M subscribers · 18 songs"),
	 * then the toolbar: Play, Shuffle, the filter (this list's songs), Save
	 * to library (a playlist of your own in the app, `importCollection`;
	 * "Saved" with a check once done) and ⋯ (Open on <service>). Docks like
	 * every page, the docked name with a 20px cover (S32 decision, L45).
	 *
	 * Back (S40g): a quiet link over the cover, "Results for “night”",
	 * returning to the search with its results and scroll as they were;
	 * also Alt+Left and the mouse's back button (`SearchView`). The app's
	 * "Back to playlists" said the wrong place.
	 */
	interface Props {
		collection: Collection;
		/** The search behind this page ("" when it was opened by URL alone). */
		query: string;
		mode: TitleMode;
		collapsed?: boolean;
		/** The songs filter. */
		filter?: string;
		/** Shown songs while filtering. */
		shown: number;
		onback: () => void;
		children?: Snippet;
		pinHeight?: number;
		titleHeight?: number;
		dock?: { bar: number; end: number } | null;
	}

	let {
		collection,
		query,
		mode,
		collapsed = false,
		filter = $bindable(""),
		shown,
		onback,
		children,
		pinHeight = $bindable(0),
		titleHeight = $bindable(0),
		dock = null,
	}: Props = $props();

	let lastLine = $state<HTMLElement | null>(null);

	const artist = $derived(collection.kind === "artist");
	const tracks = $derived(songsOf(collection));
	const cover = $derived(playlistCover(resultSeed(collection)));
	const saved = $derived(searchState.saved.has(collection.id));
	const total = $derived(tracks.length);
	const filtering = $derived(filter.trim() !== "");

	const meta = $derived.by(() => {
		if (filtering) return `${shown} of ${songs(total)}`;
		const parts: string[] = [];
		if (artist && collection.followers !== null) {
			parts.push(`${formatCount(collection.followers)} ${collection.provider === "soundcloud" ? "followers" : "subscribers"}`);
		}
		if (!artist && collection.owner) parts.push(`by ${collection.owner}`);
		parts.push(songs(total));
		const length = formatTotal(tracks.reduce((sum, s) => sum + s.durationSecs, 0));
		if (length) parts.push(length);
		return parts.join(" · ");
	});

	const docked = $derived(pageLook.dockedName ? { name: collection.name, meta: songs(filtering ? shown : total), cover } : null);

	const moreGroups = $derived([
		{
			kind: "action" as const,
			label: artist ? "Artist" : "Playlist",
			options: [{ value: "open", label: `Open on ${PROVIDER_NAMES[collection.provider]}` }],
			onselect: () => openOn(collection.provider),
		},
	]);
</script>

{#snippet title()}
	<button type="button" class="back" onclick={onback} title="Back to the results (Alt+Left)">
		<ArrowLeft class="back-icon" />
		{query ? `Results for “${query.trim()}”` : "Search"}
	</button>
	<div class="title-row">
		<span class="cover" class:round={artist} style:background={cover} aria-hidden="true"></span>
		<div class="flex min-w-0 flex-1 flex-col">
			<span class="kind">{artist ? "Artist" : "Playlist"} on {PROVIDER_NAMES[collection.provider]}</span>
			<h1 class="name" title={collection.name}>{collection.name}</h1>
			<p class="mt-1 truncate text-[13px] text-muted-foreground" bind:this={lastLine}>{meta}</p>
		</div>
	</div>
{/snippet}

{#snippet tools()}
	<button type="button" class="save page-button" class:saved aria-pressed={saved} onclick={() => toggleSaved(collection)}>
		{#if saved}
			<Check class="save-icon" />
			Saved
		{:else}
			<Plus class="save-icon" />
			Save to library
		{/if}
	</button>

	<ChoiceMenu label="More for {collection.name}" groups={moreGroups} width={192} square>
		{#snippet trigger()}
			<Ellipsis class="size-4" />
		{/snippet}
	</ChoiceMenu>
{/snippet}

<PageHeader
	{mode}
	{collapsed}
	empty={total === 0}
	onPlay={() => playCollection(collection, false)}
	onShuffle={() => playCollection(collection, true)}
	label={collection.name}
	filterLabel={artist ? "Filter songs" : "Filter playlist"}
	bind:query={filter}
	{title}
	watch={lastLine}
	{docked}
	{tools}
	{dock}
	bind:pinHeight
	bind:titleHeight
>
	{@render children?.()}
</PageHeader>

<style>
	/* Over the cover, a quiet link; a spacing below 0 (the raised panel's row, `--head-top`) moves it, never the toolbar. */
	.back {
		display: inline-flex;
		max-width: 100%;
		align-items: center;
		gap: 6px;
		margin: min(var(--head-top, 0px), 0px) 0 12px -6px;
		border-radius: 6px;
		padding: 3px 6px;
		overflow: hidden;
		color: var(--muted-foreground);
		font-size: 12px;
		font-weight: 500;
		text-overflow: ellipsis;
		white-space: nowrap;
		transition:
			background-color 120ms var(--ease-standard),
			color 120ms var(--ease-standard);
	}

	.back:hover {
		background: color-mix(in oklch, var(--foreground) 8%, transparent);
		color: var(--foreground);
	}

	.back:focus-visible,
	.save:focus-visible {
		outline: none;
		box-shadow: 0 0 0 2px var(--ring);
	}

	.back :global(.back-icon) {
		width: 14px;
		height: 14px;
		flex-shrink: 0;
	}

	/* The playlist page's title row: the cover and the text on one bottom line. */
	.title-row {
		display: flex;
		align-items: flex-end;
		gap: 24px;
	}

	.cover {
		width: 176px;
		height: 176px;
		flex-shrink: 0;
		border-radius: 10px;
		box-shadow: 0 10px 30px -12px rgb(0 0 0 / 0.55);
	}

	.cover.round {
		border-radius: 999px;
	}

	.kind {
		color: var(--muted-foreground);
		font-size: 12px;
		font-weight: 500;
	}

	.name {
		margin-top: 2px;
		overflow: hidden;
		font-size: 36px;
		font-weight: 700;
		line-height: 1.15;
		letter-spacing: -0.02em;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.save {
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
		gap: 8px;
		font-size: 13px;
		font-weight: 500;
		white-space: nowrap;
	}

	.save :global(.save-icon) {
		width: 16px;
		height: 16px;
	}
</style>
