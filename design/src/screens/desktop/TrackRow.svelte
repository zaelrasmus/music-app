<script lang="ts">
	import Ellipsis from "@lucide/svelte/icons/ellipsis";
	import GripVertical from "@lucide/svelte/icons/grip-vertical";
	import Play from "@lucide/svelte/icons/play";
	import type { Snippet } from "svelte";
	import { coverSeed } from "../../data/cover";
	import { formatTime } from "../../data/format";
	import { player, type PlaySource } from "../../data/player.svelte";
	import type { Tag } from "../../data/tags.svelte";
	import type { Track } from "../../data/tracks";
	import CoverArt from "../shared/CoverArt.svelte";
	import { adaptive } from "./adaptive.svelte";
	import PlayingBars from "../shared/PlayingBars.svelte";
	import TagChip from "./library/TagChip.svelte";
	import RhythmBars from "./rhythm/RhythmBars.svelte";

	/**
	 * One library row, after the app's `track-row.svelte`: cover (which is the
	 * play control), title over artist, and one fixed slot at the end holding
	 * the duration at rest and the menu dots on hover. The current row is
	 * tinted and its cover shows the playing bars.
	 *
	 * The current row also carries a faint rhythm backdrop (S25b), a step
	 * quieter than the player bar's because it sits in the reading area:
	 * bars rising from the row's bottom edge, cleared behind the title,
	 * artist and duration. The row is `isolate` so the bars paint over its
	 * tint and under its content; the canvas's own radius clips them to the
	 * row's corners.
	 *
	 * Library additions (S29f, g): the song's tags, two chips then "+N",
	 * between the title block and the end (hidden once the row is too narrow
	 * to keep the title readable: a container query on the row); and the
	 * sorted value when the row does not already show it (date added, last
	 * played, plays), just before the duration. Both are quiet for the rhythm
	 * backdrop. After the app: `track-row.svelte` already draws tags as
	 * chips; the sorted value is new (the sort id reaches the row).
	 *
	 * Playlist additions (S35c, e), all optional, so library rows are as
	 * before: in Custom order a track number before the cover (`number`),
	 * which turns into a drag handle under the pointer or keyboard focus
	 * (`onhandle`: a pointer pressed on it starts the page's drag); `dragging`
	 * dims the row being moved; `more` replaces the menu dots with the page's
	 * own row menu; `context` names the queue a click plays into (the
	 * playlist as `player.source`, S23).
	 */
	interface Props {
		track: Track;
		/** The list as displayed, played from this row on click. */
		queueIds: number[];
		index: number;
		/** The song's tags, in the tag list's order. */
		tags?: Tag[];
		/** The sorted value when it is not on the row already. */
		detail?: { text: string; title: string } | null;
		/** Custom order: the song's place in the playlist, 1-based (no column when not given). */
		number?: number;
		/** Custom order: a pointer pressed on the handle starts a drag. */
		onhandle?: (event: PointerEvent) => void;
		/** The row being dragged. */
		dragging?: boolean;
		/** The end slot's menu, instead of the plain dots. */
		more?: Snippet;
		/** Where a click plays from: the queue's name and source (the library's when not given). */
		context?: { name: string; source: PlaySource };
	}

	let {
		track,
		queueIds,
		index,
		tags = [],
		detail = null,
		number,
		onhandle,
		dragging = false,
		more,
		context,
	}: Props = $props();

	const visibleTags = $derived(tags.slice(0, 2));
	const hiddenTags = $derived(tags.slice(2));

	const isCurrent = $derived(player.isCurrent(track.id));
	const isPlaying = $derived(isCurrent && player.playing);

	function play() {
		if (isCurrent) player.togglePlayPause();
		else if (context) player.playQueue(queueIds, index, context.name, context.source);
		else player.playQueue(queueIds, index);
	}
</script>

<div
	class="row group/row relative isolate rounded-lg transition-colors duration-quick ease-standard has-[:focus-visible]:ring-2 has-[:focus-visible]:ring-ring {isCurrent
		? 'bg-foreground/[0.055]'
		: 'hover:bg-foreground/[0.04]'}"
	class:dragging
