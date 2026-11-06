<script lang="ts">
	import ChevronRight from "@lucide/svelte/icons/chevron-right";
	import { formatTotal, songs } from "../../../data/format";
	import { formatCount, resultSeed, songsOf, type Collection } from "../../../data/catalogue";
	import { playlistCover } from "../playlist/covers.svelte";

	/**
	 * A playlist or artist result (S40f), as a row in the Playlists index's
	 * list look (`playlists/PlaylistListRow.svelte`): cover, name over what it
	 * is, then the count, and a chevron on hover saying it opens (a page, not
	 * a play). After the app's `collection-row.svelte`: an artist's picture is
	 * round, a playlist's square, so the two lists never look alike; the
	 * second line is never empty ("Playlist · Retro Lounge", "Artist").
	 * Covers are the lab's generated artwork (`playlistCover`), as the
	 * playlist pages', so an opened result reads as the same object.
	 */
	interface Props {
		collection: Collection;
		onopen: () => void;
	}

	let { collection, onopen }: Props = $props();

	const artist = $derived(collection.kind === "artist");
	const tracks = $derived(songsOf(collection));
	const what = $derived(artist ? "Artist" : `Playlist · ${collection.owner}`);
	const followers = $derived(
		collection.followers === null ? null : `${formatCount(collection.followers)} ${collection.provider === "soundcloud" ? "followers" : "subscribers"}`,
	);
	const length = $derived(formatTotal(tracks.reduce((sum, s) => sum + s.durationSecs, 0)));
</script>

<!-- The query's container: a box cannot query its own width. -->
<div class="row-box">
<button type="button" class="row" onclick={onopen} aria-label="{collection.name}, {what}, {songs(tracks.length)}">
	<span class="cover" class:round={artist} style:background={playlistCover(resultSeed(collection))} aria-hidden="true"></span>
	<span class="name-cell">
		<span class="name" title={collection.name}>{collection.name}</span>
		<span class="what">{what}</span>
	</span>
	<span class="cell">{artist ? (followers ?? "") : (length ?? "")}</span>
	<span class="cell count">{songs(tracks.length)}</span>
	<ChevronRight class="chevron" />
</button>
</div>

<style>
	.row-box {
		container: collection-row / inline-size;
	}

	.row {
		display: grid;
		width: 100%;
		grid-template-columns: 40px minmax(0, 1fr) 128px 80px 16px;
		align-items: center;
		column-gap: 12px;
		border-radius: 8px;
		padding: 8px 16px 8px 12px;
		text-align: left;
		transition: background-color 120ms var(--ease-standard);
	}

	.row:hover {
		background: color-mix(in oklch, var(--foreground) 4%, transparent);
	}

	.row:focus-visible {
		outline: none;
		box-shadow: inset 0 0 0 2px var(--ring);
	}

	.cover {
		width: 40px;
		height: 40px;
		border-radius: 6px;
	}

	.cover.round {
		border-radius: 999px;
	}

	.name-cell {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 3px;
	}

	.name,
	.what,
	.cell {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.name {
		font-size: 13px;
		line-height: 1.25;
	}

	.what {
		color: var(--muted-foreground);
		font-size: 11px;
		line-height: 1.25;
	}

	.cell {
		color: var(--muted-foreground);
		font-size: 12px;
		font-variant-numeric: tabular-nums;
		text-align: right;
	}

	.row :global(.chevron) {
		width: 16px;
		height: 16px;
		color: var(--muted-foreground);
		opacity: 0;
		transition: opacity 120ms var(--ease-standard);
	}

	.row:hover :global(.chevron),
	.row:focus-visible :global(.chevron) {
		opacity: 1;
	}

	@container collection-row (max-width: 480px) {
		.row {
			grid-template-columns: 40px minmax(0, 1fr) 80px 16px;
		}

		.cell:not(.count) {
			display: none;
		}
	}
</style>
