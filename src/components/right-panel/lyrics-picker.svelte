<script lang="ts">
    import { untrack } from "svelte";
    import ArrowLeftIcon from "@lucide/svelte/icons/arrow-left";
    import LoaderIcon from "@lucide/svelte/icons/loader-circle";
    import { lyricsStore } from "$lib/lyrics.svelte";
    import { rightPanel } from "$lib/right-panel.svelte";

    /**
     * "Which one is this?", ported from the lab's `LyricsPicker` (refresh
     * S8): the lyrics store's candidates as a sub-view of the Lyrics tab, not
     * a modal; a back arrow is the way out a side panel teaches. It shows when
     * the lookup could not decide (`choosing`) or when asked for (`browsing`).
     * The search opens with the question asked ("artist title"); Enter asks
     * again. A choice replaces the lyrics for this track; back or Escape
     * changes nothing.
     */
    interface Props {
        /** The search the field opens with. */
        seed: string;
        onback: () => void;
    }

    let { seed, onback }: Props = $props();

    // Seeded once: a track change closes the picker (`load` clears `browsing`).
    let query = $state(untrack(() => seed));
    let input = $state<HTMLInputElement | null>(null);

    const searching = $derived(lyricsStore.status === "searching");
    const candidates = $derived(lyricsStore.candidates);

    $effect(() => {
        input?.focus();
        input?.select();
    });

    function search(event: SubmitEvent) {
        event.preventDefault();
        void lyricsStore.search(query);
    }

    /**
     * Capture phase, so it runs before the floating panel's own Escape in
     * `+layout.svelte`, which then sees `defaultPrevented` and keeps the panel
     * open: Escape here means "back", one step at a time.
     */
    function onkeydowncapture(event: KeyboardEvent) {
        if (event.key !== "Escape" || event.defaultPrevented || !rightPanel.showing("lyrics")) return;
        const target = event.target as Element | null;
        if (target?.closest?.("[role='menu'], [role='dialog']")) return;
        event.preventDefault();
        onback();
    }

    function formatDuration(secs: number | null) {
        if (secs === null) return "—";
        const total = Math.round(secs);
        return `${Math.floor(total / 60)}:${String(total % 60).padStart(2, "0")}`;
    }

    /** How far a row is from this track: the most useful column. */
    function formatDelta(delta: number | null) {
        if (delta === null) return null;
        const rounded = Math.round(delta);
        if (rounded === 0) return "exact";
        return `${rounded > 0 ? "+" : "−"}${Math.abs(rounded)}s`;
    }

    /** Brighter the closer: a song of the right length is probably the right song. */
    function deltaTone(delta: number | null) {
        if (delta === null) return "text-muted-foreground/50";
        const off = Math.abs(delta);
        if (off <= 2) return "text-foreground";
        if (off <= 10) return "text-muted-foreground";
        return "text-muted-foreground/50";
    }
</script>

<svelte:window {onkeydowncapture} />

<div class="relative flex h-full flex-col">
    <div class="flex shrink-0 items-center gap-1 px-2 pt-1">
        <button
            type="button"
            class="text-muted-foreground hover:text-foreground focus-visible:text-foreground grid size-8 place-items-center rounded-md transition-colors duration-quick ease-standard hover:bg-foreground/[0.06] focus-visible:bg-foreground/[0.06] focus-visible:outline-none"
            aria-label="Back to the lyrics"
            title="Back  (Esc)"
            onclick={onback}
        >
            <ArrowLeftIcon class="size-4" />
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
            class="border-border placeholder:text-muted-foreground focus-visible:ring-ring h-8 w-full rounded-md border bg-transparent px-2.5 text-[13px] focus-visible:ring-1 focus-visible:outline-none"
        />
    </form>

    <p class="text-muted-foreground flex shrink-0 items-center gap-1.5 px-4 pt-1 pb-2 text-[11px]" aria-live="polite">
        {#if searching}
            <LoaderIcon class="size-3 animate-spin" />
            Searching…
        {:else if candidates.length > 0}
            {candidates.length} possible matches. The length is the best clue.
        {:else}
            Nothing found. Try the artist and the title.
        {/if}
    </p>

    <ul class="min-h-0 flex-1 overflow-y-auto px-2 pb-4 {searching ? 'opacity-50' : ''}">
        {#each candidates as candidate (`${candidate.provider}:${candidate.id}`)}
            {@const delta = formatDelta(candidate.deltaSecs)}
            <li>
                <button
                    type="button"
                    class="flex w-full flex-col gap-0.5 rounded-md px-2 py-1.5 text-left transition-colors duration-quick ease-standard hover:bg-foreground/[0.06] focus-visible:bg-foreground/[0.06] focus-visible:outline-none"
                    disabled={searching}
                    onclick={() => lyricsStore.pick(candidate.id, candidate.provider)}
                >
                    <span class="flex items-baseline gap-2">
                        <span class="min-w-0 flex-1 truncate text-[13px] font-medium">{candidate.title}</span>
                        <span
                            class="shrink-0 text-[11px] tabular-nums {deltaTone(candidate.deltaSecs)}"
                            title="Length of this one: {formatDuration(candidate.durationSecs)}"
                        >
                            {delta ?? formatDuration(candidate.durationSecs)}
                        </span>
                    </span>
                    <span class="text-muted-foreground flex items-baseline gap-2 text-xs">
                        <span class="min-w-0 flex-1 truncate">{candidate.artist} · {candidate.provider}</span>
                        <!--
                          Whether it is timed is the difference between lyrics
                          that follow the song and a page of text, so it is
                          weighted, not listed: "synced" bright, "text only"
                          faint.
                        -->
                        {#if candidate.romaji}
                            <span
                                class="shrink-0 rounded-full border border-current/30 px-1.5 text-[10px]"
                                title="Comes with a romanised version"
                            >
                                romaji
                            </span>
                        {/if}
                        {#if candidate.instrumental}
                            <span class="shrink-0 text-[10px]">instrumental</span>
                        {:else if candidate.synced}
                            <span class="text-foreground shrink-0 text-[10px] font-medium">synced</span>
                        {:else}
                            <span class="text-muted-foreground/60 shrink-0 text-[10px]">text only</span>
                        {/if}
                    </span>
                </button>
            </li>
        {/each}
    </ul>
</div>
