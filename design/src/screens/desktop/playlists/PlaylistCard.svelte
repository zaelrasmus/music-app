<script lang="ts">
	import Ellipsis from "@lucide/svelte/icons/ellipsis";
	import Pin from "@lucide/svelte/icons/pin";
	import { songs } from "../../../data/format";
	import { player } from "../../../data/player.svelte";
	import ChoiceMenu from "../library/ChoiceMenu.svelte";
	import { playlistCover } from "../playlist/covers.svelte";
	import CoverPlay from "./CoverPlay.svelte";
	import NameField from "./NameField.svelte";
	import { kindWord, type IndexItem, type MenuGroup } from "./playlists-index.svelte";

	/**
	 * One playlist in the index's grid (S38b): its cover (the shared covers
	 * store, Artwork or Gradient, from the page state's seed, so Change cover
	 * on its page shows here), its name and "42 songs · Automatic".
	 *
	 * The whole card is one button that opens the playlist's page (`.open`,
	 * laid over the card: a card holding the Play and ⋯ buttons cannot itself
	 * be a button), and the target of the index's arrow keys (`data-nav`);
	 * Enter opens, Space plays (the view handles both). Over the cover, under
	 * the pointer or with focus: Play on the bottom-right corner
	 * (`CoverPlay`) and ⋯ on the top-right (Rename, Pin / Unpin, Delete). The
	 * playlist playing shows the live bars where Play appears; a pinned one
	 * has a small pin before its line.
	 *
	 * Rename swaps the name for a field in the same type (`NameField`).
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
	const line = $derived(`${songs(item.count)} · ${kindWord(item.kind)}`);
</script>

<div class="card" class:from data-id={item.id}>
	<button
		type="button"
		class="open"
		data-nav
		data-id={item.id}
		aria-label="{item.name}, {line}{item.pinned ? ', pinned' : ''}"
		onclick={onopen}
	></button>

	<div class="cover-box">
		<span class="cover" style:background={playlistCover(item.coverSeed)} aria-hidden="true"></span>
		<CoverPlay id={item.id} name={item.name} trackIds={item.trackIds} variant="grid" />
		<div class="more">
			<ChoiceMenu label="More for {item.name}" {groups} width={184} square>
				{#snippet trigger()}
					<Ellipsis class="size-4" />
				{/snippet}
			</ChoiceMenu>
		</div>
	</div>

	<div class="text" aria-hidden={!renaming}>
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
			<span class="name" title={item.name}>{item.name}</span>
		{/if}
		<span class="line">
			{#if item.pinned}<Pin class="pin" aria-label="Pinned" />{/if}<span class="truncate">{line}</span>
		</span>
	</div>
</div>

<style>
	/* The card's box: 8px around the cover and text, a faint fill under the pointer. */
	.card {
		position: relative;
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 10px;
		border-radius: 12px;
		padding: 8px;
		transition: background-color 120ms var(--ease-standard);
	}

	.card:hover,
	.card:has(:global(.pill.open)) {
		background: color-mix(in oklch, var(--foreground) 5%, transparent);
	}

	/* The card's button, over all of it; the controls and the field sit above it. */
	.open {
		position: absolute;
		inset: 0;
		z-index: 0;
		border-radius: 12px;
	}

	.open:focus-visible {
		outline: none;
		box-shadow: inset 0 0 0 2px var(--ring);
	}

	.cover-box {
		position: relative;
		aspect-ratio: 1;
		pointer-events: none;
	}

	.cover {
		position: absolute;
		inset: 0;
		border-radius: 8px;
		box-shadow: 0 8px 24px -12px rgb(0 0 0 / 0.6);
	}

	.cover-box :global(.cover-play),
	.more {
		z-index: 1;
		pointer-events: auto;
	}

	/* Under the pointer, with focus, or while its menu is open: Play rises in, ⋯ shows; the bars give way to Play. */
	.card:hover .cover-box :global(.cover-play),
	.card:focus-within .cover-box :global(.cover-play) {
		opacity: 1;
		translate: 0 0;
	}

	.card:hover .cover-box :global(.bars-badge),
	.card:focus-within .cover-box :global(.bars-badge) {
		opacity: 0;
	}

	.more {
		position: absolute;
		top: 8px;
		right: 8px;
		opacity: 0;
		transition: opacity 120ms var(--ease-standard);
	}

	.card:hover .more,
	.card:focus-within .more,
	.more:has(:global(.pill.open)) {
		opacity: 1;
	}

	/* ⋯ over a picture: a dark round chip, whatever the toolbar's look. */
	.more :global(.pill) {
		width: 28px;
		min-width: 28px;
		height: 28px;
		border: none;
		border-radius: 999px;
		background: rgb(0 0 0 / 0.55);
		padding: 0;
		color: #fff;
	}

	.more :global(.pill:hover),
	.more :global(.pill.open) {
		background: rgb(0 0 0 / 0.75);
	}

	.text {
		position: relative;
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 2px;
		padding-inline: 2px;
		pointer-events: none;
	}

	.text :global(.field) {
		pointer-events: auto;
		font-size: 13px;
		font-weight: 600;
		line-height: 18px;
	}

	.name {
		overflow: hidden;
		font-size: 13px;
		font-weight: 600;
		line-height: 18px;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.line {
		display: flex;
		min-width: 0;
		align-items: center;
		gap: 4px;
		color: var(--muted-foreground);
		font-size: 12px;
		line-height: 16px;
	}

	.line :global(.pin) {
		width: 12px;
		height: 12px;
		flex-shrink: 0;
		rotate: 45deg;
		color: var(--foreground);
	}
</style>
