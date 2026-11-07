<script lang="ts">
	import Check from "@lucide/svelte/icons/check";
	import Moon from "@lucide/svelte/icons/moon";
	import Plus from "@lucide/svelte/icons/plus";
	import Search from "@lucide/svelte/icons/search";
	import Trash2 from "@lucide/svelte/icons/trash-2";
	import X from "@lucide/svelte/icons/x";
	import { tick } from "svelte";
	import { coverSeed } from "../../../data/cover";
	import { formatTime } from "../../../data/format";
	import {
		DAY_GROUPS,
		dayGroup,
		entryArtist,
		entryTitle,
		history,
		type DayGroup,
		type HistoryEntry,
	} from "../../../data/history.svelte";
	import { player } from "../../../data/player.svelte";
	import { EXTEND_MINUTES, formatCountdown, sleep, SLEEP_MINUTES } from "../../../data/sleep.svelte";
	import { byId, type Track } from "../../../data/tracks";
	import CoverArt from "../../shared/CoverArt.svelte";
	import PlayingBars from "../../shared/PlayingBars.svelte";
	import { adaptive } from "../adaptive.svelte";
	import HistoryMenu from "./queue/HistoryMenu.svelte";
	import { rightPanel, type QueueView } from "./right-panel.svelte";

	/**
	 * The panel's Queue tab, after the app's `queue-panel.svelte`: one timeline
	 * seen from either end. "Up next" is what is playing, then what plays next
	 * from the same list; "Recently played" is the full listening history
	 * (S39d). A click on a row plays it; reordering and removing stay in the
	 * fullscreen queue for now.
	 *
	 * Recently played is library-wide, not this queue's past: every play,
	 * newest first, streamed YouTube / SoundCloud songs included
	 * (`data/history.svelte.ts`). No cap and no "See all": a second history
	 * page would only repeat it (L71). Grouped by day (Today, Yesterday, This
	 * week, Earlier) under small sticky headings, with a search field (title,
	 * artist) and the view's ⋯ ("Clear history", at once, Undo in a strip) on
	 * top. A streamed row carries a small source mark ("YT", "SC") and its own
	 * ⋯ with "Save to library" ("Saved" after). The real core must record
	 * every play, streamed songs included, before the app can show this
	 * (`odd/later.md`, "Queue history is library-wide").
	 *
	 * Lab: a library row plays the lab's queue position when it came from it,
	 * otherwise that song alone as a one-song queue. The fake player holds
	 * library songs only, so a streamed row says what the app would do
	 * instead of playing.
	 *
	 * The sleep timer is the tab's fixed footer, under both views (S28a): at
	 * the end of a long queue it was out of reach (L30), so the list now
	 * scrolls above it and it never moves. One quiet line: "Sleep timer" with
	 * "Off" on the right at rest; while set, when the music stops ("Stops in
	 * 14:56") with "+5 min" (minutes only) and "Cancel". A click on the line
	 * unfolds the choices upward, in the panel's flow, so the list area gives
	 * up the room (no popover: the panel already is the place for it). No
	 * line or card between list and footer (L9-L11): the list fades out at
	 * its bottom edge instead. The player bar's moon opens this tab with the
	 * choices unfolded (`rightPanel.focusSleepTimer()`).
	 */

	interface Props {
		/** No longer used: Recently played is the full history here (S39d). Kept for the panel's call. */
		onSeeAll?: () => void;
	}

	let {}: Props = $props();

	const views: { value: QueueView; label: string }[] = [
		{ value: "next", label: "Up next" },
		{ value: "history", label: "Recently played" },
	];

	const query = $derived(rightPanel.historyQuery.trim().toLowerCase());

	const groups = $derived.by(() => {
		const now = Date.now();
		const shown = query
			? history.entries.filter(
					(e) => entryTitle(e).toLowerCase().includes(query) || entryArtist(e).toLowerCase().includes(query),
				)
			: history.entries;
		const byGroup = new Map<DayGroup, (HistoryEntry & { queueIndex?: number })[]>();
		for (const entry of shown) {
			const group = dayGroup(entry.playedAt, now);
			byGroup.set(group, [...(byGroup.get(group) ?? []), entry]);
		}
		return DAY_GROUPS.filter((g) => byGroup.has(g)).map((g) => ({ group: g, entries: byGroup.get(g)! }));
	});

	/** A short-lived line under the search: the Undo strip after "Clear history", or what a streamed row would do. */
	let notice = $state<{ text: string; undo: boolean } | null>(null);
	let noticeTimer: ReturnType<typeof setTimeout> | undefined;

	function showNotice(text: string, undo: boolean) {
		clearTimeout(noticeTimer);
		notice = { text, undo };
		noticeTimer = setTimeout(() => (notice = null), undo ? 8000 : 5000);
	}

	function clearHistory() {
		history.clear();
		showNotice("History cleared", true);
	}

	function undoClear() {
		history.undoClear();
		clearTimeout(noticeTimer);
		notice = null;
	}

	function playEntry(entry: HistoryEntry & { queueIndex?: number }) {
		if (entry.kind === "stream") {
			showNotice(`The app would stream “${entry.title}” from ${entry.provider}; the lab's player holds library songs only.`, false);
		} else if (entry.queueIndex !== undefined) {
			player.jumpTo(entry.queueIndex);
		} else {
			player.playQueue([entry.trackId], 0, "Recently played");
		}
	}

	type SleepChoice = { key: string; label: string; current: boolean; choose: () => void };

	const choices: SleepChoice[] = $derived([
		{ key: "off", label: "Off", current: !sleep.armed, choose: () => sleep.cancel() },
		...SLEEP_MINUTES.map((minutes) => ({
			key: `m${minutes}`,
			label: `${minutes} minutes`,
			current: sleep.mode === "minutes" && sleep.minutes === minutes,
			choose: () => sleep.setMinutes(minutes),
		})),
		{ key: "track", label: "End of this track", current: sleep.mode === "end-of-track", choose: () => sleep.setEndOfTrack() },
		{ key: "queue", label: "End of the queue", current: sleep.mode === "end-of-queue", choose: () => sleep.setEndOfQueue() },
	]);

	/**
	 * What will happen, short enough to share the line with its actions in a
	 * 280px panel (the end-of choices have only "Cancel" beside them); the
	 * row's title and label carry the same words.
	 */
	const sleepState = $derived(
		sleep.fading
			? "Fading out…"
			: sleep.mode === "minutes"
				? `Stops in ${formatCountdown(sleep.secondsLeft)}`
				: sleep.mode === "end-of-track"
					? "Stops after this track"
					: "Stops after the queue",
	);

	let choosing = $state(false);
	let sleepSection = $state<HTMLElement | null>(null);
	let sleepToggle = $state<HTMLButtonElement | null>(null);

	async function showChoices() {
		choosing = true;
		await tick();
		// Focus the current choice, so Enter right away keeps what is set.
		sleepSection?.querySelector<HTMLElement>('[data-choice][aria-pressed="true"]')?.focus();
	}

	function toggleChoices() {
		if (choosing) choosing = false;
		else void showChoices();
	}

	function pick(choice: SleepChoice) {
		choice.choose();
		choosing = false;
		sleepToggle?.focus();
	}

	/** Up/Down walk the choices, Home/End jump, Escape folds them back onto the row. */
	function choicesKey(event: KeyboardEvent) {
		const items = [...(sleepSection?.querySelectorAll<HTMLElement>("[data-choice]") ?? [])];
		const at = items.indexOf(document.activeElement as HTMLElement);
		const next =
			event.key === "ArrowDown"
				? Math.min(items.length - 1, at + 1)
				: event.key === "ArrowUp"
					? Math.max(0, at - 1)
					: event.key === "Home"
						? 0
						: event.key === "End"
							? items.length - 1
							: null;
		if (next !== null) {
			event.preventDefault();
			items[next]?.focus();
		} else if (event.key === "Escape") {
			// Only the list closes; the panel's own Escape (floating) waits for the next press.
			event.preventDefault();
			event.stopPropagation();
			choosing = false;
			sleepToggle?.focus();
		}
	}

	// The player bar's moon: the footer is always in view, so the request only unfolds the choices.
	$effect(() => {
		if (!sleepSection || !rightPanel.takeSleepRequest()) return;
		void showChoices();
	});
