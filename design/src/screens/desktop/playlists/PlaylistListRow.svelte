<script lang="ts">
	import Ellipsis from "@lucide/svelte/icons/ellipsis";
	import Pin from "@lucide/svelte/icons/pin";
	import { songs } from "../../../data/format";
	import { player } from "../../../data/player.svelte";
	import ChoiceMenu from "../library/ChoiceMenu.svelte";
	import { formatLibraryTotal } from "../library/total";
	import { playlistCover } from "../playlist/covers.svelte";
	import CoverPlay from "./CoverPlay.svelte";
	import NameField from "./NameField.svelte";
	import { kindWord, lastPlayedText, type IndexItem, type MenuGroup } from "./playlists-index.svelte";

	/**
	 * One playlist in the index's list (S38c), laid out like a library row
	 * (`TrackRow`: 40px cover, 13px name over a muted 11px line, muted 12px
	 * columns, the row's fill under the pointer): cover, the name over its
	 * kind (where a track row has its artist), songs, duration, last
	 * played, then ⋯ in the end slot. Same behaviour as a card: the row is one
	 * button that opens the playlist (`data-nav`, Enter opens, Space plays),
	 * Play over the cover under the pointer (the playing playlist's bars
	 * there at rest), ⋯ (Rename, Pin / Unpin, Delete), Rename in place.
	 *
	 * Columns drop as the row narrows (a container query on the row): last
	 * played first, then the duration; the name always keeps its room.
	 */
	interface Props {
		item: IndexItem;
		renaming: boolean;
		groups: MenuGroup[];
		onopen: () => void;
		onrename: (name: string) => void;
		/** The field closed; `refocus`: by a key, so focus goes back to the card. */
		onrenameend: (refocus: boolean) => void;
	}

	let { item, renaming, groups, onopen, onrename, onrenameend }: Props = $props();

	const from = $derived(player.isPlayingFrom("playlist", item.id));
	const duration = $derived(formatLibraryTotal(item.secs) ?? "—");
</script>

<!-- The query's container: a box cannot query its own width. -->
<div class="row-box">
<div class="row" class:from data-id={item.id}>
	<button
		type="button"
		class="open"
		data-nav
		data-id={item.id}
		aria-label="{item.name}, {kindWord(item.kind)}, {songs(item.count)}{item.pinned ? ', pinned' : ''}"
		onclick={onopen}
	></button>

	<span class="cover-box">
		<span class="cover" style:background={playlistCover(item.coverSeed)} aria-hidden="true"></span>
		<CoverPlay id={item.id} name={item.name} trackIds={item.trackIds} variant="list" />
	</span>

	<span class="name-cell">
		{#if renaming}
			<NameField
				class="field"
				value={item.name}
				label="Rename {item.name}"
				leave="save"
				onsave={(name, via) => {
					onrename(name);
					onrenameend(via === "key");
				}}
				oncancel={(via) => onrenameend(via === "key")}
			/>
		{:else}
			<span class="name-line">
				<span class="name" title={item.name}>{item.name}</span>
				{#if item.pinned}<Pin class="pin" aria-hidden="true" />{/if}
			</span>
		{/if}
		<span class="kind" aria-hidden="true">{kindWord(item.kind)}</span>
	</span>
	<span class="cell songs" aria-hidden="true">{songs(item.count)}</span>
	<span class="cell duration" aria-hidden="true">{duration}</span>
	<span class="cell played" aria-hidden="true">{lastPlayedText(item.lastPlayed)}</span>

	<span class="more">
		<ChoiceMenu label="More for {item.name}" {groups} width={184} square>
			{#snippet trigger()}
				<Ellipsis class="size-4" />
			{/snippet}
		</ChoiceMenu>
	</span>
</div>
</div>

<style>
	.row-box {
		container: playlist-row / inline-size;
	}

	.row {
		position: relative;
		display: grid;
		grid-template-columns: 40px minmax(0, 1fr) 80px 96px 136px 32px;
		align-items: center;
		column-gap: 12px;
		border-radius: 8px;
		padding: 8px 16px 8px 12px;
		transition: background-color 120ms var(--ease-standard);
	}

	.row:hover,
	.row:has(:global(.pill.open)) {
		background: color-mix(in oklch, var(--foreground) 4%, transparent);
	}

	.row.from {
		background: color-mix(in oklch, var(--foreground) 5.5%, transparent);
	}

	.open {
		position: absolute;
		inset: 0;
		z-index: 0;
		border-radius: 8px;
	}

	.open:focus-visible {
		outline: none;
		box-shadow: inset 0 0 0 2px var(--ring);
	}

	/* Everything but the controls lets the pointer through to the row's button. */
	.cover-box,
	.name-cell,
	.cell {
		position: relative;
		pointer-events: none;
	}

	.cover-box {
		width: 40px;
		height: 40px;
	}

	.cover {
		position: absolute;
		inset: 0;
		border-radius: 6px;
	}

	.cover-box :global(.cover-play),
	.more,
	.name-cell :global(.field) {
		z-index: 1;
		pointer-events: auto;
	}

	.name-cell :global(.field) {
		font-size: 13px;
	}

	.row:hover .cover-box :global(.cover-play),
	.row:focus-within .cover-box :global(.cover-play) {
		opacity: 1;
	}

	.name-cell {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 3px;
	}

	.name-line {
		display: flex;
		min-width: 0;
		align-items: center;
		gap: 6px;
		font-size: 13px;
		line-height: 1.25;
	}

	.kind {
		overflow: hidden;
		color: var(--muted-foreground);
		font-size: 11px;
		line-height: 1.25;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.name {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.from .name {
		font-weight: 500;
	}

	.name-cell :global(.pin) {
		width: 12px;
		height: 12px;
		flex-shrink: 0;
		rotate: 45deg;
		color: var(--muted-foreground);
	}

	.cell {
		overflow: hidden;
		color: var(--muted-foreground);
		font-size: 12px;
		font-variant-numeric: tabular-nums;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	/* The end slot: ⋯ under the pointer or with focus, as a track row's. */
	.more {
		position: relative;
		opacity: 0;
		transition: opacity 120ms var(--ease-standard);
	}

	.row:hover .more,
	.row:focus-within .more,
	.more:has(:global(.pill.open)) {
		opacity: 1;
	}

	.more :global(.pill) {
		width: 32px;
		min-width: 32px;
		height: 32px;
		border: none;
		background: transparent;
		padding: 0;
		color: var(--muted-foreground);
	}

	.more :global(.pill:hover),
	.more :global(.pill.open) {
		background: var(--accent);
		color: var(--foreground);
	}

	@container playlist-row (max-width: 560px) {
		.row {
			grid-template-columns: 40px minmax(0, 1fr) 80px 96px 32px;
		}

		.played {
			display: none;
		}
	}

	@container playlist-row (max-width: 440px) {
		.row {
			grid-template-columns: 40px minmax(0, 1fr) 80px 32px;
		}

		.duration {
			display: none;
		}
	}
</style>
