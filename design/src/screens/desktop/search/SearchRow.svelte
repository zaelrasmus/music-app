<script lang="ts">
	import Check from "@lucide/svelte/icons/check";
	import Ellipsis from "@lucide/svelte/icons/ellipsis";
	import Play from "@lucide/svelte/icons/play";
	import Plus from "@lucide/svelte/icons/plus";
	import { countNoun, formatCount, resultSeed, sourceInfo, type Song } from "../../../data/catalogue";
	import { formatTime } from "../../../data/format";
	import { player } from "../../../data/player.svelte";
	import CoverArt from "../../shared/CoverArt.svelte";
	import PlayingBars from "../../shared/PlayingBars.svelte";
	import { adaptive } from "../adaptive.svelte";
	import ChoiceMenu from "../library/ChoiceMenu.svelte";
	import { addToLibrary, inLibrary, playSong, songMenu } from "./actions";

	/**
	 * One song result (S40f), in the library row's look (`TrackRow.svelte`,
	 * read only: it takes a library `Track`, with no room for a source, a
	 * count or a preview): the cover is the play control (the overlay on
	 * hover), title over artist, then the count, "+" and one end slot holding
	 * the duration at rest and ⋯ on hover. Same paddings, type sizes and
	 * hover tint as the library's rows, so the page reads as part of the app.
	 *
	 * What a result needs that a library row does not:
	 * - a small source mark before the artist ("YTM", "YT", "SC", the
	 *   history's two-letter style), so a streamed row reads "not yours";
	 * - views or plays (the app's `formatCount`, the noun by provider);
	 * - a quiet "30s preview" mark on SoundCloud Go+ uploads (the app's
	 *   `looksLikePreview`), worth knowing before the click; "Live" in the
	 *   duration's place for a live stream;
	 * - "+" (add to library), shown on hover, a ✓ that stays once the song is
	 *   in the library (a library song found again says so: the app's
	 *   `filed`); ⋯ with Add to playlist, Go to artist, Open on <service>.
	 *
	 * YouTube results draw a 16:9 thumbnail (71 x 40) instead of a square: a
	 * plain YouTube search returns video frames, not album art (the app's
	 * `artClass`); YT Music and SoundCloud are square, as the library is.
	 */
	interface Props {
		song: Song;
		/** Go to artist, from the ⋯ menu. */
		ongoartist: (song: Song) => void;
	}

	let { song, ongoartist }: Props = $props();

	const filed = $derived(inLibrary(song));
	const current = $derived(song.libraryId !== null && player.isCurrent(song.libraryId));
	const playing = $derived(current && player.playing);
	const wide = $derived(song.source === "youtube");
	const mark = $derived(song.source === "ytmusic" ? "YTM" : song.source === "youtube" ? "YT" : "SC");
	const groups = $derived(songMenu(song, ongoartist));

	/** Hours when there are hours, as the app's `formatDuration` (a ten-hour loop is not "600:00"). */
	function duration(secs: number): string {
		if (secs < 3600) return formatTime(secs);
		const h = Math.floor(secs / 3600);
		return `${h}:${formatTime(secs - h * 3600).padStart(5, "0")}`;
	}
</script>

