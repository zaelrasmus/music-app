<script lang="ts">
	import ListX from "@lucide/svelte/icons/list-x";
	import Undo2 from "@lucide/svelte/icons/undo-2";
	import { fly } from "svelte/transition";
	import { formatTime, formatTotal, songs } from "../../../data/format";
	import type { Palette } from "../../../data/palette";
	import { player } from "../../../data/player.svelte";
	import { reducedMotion } from "../shared/motion.svelte";
	import { glass, startsIn } from "./immersive.svelte";
	import { cleared, drag } from "./queue-ops.svelte";
	import QueueRow from "./QueueRow.svelte";
	import QueueShelf from "./QueueShelf.svelte";

	/**
	 * Queue mode: a shelf of big covers (now, then the next few) and, under
	 * it, a compact "Later" list for the rest beside what already played.
	 * "Clear" empties up next with a few seconds to undo.
	 */
	let { palette }: { palette: Palette } = $props();

	/** Cards on the shelf after "Now". */
	const SHELF = 8;

	/** Up next with queue indices and the seconds until each starts. */
	const upcoming = $derived.by(() => {
		let at = Math.max(player.durationSecs - player.positionSecs, 0);
		return player.upNext.map((track, k) => {
			const entry = { track, index: player.index + 1 + k, startsInSecs: at };
			at += track.durationSecs;
			return entry;
		});
	});
	const shelf = $derived(upcoming.slice(0, SHELF));
	const later = $derived(upcoming.slice(SHELF));
	/** Queue entries past the 20 `upNext` shows. */
	const beyond = $derived(Math.max(player.queue.length - (player.index + 1) - player.upNext.length, 0));
	const upNextCount = $derived(player.queue.length - player.index - 1);
	const left = $derived(formatTotal(player.remainingSecs));
</script>

<div class="queue absolute inset-0 flex flex-col pt-16 pb-[118px]">
	<!-- Header -->
	<header class="flex shrink-0 items-end justify-between gap-6 px-12 pb-4">
		<div class="flex min-w-0 flex-col gap-1">
			<h2 class="text-[clamp(28px,3cqw,40px)] leading-none font-bold tracking-[-0.025em]">Up next</h2>
			<p class="truncate text-sm text-muted-foreground">
				{#if upNextCount > 0}
					{songs(upNextCount)} · {left} left
				{:else}
					This is the last track{left ? ` · ${left} left` : ""}
				{/if}
			</p>
		</div>
		<button
			type="button"
			class="flex h-9 shrink-0 items-center gap-2 rounded-full border border-border bg-foreground/[0.06] px-3.5 text-sm font-medium transition-colors duration-quick ease-standard hover:bg-foreground/12 focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none disabled:opacity-40 disabled:hover:bg-foreground/[0.06]"
			disabled={upNextCount === 0}
			onclick={() => cleared.clear()}
		>
			<ListX class="size-4" />
			Clear up next
		</button>
	</header>

	<QueueShelf {palette} cards={shelf} />

	<!-- Later, beside what already played. -->
	<div class="grid min-h-0 flex-1 grid-cols-[minmax(0,2fr)_minmax(0,1fr)] gap-10 px-12 pt-4">
		<section class="flex min-h-0 flex-col gap-2" aria-label="Later">
			<h3 class="flex items-baseline gap-2 px-2 text-xs font-semibold tracking-[0.14em] text-muted-foreground uppercase">
				Later
				{#if later.length > 0}<span class="font-normal tracking-normal normal-case tabular-nums">{songs(later.length + beyond)}</span>{/if}
			</h3>
			{#if later.length > 0}
				<!-- svelte-ignore a11y_no_noninteractive_element_interactions: the list is a drop zone for drag reorder. -->
				<ol
					class="list grid min-h-0 flex-1 content-start gap-x-6 overflow-y-auto pb-2 @min-[1200px]/queue:grid-cols-2"
					ondragover={(e) => drag.from !== null && e.preventDefault()}
					ondrop={(e) => drag.drop(e)}
				>
					{#each later as entry (entry.track.id)}
						<QueueRow track={entry.track} index={entry.index} meta={startsIn(entry.startsInSecs)} />
					{/each}
					{#if beyond > 0}
						<li class="flex h-12 items-center px-2 text-xs text-muted-foreground">and {songs(beyond)} more</li>
					{/if}
				</ol>
			{:else}
				<p class="px-2 text-sm text-muted-foreground">
					{upNextCount > 0 ? "Everything up next is on the shelf." : "Nothing after this track."}
				</p>
			{/if}
		</section>

		<section class="flex min-h-0 flex-col gap-2" aria-label="Played">
			<h3 class="px-2 text-xs font-semibold tracking-[0.14em] text-muted-foreground uppercase">Played</h3>
			{#if player.played.length > 0}
				<ol class="list min-h-0 flex-1 overflow-y-auto pb-2">
					{#each player.played as track, k (track.id)}
						<QueueRow {track} index={player.index - 1 - k} meta={formatTime(track.durationSecs)} played />
					{/each}
				</ol>
			{:else}
				<p class="px-2 text-sm text-muted-foreground">Nothing yet. This is the first track.</p>
			{/if}
		</section>
	</div>

	{#if cleared.ids}
		<div
			class="absolute inset-x-0 bottom-[118px] z-10 flex justify-center"
			transition:fly={{ y: reducedMotion.current ? 0 : 12, duration: 200 }}
		>
			<div data-keep-awake role="status" class="flex h-11 items-center gap-3 rounded-full pr-1.5 pl-4 text-sm {glass}">
				Cleared {songs(cleared.ids.length)} from up next
				<button
					type="button"
					class="flex h-8 items-center gap-1.5 rounded-full bg-foreground px-3 text-sm font-medium text-background transition-transform duration-quick ease-standard hover:scale-[1.03] focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background focus-visible:outline-none"
					onclick={() => cleared.undo()}
				>
					<Undo2 class="size-3.5" />
					Undo
				</button>
			</div>
		</div>
	{/if}
</div>

<style>
	.queue {
		container: queue / size;
		/* Card sizes follow the height (cqh: of the padded box): the shelf must leave room for "Later". */
		--big: clamp(140px, calc(45cqh - 50px), 320px);
		--small: max(calc(var(--big) * 0.66), 112px);
	}

	.list {
		scrollbar-width: thin;
		scrollbar-color: rgb(255 255 255 / 0.15) transparent;
		mask-image: linear-gradient(to bottom, black calc(100% - 24px), transparent);
	}
</style>
