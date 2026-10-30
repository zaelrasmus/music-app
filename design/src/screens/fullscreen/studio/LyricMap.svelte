<script lang="ts">
	import { formatTime } from "../../../data/format";
	import type { TrackLyrics } from "../../../data/lyrics";
	import { player } from "../../../data/player.svelte";
	import { formatOffset } from "./studio.svelte";

	/**
	 * The lyric map, beside the sheet on wide windows: readouts (line, next
	 * line, offset, source) over the whole song drawn top to bottom, each
	 * line a bar as long as its text, gaps hatched, the playhead across it.
	 * Click or drag to seek; arrows work too.
	 */

	interface Props {
		lyrics: TrackLyrics | null;
		offsetMs: number;
		active: number;
		progress: number;
		onSeek: (secs: number) => void;
	}

	let { lyrics, offsetMs, active, progress, onSeek }: Props = $props();

	let lane = $state<HTMLDivElement | null>(null);
	let dragging = false;

	const duration = $derived(Math.max(player.durationSecs, 1));
	const synced = $derived(lyrics?.kind === "synced");
	const longest = $derived(lyrics ? Math.max(1, ...lyrics.lines.map((l) => l.text.length)) : 1);

	type Block = { top: number; height: number; width: number; gap: boolean; index: number };
	const blocks = $derived.by<Block[]>(() => {
		if (!lyrics || !synced) return [];
		const end = duration * 1000;
		return lyrics.lines.map((line, i) => {
			const start = Math.max(0, (line.atMs ?? 0) - offsetMs);
			const next = Math.min(end, Math.max(0, (lyrics.lines[i + 1]?.atMs ?? end + offsetMs) - offsetMs));
			return {
				top: (start / end) * 100,
				height: Math.max(0, ((next - start) / end) * 100),
				width: line.text === "" ? 100 : 28 + 72 * (line.text.length / longest),
				gap: line.text === "",
				index: i,
			};
		});
	});

	const sung = $derived(lyrics ? lyrics.lines.filter((l) => l.text !== "") : []);
	const lineNumber = $derived.by(() => {
		if (!lyrics || active < 0) return 0;
		return lyrics.lines.slice(0, active + 1).filter((l) => l.text !== "").length;
	});
	const nextIn = $derived.by(() => {
		if (!lyrics || !synced) return null;
		const nowMs = player.positionSecs * 1000 + offsetMs;
		const next = lyrics.lines.find((l) => l.text !== "" && (l.atMs ?? 0) > nowMs);
		return next ? ((next.atMs ?? 0) - nowMs) / 1000 : null;
	});
	const minutes = $derived(Array.from({ length: Math.floor(duration / 60) + 1 }, (_, m) => m));

	function secsAt(clientY: number): number {
		if (!lane) return 0;
		const rect = lane.getBoundingClientRect();
		return Math.min(Math.max((clientY - rect.top) / rect.height, 0), 1) * duration;
	}

	function down(event: PointerEvent) {
		lane?.setPointerCapture(event.pointerId);
		dragging = true;
		onSeek(secsAt(event.clientY));
	}

	function move(event: PointerEvent) {
		if (dragging) onSeek(secsAt(event.clientY));
	}

	function up(event: PointerEvent) {
		dragging = false;
		lane?.releasePointerCapture(event.pointerId);
	}

	function key(event: KeyboardEvent) {
		let next: number | null = null;
		if (event.key === "ArrowUp" || event.key === "ArrowLeft") next = player.positionSecs - 5;
		else if (event.key === "ArrowDown" || event.key === "ArrowRight") next = player.positionSecs + 5;
		if (next === null) return;
		event.preventDefault();
		onSeek(Math.min(Math.max(next, 0), duration));
	}
</script>