</script>

{#snippet sleepTimer()}
	<section bind:this={sleepSection} class="shrink-0 px-2 pt-1 pb-3" aria-label="Sleep timer">
		<!--
		  The choices come first in the flow, so they unfold upward from the
		  line and the list above gives up the room. Capped and scrolling on a
		  short panel, so the line itself never leaves the bottom.
		-->
		<div id="queue-sleep-choices">
			{#if choosing}
				<ul class="sleep-choices pb-1 pl-5" aria-label="Pause playback after">
					{#each choices as choice (choice.key)}
						<li>
							<button
								type="button"
								data-choice
								class="flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left text-[13px] transition-colors duration-quick ease-standard hover:bg-foreground/[0.06] focus-visible:bg-foreground/[0.06] focus-visible:outline-none {choice.current
									? 'text-foreground'
									: 'text-muted-foreground hover:text-foreground'}"
								aria-pressed={choice.current}
								onclick={() => pick(choice)}
								onkeydown={choicesKey}
							>
								<span class="flex-1">{choice.label}</span>
								{#if choice.current}
									<Check class="size-3.5 shrink-0" aria-hidden="true" />
								{/if}
							</button>
						</li>
					{/each}
				</ul>
			{/if}
		</div>

		<!-- One line: the row button (moon, label or state) and, while set, its two actions. -->
		<div class="flex items-center gap-4">
			<button
				bind:this={sleepToggle}
				type="button"
				class="flex min-w-0 flex-1 items-center gap-3 rounded-md px-2 py-1.5 text-left text-[13px] transition-colors duration-quick ease-standard hover:bg-foreground/[0.06] focus-visible:bg-foreground/[0.06] focus-visible:outline-none"
				aria-expanded={choosing}
				aria-controls="queue-sleep-choices"
				aria-label={sleep.armed ? `Sleep timer: ${sleepState}` : "Sleep timer: off"}
				title={sleep.armed ? sleepState : undefined}
				onclick={toggleChoices}
			>
				<Moon class="size-4 shrink-0 {sleep.armed ? 'text-foreground' : 'text-muted-foreground'}" />
				{#if sleep.armed}
					<span class="min-w-0 flex-1 truncate font-medium tabular-nums">{sleepState}</span>
				{:else}
					<span class="flex-1 font-medium text-muted-foreground">Sleep timer</span>
					<span class="text-xs text-muted-foreground">Off</span>
				{/if}
			</button>
			{#if sleep.armed}
				{#if sleep.mode === "minutes"}
					<button type="button" class="sleep-action shrink-0" onclick={() => sleep.extend()}>+{EXTEND_MINUTES} min</button>
				{/if}
				<button type="button" class="sleep-action mr-2 shrink-0" onclick={() => sleep.cancel()}>Cancel</button>
			{/if}
		</div>
	</section>
{/snippet}

{#snippet heading(text: string)}
	<h3 class="px-2 pt-3 pb-1.5 text-[10px] font-semibold tracking-[0.08em] text-muted-foreground uppercase">{text}</h3>
{/snippet}

{#snippet row(track: Track, index: number, current: boolean)}
	<li>
		<button
			type="button"
			class="group/row flex w-full items-center gap-3 rounded-md px-2 py-1.5 text-left transition-colors duration-quick ease-standard hover:bg-foreground/[0.06] focus-visible:bg-foreground/[0.06] focus-visible:outline-none"
			aria-current={current ? "true" : undefined}
			onclick={() => player.jumpTo(index)}
		>
			<CoverArt seed={coverSeed(track)} class="size-10 rounded-md" glyph={false} />
			<span class="flex min-w-0 flex-1 flex-col gap-0.5">
				<span class="truncate text-[13px] leading-tight font-medium {current ? 'text-foreground' : ''}">{track.title}</span>
				<span class="truncate text-xs leading-tight text-muted-foreground">{track.artist}</span>
			</span>
			{#if current}
				<PlayingBars animate={player.playing} live accent={adaptive.on("playingBars")} class="mr-1 shrink-0 text-foreground" />
			{:else}
				<span class="shrink-0 text-[11px] text-muted-foreground tabular-nums">{formatTime(track.durationSecs)}</span>
			{/if}
		</button>
	</li>
{/snippet}

{#snippet historyRow(entry: HistoryEntry & { queueIndex?: number })}
	{@const title = entryTitle(entry)}
	{@const artist = entryArtist(entry)}
	<li class="group/row relative">
		<button
			type="button"
			class="flex w-full items-center gap-3 rounded-md px-2 py-1.5 text-left transition-colors duration-quick ease-standard hover:bg-foreground/[0.06] focus-visible:bg-foreground/[0.06] focus-visible:outline-none"
			title={entry.kind === "stream" ? `${entry.provider}${entry.saved ? " · saved to library" : ", not in your library"}` : undefined}
			onclick={() => playEntry(entry)}
		>
			<CoverArt seed={coverSeed({ title, artist })} class="size-10 rounded-md" glyph={false} />
			<span class="flex min-w-0 flex-1 flex-col gap-0.5">
				<span class="truncate text-[13px] leading-tight font-medium">{title}</span>
				<span class="flex min-w-0 items-center gap-1.5 text-xs leading-tight text-muted-foreground">
					{#if entry.kind === "stream"}
						<span class="source-mark" aria-label={entry.provider}>{entry.provider === "YouTube" ? "YT" : "SC"}</span>
					{/if}
					<span class="truncate">{artist}</span>
				</span>
			</span>
			<span class="shrink-0 text-[11px] text-muted-foreground tabular-nums" class:duration-hide={entry.kind === "stream"}>
				{formatTime(entry.kind === "stream" ? entry.durationSecs : byId(entry.trackId).durationSecs)}
			</span>
		</button>
		{#if entry.kind === "stream"}
			<span class="row-menu">
				<HistoryMenu
					label="More actions for {title}"
					reveal
					items={[
						entry.saved
							? { label: "Saved", icon: Check, disabled: true, onselect: () => {} }
							: { label: "Save to library", icon: Plus, onselect: () => history.saveToLibrary(entry) },
					]}
				/>
			</span>
		{/if}
	</li>
{/snippet}

<div class="flex h-full flex-col">
	<!--
	  Which end of the timeline: two words, the active one bright. A heading you
	  can switch, not a second row of pills under the tabs (L12).
	-->
	<div class="flex shrink-0 items-center gap-4 px-4 pt-1.5 pb-1" role="group" aria-label="Queue view">
		{#each views as view (view.value)}
			{@const on = rightPanel.queueView === view.value}
			<button
				type="button"
				class="rounded-sm text-[13px] font-semibold transition-colors duration-quick ease-standard focus-visible:underline focus-visible:underline-offset-4 focus-visible:outline-none {on
					? 'text-foreground'
					: 'text-muted-foreground hover:text-foreground'}"
				aria-pressed={on}
				onclick={() => (rightPanel.queueView = view.value)}
			>
				{view.label}
			</button>
		{/each}
	</div>

	{#if rightPanel.queueView === "history"}
		<!-- Search and the view's ⋯ stay put; the day headings stick under them as the list scrolls. -->
		<div class="flex shrink-0 items-center gap-1 px-3 pt-1.5 pb-1">
			<label class="history-search">
				<Search class="size-3.5 shrink-0" aria-hidden="true" />
				<input
					type="search"
					placeholder="Search history"
					aria-label="Search history by title or artist"
					bind:value={rightPanel.historyQuery}
					onkeydown={(e) => {
						if (e.key === "Escape" && rightPanel.historyQuery) {
							e.preventDefault();
							e.stopPropagation();
							rightPanel.historyQuery = "";
						}
					}}
				/>
				{#if rightPanel.historyQuery}
					<button type="button" class="search-clear" aria-label="Clear search" onclick={() => (rightPanel.historyQuery = "")}>
						<X class="size-3" />
					</button>
				{/if}
			</label>
			<HistoryMenu
				label="History actions"
				items={[{ label: "Clear history", icon: Trash2, disabled: history.entries.length === 0, onselect: clearHistory }]}
			/>
		</div>
		{#if notice}
			<div class="history-notice" role="status">
				<span class="min-w-0 flex-1">{notice.text}</span>
				{#if notice.undo}
					<button type="button" class="sleep-action shrink-0" onclick={undoClear}>Undo</button>
				{/if}
			</div>
		{/if}
	{/if}

	<!-- The list scrolls on its own above the fixed sleep timer; its bottom edge fades instead of a line. -->
	<div class="list-fade min-h-0 flex-1 overflow-y-auto px-2 pb-6">
		{#if rightPanel.queueView === "next"}
			{#if player.track}
				{@render heading("Now playing")}
				<ul>
					{@render row(player.track, player.index, true)}
				</ul>

				{@render heading(`Next from ${player.contextName}`)}
				{#if player.upNext.length > 0}
					<ul>
						{#each player.upNext as track, i (`${track.id}-${i}`)}
							{@render row(track, player.index + 1 + i, false)}
						{/each}
					</ul>
				{:else}
					<p class="px-2 py-2 text-[13px] text-muted-foreground">Nothing after this track.</p>
				{/if}
			{:else}
				<p class="px-2 py-6 text-center text-[13px] text-muted-foreground">
					Nothing playing. Play something to see what comes next.
				</p>
			{/if}
		{:else if groups.length > 0}
			{#each groups as { group, entries } (group)}
				<h3 class="day-heading">{group}</h3>
				<ul>
					{#each entries as entry (entry.key)}
						{@render historyRow(entry)}
					{/each}
				</ul>
			{/each}
		{:else if query}
			<div class="flex flex-col items-center gap-2 px-2 py-6 text-center text-[13px] text-muted-foreground">
				<p>No plays match “{rightPanel.historyQuery.trim()}”.</p>
				<button type="button" class="sleep-action" onclick={() => (rightPanel.historyQuery = "")}>Clear</button>
			</div>
		{:else}
			<p class="px-2 py-6 text-center text-[13px] text-muted-foreground">
				{history.cleared ? "History cleared. Songs you play show up here." : "Nothing played yet. Tracks you play show up here."}
			</p>
		{/if}
	</div>
	{@render sleepTimer()}
</div>

<style>
	/*
	 * The list's last 24px fade out over whatever is behind (the panel tone,
	 * a tint), so it slips under the footer rather than meeting a line. A
	 * mask, not a gradient in the panel colour, because the panel's surface
	 * is not one flat colour. `pb-6` lets the last row scroll clear of it.
	 */
	.list-fade {
		mask-image: linear-gradient(to bottom, black calc(100% - 24px), transparent);
	}
	/* Recently played (S39d), scoped so a long-running dev server cannot serve it unstyled. */
	.day-heading {
		position: sticky;
		top: 0;
		z-index: 2;
		margin: 0 -8px;
		padding: 10px 16px 6px;
		font-size: 10px;
		font-weight: 600;
		letter-spacing: 0.08em;
		text-transform: uppercase;
		color: var(--muted-foreground);
		/* The panel's surface plus its 3% foreground veil, slightly see-through over the rows below. */
		background: color-mix(in oklab, color-mix(in oklab, var(--window-surface, var(--background)) 96%, var(--foreground)) 88%, transparent);
		backdrop-filter: blur(12px);
	}
	.history-search {
		display: flex;
		min-width: 0;
		flex: 1;
		align-items: center;
		gap: 6px;
		height: 28px;
		padding: 0 8px;
		border-radius: 6px;
		background: color-mix(in oklab, var(--foreground) 6%, transparent);
		color: var(--muted-foreground);
		transition: background-color 150ms ease;
	}
	.history-search:focus-within {
		background: color-mix(in oklab, var(--foreground) 9%, transparent);
		color: var(--foreground);
	}
	.history-search input {
		min-width: 0;
		flex: 1;
		background: transparent;
		font-size: 12px;
		color: var(--foreground);
		outline: none;
	}
	.history-search input::placeholder {
		color: var(--muted-foreground);
	}
	.history-search input::-webkit-search-cancel-button {
		display: none;
	}
	.search-clear {
		display: grid;
		place-items: center;
		width: 18px;
		height: 18px;
		border-radius: 4px;
		color: var(--muted-foreground);
		cursor: pointer;
	}
	.search-clear:hover,
	.search-clear:focus-visible {
		color: var(--foreground);
		outline: none;
	}
	.history-notice {
		display: flex;
		align-items: center;
		gap: 12px;
		margin: 2px 12px 4px;
		padding: 6px 10px;
		border-radius: 6px;
		background: color-mix(in oklab, var(--foreground) 6%, transparent);
		font-size: 12px;
		color: var(--foreground);
	}
	/* The source of a streamed song: two letters, monochrome, so the row reads "not in your library". */
	.source-mark {
		flex-shrink: 0;
		padding: 0 4px;
		border: 1px solid color-mix(in oklab, var(--foreground) 22%, transparent);
		border-radius: 3px;
		font-size: 9px;
		font-weight: 600;
		line-height: 13px;
		letter-spacing: 0.04em;
	}
	/* A streamed row's ⋯ takes the duration's place on hover or focus. */
	.row-menu {
		position: absolute;
		inset-block: 0;
		right: 6px;
		display: flex;
		align-items: center;
	}
	/* Rows are positioned, so a later one would paint over an open menu: lift its own row (over the sticky headings too). */
	li:has(:global(.history-menu.open)) {
		z-index: 3;
	}
	:global(.group\/row:hover) .duration-hide,
	:global(.group\/row:focus-within) .duration-hide,
	li:has(:global(.history-menu.open)) .duration-hide {
		visibility: hidden;
	}
	.sleep-choices {
		max-height: min(340px, 50vh);
		overflow-y: auto;
	}
	/* The panel's quiet text buttons, scoped so a long-running dev server cannot serve them unstyled. */
	.sleep-action {
		font-size: 12px;
		font-weight: 500;
		color: var(--muted-foreground);
		border-radius: 4px;
		cursor: pointer;
		transition: color 150ms ease;
	}
	.sleep-action:hover,
	.sleep-action:focus-visible {
		color: var(--foreground);
	}
	.sleep-action:focus-visible {
		outline: none;
		text-decoration: underline;
		text-underline-offset: 4px;
	}
	@media (prefers-reduced-motion: reduce) {
		.sleep-action {
			transition: none;
		}
	}
</style>
