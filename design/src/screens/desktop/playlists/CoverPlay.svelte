<script lang="ts">
	import Pause from "@lucide/svelte/icons/pause";
	import Play from "@lucide/svelte/icons/play";
	import { player } from "../../../data/player.svelte";
	import PlayingBars from "../../shared/PlayingBars.svelte";
	import { adaptive } from "../adaptive.svelte";

	/**
	 * A playlist's play control on its cover (S38b, c): plays it from the
	 * top without opening it, with the playlist as the player's source
	 * (`player.source`, S23), so the sidebar and this index both mark it.
	 * Hidden until the card or row is under the pointer or holds focus (the
	 * parent shows it, `.cover-play`); the playlist playing shows the live
	 * playing bars in its place at rest, and under the pointer turns into
	 * Pause / Resume. An empty playlist has nothing to play: no control.
	 *
	 * Not in the tab order: the card's own button takes Space for play
	 * (S38e), so a second stop per card would only lengthen Tab.
	 */
	interface Props {
		id: number;
		name: string;
		trackIds: number[];
		/** "grid": a round 40px button on the cover's corner; "list": over the 40px cover, as a track row's. */
		variant: "grid" | "list";
	}

	let { id, name, trackIds, variant }: Props = $props();

	const from = $derived(player.isPlayingFrom("playlist", id));
	const playing = $derived(from && player.playing);
</script>

{#if trackIds.length > 0}
	{#if from && variant === "grid"}
		<span class="bars-badge" aria-hidden="true"><PlayingBars animate={playing} live accent={adaptive.on("playingBars")} /></span>
	{:else if from}
		<span class="bars-cover" aria-hidden="true"><PlayingBars animate={playing} live accent={adaptive.on("playingBars")} /></span>
	{/if}
	<button
		type="button"
		tabindex="-1"
		class="cover-play {variant}"
		class:from
		aria-label={playing ? `Pause ${name}` : from ? `Resume ${name}` : `Play ${name}`}
		title={playing ? "Pause" : "Play"}
		onclick={(e) => {
			e.stopPropagation();
			if (from) player.togglePlayPause();
			else player.playQueue(trackIds, 0, name, { kind: "playlist", id });
		}}
	>
		{#if playing}
			<Pause class="size-4 fill-current" />
		{:else}
			<Play class="size-4 fill-current" />
		{/if}
	</button>
{/if}

<style>
	/* Grid: the app's white primary, round, on the cover's bottom-right corner. */
	.cover-play.grid {
		position: absolute;
		right: 8px;
		bottom: 8px;
		display: grid;
		width: 40px;
		height: 40px;
		place-items: center;
		border-radius: 999px;
		background: var(--primary);
		color: var(--primary-foreground);
		box-shadow: 0 6px 16px -6px rgb(0 0 0 / 0.6);
		opacity: 0;
		translate: 0 6px;
		transition:
			opacity 140ms var(--ease-standard),
			translate 140ms var(--ease-standard),
			scale 120ms var(--ease-standard);
	}

	.cover-play.grid:hover {
		scale: 1.06;
	}

	/* The playing playlist's bars at rest, where Play appears. */
	.bars-badge {
		position: absolute;
		right: 8px;
		bottom: 8px;
		display: grid;
		width: 40px;
		height: 40px;
		place-items: center;
		border-radius: 999px;
		background: rgb(0 0 0 / 0.6);
		color: #fff;
		transition: opacity 140ms var(--ease-standard);
	}

	/* List: the track row's overlay, the whole 40px cover. */
	.cover-play.list,
	.bars-cover {
		position: absolute;
		inset: 0;
		display: grid;
		place-items: center;
		border-radius: 6px;
		background: rgb(0 0 0 / 0.55);
		color: #fff;
	}

	.cover-play.list {
		opacity: 0;
		transition: opacity 120ms var(--ease-standard);
	}

	.cover-play:focus-visible {
		outline: none;
		box-shadow: 0 0 0 2px var(--ring);
	}

	@media (prefers-reduced-motion: reduce) {
		.cover-play.grid {
			translate: none;
			transition-duration: 1ms;
		}
	}
</style>