<aside class="hidden min-h-0 flex-col border-l border-border/60 bg-background/30 @min-[60rem]/lyrics:flex" aria-label="Lyric map">
	<div class="flex h-12 shrink-0 items-center border-y border-border/60 px-5">
		<span class="font-mono text-[10.5px] tracking-[0.16em] text-foreground uppercase">Lyric map</span>
	</div>

	<dl class="grid shrink-0 grid-cols-2 gap-px border-b border-border/60 bg-border/60">
		<div class="readout">
			<dt>Line</dt>
			<dd>{synced ? `${String(lineNumber).padStart(2, "0")} / ${String(sung.length).padStart(2, "0")}` : "—"}</dd>
		</div>
		<div class="readout">
			<dt>Next line</dt>
			<dd>{nextIn === null ? "—" : `in ${nextIn.toFixed(1)} s`}</dd>
		</div>
		<div class="readout">
			<dt>Offset</dt>
			<dd>{synced ? formatOffset(offsetMs) : "—"}</dd>
		</div>
		<div class="readout">
			<dt>Source</dt>
			<dd class="truncate">{lyrics?.origin ?? "—"}</dd>
		</div>
	</dl>

	<div class="relative min-h-0 flex-1 px-5 pt-5 pb-6">
		{#if synced}
			<div
				bind:this={lane}
				role="slider"
				tabindex="0"
				aria-label="Lyric map: seek"
				aria-valuemin={0}
				aria-valuemax={Math.round(duration)}
				aria-valuenow={Math.round(player.positionSecs)}
				aria-valuetext={formatTime(player.positionSecs)}
				class="lane relative ml-10 h-full cursor-pointer touch-none rounded-sm focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-4 focus-visible:ring-offset-background focus-visible:outline-none"
				onpointerdown={down}
				onpointermove={move}
				onpointerup={up}
				onpointercancel={up}
				onkeydown={key}
			>
				{#each minutes as m (m)}
					<span class="tick" style:top="{((m * 60) / duration) * 100}%">
						<span>{m}:00</span>
					</span>
				{/each}

				{#each blocks as block (block.index)}
					<span
						class="block"
						class:gap={block.gap}
						data-state={block.index === active ? "active" : block.index < active ? "past" : "next"}
						style:top="{block.top}%"
						style:height="max(2px, calc({block.height}% - 2px))"
						style:width="{block.width}%"
					>
						{#if block.index === active}
							<span class="fill" style:height="{progress * 100}%"></span>
						{/if}
					</span>
				{/each}

				<span class="playhead" style:top="{(player.positionSecs / duration) * 100}%">
					<span class="playhead-time">{formatTime(player.positionSecs)}</span>
				</span>
			</div>
		{:else}
			<p class="mt-2 text-sm text-muted-foreground">
				{lyrics?.kind === "unsynced" ? "No timestamps in these lyrics: nothing to map." : "No lyrics on this track."}
			</p>
		{/if}
	</div>
</aside>

<style>
	.readout {
		background: color-mix(in oklch, var(--background) 82%, transparent);
		padding: 0.6rem 1.25rem 0.7rem;
		min-width: 0;
	}

	.readout dt {
		font-family: var(--font-mono);
		font-size: 9.5px;
		letter-spacing: 0.14em;
		text-transform: uppercase;
		color: var(--muted-foreground);
	}

	.readout dd {
		margin-top: 0.2rem;
		font-family: var(--font-mono);
		font-size: 14px;
		font-variant-numeric: tabular-nums;
		color: var(--foreground);
	}

	.lane {
		border-left: 1px solid oklch(1 0 0 / 0.12);
	}

	.tick {
		position: absolute;
		left: -2.5rem;
		right: 0;
		height: 0;
		border-top: 1px dashed oklch(1 0 0 / 0.07);
	}

	.tick span {
		position: absolute;
		top: -0.45rem;
		left: 0;
		font-family: var(--font-mono);
		font-size: 9.5px;
		color: var(--muted-foreground);
	}

	.block {
		position: absolute;
		left: 6px;
		max-width: calc(100% - 6px);
		border-radius: 2px;
		background: oklch(1 0 0 / 0.16);
		overflow: hidden;
		transition: background-color var(--transition-duration-base) var(--ease-standard);
	}

	.block.gap {
		width: calc(100% - 6px) !important;
		background: repeating-linear-gradient(135deg, oklch(1 0 0 / 0.07) 0 3px, transparent 3px 6px);
	}

	.block[data-state="past"]:not(.gap) {
		background: color-mix(in oklch, var(--vivid) 45%, transparent);
	}

	.block[data-state="active"] {
		background: color-mix(in oklch, var(--vivid) 30%, transparent);
		box-shadow: 0 0 10px var(--vivid-glow);
	}

	.fill {
		position: absolute;
		inset: 0 0 auto 0;
		background: linear-gradient(var(--vivid), var(--vivid2));
		transition: height 250ms linear;
	}

	.playhead {
		position: absolute;
		left: -0.25rem;
		right: -0.5rem;
		height: 0;
		border-top: 1.5px solid var(--foreground);
		pointer-events: none;
		transition: top 250ms linear;
	}

	.playhead-time {
		position: absolute;
		right: 0;
		top: -1.15rem;
		font-family: var(--font-mono);
		font-size: 10px;
		color: var(--foreground);
		background: var(--background);
		padding: 0 0.25rem;
		border-radius: 2px;
	}

	@media (prefers-reduced-motion: reduce) {
		.fill,
		.playhead {
			transition: none;
		}
	}
</style>
