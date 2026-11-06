<script lang="ts">
	import { onMount, tick, untrack } from "svelte";
	import { player } from "../../data/player.svelte";
	import { tagStore } from "../../data/tags.svelte";
	import { directional, letterOf, libraryState, sortValue } from "./library/library.svelte";
	import type { Dock } from "./library/PageHeader.svelte";
	import LetterRail from "./library/LetterRail.svelte";
	import PageFrame from "./library/PageFrame.svelte";
	import LibraryHeader, { dockGap } from "./LibraryHeader.svelte";
	import TrackRow from "./TrackRow.svelte";

	/**
	 * The library view, after the app's `library-view.svelte` inside
	 * `page-shell.svelte`: a fixed header over a list that scrolls. One gutter
	 * (`px-8`) for the header; rows sit one step further out (`px-5`) so their
	 * hover background bleeds slightly wider than the heading.
	 *
	 * The list is `libraryState`'s (S29): filtered by text and tags, sorted,
	 * then flat or grouped by artist or album; the queue a row plays into is
	 * exactly what is displayed. The letter rail (S29h) sits beside the
	 * scroller in a wrapper that does not scroll.
	 *
	 * Where the head goes follows the title switch (S30a): above the scroller
	 * (Fold, Fixed), or inside it with the rows as its children (Scroll), so
	 * its toolbar can pin while the title scrolls away. `pin` is the pinned
	 * block's height: the group headings stick under it, and the scroll
	 * padding keeps the rail's jumps and keyboard focus clear of it. The
	 * head's top spacing follows the right panel's settings, not whether it is
	 * open (S30b, `PageHeader`).
	 *
	 * Title bar (S41): the view reaches up under the title bar by its height
	 * (`reach`) in every setting, as a raised right panel does, and the head
	 * pads itself down by the bar, so at rest everything sits under the bar.
	 * Toolbar on scroll, In the bar (S32): the head lays out as Scroll
	 * whatever the Title switch, and the same pinned toolbar (with the
	 * filters strip) scrolls up until it docks in the title bar row. Under
	 * the bar: the Title switch applies, and Scroll's pinned toolbar sticks
	 * under the bar (`pin` counts the bar). The rail starts below the head
	 * at rest, as in Scroll, and its jumps land under the pinned toolbar.
	 *
	 * Rows carry tags and the sorted value only while the View menu shows
	 * them (S30c).
	 *
	 * The frame (root, look variables, scroller and its scrollbar) and the
	 * head's shared parts are `library/PageFrame` and `library/PageHeader`
	 * (S35: the playlist page is laid out by the same two, from the same
	 * switches), where the notes on the look (S33, S34b) and the scroller
	 * live. Clear filters is the frame's `.page-button`, in the toolbar's
	 * shape.
	 */

	interface Props {
		/** The title bar's height, px (0 until measured). */
		titlebarHeight?: number;
		/** Docking: what the toolbar keeps clear at its right end, px (the layout's, by settings). */
		toolbarEnd?: number;
	}

	let { titlebarHeight = 0, toolbarEnd = 32 }: Props = $props();

	let scroller = $state<HTMLElement | null>(null);
	let collapsed = $state(false);
	let pinHeight = $state(0);
	let titleHeight = $state(0);

	/** The toolbar docks in the title bar row as the list scrolls (S32, S41c). */
	const docking = $derived(libraryState.toolbarOnScroll === "bar" && titlebarHeight > 0);
	/** How far the view reaches up under the title bar, px: the whole bar, in every setting (S41f). */
	const reach = $derived(titlebarHeight);
	const mode = $derived(docking ? "scroll" : libraryState.titleMode);
	/** Scroll: the pinned block, and under the bar the bar over it. */
	const pin = $derived(mode === "scroll" ? pinHeight + (docking ? 0 : titlebarHeight) : 0);
	const dock = $derived<Dock | null>(
		titlebarHeight > 0 ? { bar: titlebarHeight, end: toolbarEnd, toolbar: libraryState.toolbarOnScroll } : null,
	);
	/** Scroll: the rail starts below the head at rest, so it never sits beside the toolbar (docking: past the gap under the band too). */
	const railTop = $derived(mode === "scroll" ? titleHeight + pinHeight + (docking ? dockGap(titlebarHeight) : 0) + 8 : 8);

	const ids = $derived(libraryState.shown.map((t) => t.id));
	const flat = $derived(libraryState.layout === "flat");

	/** Where each group starts in the queue. */
	const offsets = $derived.by(() => {
		const map = new Map<string, number>();
		let at = 0;
		for (const group of libraryState.groups) {
			map.set(group.key, at);
			at += group.tracks.length;
		}
		return map;
	});

	/**
	 * The first row (flat) or group per letter, in display order, for the
	 * rail: `data-letter` goes on those only.
	 */
	const firsts = $derived.by(() => {
		const field = libraryState.letterField;
		const map = new Map<string | number, string>();
		if (field === null) return map;
		const seen = new Set<string>();
		const mark = (key: string | number, text: string) => {
			const letter = letterOf(text);
			if (seen.has(letter)) return;
			seen.add(letter);
			map.set(key, letter);
		};
		if (flat) for (const track of libraryState.results) mark(track.id, track[field]);
		else for (const group of libraryState.groups) mark(group.key, group.title);
		return map;
	});

	const present = $derived(new Set(firsts.values()));

	const railShown = $derived(libraryState.letterRail && libraryState.letterField !== null && libraryState.shown.length > 30);

	/** Z–A lists get a Z–A rail. Album groups always run A–Z. */
	const descending = $derived(
		libraryState.direction === "desc" &&
			directional(libraryState.sort) &&
			(flat || (libraryState.layout === "artist" && libraryState.sort === "artist")),
	);

	/**
	 * Fold the title once the list has scrolled. Only when the list overflows
	 * by more than the title's own height, or folding it would end the
	 * overflow and unfold it again.
	 */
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

	// The switch flipped: settle at once rather than on the next scroll.
	$effect(() => {
		void mode;
		untrack(onscroll);
	});

	onMount(async () => {
		if (!libraryState.scrollOnLoad || !scroller) return;
		await tick();
		scroller.scrollTop = libraryState.scrollOnLoad;
		onscroll();
	});

	/** Row contents the View menu hides (S30c): no tags, and the end slot as it is without a sorted value. */
	function tagsOf(id: number) {
		return libraryState.showTags ? tagStore.forTrack(id) : [];
	}

	function detailOf(track: (typeof libraryState.shown)[number]) {
		return libraryState.showDetail ? sortValue(track, libraryState.sort) : null;
	}

	function shuffleAll() {
		if (ids.length === 0) return;
		if (!player.shuffle) player.toggleShuffle();
		player.playQueue(ids, Math.floor(Math.random() * ids.length));
	}