<div class="row" class:current>
	<button
		type="button"
		class="main"
		aria-label={playing ? `Pause ${song.title}` : `Play ${song.title}`}
		title={song.libraryId === null ? `${song.title}: streams from ${sourceInfo(song.source).name}` : `${song.title}: in your library`}
		onclick={() => playSong(song)}
	>
		<span class="cover-box" class:wide>
			<CoverArt seed={resultSeed(song)} class="cover-art" glyph={false} />
			{#if current}
				<span class="overlay shown" aria-hidden="true"><PlayingBars animate={playing} live accent={adaptive.on("playingBars")} /></span>
			{:else}
				<span class="overlay" aria-hidden="true"><Play class="play-icon" /></span>
			{/if}
		</span>
		<span class="text">
			<span class="title" title={song.title}>{song.title}</span>
			<span class="byline">
				<span class="mark" aria-label={sourceInfo(song.source).name}>{mark}</span>
				<span class="artist">{song.artist}</span>
				{#if song.preview}
					<span class="preview" title="SoundCloud streams a 30-second snippet of this upload (Go+). Another upload of the same song may be full length.">30s preview</span>
				{/if}
			</span>
		</span>
	</button>

	<span class="plays" title="{song.plays.toLocaleString('en')} {countNoun(song.provider)}">
		{formatCount(song.plays)}
		{countNoun(song.provider)}
	</span>

	<span class="add-slot">
		{#if filed}
			<span class="filed" title="In your library" aria-label="{song.title} is in your library"><Check class="add-icon" /></span>
		{:else}
			<button
				type="button"
				class="add"
				aria-label="Add {song.title} to your library"
				title="Add to your library. Playing a song does not add it."
				onclick={() => addToLibrary(song)}
			>
				<Plus class="add-icon" />
			</button>
		{/if}
	</span>

	<!-- One slot, two things: the duration at rest, ⋯ on hover (as a library row). -->
	<span class="end">
		{#if song.live}
			<span class="duration live">Live</span>
		{:else}
			<span class="duration">{duration(song.durationSecs)}</span>
		{/if}
		<span class="more">
			<ChoiceMenu label="More for {song.title}" {groups} width={216} square>
				{#snippet trigger()}
					<Ellipsis class="size-4" />
				{/snippet}
			</ChoiceMenu>
		</span>
	</span>
</div>

<style>
	.row {
		container: search-row / inline-size;
		position: relative;
		display: flex;
		align-items: center;
		gap: 12px;
		border-radius: 8px;
		padding: 0 16px 0 12px;
		transition: background-color 120ms var(--ease-standard);
	}

	.row:hover,
	.row:has(:global(.pill.open)) {
		background: color-mix(in oklch, var(--foreground) 4%, transparent);
	}

	.row.current {
		background: color-mix(in oklch, var(--foreground) 5.5%, transparent);
	}

	.row:has(:focus-visible) {
		box-shadow: 0 0 0 2px var(--ring);
	}

	/* Over the rows after it: an open ⋯ menu. */
	.row:has(:global(.pill.open)) {
		z-index: 2;
	}

	.main {
		display: flex;
		min-width: 0;
		flex: 1;
		align-items: center;
		gap: 12px;
		padding-block: 12px;
		text-align: left;
	}

	.main:focus-visible {
		outline: none;
	}

	.cover-box {
		position: relative;
		width: 40px;
		height: 40px;
		flex-shrink: 0;
	}

	.cover-box.wide {
		width: 71px;
	}

	.cover-box :global(.cover-art) {
		width: 100%;
		height: 100%;
		border-radius: 6px;
	}

	.overlay {
		position: absolute;
		inset: 0;
		display: grid;
		place-items: center;
		border-radius: 6px;
		background: rgb(0 0 0 / 0.55);
		color: white;
		opacity: 0;
		transition: opacity 120ms var(--ease-standard);
	}

	.overlay.shown,
	.row:hover .overlay,
	.row:has(.main:focus-visible) .overlay {
		opacity: 1;
	}

	.overlay :global(.play-icon) {
		width: 16px;
		height: 16px;
		fill: currentColor;
	}

	.text {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 3px;
	}

	.title {
		overflow: hidden;
		font-size: 13px;
		line-height: 1.25;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.current .title {
		font-weight: 500;
	}

	.byline {
		display: flex;
		min-width: 0;
		align-items: center;
		gap: 6px;
		color: var(--muted-foreground);
		font-size: 11px;
		line-height: 1.25;
	}

	.artist {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	/* The history's source mark: letters, monochrome, a hairline box. */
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

	.preview {
		flex-shrink: 0;
		padding: 0 6px;
		border-radius: 999px;
		background: color-mix(in oklch, var(--foreground) 8%, transparent);
		font-size: 10px;
		line-height: 15px;
	}

	.plays {
		width: 7rem;
		flex-shrink: 0;
		overflow: hidden;
		color: var(--muted-foreground);
		font-size: 12px;
		font-variant-numeric: tabular-nums;
		text-align: right;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.add-slot {
		display: grid;
		width: 32px;
		height: 32px;
		flex-shrink: 0;
		place-items: center;
	}

	.add,
	.filed {
		display: grid;
		width: 32px;
		height: 32px;
		place-items: center;
		border-radius: 6px;
		color: var(--muted-foreground);
	}

	.add {
		opacity: 0;
		transition:
			opacity 120ms var(--ease-standard),
			background-color 120ms var(--ease-standard),
			color 120ms var(--ease-standard);
	}

	.row:hover .add,
	.add:focus-visible {
		opacity: 1;
	}

	.add:hover {
		background: var(--accent);
		color: var(--foreground);
	}

	.add:focus-visible {
		outline: none;
		box-shadow: 0 0 0 2px var(--ring);
	}

	.filed {
		color: var(--foreground);
	}

	.add-slot :global(.add-icon) {
		width: 16px;
		height: 16px;
	}

	.end {
		position: relative;
		display: grid;
		width: 48px;
		height: 32px;
		flex-shrink: 0;
		align-items: center;
		justify-items: end;
	}

	.duration,
	.more {
		grid-area: 1 / 1;
	}

	.duration {
		padding-right: 8px;
		color: var(--muted-foreground);
		font-size: 12px;
		font-variant-numeric: tabular-nums;
		transition: opacity 120ms var(--ease-standard);
	}

	.duration.live {
		color: var(--destructive);
		font-weight: 600;
		letter-spacing: 0.02em;
	}

	.more {
		opacity: 0;
		transition: opacity 120ms var(--ease-standard);
	}

	.row:hover .more,
	.row:focus-within .more,
	.more:has(:global(.pill.open)) {
		opacity: 1;
	}

	.row:hover .duration,
	.row:focus-within .duration,
	.row:has(:global(.pill.open)) .duration {
		opacity: 0;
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

	@container search-row (max-width: 520px) {
		.plays {
			display: none;
		}
	}
</style>
