<script lang="ts">
	import Plus from "@lucide/svelte/icons/plus";
	import Check from "@lucide/svelte/icons/check";
	import X from "@lucide/svelte/icons/x";
	import { tick, untrack, type Snippet } from "svelte";
	import { KIND_LABELS, songsOf, sourceInfo, type Collection, type Song } from "../../../data/catalogue";
	import { coverSeed } from "../../../data/cover";
	import { formatTime } from "../../../data/format";
	import { history, type StreamPlay } from "../../../data/history.svelte";
	import CoverArt from "../../shared/CoverArt.svelte";
	import { pageLook } from "../library/library.svelte";
	import type { Dock } from "../library/PageHeader.svelte";
	import PageFrame from "../library/PageFrame.svelte";
	import NoticeStrip from "../playlist/NoticeStrip.svelte";
	import { playlistNotice } from "../playlist/notice.svelte";
	import { streamNotice } from "./actions";
	import CollectionRow from "./CollectionRow.svelte";
	import ResultHeader from "./ResultHeader.svelte";
	import { searchState } from "./search.svelte";
	import SearchHeader from "./SearchHeader.svelte";
	import SearchRow from "./SearchRow.svelte";

	/**
	 * The Search page for online songs (S40), on the pages' shared frame and
	 * head (`PageFrame`, `PageHeader`), so it scrolls, folds or docks in the
	 * title bar exactly as the library, a playlist and the Playlists index
	 * do. Replaces the app's `src/components/provider-search.svelte` (read
	 * only) on the old `PageShell` look; state in `search.svelte.ts`, fake
	 * answers in `data/catalogue.ts`.
	 *
	 * What the list shows:
	 * - Nothing typed (S40h): Recent searches (this visit's, a × on each) and
	 *   "Played from search" (the history's streamed plays, never saved: the
	 *   app's start page was an empty state with copy claiming that playing
	 *   saves to the library, S40j).
	 * - Results: songs as `SearchRow` (the library row's look), playlists
	 *   and artists as `CollectionRow`. While typing or switching, the last
	 *   answer stays, dimmed, the spinner in the field (S40i): no empty
	 *   flash. A first search dims the start the same way.
	 * - No results (S40d): "Nothing for “x” on YT Music", then one button per
	 *   other source that answers this kind ("Try YouTube", "Try
	 *   SoundCloud"): one request, on click, the query kept.
	 * - An error: the head's line with Retry (S40i), nothing under it.
	 * - An opened playlist or artist (S40g): its own page (`ResultHeader`)
	 *   in this same frame; the results' scroll is kept and restored on Back
	 *   (the link over the cover, Alt+Left, the mouse's back button).
	 *
	 * Notices (what a streamed Play would do, Added with Undo) use the
	 * playlist page's strip (`NoticeStrip`), as the Playlists index does.
	 */
	interface Props {
		titlebarHeight?: number;
		toolbarEnd?: number;
	}

	let { titlebarHeight = 0, toolbarEnd = 32 }: Props = $props();

	let scroller = $state<HTMLElement | null>(null);
	let collapsed = $state(false);
	let pinHeight = $state(0);
	let titleHeight = $state(0);
	/** The opened page's songs filter. */
	let filter = $state("");

	/** The toolbar docks in the title bar row as the list scrolls (S32, S41c). */
	const docking = $derived(pageLook.toolbarOnScroll === "bar" && titlebarHeight > 0);
	/** How far the view reaches up under the title bar, px: the whole bar, in every setting (S41f). */
	const reach = $derived(titlebarHeight);
	const mode = $derived(docking ? "scroll" : pageLook.titleMode);
	/** Scroll: the pinned block, and under the bar the bar over it. */
	const pin = $derived(mode === "scroll" ? pinHeight + (docking ? 0 : titlebarHeight) : 0);
	const dock = $derived<Dock | null>(
		titlebarHeight > 0 ? { bar: titlebarHeight, end: toolbarEnd, toolbar: pageLook.toolbarOnScroll } : null,
	);

	const opened = $derived(searchState.opened);
	const answer = $derived(searchState.answer);
	/** Typed, but nothing answered yet: the start stays, dimmed. */
	const waitingFirst = $derived(!searchState.blank && !answer && !searchState.error);

	const openedSongs = $derived.by(() => {
		if (!opened) return [];
		const all = songsOf(opened.collection);
		const words = filter.toLowerCase().split(/\s+/).filter(Boolean);
		if (words.length === 0) return all;
		return all.filter((s) => words.every((w) => `${s.title} ${s.artist}`.toLowerCase().includes(w)));
	});

	function onscroll() {
		if (!scroller) return;
		if (mode !== "fold") {
			collapsed = false;
			return;
		}
		const top = scroller.scrollTop;
		if (collapsed) collapsed = top > 24;
		else collapsed = top > 24 && scroller.scrollHeight - scroller.clientHeight > 140;
	}

	$effect(() => {
		void mode;
		untrack(onscroll);
	});

	async function open(collection: Collection) {
		searchState.open(collection, scroller?.scrollTop ?? 0);
		filter = "";
		await tick();
		scroller?.scrollTo({ top: 0 });
	}

	function goToArtist(song: Song) {
		searchState.openArtist(song.artistId, scroller?.scrollTop ?? 0);
		filter = "";
		tick().then(() => scroller?.scrollTo({ top: 0 }));
	}

	async function back() {
		if (!searchState.opened) return;
		searchState.back();
		filter = "";
		await tick();
		if (scroller) scroller.scrollTop = searchState.resultsScroll;
		// The field again, where the search was left.
		document.querySelector<HTMLInputElement>(".search-head input[type=search]")?.focus({ preventScroll: true });
	}

	/** Alt+Left and the mouse's back button: Back, on an opened page. */
	function onkeydown(event: KeyboardEvent) {
		if (event.altKey && event.key === "ArrowLeft" && searchState.opened) {
			event.preventDefault();
			back();
		}
	}

	function onmouseup(event: MouseEvent) {
		if (event.button === 3 && searchState.opened) {
			event.preventDefault();
			back();
		}
	}

	function playStream(entry: StreamPlay) {
		streamNotice(entry.title, entry.provider);
	}

	function saveStream(entry: StreamPlay) {
		history.saveToLibrary(entry);
		playlistNotice.show({ message: `Saved “${entry.title}” to your library` });
	}
