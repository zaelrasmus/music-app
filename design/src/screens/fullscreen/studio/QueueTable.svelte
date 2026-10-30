<script lang="ts">
	import ChevronDown from "@lucide/svelte/icons/chevron-down";
	import ListX from "@lucide/svelte/icons/list-x";
	import Undo2 from "@lucide/svelte/icons/undo-2";
	import { onDestroy, tick } from "svelte";
	import { coverGradient, coverSeed } from "../../../data/cover";
	import { formatTime, formatTotal, songs } from "../../../data/format";
	import { player } from "../../../data/player.svelte";
	import QueueRow from "./QueueRow.svelte";
	import { formatClock } from "./studio.svelte";

	/**
	 * The queue as a table: History (dimmed), Now and Up next, with the clock
	 * time each track starts. Above it, a timeline of the next stretch of
	 * listening with quarter-hour marks, and the total: when the list ends,
	 * how many songs, how long. Rows play on click, reorder by drag or by
	 * Up / Down on their handle, and offer "Play next" and "Remove".
	 */

	let now = $state(Date.now());
	const clockTimer = setInterval(() => (now = Date.now()), 15_000);
	onDestroy(() => clearInterval(clockTimer));

	let showHistory = $state(true);
	let scroller = $state<HTMLElement | null>(null);
	let list = $state<HTMLElement | null>(null);
	const rowEls: HTMLElement[] = $state([]);
	const handles: Record<number, HTMLButtonElement | null | undefined> = $state({});
	let announcement = $state("");

	/** Seconds until the up-next entry `k` starts. */
	const startsIn = $derived.by(() => {
		let at = Math.max(player.durationSecs - player.positionSecs, 0);
		return player.upNext.map((t) => {
			const s = at;
			at += t.durationSecs;
			return s;
		});
	});
	const history = $derived([...player.played].reverse());
	const remainingCount = $derived(Math.max(player.queue.length - player.index, 0));
	const laterCount = $derived(Math.max(player.queue.length - player.index - 1 - player.upNext.length, 0));
	const endsAt = $derived.by(() => {
		const end = new Date(now + player.remainingSecs * 1000);
		const days = Math.round((new Date(end).setHours(0, 0, 0, 0) - new Date(now).setHours(0, 0, 0, 0)) / 86_400_000);
		// "Ends at 1:15 AM", "Ends tomorrow at 5:20 PM", "Ends in 3 days at 9:02 AM".
		const day = days <= 0 ? "" : days === 1 ? "tomorrow " : `in ${days} days `;
		return { day, clock: formatClock(end) };
	});
	const clockAt = (secsFromNow: number) => formatClock(new Date(now + secsFromNow * 1000));

	// --- timeline ---------------------------------------------------------

	/** The current track's rest and the visible up-next, as fractions of their sum. */
	const timeline = $derived.by(() => {
		const rest = Math.max(player.durationSecs - player.positionSecs, 0);
		const parts = [
			...(player.track ? [{ id: player.track.id, title: player.track.title, seed: coverSeed(player.track), secs: rest, now: true }] : []),
			...player.upNext.map((t) => ({ id: t.id, title: t.title, seed: coverSeed(t), secs: t.durationSecs, now: false })),
		];
		const total = parts.reduce((sum, p) => sum + p.secs, 0) || 1;
		// Quarter-hour marks on the wall clock.
		const marks: { x: number; label: string }[] = [];
		const quarter = 15 * 60 * 1000;
		for (let t = Math.ceil(now / quarter) * quarter; t < now + total * 1000; t += quarter) {
			const x = (t - now) / (total * 1000);
			// Keep clear of the "Now" and end labels.
			if (x > 0.05 && x < 0.9) marks.push({ x, label: formatClock(new Date(t)).replace(/ [AP]M$/, "") });
		}
		return { parts: parts.map((p) => ({ ...p, width: p.secs / total })), marks, total };
	});

	// --- actions ----------------------------------------------------------

	/** "Play next" from anywhere in the queue, history included. */
	function queueAfterNow(index: number) {
		if (index > player.index) player.playNext(index);
		else if (index < player.index) player.move(index, player.index);
	}

	let undo = $state<{ ids: number[]; trackId: number | null } | null>(null);
	let undoTimer: ReturnType<typeof setTimeout> | null = null;
	onDestroy(() => {
		if (undoTimer) clearTimeout(undoTimer);
	});

	function clear() {
		const ids = player.queue.slice(player.index + 1);
		if (ids.length === 0) return;
		player.clearUpNext();
		undo = { ids, trackId: player.trackId };
		announcement = `Cleared ${songs(ids.length)} from up next`;
		if (undoTimer) clearTimeout(undoTimer);
		undoTimer = setTimeout(() => (undo = null), 8000);
	}

	function restore() {
		if (!undo) return;
		// Put them back after whatever is queued now, if the same track still plays.
		if (player.trackId === undo.trackId) {
			const known = new Set(player.queue);
			player.queue = [...player.queue, ...undo.ids.filter((id) => !known.has(id))];
			announcement = `Restored ${songs(undo.ids.length)}`;
		}
		undo = null;
	}

	// --- reorder ----------------------------------------------------------

	const base = $derived(player.index + 1);
	let dragFrom = $state<number | null>(null);
	/** Slot the drop would land in, 0..upNext.length. */
	let dropSlot = $state<number | null>(null);
	let dragHandle: HTMLElement | null = null;
	/** Pointer height inside the list, for the ghost that follows it. */
	let ghostY = $state(0);

	function slotAt(clientY: number): number {
		const n = player.upNext.length;
		for (let k = 0; k < n; k++) {
			const rect = rowEls[k]?.getBoundingClientRect();
			if (rect && clientY < rect.top + rect.height / 2) return k;
		}
		return n;
	}

	function handleDown(k: number, event: PointerEvent) {
		if (event.button !== 0) return;
		dragHandle = event.currentTarget as HTMLElement;
		dragHandle.setPointerCapture(event.pointerId);
		dragFrom = k;
		dropSlot = k;
		if (list) ghostY = event.clientY - list.getBoundingClientRect().top;
		event.preventDefault();
	}

	function handleMove(event: PointerEvent) {
		if (dragFrom === null) return;
		dropSlot = slotAt(event.clientY);
		if (list) ghostY = event.clientY - list.getBoundingClientRect().top;
		// Scroll when held near the edges.
		if (scroller) {
			const rect = scroller.getBoundingClientRect();
			if (event.clientY < rect.top + 48) scroller.scrollBy({ top: -14 });
			else if (event.clientY > rect.bottom - 48) scroller.scrollBy({ top: 14 });
		}
	}

	function handleUp(event: PointerEvent) {
		if (dragFrom === null) return;
		dragHandle?.releasePointerCapture(event.pointerId);
		const from = dragFrom;
		const slot = dropSlot ?? from;
		const to = slot > from ? slot - 1 : slot;
		dragFrom = null;
		dropSlot = null;
		if (to !== from) moveTo(from, to);
	}

	async function moveTo(from: number, to: number) {
		const track = player.upNext[from];
		if (!track) return;
		player.move(base + from, base + to);
		announcement = `${track.title} moved to position ${to + 1} in up next`;
		await tick();
		handles[track.id]?.focus();
	}

	function handleKey(k: number, event: KeyboardEvent) {
		let to: number | null = null;
		if (event.key === "ArrowUp") to = k - 1;
		else if (event.key === "ArrowDown") to = k + 1;
		else if (event.key === "Home") to = 0;
		else if (event.key === "End") to = player.upNext.length - 1;
		if (to === null) return;
		event.preventDefault();
		event.stopPropagation();
		if (to < 0 || to >= player.upNext.length || to === k) return;
		moveTo(k, to);
	}

	const dropTop = $derived.by(() => {
		if (dropSlot === null || dragFrom === null || !list) return null;
		const n = player.upNext.length;
		const row = rowEls[Math.min(dropSlot, n - 1)];
		if (!row) return null;
		return dropSlot < n ? row.offsetTop : row.offsetTop + row.offsetHeight;
	});
