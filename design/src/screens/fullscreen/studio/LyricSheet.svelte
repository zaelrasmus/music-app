<script lang="ts">
	import ArrowDown from "@lucide/svelte/icons/arrow-down";
	import ArrowUp from "@lucide/svelte/icons/arrow-up";
	import Minus from "@lucide/svelte/icons/minus";
	import Plus from "@lucide/svelte/icons/plus";
	import { tick } from "svelte";
	import { formatTime } from "../../../data/format";
	import { activeLineIndex, lineProgress, lyricsFor, type LyricLine } from "../../../data/lyrics";
	import { player } from "../../../data/player.svelte";
	import { fullscreen } from "../fullscreen.svelte";
	import { reducedMotion } from "../shared/motion.svelte";
	import LyricMap from "./LyricMap.svelte";
	import LyricsInstrumental from "./LyricsInstrumental.svelte";
	import { formatOffset, formatStamp, lyricOffsets, nudgeOffset } from "./studio.svelte";

	/**
	 * Lyrics as a lyric sheet: a mono timestamp gutter beside every line, the
	 * current line marked by a bar and a band, instrumental gaps as labelled
	 * breaks. A toolbar holds Follow and the per-track offset; a lyric map
	 * on the right (wide windows) shows the whole song at once.
	 *
	 * Timing is per line (LRC): the only motion inside a line is a thin
	 * elapsed-time hairline under the band, never a word-by-word fill.
	 */

	const track = $derived(player.track);
	const lyrics = $derived(
		track ? lyricsFor(track, fullscreen.lyricsState === "auto" ? undefined : fullscreen.lyricsState) : null,
	);
	const offsetMs = $derived(track ? (lyricOffsets.get(track.id) ?? 0) : 0);
	const synced = $derived(lyrics?.kind === "synced");
	/** The lyric clock: positive offsets pull the lines earlier (LRC sign). */
	const lyricMs = $derived(player.positionSecs * 1000 + offsetMs);
	const endMs = $derived(player.durationSecs * 1000 + offsetMs);
	const active = $derived(synced && lyrics ? activeLineIndex(lyrics.lines, lyricMs) : -1);
	const progress = $derived(lyrics && active >= 0 ? lineProgress(lyrics.lines, active, lyricMs, endMs) : 0);

	let follow = $state(true);
	let scroller = $state<HTMLElement | null>(null);
	const rows: HTMLElement[] = $state([]);
	/** Where the current line is while you read elsewhere. */
	let away = $state<"up" | "down">("down");

	/** Seconds into the recording where `line` is heard. */
	function audioSecs(line: LyricLine): number {
		return Math.max(0, (line.atMs ?? 0) - offsetMs) / 1000;
	}

	function gapLabel(index: number): string {
		if (!lyrics) return "";
		if (index === 0) return "Intro";
		if (index === lyrics.lines.length - 1) return "Outro";
		return "Instrumental";
	}

	function gapSecs(index: number): number {
		if (!lyrics) return 0;
		const at = lyrics.lines[index].atMs ?? 0;
		const end = lyrics.lines[index + 1]?.atMs ?? player.durationSecs * 1000 + offsetMs;
		return Math.max(0, (end - at) / 1000);
	}

	function centre(behavior: ScrollBehavior) {
		const row = rows[active];
		if (!scroller || !row) return;
		const top = row.offsetTop - scroller.clientHeight * 0.36 + row.offsetHeight / 2;
		scroller.scrollTo({ top: Math.max(0, top), behavior });
	}

	// Follow the song. The first placement is instant; later ones glide.
	let placed = false;
	$effect(() => {
		void active;
		void track;
		if (!follow || !synced) return;
		tick().then(() => {
			centre(placed && !reducedMotion.current ? "smooth" : "instant");
			placed = true;
		});
	});

	/** Any scroll the user starts pauses following. */
	function tookOver() {
		if (synced && follow) follow = false;
	}

	function onkeydown(event: KeyboardEvent) {
		if (["PageUp", "PageDown", "Home", "End"].includes(event.key)) tookOver();
	}

	function onpointerdown(event: PointerEvent) {
		// A grab on the scrollbar itself.
		if (scroller && event.target === scroller && event.offsetX > scroller.clientWidth) tookOver();
	}

	// Attached by hand: the sheet is a plain scroll container, not a control.
	$effect(() => {
		const el = scroller;
		if (!el) return;
		el.addEventListener("wheel", tookOver, { passive: true });
		el.addEventListener("touchmove", tookOver, { passive: true });
		el.addEventListener("keydown", onkeydown);
		el.addEventListener("pointerdown", onpointerdown);
		return () => {
			el.removeEventListener("wheel", tookOver);
			el.removeEventListener("touchmove", tookOver);
			el.removeEventListener("keydown", onkeydown);
			el.removeEventListener("pointerdown", onpointerdown);
		};
	});

	function onscroll() {
		const row = rows[active];
		if (!scroller || !row) return;
		away = row.offsetTop < scroller.scrollTop ? "up" : "down";
	}

	function resume() {
		follow = true;
		centre(reducedMotion.current ? "instant" : "smooth");
	}

	function seekTo(line: LyricLine) {
		player.seek(audioSecs(line));
		if (!follow) resume();
	}

	const lineCount = $derived(lyrics ? lyrics.lines.filter((l) => l.text !== "").length : 0);
	/** Unsynced pages number their lines in the gutter instead of a time. */
	const numbers = $derived.by(() => {
		let n = 0;
		return lyrics ? lyrics.lines.map((l) => (l.text === "" ? 0 : ++n)) : [];
	});