</script>

<svelte:window {onkeydown} {onmouseup} />

{#snippet start()}
	<div class="start">
		{#if searchState.recents.length > 0}
			<section>
				<h2 class="section-title">Recent searches</h2>
				<ul class="recents">
					{#each searchState.recents as recent (recent)}
						<li class="recent">
							<button type="button" class="recent-run" onclick={() => searchState.useRecent(recent)}>{recent}</button>
							<button type="button" class="recent-remove" aria-label="Remove “{recent}” from recent searches" onclick={() => searchState.removeRecent(recent)}>
								<X class="recent-x" />
							</button>
						</li>
					{/each}
				</ul>
			</section>
		{/if}

		{#if searchState.playedFromSearch.length > 0}
			<section>
				<h2 class="section-title">Played from search</h2>
				<p class="section-hint">Streamed, not in your library. Save the ones worth keeping.</p>
				<ul class="played">
					{#each searchState.playedFromSearch as entry (entry.key)}
						<li class="played-row">
							<button type="button" class="played-main" onclick={() => playStream(entry)} aria-label="Play {entry.title}">
								<CoverArt seed={coverSeed(entry)} class="size-10 rounded-md" glyph={false} />
								<span class="played-text">
									<span class="played-title">{entry.title}</span>
									<span class="played-by">
										<span class="mark" aria-label={entry.provider}>{entry.provider === "YouTube" ? "YT" : "SC"}</span>
										<span class="truncate">{entry.artist}</span>
									</span>
								</span>
							</button>
							{#if entry.saved}
								<span class="played-saved" title="Saved to your library"><Check class="played-icon" /></span>
							{:else}
								<button type="button" class="played-save" title="Save to library" aria-label="Save {entry.title} to your library" onclick={() => saveStream(entry)}>
									<Plus class="played-icon" />
								</button>
							{/if}
							<span class="played-duration">{formatTime(entry.durationSecs)}</span>
						</li>
					{/each}
				</ul>
			</section>
		{/if}
	</div>
{/snippet}

{#snippet results()}
	{#if answer}
		{#if answer.results.length === 0}
			<div class="state">
				<p class="text-sm font-medium">Nothing for “{answer.query.trim()}” on {sourceInfo(answer.source).name}</p>
				<p class="text-[13px] text-muted-foreground">
					{searchState.alternatives.length > 0
						? `Each source has its own catalogue: try the same search on another.`
						: `Try fewer words.`}
				</p>
				{#if searchState.alternatives.length > 0}
					<div class="mt-3 flex flex-wrap gap-2">
						{#each searchState.alternatives as alt (alt)}
							<button type="button" class="page-button try" onclick={() => searchState.setSource(alt)}>Try {sourceInfo(alt).name}</button>
						{/each}
					</div>
				{/if}
			</div>
		{:else}
			<ul class="list" aria-label="{KIND_LABELS[answer.kind]} on {sourceInfo(answer.source).name}">
				{#each answer.results as result (result.id)}
					<li>
						{#if result.kind === "track"}
							<SearchRow song={result} ongoartist={goToArtist} />
						{:else}
							<CollectionRow collection={result} onopen={() => open(result)} />
						{/if}
					</li>
				{/each}
			</ul>
		{/if}
	{/if}
{/snippet}

{#snippet body()}
	<div class="body" class:dimmed={searchState.busy && !opened} aria-busy={searchState.busy}>
		{#if opened}
			{#if openedSongs.length === 0}
				<div class="state">
					<p class="text-sm font-medium">{filter.trim() ? `No songs match “${filter.trim()}”` : "Nothing in here yet"}</p>
				</div>
			{:else}
				<ul class="list" aria-label="Songs in {opened.collection.name}">
					{#each openedSongs as song (song.id)}
						<li><SearchRow {song} ongoartist={goToArtist} /></li>
					{/each}
				</ul>
			{/if}
		{:else if searchState.blank || waitingFirst}
			{@render start()}
		{:else}
			{@render results()}
		{/if}
	</div>
{/snippet}

{#snippet header(children?: Snippet)}
	{#if opened}
		<ResultHeader
			collection={opened.collection}
			query={opened.query}
			{mode}
			{collapsed}
			bind:filter
			shown={openedSongs.length}
			onback={back}
			{dock}
			bind:pinHeight
			bind:titleHeight
		>
			{@render children?.()}
		</ResultHeader>
	{:else}
		<SearchHeader {mode} {collapsed} {dock} autofocus={!searchState.openOnLoad} bind:pinHeight bind:titleHeight>
			{@render children?.()}
		</SearchHeader>
	{/if}
{/snippet}

{#snippet head()}
	{@render header()}
{/snippet}

{#snippet notice()}
	<NoticeStrip />
{/snippet}

<PageFrame {reach} {pin} bind:scroller {onscroll} head={mode === "scroll" ? undefined : head} aside={notice}>
	{#if mode === "scroll"}
		{@render header(body)}
	{:else}
		{@render body()}
	{/if}
</PageFrame>

<style>
	/* The rows' left edge on the title's (32px): their own 12px padding comes out of it. */
	.body {
		padding: 0 20px 32px;
		transition: opacity 120ms var(--ease-standard);
	}

	/* What was on screen stays while the next answer comes (S40i). */
	.body.dimmed {
		opacity: 0.5;
	}

	.list {
		display: flex;
		flex-direction: column;
	}

	.list > li:has(:global(.pill.open)) {
		position: relative;
		z-index: 2;
	}

	.state {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 4px;
		padding: 24px 12px;
	}

	.try {
		font-size: 13px;
		font-weight: 500;
	}

	.try:focus-visible {
		outline: none;
		box-shadow: 0 0 0 2px var(--ring);
	}

	.start {
		display: flex;
		flex-direction: column;
		gap: 28px;
		padding: 8px 12px 0;
	}

	.section-title {
		font-size: 15px;
		font-weight: 600;
	}

	.section-hint {
		margin-top: 2px;
		color: var(--muted-foreground);
		font-size: 12px;
	}

	.recents {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
		margin-top: 10px;
	}

	/* A chip: the query to run again, and its own × to forget it. */
	.recent {
		display: flex;
		height: 30px;
		align-items: center;
		border-radius: 999px;
		background: color-mix(in oklch, var(--foreground) 8%, transparent);
		transition: background-color 120ms var(--ease-standard);
	}

	.recent:hover {
		background: color-mix(in oklch, var(--foreground) 12%, transparent);
	}

	.recent-run {
		height: 100%;
		border-radius: 999px 0 0 999px;
		padding: 0 6px 0 12px;
		font-size: 13px;
	}

	.recent-remove {
		display: grid;
		width: 22px;
		height: 22px;
		margin-right: 4px;
		place-items: center;
		border-radius: 999px;
		color: var(--muted-foreground);
	}

	.recent-remove:hover {
		background: color-mix(in oklch, var(--foreground) 12%, transparent);
		color: var(--foreground);
	}

	.recent-run:focus-visible,
	.recent-remove:focus-visible,
	.played-main:focus-visible,
	.played-save:focus-visible {
		outline: none;
		box-shadow: 0 0 0 2px var(--ring);
	}

	.recent :global(.recent-x) {
		width: 12px;
		height: 12px;
	}

	.played {
		display: flex;
		flex-direction: column;
		margin: 8px -12px 0;
	}

	.played-row {
		display: flex;
		align-items: center;
		gap: 12px;
		border-radius: 8px;
		padding: 0 16px 0 12px;
		transition: background-color 120ms var(--ease-standard);
	}

	.played-row:hover {
		background: color-mix(in oklch, var(--foreground) 4%, transparent);
	}

	.played-main {
		display: flex;
		min-width: 0;
		flex: 1;
		align-items: center;
		gap: 12px;
		border-radius: 6px;
		padding-block: 10px;
		text-align: left;
	}

	.played-text {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 3px;
	}

	.played-title {
		overflow: hidden;
		font-size: 13px;
		line-height: 1.25;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.played-by {
		display: flex;
		min-width: 0;
		align-items: center;
		gap: 6px;
		color: var(--muted-foreground);
		font-size: 11px;
		line-height: 1.25;
	}

	.mark {
		flex-shrink: 0;
		padding: 0 4px;
		border: 1px solid color-mix(in oklab, var(--foreground) 22%, transparent);
		border-radius: 3px;
		font-size: 9px;
		font-weight: 600;
		line-height: 13px;
		letter-spacing: 0.04em;
	}

	.played-save,
	.played-saved {
		display: grid;
		width: 32px;
		height: 32px;
		flex-shrink: 0;
		place-items: center;
		border-radius: 6px;
		color: var(--muted-foreground);
	}

	.played-save {
		opacity: 0;
		transition: opacity 120ms var(--ease-standard);
	}

	.played-row:hover .played-save,
	.played-save:focus-visible {
		opacity: 1;
	}

	.played-save:hover {
		background: var(--accent);
		color: var(--foreground);
	}

	.played-saved {
		color: var(--foreground);
	}

	.played-row :global(.played-icon) {
		width: 16px;
		height: 16px;
	}

	.played-duration {
		width: 48px;
		flex-shrink: 0;
		padding-right: 8px;
		color: var(--muted-foreground);
		font-size: 12px;
		font-variant-numeric: tabular-nums;
		text-align: right;
	}
</style>