</script>

{#snippet list()}
	<div class="rows px-5 pb-8" class:railed={railShown}>
		{#if libraryState.shown.length === 0}
			<div class="flex flex-col items-start gap-1 px-3 py-6">
				<p class="text-sm font-medium">Nothing matches</p>
				<p class="text-[13px] text-muted-foreground">Try a shorter filter, or clear the tag filters.</p>
				<button
					type="button"
					class="page-button mt-3 inline-flex items-center text-[13px] font-medium transition-colors duration-quick ease-standard focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
					onclick={() => libraryState.clearAll()}
				>
					Clear filters
				</button>
			</div>
		{:else if flat}
			<ul class="flex flex-col">
				{#each libraryState.results as track, i (track.id)}
					<li data-letter={firsts.get(track.id)}>
						<TrackRow {track} queueIds={ids} index={i} tags={tagsOf(track.id)} detail={detailOf(track)} />
					</li>
				{/each}
			</ul>
		{:else}
			<div class="flex flex-col gap-5">
				{#each libraryState.groups as group (group.key)}
					{@const offset = offsets.get(group.key) ?? 0}
					<section class="flex flex-col gap-1" data-letter={firsts.get(group.key)}>
						<h2
							style:top="{pin}px"
							class="sticky z-[1] truncate bg-background px-3 py-1.5 text-[11px] font-semibold tracking-[0.07em] text-muted-foreground uppercase"
						>
							<span class="text-foreground/80">{group.title}</span>
							{#if group.subtitle}
								<span class="opacity-70"> · {group.subtitle}</span>
							{/if}
							<span class="opacity-60">({group.tracks.length})</span>
						</h2>
						<ul class="flex flex-col">
							{#each group.tracks as track, i (track.id)}
								<li>
									<TrackRow {track} queueIds={ids} index={offset + i} tags={tagsOf(track.id)} detail={detailOf(track)} />
								</li>
							{/each}
						</ul>
					</section>
				{/each}
			</div>
		{/if}
	</div>
{/snippet}

<!-- Fold, Fixed: the head above the scroller. -->
{#snippet head()}
	<LibraryHeader {mode} {collapsed} empty={ids.length === 0} onPlay={() => player.playQueue(ids, 0)} onShuffle={shuffleAll} {dock} />
{/snippet}

{#snippet rail()}
	<LetterRail {scroller} {present} {descending} />
{/snippet}

<PageFrame {reach} {pin} {railTop} bind:scroller {onscroll} head={mode === "scroll" ? undefined : head} aside={railShown ? rail : undefined}>
	{#if mode === "scroll"}
		<LibraryHeader
			{mode}
			empty={ids.length === 0}
			onPlay={() => player.playQueue(ids, 0)}
			onShuffle={shuffleAll}
			{dock}
			bind:pinHeight
			bind:titleHeight
		>
			{@render list()}
		</LibraryHeader>
	{:else}
		{@render list()}
	{/if}
</PageFrame>

<style>
	/* Room for the rail, so the rows' end slots stay clear of it. */
	.rows.railed {
		padding-right: 36px;
	}
</style>
