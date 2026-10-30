<script lang="ts">
	import GripVertical from "@lucide/svelte/icons/grip-vertical";
	import ListStart from "@lucide/svelte/icons/list-start";
	import X from "@lucide/svelte/icons/x";
	import { coverSeed } from "../../../data/cover";
	import { formatTime } from "../../../data/format";
	import type { Track } from "../../../data/tracks";
	import CoverArt from "../../shared/CoverArt.svelte";
	import PlayingBars from "../../shared/PlayingBars.svelte";

	/**
	 * One row of the queue table. The title cell's button stretches over the
	 * whole row (click anywhere to play); the handle, "Play next" and
	 * "Remove" sit above it. Up-next rows show a drag handle in place of the
	 * number on hover or focus; Up / Down on the handle reorder.
	 */

	interface Props {
		track: Track;
		/** Position in `player.queue`. */
		queueIndex: number;
		kind: "history" | "now" | "next";
		/** Clock time it starts (or started), "—" when unknown. */
		starts: string;
		playing?: boolean;
		/** 0..1 through the track, for the now row. */
		progress?: number;
		/** Being dragged: drawn lifted. */
		lifted?: boolean;
		onPlay: () => void;
		onPlayNext?: () => void;
		onRemove?: () => void;
		onHandleDown?: (event: PointerEvent) => void;
		onHandleMove?: (event: PointerEvent) => void;
		onHandleUp?: (event: PointerEvent) => void;
		onHandleKey?: (event: KeyboardEvent) => void;
		handle?: HTMLButtonElement | null | undefined;
	}

	let {
		track,
		queueIndex,
		kind,
		starts,
		playing = false,
		progress = 0,
		lifted = false,
		onPlay,
		onPlayNext,
		onRemove,
		onHandleDown,
		onHandleMove,
		onHandleUp,
		onHandleKey,
		handle = $bindable(),
	}: Props = $props();

	const action =
		"grid size-7 place-items-center rounded-md text-muted-foreground transition-colors duration-quick ease-standard hover:bg-accent hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none";
</script>

<div class="row group relative grid h-11 items-center gap-x-4 rounded-md pr-2" data-kind={kind} class:lifted>
	{#if kind === "now"}
		<span class="now-band" aria-hidden="true">
			<span class="now-progress" style:width="{progress * 100}%"></span>
		</span>
	{/if}

	<!-- # / handle -->
	<span class="relative z-[2] grid h-full place-items-center">
		{#if kind === "now"}
			<PlayingBars animate={playing} class="text-[var(--vivid)]" />
		{:else if kind === "next" && onHandleDown}
			<span class="num font-mono text-[11px] text-muted-foreground tabular-nums group-focus-within:opacity-0 group-hover:opacity-0">
				{String(queueIndex + 1).padStart(3, "0")}
			</span>
			<button
				bind:this={handle}
				type="button"
				class="absolute inset-y-1.5 left-1/2 grid w-6 -translate-x-1/2 cursor-grab touch-none place-items-center rounded-md text-muted-foreground opacity-0 transition-opacity duration-quick group-focus-within:opacity-100 group-hover:opacity-100 hover:text-foreground focus-visible:opacity-100 focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none active:cursor-grabbing"
				aria-label="Reorder {track.title}. Up and Down arrows move it"
				title="Drag to reorder (or Up / Down)"
				onpointerdown={onHandleDown}
				onpointermove={onHandleMove}
				onpointerup={onHandleUp}
				onpointercancel={onHandleUp}
				onkeydown={onHandleKey}
			>
				<GripVertical class="size-4" />
			</button>
		{:else}
			<span class="font-mono text-[11px] text-muted-foreground tabular-nums">{String(queueIndex + 1).padStart(3, "0")}</span>
		{/if}
	</span>

	<!-- Title: its button covers the row. -->
	<span class="flex min-w-0 items-center gap-3">
		<CoverArt seed={coverSeed(track)} glyph={false} class="size-8 rounded-[5px]" />
		<button
			type="button"
			class="play min-w-0 truncate text-left text-sm focus-visible:outline-none {kind === 'now'
				? 'font-medium text-foreground'
				: 'text-foreground/90'}"
			aria-current={kind === "now" ? "true" : undefined}
			title={kind === "now" ? "Playing" : `Play ${track.title}`}
			onclick={onPlay}
		>
			{track.title}
		</button>
	</span>

	<span class="truncate text-sm text-muted-foreground">{track.artist}</span>
	<span class="col-album truncate text-sm text-muted-foreground">{track.album}</span>
	<span class="font-mono text-xs text-muted-foreground tabular-nums">{starts}</span>
	<span class="text-right font-mono text-xs text-muted-foreground tabular-nums">{formatTime(track.durationSecs)}</span>

	<span class="relative z-[2] flex justify-end gap-0.5">
		{#if onPlayNext}
			<button
				type="button"
				class="{action} opacity-0 group-focus-within:opacity-100 group-hover:opacity-100 focus-visible:opacity-100"
				aria-label="Play {track.title} next"
				title="Play next"
				onclick={onPlayNext}
			>
				<ListStart class="size-4" />
			</button>
		{/if}
		{#if onRemove}
			<button
				type="button"
				class="{action} opacity-0 group-focus-within:opacity-100 group-hover:opacity-100 focus-visible:opacity-100"
				aria-label="Remove {track.title} from the queue"
				title="Remove"
				onclick={onRemove}
			>
				<X class="size-4" />
			</button>
		{/if}
	</span>
</div>

<style>
	.row {
		grid-template-columns: var(--queue-columns);
		transition:
			background-color var(--transition-duration-quick) var(--ease-standard),
			opacity var(--transition-duration-quick) var(--ease-standard);
	}

	.row:hover,
	.row:focus-within {
		background: var(--accent);
	}

	.row[data-kind="history"] {
		opacity: 0.55;
	}

	.row[data-kind="history"]:hover,
	.row[data-kind="history"]:focus-within {
		opacity: 1;
	}

	.lifted {
		opacity: 0.35;
	}

	/* The stretched hit area: the whole row plays the track. */
	.play::after {
		content: "";
		position: absolute;
		inset: 0;
		z-index: 1;
		border-radius: calc(var(--radius) * 0.8);
	}

	.play:focus-visible::after {
		outline: 2px solid var(--ring);
		outline-offset: -2px;
	}

	.now-band {
		position: absolute;
		inset: 0;
		border-radius: inherit;
		overflow: hidden;
		background: linear-gradient(90deg, var(--vivid-soft), transparent 85%);
		pointer-events: none;
	}

	.now-band::before {
		content: "";
		position: absolute;
		left: 0;
		top: 8px;
		bottom: 8px;
		width: 3px;
		border-radius: 3px;
		background: var(--vivid);
		box-shadow: 0 0 12px var(--vivid-glow);
	}

	.now-progress {
		position: absolute;
		left: 0;
		bottom: 0;
		height: 1px;
		background: linear-gradient(90deg, var(--vivid), var(--vivid2));
		transition: width 250ms linear;
	}

	@media (prefers-reduced-motion: reduce) {
		.now-progress {
			transition: none;
		}
	}
</style>