</script>

<div class="@container/lyrics h-full min-h-0">
<div class="grid h-full min-h-0 grid-cols-1 @min-[60rem]/lyrics:grid-cols-[minmax(0,1fr)_17rem]">
	<section class="relative flex min-h-0 min-w-0 flex-col" aria-label="Lyrics">
		<!-- Toolbar -->
		<div class="flex h-12 shrink-0 items-center gap-4 border-y border-border/60 bg-background/35 px-8">
			<span class="font-mono text-[10.5px] tracking-[0.16em] text-foreground uppercase">Lyric sheet</span>
			{#if lyrics}
				{#if lyrics.kind === "synced"}
					<span class="tag">Synced · LRC</span>
				{:else if lyrics.kind === "unsynced"}
					<span class="tag tag-warn" title="These lyrics have no timestamps, so the sheet does not follow the song.">Not synced</span>
				{:else}
					<span class="tag">Instrumental</span>
				{/if}
				<span class="hidden truncate text-xs text-muted-foreground @min-[44rem]/lyrics:inline">Lyrics from {lyrics.origin}</span>
			{/if}

			<div class="ml-auto flex items-center gap-3">
				<button
					type="button"
					role="switch"
					aria-checked={synced && follow}
					disabled={!synced}
					title="Keep the current line in view"
					class="flex h-8 items-center gap-2 rounded-md border border-border px-2.5 font-mono text-[11px] tracking-[0.08em] uppercase transition-colors duration-quick ease-standard hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none disabled:opacity-40 disabled:hover:bg-transparent {synced &&
					follow
						? 'text-foreground'
						: 'text-muted-foreground'}"
					onclick={() => (follow ? (follow = false) : resume())}
				>
					<span class="led" data-on={synced && follow} aria-hidden="true"></span>
					Follow
				</button>

				<div
					class="flex h-8 items-center rounded-md border border-border font-mono text-[11px] {synced ? '' : 'opacity-40'}"
					role="group"
					aria-label="Lyrics offset"
				>
					<span class="hidden pr-1 pl-2.5 tracking-[0.08em] text-muted-foreground uppercase @min-[40rem]/lyrics:inline">Offset</span>
					<button
						type="button"
						class="grid h-full w-7 place-items-center text-muted-foreground transition-colors duration-quick hover:bg-accent hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none disabled:hover:bg-transparent"
						aria-label="Show the lyrics 0.1 s later"
						title="Lyrics early? Show them 0.1 s later"
						disabled={!synced || !track}
						onclick={() => track && nudgeOffset(track.id, -1)}
					>
						<Minus class="size-3.5" />
					</button>
					<button
						type="button"
						class="h-full min-w-[4.25rem] px-1 text-center tabular-nums transition-colors duration-quick hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none disabled:hover:bg-transparent {offsetMs ===
						0
							? 'text-muted-foreground'
							: 'text-foreground'}"
						aria-label="Offset {formatOffset(offsetMs)}. Reset to zero"
						title="Reset the offset"
						disabled={!synced || offsetMs === 0}
						onclick={() => track && lyricOffsets.set(track.id, 0)}
					>
						{formatOffset(offsetMs)}
					</button>
					<button
						type="button"
						class="grid h-full w-7 place-items-center text-muted-foreground transition-colors duration-quick hover:bg-accent hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none disabled:hover:bg-transparent"
						aria-label="Show the lyrics 0.1 s earlier"
						title="Lyrics late? Show them 0.1 s earlier"
						disabled={!synced || !track}
						onclick={() => track && nudgeOffset(track.id, 1)}
					>
						<Plus class="size-3.5" />
					</button>
				</div>
			</div>
		</div>

		{#if !lyrics || lyrics.kind === "instrumental"}
			<LyricsInstrumental />
		{:else}
			<!-- A new sheet per track and kind: it starts at the top, not where the last one was. -->
			{#key `${track?.id}:${lyrics.kind}`}
			<div
				bind:this={scroller}
				class="sheet @container/sheet min-h-0 flex-1 overflow-y-auto overscroll-contain"
				{onscroll}
			>
				{#if lyrics.kind === "unsynced"}
					<div class="mx-auto w-full max-w-[56rem] px-8 pt-8 pb-6">
						<p class="max-w-[40rem] rounded-md border border-border bg-background/40 px-4 py-3 text-sm text-muted-foreground">
							<span class="font-medium text-foreground">Not synced.</span>
							These lyrics have no timestamps, so the sheet stays put while the song plays. Read at your own pace.
						</p>
					</div>
				{/if}

				<ol class="mx-auto w-full max-w-[56rem] px-8 {synced ? 'pt-[30cqh] pb-[50cqh]' : 'pb-16'}">
					{#each lyrics.lines as line, i (i)}
						{@const state = i === active ? "active" : i < active ? "past" : "next"}
						{#if !synced}
							{#if line.text === ""}
								<li class="h-6" aria-hidden="true"></li>
							{:else}
								<li class="grid grid-cols-[4.5rem_minmax(0,1fr)] items-baseline py-1.5">
									<span class="gutter text-muted-foreground">{String(numbers[i]).padStart(2, "0")}</span>
									<span class="line text-foreground/90">{line.text}</span>
								</li>
							{/if}
						{:else if line.text === ""}
							<li bind:this={rows[i]} class="row" data-state={state}>
								<button
									type="button"
									class="row-hit grid w-full grid-cols-[6.5rem_minmax(0,1fr)] pl-4 items-center py-3 text-left"
									aria-current={state === "active" ? "true" : undefined}
									aria-label="{gapLabel(i)}, {formatTime(gapSecs(i))}. Play from {formatTime(audioSecs(line))}"
									onclick={() => seekTo(line)}
								>
									<span class="gutter">{formatStamp(audioSecs(line) * 1000)}</span>
									<span class="flex min-w-0 items-center gap-3">
										<span class="break-tag">{gapLabel(i)} · {formatTime(gapSecs(i))}</span>
										<span class="break-rule relative h-px min-w-8 flex-1">
											{#if state === "active"}
												<span class="break-fill" style:width="{progress * 100}%"></span>
											{/if}
										</span>
										{#if state === "active"}
											<span class="font-mono text-[11px] text-muted-foreground tabular-nums">
												{formatTime(gapSecs(i) * (1 - progress))} left
											</span>
										{/if}
									</span>
								</button>
							</li>
						{:else}
							<li bind:this={rows[i]} class="row" data-state={state}>
								{#if state === "active"}
									<span class="band" aria-hidden="true">
										<span class="hairline" style:width="{progress * 100}%"></span>
									</span>
								{/if}
								<button
									type="button"
									class="row-hit relative grid w-full grid-cols-[6.5rem_minmax(0,1fr)] pl-4 items-baseline py-2.5 text-left"
									aria-current={state === "active" ? "true" : undefined}
									title="Play from {formatTime(audioSecs(line))}"
									onclick={() => seekTo(line)}
								>
									<span class="gutter">{formatStamp(audioSecs(line) * 1000)}</span>
									<span class="line">{line.text}</span>
								</button>
							</li>
						{/if}
					{/each}
				</ol>

				<p class="mx-auto mb-10 w-full max-w-[56rem] pr-8 {synced ? 'pl-[9.5rem]' : 'pl-[6.5rem]'} font-mono text-[11px] tracking-[0.08em] text-muted-foreground">
					Lyrics from {lyrics.origin} · {lineCount} lines
				</p>
			</div>
			{/key}

			{#if synced && !follow}
				<button
					type="button"
					class="back absolute bottom-5 left-1/2 flex h-9 -translate-x-1/2 items-center gap-2 rounded-full border border-border bg-popover/95 pr-4 pl-3 text-sm font-medium text-foreground shadow-xl transition-colors duration-quick hover:bg-secondary focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
					onclick={resume}
				>
					{#if away === "up"}<ArrowUp class="size-4" />{:else}<ArrowDown class="size-4" />{/if}
					Back to the current line
				</button>
			{/if}
		{/if}
	</section>

	<LyricMap {lyrics} {offsetMs} {active} {progress} onSeek={(secs) => player.seek(secs)} />
</div>
</div>

<style>
	.tag {
		display: inline-flex;
		height: 1.375rem;
		align-items: center;
		border-radius: 999px;
		border: 1px solid var(--border);
		padding-inline: 0.5rem;
		font-family: var(--font-mono);
		font-size: 10px;
		letter-spacing: 0.08em;
		text-transform: uppercase;
		color: var(--muted-foreground);
		white-space: nowrap;
	}

	.tag-warn {
		color: var(--foreground);
		border-color: color-mix(in oklch, var(--vivid2) 55%, transparent);
		background: color-mix(in oklch, var(--vivid2) 14%, transparent);
	}

	.led {
		width: 6px;
		height: 6px;
		border-radius: 999px;
		background: var(--muted);
		transition:
			background-color var(--transition-duration-base) var(--ease-standard),
			box-shadow var(--transition-duration-base) var(--ease-standard);
	}

	.led[data-on="true"] {
		background: var(--vivid);
		box-shadow: 0 0 8px var(--vivid-glow);
	}

	.sheet {
		mask-image: linear-gradient(to bottom, transparent, black 9%, black 84%, transparent);
		scrollbar-width: thin;
		scrollbar-color: oklch(1 0 0 / 0.16) transparent;
	}

	.gutter {
		font-family: var(--font-mono);
		font-size: 12px;
		font-variant-numeric: tabular-nums;
		letter-spacing: 0.02em;
		color: var(--muted-foreground);
		transition: color var(--transition-duration-base) var(--ease-standard);
	}

	.line {
		font-size: clamp(1.1rem, 2.4cqi, 1.65rem);
		line-height: 1.3;
		letter-spacing: -0.01em;
		text-wrap: balance;
		transition: color var(--transition-duration-slow) var(--ease-standard);
	}

	.row {
		position: relative;
		border-radius: calc(var(--radius) * 0.8);
	}

	.row-hit {
		border-radius: inherit;
		cursor: pointer;
		padding-right: 1rem;
	}

	.row-hit:focus-visible {
		outline: 2px solid var(--ring);
		outline-offset: -2px;
	}

	.row:not([data-state="active"]):hover {
		background: var(--accent);
	}

	.row:hover .gutter {
		color: var(--foreground);
	}

	.row[data-state="past"] .line {
		color: var(--muted-foreground);
	}

	.row[data-state="next"] .line {
		color: color-mix(in oklch, var(--foreground) 78%, transparent);
	}

	.row[data-state="active"] .line {
		color: var(--foreground);
		font-weight: 500;
	}

	.row[data-state="active"] .gutter {
		color: var(--foreground);
	}

	/* The current line: a band in the cover's tint and a lit marker bar. */
	.band {
		position: absolute;
		inset: 0;
		border-radius: inherit;
		background: linear-gradient(90deg, var(--vivid-soft), color-mix(in oklch, var(--vivid-soft) 30%, transparent) 70%, transparent);
		pointer-events: none;
	}

	.band::before {
		content: "";
		position: absolute;
		left: 0;
		top: 8px;
		bottom: 8px;
		width: 3px;
		border-radius: 3px;
		background: var(--vivid);
		box-shadow: 0 0 14px var(--vivid-glow);
	}

	/* Time elapsed in the line (estimated: LRC has no word timing). */
	.hairline {
		position: absolute;
		left: 7.5rem;
		bottom: 0;
		height: 1px;
		max-width: calc(100% - 7.5rem);
		background: linear-gradient(90deg, var(--vivid), var(--vivid2));
		opacity: 0.7;
		transition: width 250ms linear;
	}

	.break-tag {
		font-family: var(--font-mono);
		font-size: 10.5px;
		letter-spacing: 0.12em;
		text-transform: uppercase;
		color: var(--muted-foreground);
		white-space: nowrap;
		border: 1px solid var(--border);
		border-radius: 999px;
		padding: 0.15rem 0.6rem;
		transition:
			color var(--transition-duration-base) var(--ease-standard),
			border-color var(--transition-duration-base) var(--ease-standard);
	}

	.row[data-state="active"] .break-tag {
		color: var(--foreground);
		border-color: color-mix(in oklch, var(--vivid) 60%, transparent);
		background: var(--vivid-soft);
	}

	.break-rule {
		background-image: linear-gradient(90deg, oklch(1 0 0 / 0.22) 50%, transparent 50%);
		background-size: 8px 1px;
	}

	.break-fill {
		position: absolute;
		inset: 0 auto 0 0;
		background: linear-gradient(90deg, var(--vivid), var(--vivid2));
		box-shadow: 0 0 8px var(--vivid-glow);
		transition: width 250ms linear;
	}

	.back {
		animation: rise var(--transition-duration-slow) var(--ease-emphasized);
	}

	@keyframes rise {
		from {
			opacity: 0;
			translate: -50% 8px;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.back {
			animation: none;
		}

		.hairline,
		.break-fill {
			transition: none;
		}
	}
</style>
