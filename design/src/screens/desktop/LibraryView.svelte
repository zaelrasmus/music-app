<script lang="ts">
	import { formatTotal, songs } from "../../data/format";
	import { player } from "../../data/player.svelte";
	import { library, totalSecs, TRACK_COUNT, type Track } from "../../data/tracks";
	import LibraryHeader from "./LibraryHeader.svelte";
	import TrackRow from "./TrackRow.svelte";

	/**
	 * The library view, after the app's `library-view.svelte` inside
	 * `page-shell.svelte`: a fixed header over a list that scrolls. One gutter
	 * (`px-8`) for the header; rows sit one step further out (`px-5`) so their
	 * hover background bleeds slightly wider than the heading.
	 */

	let query = $state("");
	let grouped = $state(false);
	let newestFirst = $state(true);

	const filtering = $derived(query.trim() !== "");

	/** The flat list: the rendered rows, filtered and in the chosen direction. */
	const rows = $derived.by(() => {
		const needle = query.trim().toLowerCase();
		const matches = needle
			? library.filter((t) => t.title.toLowerCase().includes(needle) || t.artist.toLowerCase().includes(needle))
			: library;
		return newestFirst ? matches : [...matches].reverse();
	});

	/** By artist: every rendered row, grouped and sorted by artist name. */
	const groups = $derived.by(() => {
		const byArtist = new Map<string, Track[]>();
		for (const t of library) byArtist.set(t.artist, [...(byArtist.get(t.artist) ?? []), t]);
		return [...byArtist.entries()]
			.sort(([a], [b]) => a.localeCompare(b))
			.map(([artist, tracks]) => ({ artist, tracks }));
	});

	const shown = $derived(grouped ? groups.flatMap((g) => g.tracks) : rows);
	const ids = $derived(shown.map((t) => t.id));

	/**
	 * The whole seeded library while unfiltered (only the newest rows are
	 * rendered), the matches while searching.
	 */
	const meta = $derived(
		filtering
			? [songs(rows.length), formatTotal(rows.reduce((sum, t) => sum + t.durationSecs, 0))]
			: [songs(TRACK_COUNT), formatTotal(totalSecs)],
	);

	function shuffleAll() {
		if (ids.length === 0) return;
		if (!player.shuffle) player.toggleShuffle();
		player.playQueue(ids, Math.floor(Math.random() * ids.length));
	}
</script>

<div class="flex h-full min-h-0 flex-col">
	<header class="flex shrink-0 flex-col gap-4 px-8 pt-6 pb-4">
		<LibraryHeader
			{meta}
			empty={ids.length === 0}
			onPlay={() => player.playQueue(ids, 0)}
			onShuffle={shuffleAll}
			bind:query
			bind:grouped
			bind:newestFirst
		/>
	</header>

	<div class="scroller min-h-0 flex-1 overflow-y-auto px-5 pb-8">
		{#if grouped}
			<div class="flex flex-col gap-5">
				{#each groups as group (group.artist)}
					{@const offset = ids.indexOf(group.tracks[0].id)}
					<section class="flex flex-col gap-1">
						<h2
							class="sticky top-0 z-[1] bg-background/90 px-3 py-1.5 text-[11px] font-semibold tracking-[0.07em] text-muted-foreground uppercase backdrop-blur-sm"
						>
							{group.artist}
							<span class="opacity-60">({group.tracks.length})</span>
						</h2>
						<ul class="flex flex-col">
							{#each group.tracks as track, i (track.id)}
								<li><TrackRow {track} queueIds={ids} index={offset + i} /></li>
							{/each}
						</ul>
					</section>
				{/each}
			</div>
		{:else if rows.length === 0}
			<p class="px-3 py-6 text-sm text-muted-foreground">Nothing matches. Try a shorter search.</p>
		{:else}
			<ul class="flex flex-col">
				{#each rows as track, i (track.id)}
					<li><TrackRow {track} queueIds={ids} index={i} /></li>
				{/each}
			</ul>
		{/if}
	</div>
</div>

<style>
	/* The app's scrollbar (`layout.css`): a floating thumb, no track. */
	.scroller::-webkit-scrollbar {
		width: 10px;
	}

	.scroller::-webkit-scrollbar-track {
		background: transparent;
	}

	.scroller::-webkit-scrollbar-thumb {
		background-color: color-mix(in oklch, var(--foreground) 18%, transparent);
		border-radius: 999px;
		border: 3px solid transparent;
		background-clip: content-box;
	}

	.scroller::-webkit-scrollbar-thumb:hover {
		background-color: color-mix(in oklch, var(--foreground) 32%, transparent);
	}
</style>