</script>

<div class="studio-queue @container/queue flex h-full min-h-0 flex-col">
	<!-- Toolbar -->
	<div class="flex h-12 shrink-0 items-center gap-4 border-y border-border/60 bg-background/35 px-8">
		<span class="font-mono text-[10.5px] tracking-[0.16em] text-foreground uppercase">Queue</span>
		<span class="min-w-0 truncate text-xs text-muted-foreground">Playing from <span class="text-foreground">{player.contextName}</span></span>
		<span class="ml-auto hidden font-mono text-[11px] whitespace-nowrap text-muted-foreground tabular-nums @min-[46rem]/queue:inline">
			{#if player.remainingSecs > 0}
				Ends {endsAt.day}at <span class="text-foreground">{endsAt.clock}</span> · {songs(remainingCount)} · {formatTotal(player.remainingSecs)}
			{/if}
		</span>
		<button
			type="button"
			class="ml-auto flex h-8 shrink-0 items-center gap-2 rounded-md border border-border px-2.5 font-mono text-[11px] tracking-[0.08em] text-muted-foreground uppercase transition-colors duration-quick ease-standard hover:bg-accent hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none disabled:opacity-40 disabled:hover:bg-transparent @min-[46rem]/queue:ml-0"
			disabled={player.upNext.length === 0}
			onclick={clear}
		>
			<ListX class="size-3.5" />
			Clear up next
		</button>
	</div>

	<!-- Timeline: the next stretch of listening, on the wall clock. -->
	{#if timeline.parts.length > 0}
		<div class="timeline shrink-0 px-8 pt-4 pb-2" aria-hidden="true">
			<div class="relative h-7">
				<div class="flex h-3 gap-[2px] overflow-hidden rounded-[3px]">
					{#each timeline.parts as part (part.id)}
						<span
							class="segment h-full min-w-[2px]"
							class:now={part.now}
							style:flex-grow={part.width}
							style:background-image={coverGradient(part.seed)}
							title={part.title}
						></span>
					{/each}
				</div>
				{#each timeline.marks as mark (mark.label)}
					<span class="mark" style:left="{mark.x * 100}%"><span>{mark.label}</span></span>
				{/each}
				<span class="absolute top-4 left-0 font-mono text-[10px] text-foreground">Now</span>
				<span class="absolute top-4 right-0 font-mono text-[10px] text-muted-foreground">
					{clockAt(timeline.total)}{laterCount > 0 ? ` · +${laterCount}` : ""}
				</span>
			</div>
		</div>
	{/if}

	<!-- Column heads (the rows say the same to a screen reader). -->
	<div class="cols grid shrink-0 items-center gap-x-4 border-b border-border/60 px-8 pt-3 pr-10 pb-2 font-mono text-[9.5px] tracking-[0.14em] text-muted-foreground uppercase" aria-hidden="true">
		<span class="text-center">#</span>
		<span>Title</span>
		<span>Artist</span>
		<span class="col-album">Album</span>
		<span>Starts</span>
		<span class="text-right">Time</span>
		<span></span>
	</div>

	<div bind:this={scroller} class="scroller min-h-0 flex-1 overflow-y-auto overscroll-contain px-8 pb-10">
		{#if history.length > 0}
			<section aria-label="History" class="pt-3">
				<button
					type="button"
					class="section-head group flex items-center gap-2 rounded-sm hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
					aria-expanded={showHistory}
					onclick={() => (showHistory = !showHistory)}
				>
					<ChevronDown class="size-3.5 transition-transform duration-base ease-standard {showHistory ? '' : '-rotate-90'}" />
					History <span class="text-muted-foreground">· {history.length}</span>
				</button>
				{#if showHistory}
					<ol class="mt-1">
						{#each history as track, h (track.id)}
							{@const queueIndex = player.index - history.length + h}
							<li>
								<QueueRow
									{track}
									{queueIndex}
									kind="history"
									starts="Played"
									onPlay={() => player.jumpTo(queueIndex)}
									onPlayNext={() => queueAfterNow(queueIndex)}
									onRemove={() => player.removeAt(queueIndex)}
								/>
							</li>
						{/each}
					</ol>
				{/if}
			</section>
		{/if}

		{#if player.track}
			<section aria-label="Now playing" class="pt-3">
				<h3 class="section-head">Now playing</h3>
				<div class="mt-1">
					<QueueRow
						track={player.track}
						queueIndex={player.index}
						kind="now"
						playing={player.playing}
						progress={player.progress}
						starts={clockAt(-player.positionSecs)}
						onPlay={() => player.togglePlayPause()}
					/>
				</div>
			</section>
		{/if}

		<section aria-label="Up next" class="pt-3">
			<h3 class="section-head">
				Up next
				{#if player.upNext.length > 0}
					<span class="text-muted-foreground">· {songs(player.queue.length - player.index - 1)}</span>
				{/if}
			</h3>

			{#if player.upNext.length === 0}
				<div class="mt-2 flex items-center gap-4 rounded-md border border-dashed border-border px-5 py-5">
					<div class="flex-1">
						<p class="text-sm font-medium text-foreground">Nothing up next</p>
						<p class="mt-0.5 text-sm text-muted-foreground">
							{player.repeat === "all"
								? "Repeat is on: the list starts over after this track."
								: "Playback stops after this track. Add songs from the library, or play next from History."}
						</p>
					</div>
					{#if undo}
						<button
							type="button"
							class="flex h-8 shrink-0 items-center gap-2 rounded-md border border-border px-3 text-sm text-foreground hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
							onclick={restore}
						>
							<Undo2 class="size-4" /> Undo clear
						</button>
					{/if}
				</div>
			{:else}
				<ol bind:this={list} class="relative mt-1">
					{#each player.upNext as track, k (track.id)}
						<li bind:this={rowEls[k]}>
							<QueueRow
								{track}
								queueIndex={base + k}
								kind="next"
								starts={clockAt(startsIn[k])}
								lifted={dragFrom === k}
								bind:handle={handles[track.id]}
								onPlay={() => player.jumpTo(base + k)}
								onPlayNext={k > 0 ? () => player.playNext(base + k) : undefined}
								onRemove={() => player.removeAt(base + k)}
								onHandleDown={(e) => handleDown(k, e)}
								onHandleMove={handleMove}
								onHandleUp={handleUp}
								onHandleKey={(e) => handleKey(k, e)}
							/>
						</li>
					{/each}
					{#if dropTop !== null}
						<span class="drop" style:top="{dropTop}px" aria-hidden="true"></span>
					{/if}
					{#if dragFrom !== null && player.upNext[dragFrom]}
						{@const dragged = player.upNext[dragFrom]}
						<span class="ghost" style:top="{ghostY}px" aria-hidden="true">
							<span class="size-6 shrink-0 rounded-[4px]" style:background-image={coverGradient(coverSeed(dragged))}></span>
							<span class="truncate">{dragged.title}</span>
							<span class="font-mono text-[11px] text-muted-foreground">{formatTime(dragged.durationSecs)}</span>
						</span>
					{/if}
				</ol>
				{#if laterCount > 0}
					<p class="mt-3 pl-[4rem] font-mono text-[11px] text-muted-foreground">
						+ {songs(laterCount)} later in the queue
					</p>
				{/if}
			{/if}
		</section>
	</div>

	<p class="sr-only" aria-live="polite">{announcement}</p>
</div>

<style>
	.studio-queue {
		--queue-columns: 3rem minmax(0, 1.5fr) minmax(0, 1fr) minmax(0, 1fr) 5.5rem 3.5rem 4.25rem;
	}

	@container queue (width < 60rem) {
		.studio-queue {
			--queue-columns: 3rem minmax(0, 1.6fr) minmax(0, 1fr) 5.5rem 3.5rem 4.25rem;
		}

		.studio-queue :global(.col-album) {
			display: none;
		}
	}

	/* Short windows give the rows the room; the "Ends at" line still says it. */
	@container studio (height < 46rem) {
		.timeline {
			display: none;
		}
	}

	.cols {
		grid-template-columns: var(--queue-columns);
	}

	.scroller {
		scrollbar-width: thin;
		scrollbar-color: oklch(1 0 0 / 0.16) transparent;
		mask-image: linear-gradient(to bottom, black 92%, transparent);
	}

	.section-head {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		padding: 0.25rem 0;
		font-family: var(--font-mono);
		font-size: 10.5px;
		letter-spacing: 0.14em;
		text-transform: uppercase;
		color: var(--foreground);
	}

	.segment {
		flex-basis: 0;
		opacity: 0.55;
	}

	.segment.now {
		opacity: 1;
		box-shadow: inset 0 0 0 1px oklch(1 0 0 / 0.5);
	}

	.mark {
		position: absolute;
		top: -2px;
		height: 16px;
		border-left: 1px solid oklch(1 0 0 / 0.55);
	}

	.mark span {
		position: absolute;
		top: 18px;
		left: 0;
		translate: -50% 0;
		font-family: var(--font-mono);
		font-size: 10px;
		color: var(--muted-foreground);
		white-space: nowrap;
	}

	.drop {
		position: absolute;
		left: 0;
		right: 0;
		height: 2px;
		margin-top: -1px;
		border-radius: 2px;
		background: var(--vivid);
		box-shadow: 0 0 10px var(--vivid-glow);
		pointer-events: none;
	}

	.ghost {
		position: absolute;
		left: 3rem;
		z-index: 5;
		display: flex;
		max-width: 24rem;
		height: 2.25rem;
		align-items: center;
		gap: 0.625rem;
		translate: 0 -50%;
		rotate: -1deg;
		border: 1px solid var(--border);
		border-radius: calc(var(--radius) * 0.8);
		background: color-mix(in oklch, var(--popover) 94%, transparent);
		padding: 0 0.75rem 0 0.375rem;
		font-size: 0.875rem;
		color: var(--foreground);
		box-shadow: 0 14px 30px -10px oklch(0 0 0 / 0.7);
		pointer-events: none;
	}

	@media (prefers-reduced-motion: reduce) {
		.ghost {
			rotate: none;
		}
	}

	.drop::before {
		content: "";
		position: absolute;
		left: -3px;
		top: -3px;
		width: 8px;
		height: 8px;
		border-radius: 999px;
		background: var(--vivid);
	}
</style>
