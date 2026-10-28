<script lang="ts">
	import RefreshCw from "@lucide/svelte/icons/refresh-cw";
	import { songs } from "../../data/format";
	import { library, TRACK_COUNT, type Track } from "../../data/tracks";
	import TrackItem from "./TrackItem.svelte";

	/**
	 * The library tab (`LibraryScreen.kt`): Tracks / Artists chips, the sort
	 * menu and Rescan on one row, then the count and the list, or the list
	 * grouped under artist headings.
	 */

	let mode = $state<"tracks" | "artists">("tracks");

	const ids = $derived(library.map((t) => t.id));

	const groups = $derived.by(() => {
		const byArtist = new Map<string, Track[]>();
		for (const t of library) byArtist.set(t.artist, [...(byArtist.get(t.artist) ?? []), t]);
		return [...byArtist.entries()]
			.sort(([a], [b]) => a.localeCompare(b))
			.map(([artist, tracks]) => ({ artist, tracks }));
	});
	const groupedIds = $derived(groups.flatMap((g) => g.tracks.map((t) => t.id)));

	/** Material 3 FilterChip: outlined at rest, filled with the secondary container when selected. */
	const chip = "inline-flex h-8 items-center rounded-lg px-4 text-sm font-medium transition-colors duration-quick ease-standard";
</script>

<!-- The controls stay put while the list scrolls under them. -->
<div class="sticky top-0 z-[1] bg-background" style:padding-top="var(--safe-top, 0px)">
	<div class="flex items-center gap-2 pt-1 pr-1 pl-4">
		<button
			type="button"
			class="{chip} {mode === 'tracks' ? 'bg-secondary text-secondary-foreground' : 'border border-border text-muted-foreground'}"
			aria-pressed={mode === "tracks"}
			onclick={() => (mode = "tracks")}
		>
			Tracks
		</button>
		<button
			type="button"
			class="{chip} {mode === 'artists' ? 'bg-secondary text-secondary-foreground' : 'border border-border text-muted-foreground'}"
			aria-pressed={mode === "artists"}
			onclick={() => (mode = "artists")}
		>
			Artists
		</button>
		<span class="flex-1"></span>
		{#if mode === "tracks"}
			<!-- The sort menu (not built); the label matches the list's order. -->
			<button
				type="button"
				class="h-10 truncate rounded-full px-3 text-sm font-medium text-primary transition-colors duration-quick ease-standard active:bg-foreground/10"
			>
				Date added: Newest first
			</button>
		{/if}
		<button
			type="button"
			class="grid size-12 shrink-0 place-items-center rounded-full text-muted-foreground transition-colors duration-quick ease-standard active:bg-foreground/10"
			aria-label="Rescan"
		>
			<RefreshCw class="size-5" />
		</button>
	</div>
</div>

{#if mode === "tracks"}
	<p class="px-4 py-2 text-sm text-muted-foreground">{songs(TRACK_COUNT)}</p>
	{#each library as track, i (track.id)}
		<TrackItem {track} queueIds={ids} index={i} />
	{/each}
{:else}
	{#each groups as group (group.artist)}
		{@const offset = groupedIds.indexOf(group.tracks[0].id)}
		<h2 class="px-4 pt-4 pb-1 text-sm font-medium text-primary">{group.artist} ({group.tracks.length})</h2>
		{#each group.tracks as track, i (track.id)}
			<TrackItem {track} queueIds={groupedIds} index={offset + i} />
		{/each}
	{/each}
{/if}
