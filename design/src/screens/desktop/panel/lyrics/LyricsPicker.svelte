<script lang="ts">
	import ArrowLeft from "@lucide/svelte/icons/arrow-left";
	import { lyricsCandidates, type LyricsCandidate } from "../../../../data/lyrics";
	import { formatTime } from "../../../../data/format";
	import type { Track } from "../../../../data/tracks";
	import { untrack } from "svelte";
	import { rightPanel } from "../right-panel.svelte";

	/**
	 * "Which one is this?", the app's candidate picker, as a sub-view of the
	 * Lyrics tab rather than a modal: the panel is already the place for
	 * lyrics, and a back arrow is the way out a side panel teaches. The search
	 * opens with the question asked ("artist title"); Enter asks again. A
	 * choice replaces the lyrics for this track; back or Escape changes nothing.
	 */

	interface Props {
		track: Track;
		onBack: () => void;
		onPick: (candidate: LyricsCandidate) => void;
	}

	let { track, onBack, onPick }: Props = $props();

	// Seeded once from the track: the picker closes on a track change, so it
	// never has to follow one.
	const initial = untrack(() => `${track.artist} ${track.title}`);
	let query = $state(initial);
	let results = $state<LyricsCandidate[]>(untrack(() => lyricsCandidates(track, initial)));

	let input = $state<HTMLInputElement | null>(null);

	$effect(() => {
		input?.focus();
		input?.select();
	});

	function search(event: SubmitEvent) {
		event.preventDefault();
		results = lyricsCandidates(track, query);
	}

	/**
	 * Capture phase, so it runs before the floating panel's own Escape on the
	 * window, which then sees `defaultPrevented` and keeps the panel open:
	 * Escape here means "back", one step at a time.
	 */
	function onkeydowncapture(event: KeyboardEvent) {
		if (event.key !== "Escape" || event.defaultPrevented || !rightPanel.showing("lyrics")) return;
		const target = event.target as Element | null;
		if (target?.closest?.("[role='menu'], [role='dialog'], [data-lab-chrome]")) return;
		event.preventDefault();
		onBack();
	}

	/** How far a row is from this track: the app's `formatDelta`. The most useful column. */
	function formatDelta(delta: number) {
		const rounded = Math.round(delta);
		if (rounded === 0) return "exact";
		return `${rounded > 0 ? "+" : "−"}${Math.abs(rounded)}s`;
	}

	/** Brighter the closer: a song of the right length is probably the right song. */
	function deltaTone(delta: number) {
		const off = Math.abs(delta);
		if (off <= 2) return "text-foreground";
		if (off <= 10) return "text-muted-foreground";
		return "text-muted-foreground/50";
	}
</script>

<svelte:window {onkeydowncapture} />

<div class="flex h-full flex-col">
	<div class="flex shrink-0 items-center gap-1 px-2 pt-1">
		<button
			type="button"
			class="grid size-8 place-items-center rounded-md text-muted-foreground transition-colors duration-quick ease-standard hover:bg-foreground/[0.06] hover:text-foreground focus-visible:bg-foreground/[0.06] focus-visible:text-foreground focus-visible:outline-none"
			aria-label="Back to the lyrics"
			title="Back  (Esc)"
			onclick={onBack}
		>
			<ArrowLeft class="size-4" />
		</button>
		<h3 class="text-[13px] font-semibold">Which one is this?</h3>
	</div>

	<form class="shrink-0 px-4 pt-2 pb-1" role="search" onsubmit={search}>
		<input
			bind:this={input}
			bind:value={query}
			type="search"
			placeholder="Search by artist and title"
			aria-label="Search lyrics"
			class="h-8 w-full rounded-md border border-border bg-transparent px-2.5 text-[13px] placeholder:text-muted-foreground focus-visible:ring-1 focus-visible:ring-ring focus-visible:outline-none"
		/>
	</form>

	<p class="shrink-0 px-4 pt-1 pb-2 text-[11px] text-muted-foreground" aria-live="polite">
		{#if results.length > 0}
			{results.length} possible matches. The length is the best clue.
		{:else}
			Nothing found. Try the artist and the title.
		{/if}
	</p>

	<ul class="min-h-0 flex-1 overflow-y-auto px-2 pb-4">
		{#each results as candidate (candidate.id)}
			<li>
				<button
					type="button"
					class="flex w-full flex-col gap-0.5 rounded-md px-2 py-1.5 text-left transition-colors duration-quick ease-standard hover:bg-foreground/[0.06] focus-visible:bg-foreground/[0.06] focus-visible:outline-none"
					onclick={() => onPick(candidate)}
				>
					<span class="flex items-baseline gap-2">
						<span class="min-w-0 flex-1 truncate text-[13px] font-medium">{candidate.title}</span>
						<span
							class="shrink-0 text-[11px] tabular-nums {deltaTone(candidate.deltaSecs)}"
							title="Length of this one: {formatTime(candidate.durationSecs)}"
						>
							{formatDelta(candidate.deltaSecs)}
						</span>
					</span>
					<span class="flex items-baseline gap-2 text-xs text-muted-foreground">
						<span class="min-w-0 flex-1 truncate">{candidate.artist} · {candidate.provider}</span>
						<!--
						  Whether it is timed is the difference between lyrics that
						  follow the song and a page of text, so it is weighted, not
						  listed: "synced" bright, "text only" faint.
						-->
						{#if candidate.romanised}
							<span class="shrink-0 rounded-full border border-current/30 px-1.5 text-[10px]" title="Comes with a romanised version">
								romaji
							</span>
						{/if}
						{#if candidate.instrumental}
							<span class="shrink-0 text-[10px]">instrumental</span>
						{:else if candidate.synced}
							<span class="shrink-0 text-[10px] font-medium text-foreground">synced</span>
						{:else}
							<span class="shrink-0 text-[10px] text-muted-foreground/60">text only</span>
						{/if}
					</span>
				</button>
			</li>
		{/each}
	</ul>
</div>
