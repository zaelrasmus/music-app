<script lang="ts">
	import ChevronDown from "@lucide/svelte/icons/chevron-down";
	import GripVertical from "@lucide/svelte/icons/grip-vertical";
	import History from "@lucide/svelte/icons/history";
	import ListEnd from "@lucide/svelte/icons/list-end";
	import ListStart from "@lucide/svelte/icons/list-start";
	import ListX from "@lucide/svelte/icons/list-x";
	import Repeat from "@lucide/svelte/icons/repeat";
	import X from "@lucide/svelte/icons/x";
	import { onDestroy, tick } from "svelte";
	import { fly, slide } from "svelte/transition";
	import { coverSeed } from "../../../data/cover";
	import { formatTime, formatTotal, songs } from "../../../data/format";
	import { player } from "../../../data/player.svelte";
	import type { Track } from "../../../data/tracks";
	import CoverArt from "../../shared/CoverArt.svelte";
	import PlayingBars from "../../shared/PlayingBars.svelte";
	import { reducedMotion } from "../shared/motion.svelte";
	import { endsAt, tokenDuration, tokenEasingFn } from "./mix.svelte";

	/**
	 * The queue pane: "Playing from {context}" with one summary line, "Ends at
	 * 1:15 AM · 23 songs · 1 hr 24 min" (the wall clock when the list runs
	 * out, the songs left counting this one, the time left), a collapsible
	 * History, a now-playing card, then Up next. Rows play on
	 * click; on hover or focus they show a drag handle, "Play next" and
	 * "Remove". Drag the handle to reorder (a drop line marks the slot), or
	 * focus it and use Up / Down. Clear and Remove offer an undo.
	 * Up-next entry k is queue index `player.index + 1 + k`.
	 */

	let historyOpen = $state(false);
	let list = $state<HTMLDivElement | null>(null);
	let announce = $state("");

	type Toast = { id: number; text: string; undo: () => void };
	let toast = $state<Toast | null>(null);
	let toastTimer: ReturnType<typeof setTimeout> | null = null;

	const base = $derived(player.index + 1);
	const after = $derived(Math.max(0, player.queue.length - base - player.upNext.length));
	const left = $derived(formatTotal(player.remainingSecs));
	/** Songs still to hear, this one included: the same span as `left`. */
	const remaining = $derived(Math.max(0, player.queue.length - player.index));

	// The wall clock moves the end time even while paused.
	let now = $state(Date.now());
	const clock = setInterval(() => (now = Date.now()), 15_000);
	onDestroy(() => clearInterval(clock));
	const ends = $derived(endsAt(now, player.remainingSecs));
	/** History in play order, oldest first, so it reads down into "Now". */
	const history = $derived([...player.played].reverse());

	function show(text: string, undo: () => void) {
		if (toastTimer !== null) clearTimeout(toastTimer);
		toast = { id: (toast?.id ?? 0) + 1, text, undo };
		toastTimer = setTimeout(() => (toast = null), 6000);
	}

	function runUndo() {
		toast?.undo();
		toast = null;
		if (toastTimer !== null) clearTimeout(toastTimer);
	}

	function clear() {
		const removed = player.queue.slice(base);
		if (removed.length === 0) return;
		const playing = player.trackId;
		player.clearUpNext();
		show(`Cleared ${songs(removed.length)} from Up next`, () => {
			if (player.trackId !== playing) return;
			player.queue = [...player.queue.slice(0, player.index + 1), ...removed, ...player.queue.slice(player.index + 1)];
		});
	}

	function remove(k: number, track: Track) {
		const at = base + k;
		player.removeAt(at);
		show(`Removed “${track.title}”`, () => {
			const q = [...player.queue];
			q.splice(Math.min(at, q.length), 0, track.id);
			player.queue = q;
		});
	}

	function playNext(k: number, track: Track) {
		player.playNext(base + k);
		announce = `${track.title} plays next`;
	}

	// ---- Reorder: pointer drag on the handle, Up / Down on a focused handle.

	type Drag = { k: number; id: number; startY: number; dy: number; slot: number; tops: number[]; mids: number[] };
	let drag = $state<Drag | null>(null);

	function contentY(clientY: number): number {
		if (!list) return clientY;
		return clientY - list.getBoundingClientRect().top + list.scrollTop;
	}

	function rows(): HTMLElement[] {
		return list ? [...list.querySelectorAll<HTMLElement>("[data-next-row]")] : [];
	}

	function dragStart(event: PointerEvent, k: number, id: number) {
		if (event.button !== 0) return;
		const all = rows();
		(event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
		drag = {
			k,
			id,
			startY: contentY(event.clientY),
			dy: 0,
			slot: k,
			tops: [...all.map((r) => r.offsetTop), (all.at(-1)?.offsetTop ?? 0) + (all.at(-1)?.offsetHeight ?? 0)],
			mids: all.map((r) => r.offsetTop + r.offsetHeight / 2),
		};
		event.preventDefault();
	}

	function dragMove(event: PointerEvent) {
		if (!drag || !list) return;
		// Scroll the list when the pointer nears its top or bottom edge.
		const box = list.getBoundingClientRect();
		if (event.clientY < box.top + 48) list.scrollTop -= 12;
		else if (event.clientY > box.bottom - 48) list.scrollTop += 12;
		const y = contentY(event.clientY);
		drag.dy = y - drag.startY;
		let slot = drag.mids.length;
		for (let i = 0; i < drag.mids.length; i++) {
			if (y < drag.mids[i]) {
				slot = i;
				break;
			}
		}
		drag.slot = slot;
	}

	function dragEnd() {
		if (!drag) return;
		const { k, slot } = drag;
		drag = null;
		if (slot === k || slot === k + 1) return;
		const to = slot > k ? slot - 1 : slot;
		player.move(base + k, base + to);
		announce = `Moved to position ${to + 1} in Up next`;
	}

	async function keyMove(event: KeyboardEvent, k: number, track: Track) {
		const step = event.key === "ArrowUp" ? -1 : event.key === "ArrowDown" ? 1 : 0;
		if (step === 0) return;
		event.preventDefault();
		const to = k + step;
		if (to < 0 || to >= player.upNext.length) return;
		player.move(base + k, base + to);
		announce = `${track.title} moved to position ${to + 1} in Up next`;
		await tick();
		list?.querySelector<HTMLElement>(`[data-handle="${track.id}"]`)?.focus();
	}

	function dropLineTop(d: Drag): number {
		return d.tops[Math.min(d.slot, d.tops.length - 1)] - 1;
	}

	// The list keeps its scroll on a track change; bring the current card back into view.
	const ease = tokenEasingFn("standard");
	$effect(() => {
		void player.trackId;
		const el = list;
		if (!el) return;
		const card = el.querySelector<HTMLElement>("[data-now]");
		if (!card) return;
		const to = Math.max(0, card.offsetTop - 8);
		if (reducedMotion.current || Math.abs(el.scrollTop - to) < 4) {
			el.scrollTop = to;
			return;
		}
		const from = el.scrollTop;
		const start = performance.now();
		const duration = tokenDuration("slow") * 1.5;
		let raf = 0;
		const step = (now: number) => {
			const k = Math.min(1, (now - start) / duration);
			el.scrollTop = from + (to - from) * ease(k);
			if (k < 1) raf = requestAnimationFrame(step);
		};
		raf = requestAnimationFrame(step);
		return () => cancelAnimationFrame(raf);
	});

	const iconButton =
		"grid size-8 shrink-0 place-items-center rounded-full text-foreground/70 transition-colors duration-quick ease-standard hover:bg-foreground/12 hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none";
	const mask = "linear-gradient(to bottom, transparent 0, black 28px, black calc(100% - 56px), transparent 100%)";
</script>

{#snippet dot()}<span aria-hidden="true">{" · "}</span><span class="sr-only">, </span>{/snippet}

<div class="flex h-full w-full flex-col">
	<!-- Header. -->
	<header class="flex shrink-0 items-end justify-between gap-6 pb-4">
		<div class="min-w-0">
			<p class="text-xs font-semibold tracking-[0.14em] text-muted-foreground uppercase">Playing from</p>
			<h3 class="mt-1 truncate text-[clamp(1.5rem,2.2cqw,2rem)] leading-tight font-bold tracking-tight first-letter:uppercase">
				{player.contextName}
			</h3>
			{#if left}
				<p class="mt-1 truncate text-sm text-muted-foreground tabular-nums">
					Ends {ends}{@render dot()}{songs(remaining)}{@render dot()}{left}
				</p>
			{/if}
		</div>
		<button
			type="button"
			class="inline-flex h-9 shrink-0 items-center gap-2 rounded-full border border-foreground/15 px-3.5 text-sm font-medium text-foreground/85 transition-colors duration-quick ease-standard hover:bg-foreground/10 hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none disabled:pointer-events-none disabled:opacity-40"
			disabled={player.upNext.length === 0}
			onclick={clear}
		>
			<ListX class="size-4" />
			Clear
		</button>
	</header>

	<div
		bind:this={list}
		class="no-scrollbar relative min-h-0 flex-1 overflow-y-auto overscroll-contain pt-2 pb-14"
		style:mask-image={mask}
	>
		<!-- History. -->
		{#if history.length > 0}
			<button
				type="button"
				class="group/hist mb-1 flex h-9 w-full items-center gap-2 rounded-lg px-2 text-left text-sm font-semibold text-muted-foreground transition-colors duration-quick ease-standard hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
				aria-expanded={historyOpen}
				onclick={() => (historyOpen = !historyOpen)}
			>
				<History class="size-4" />
				History
				<span class="font-normal tabular-nums">{history.length}</span>
				<ChevronDown class="ml-auto size-4 transition-transform duration-base ease-standard {historyOpen ? 'rotate-180' : ''}" />
			</button>
			{#if historyOpen}
				<ol class="mb-2" transition:slide={{ duration: reducedMotion.current ? 0 : tokenDuration("slow") }} aria-label="History">
					{#each history as track, i (track.id)}
						{@const at = player.index - history.length + i}
						<li>
							<button
								type="button"
								class="flex w-full items-center gap-3 rounded-lg px-2 py-1.5 text-left opacity-60 transition-[opacity,background-color] duration-quick ease-standard hover:bg-foreground/8 hover:opacity-100 focus-visible:opacity-100 focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
								aria-label="Play {track.title} by {track.artist} again"
								onclick={() => player.jumpTo(at)}
							>
								<CoverArt seed={coverSeed(track)} class="size-9 rounded-md" glyph={false} />
								<span class="min-w-0 flex-1">
									<span class="block truncate text-sm font-medium">{track.title}</span>
									<span class="block truncate text-xs text-muted-foreground">{track.artist}</span>
								</span>
								<span class="text-xs text-muted-foreground tabular-nums">{formatTime(track.durationSecs)}</span>
							</button>
						</li>
					{/each}
				</ol>
			{/if}
		{/if}

		<!-- Now playing. -->
		{#if player.track}
			<div
				data-now
				class="relative flex items-center gap-4 overflow-hidden rounded-2xl border border-foreground/10 bg-foreground/8 p-3 pr-4 shadow-[0_10px_40px_-18px_oklch(0_0_0/0.8)]"
			>
				<CoverArt seed={coverSeed(player.track)} class="size-14 rounded-lg shadow-md" glyph={false} />
				<div class="min-w-0 flex-1">
					<p class="flex items-center gap-2 text-[11px] font-semibold tracking-[0.14em] text-foreground/75 uppercase">
						<PlayingBars animate={player.playing && !reducedMotion.current} class="text-foreground" />
						{player.playing ? "Now playing" : "Paused"}
					</p>
					<p class="mt-1 truncate text-base font-semibold">{player.track.title}</p>
					<p class="truncate text-sm text-muted-foreground">{player.track.artist}</p>
				</div>
				<span class="text-xs text-muted-foreground tabular-nums">
					{formatTime(player.positionSecs)} / {formatTime(player.durationSecs)}
				</span>
				<!-- Progress along the card's bottom edge. -->
				<span class="absolute inset-x-0 bottom-0 h-[2px] bg-foreground/10" aria-hidden="true">
					<span class="block h-full bg-foreground/70" style:width="{player.progress * 100}%"></span>
				</span>
			</div>
		{/if}

		<!-- Up next. -->
		<div class="mt-6 mb-2 flex items-baseline justify-between px-2">
			<h4 class="text-sm font-semibold">Up next</h4>
			{#if player.upNext.length > 0}
				<span class="text-xs text-muted-foreground">Drag to reorder</span>
			{/if}
		</div>

		{#if player.upNext.length === 0}
			<div class="flex flex-col items-center rounded-2xl border border-dashed border-foreground/15 px-6 py-10 text-center">
				<span class="grid size-12 place-items-center rounded-full bg-foreground/8">
					<ListEnd class="size-5 text-foreground/80" />
				</span>
				<p class="mt-4 text-base font-semibold">Nothing up next</p>
				<p class="mt-1 max-w-xs text-sm text-muted-foreground">
					{player.repeat === "all"
						? "The list starts over when this song ends."
						: "Playback stops when this song ends. Add songs from your library, or repeat the list."}
				</p>
				{#if player.repeat !== "all"}
					<button
						type="button"
						class="mt-5 inline-flex h-9 items-center gap-2 rounded-full bg-foreground px-4 text-sm font-semibold text-background transition-[scale] duration-quick ease-standard hover:scale-[1.03] focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-transparent focus-visible:outline-none"
						onclick={() => (player.repeat = "all")}
					>
						<Repeat class="size-4" />
						Repeat the list
					</button>
				{/if}
			</div>
		{:else}
			<ol class="relative" aria-label="Up next">
				{#each player.upNext as track, k (track.id)}
					{@const dragged = drag?.id === track.id}
					<li
						data-next-row
						class="group/row relative flex items-center gap-1 rounded-xl pr-1 transition-[background-color,box-shadow] duration-quick ease-standard {dragged
							? 'z-10 bg-popover/95 shadow-[0_16px_40px_-12px_oklch(0_0_0/0.8)]'
							: 'hover:bg-foreground/8 focus-within:bg-foreground/8'}"
						style:transform={dragged ? `translateY(${drag?.dy ?? 0}px) scale(1.01)` : undefined}
					>
						<button
							type="button"
							data-handle={track.id}
							class="grid h-12 w-7 shrink-0 cursor-grab touch-none place-items-center rounded-md text-foreground/60 opacity-0 transition-opacity duration-quick ease-standard group-hover/row:opacity-100 group-focus-within/row:opacity-100 hover:text-foreground focus-visible:opacity-100 focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none active:cursor-grabbing {dragged
								? 'opacity-100'
								: ''}"
							aria-label="Reorder {track.title}, position {k + 1} of {player.upNext.length}. Up and Down arrows move it."
							onpointerdown={(e) => dragStart(e, k, track.id)}
							onpointermove={dragMove}
							onpointerup={dragEnd}
							onpointercancel={dragEnd}
							onkeydown={(e) => keyMove(e, k, track)}
						>
							<GripVertical class="size-4" />
						</button>
						<button
							type="button"
							class="flex min-w-0 flex-1 items-center gap-3 rounded-lg py-1.5 text-left focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
							aria-label="Play {track.title} by {track.artist}"
							onclick={() => player.jumpTo(base + k)}
						>
							<CoverArt seed={coverSeed(track)} class="size-10 rounded-md" glyph={false} />
							<span class="min-w-0 flex-1">
								<span class="block truncate text-[15px] font-medium">{track.title}</span>
								<span class="block truncate text-[13px] text-muted-foreground">{track.artist}</span>
							</span>
						</button>
						<span class="flex items-center opacity-0 transition-opacity duration-quick ease-standard group-hover/row:opacity-100 group-focus-within/row:opacity-100">
							{#if k > 0}
								<button type="button" class={iconButton} aria-label="Play {track.title} next" title="Play next" onclick={() => playNext(k, track)}>
									<ListStart class="size-4" />
								</button>
							{/if}
							<button type="button" class={iconButton} aria-label="Remove {track.title} from the queue" title="Remove" onclick={() => remove(k, track)}>
								<X class="size-4" />
							</button>
						</span>
						<span class="w-11 shrink-0 text-right text-[13px] text-muted-foreground tabular-nums">{formatTime(track.durationSecs)}</span>
					</li>
				{/each}
				{#if drag && drag.slot !== drag.k && drag.slot !== drag.k + 1}
					<span
						class="pointer-events-none absolute right-2 left-2 h-[2px] rounded-full bg-foreground shadow-[0_0_10px_oklch(1_0_0/0.6)]"
						style:top="{dropLineTop(drag)}px"
						aria-hidden="true"
					>
						<span class="absolute -top-[3px] -left-1 size-2 rounded-full bg-foreground"></span>
					</span>
				{/if}
			</ol>
			{#if after > 0}
				<p class="mt-3 px-2 text-xs text-muted-foreground">and {songs(after)} more</p>
			{/if}
		{/if}
	</div>

	<p class="sr-only" aria-live="polite">{announce}</p>

	{#if toast}
		{#key toast.id}
			<div
				class="absolute bottom-4 left-1/2 z-20 flex -translate-x-1/2 items-center gap-3 rounded-full border border-foreground/10 bg-popover/95 py-1.5 pr-1.5 pl-4 text-sm text-popover-foreground shadow-[0_16px_40px_-12px_oklch(0_0_0/0.8)] backdrop-blur-xl"
				role="status"
				transition:fly={{ y: reducedMotion.current ? 0 : 12, duration: tokenDuration("base") }}
			>
				<span class="max-w-72 truncate">{toast.text}</span>
				<button
					type="button"
					class="h-7 rounded-full bg-foreground px-3 text-xs font-semibold text-background focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-popover focus-visible:outline-none"
					onclick={runUndo}
				>
					Undo
				</button>
			</div>
		{/key}
	{/if}
</div>

<style>
	.no-scrollbar {
		scrollbar-width: none;
	}
</style>