>
	{#if isCurrent}
		<RhythmBars class="absolute inset-0 -z-10 h-full w-full rounded-lg" pitch={16} minBars={12} max={0.6} subtle={0.06} strong={0.11} />
	{/if}
	<div class="flex items-center gap-3 pr-4 pl-3">
		{#if number !== undefined}
			<!-- The number at rest, the handle under the pointer: one slot, nothing moves. -->
			<span class="number grid shrink-0 place-items-center" data-rhythm-quiet>
				<span class="number-text col-start-1 row-start-1 text-xs text-muted-foreground tabular-nums">{number}</span>
				{#if onhandle}
					<span
						class="handle col-start-1 row-start-1 grid place-items-center rounded-md text-muted-foreground"
						data-handle
						title="Drag to reorder (Alt+Up, Alt+Down)"
						aria-hidden="true"
						onpointerdown={onhandle}
					>
						<GripVertical class="size-4" />
					</span>
				{/if}
			</span>
		{/if}
		<!-- The whole title block is the play control. -->
		<button
			type="button"
			class="flex min-w-0 flex-1 items-center gap-3 py-3 text-left focus-visible:outline-none"
			aria-label={isPlaying ? `Pause ${track.title}` : `Play ${track.title}`}
			onclick={play}
		>
			<span class="relative shrink-0">
				<CoverArt seed={coverSeed(track)} class="size-10 rounded-md" glyph={false} />

				{#if isCurrent}
					<span class="absolute inset-0 grid place-items-center rounded-md bg-black/55 text-white" aria-hidden="true">
						<PlayingBars animate={isPlaying} live accent={adaptive.on("playingBars")} />
					</span>
				{:else}
					<!-- The hover play overlay. -->
					<span
						class="absolute inset-0 grid place-items-center rounded-md bg-black/55 text-white opacity-0 transition-opacity duration-quick ease-standard group-hover/row:opacity-100 group-has-[:focus-visible]/row:opacity-100"
						aria-hidden="true"
					>
						<Play class="size-4 fill-current" />
					</span>
				{/if}
			</span>

			<span class="flex min-w-0 flex-1 flex-col gap-[3px]" data-rhythm-quiet>
				<span class="truncate text-[13px] leading-tight {isCurrent ? 'font-medium' : ''}" title={track.title}>
					{track.title}
				</span>
				<span class="flex items-center gap-1.5 text-[11px] leading-tight text-muted-foreground">
					<span class="truncate">{track.artist}</span>
				</span>
			</span>
		</button>

		{#if tags.length > 0}
			<span class="tags flex shrink-0 items-center gap-1" data-rhythm-quiet>
				{#each visibleTags as tag (tag.id)}
					<TagChip id={tag.id} name={tag.name} color={tag.color} />
				{/each}
				{#if hiddenTags.length > 0}
					<span class="more text-muted-foreground" title={hiddenTags.map((t) => t.name).join(", ")}>
						+{hiddenTags.length}
					</span>
				{/if}
			</span>
		{/if}

		{#if detail}
			<span class="detail shrink-0 truncate text-xs text-muted-foreground tabular-nums" title={detail.title} data-rhythm-quiet>
				{detail.text}
			</span>
		{/if}

		<!-- One slot, two things: the duration at rest, the menu over it on hover. -->
		<span class="{detail ? 'ml-2' : 'ml-8'} grid h-8 w-12 shrink-0 items-center justify-items-end" data-rhythm-quiet>
			<span
				class="col-start-1 row-start-1 pr-2 text-right text-xs text-muted-foreground tabular-nums transition-opacity duration-quick ease-standard group-hover/row:opacity-0"
			>
				{formatTime(track.durationSecs)}
			</span>

			<span class="col-start-1 row-start-1">
				{#if more}
					{@render more()}
				{:else}
					<button
						type="button"
						class="inline-grid size-8 shrink-0 place-items-center rounded-md text-muted-foreground opacity-0 transition-[color,background-color,opacity] duration-quick ease-standard group-hover/row:opacity-100 hover:bg-accent hover:text-foreground focus-visible:opacity-100"
						aria-label="More actions for {track.title}"
					>
						<Ellipsis class="size-4" />
					</button>
				{/if}
			</span>
		</span>
	</div>
</div>

<style>
	.row {
		container: track-row / inline-size;
	}

	.tags {
		max-width: 16rem;
	}

	.more {
		padding: 0 2px;
		font-size: 11px;
		font-weight: 500;
	}

	/* One column, so the values line up down the list. */
	.detail {
		width: 7rem;
		margin-left: 12px;
		text-align: right;
	}

	/* Wide enough for three digits; the handle a 24px target in the same place. */
	.number {
		width: 24px;
	}

	/* Over the number: a faded number (opacity below 1) is its own layer and would take the press. */
	.handle {
		position: relative;
		z-index: 1;
		width: 24px;
		height: 32px;
		opacity: 0;
		cursor: grab;
		touch-action: none;
		transition: opacity 120ms var(--ease-standard);
	}

	.handle:hover {
		color: var(--foreground);
	}

	.number-text {
		pointer-events: none;
		transition: opacity 120ms var(--ease-standard);
	}

	.row:hover .handle,
	.row:has(:focus-visible) .handle,
	.dragging .handle {
		opacity: 1;
	}

	.row:hover .number:has(.handle) .number-text,
	.row:has(:focus-visible) .number:has(.handle) .number-text,
	.dragging .number-text {
		opacity: 0;
	}

	/* The row in hand stays in its place, faint; the drop line shows where it goes. */
	.dragging {
		opacity: 0.45;
	}

	@container track-row (max-width: 560px) {
		.tags {
			display: none;
		}
	}
</style>
