<script lang="ts">
    import CoverArt from "$components/cover-art.svelte";
    import PlayingBars from "$components/playing-bars.svelte";
    import { adaptive } from "$lib/adaptive.svelte";
    import { coverSeed } from "$lib/cover";
    import { historyStore } from "$lib/history.svelte";
    import { libraryView } from "$lib/library-view.svelte";
    import { player } from "$lib/player.svelte";
    import { playFromSearch, providerSearch } from "$lib/provider-search.svelte";
    import { setInLibrary, trackStore, type Track } from "$lib/tracks.svelte";
    import { toast } from "svelte-sonner";
    import { formatDuration, sourceMark } from "./format";
    import PlusIcon from "@lucide/svelte/icons/plus";
    import CheckIcon from "@lucide/svelte/icons/check";
    import XIcon from "@lucide/svelte/icons/x";

    /**
     * What the Search page shows before typing (refresh S40h; port S12),
     * ported from the lab's `SearchView` start:
     *
     * - Recent searches: the last 8, newest first, remembered across restarts
     *   (`providerSearch.recents`); a chip runs one again on the source and
     *   kind now chosen, its × forgets it.
     * - Played from search: exactly the plays the core logged as played from
     *   search (`historyStore.fromSearch`: a result, or a collection opened
     *   from the results), one row per song, newest play first, at most 8.
     *   A song played from a playlist or the library is not here even when
     *   it streams. A row plays the song, again as from search; "+" files
     *   it in the library, ✓ when it is there.
     *
     * The page's old empty state claimed that playing saves to the library;
     * nothing here does (S40j).
     */

    const MAX_PLAYED = 8;

    const played = $derived.by(() => {
        const seen = new Set<number>();
        const out: Track[] = [];
        for (const play of historyStore.fromSearch) {
            if (out.length === MAX_PLAYED) break;
            if (seen.has(play.track.id)) continue;
            seen.add(play.track.id);
            out.push(play.track);
        }
        return out;
    });

    /** Filed this visit: the ✓ shows at once, before the history reloads. */
    let filed = $state<number[]>([]);
    let saving = $state<number | null>(null);

    function play(track: Track) {
        if (player.isCurrent(track.id)) void player.togglePlayPause();
        else playFromSearch([track.id], 0, "Played from search").catch((e) => toast.error(String(e)));
    }

    async function save(track: Track) {
        saving = track.id;
        try {
            if (!(await setInLibrary(track.id, true))) return;
            filed = [...filed, track.id];
            await Promise.all([trackStore.load(), libraryView.refresh()]);
        } finally {
            saving = null;
        }
    }
</script>

<div class="start">
    {#if providerSearch.recents.length > 0}
        <section>
            <h2 class="section-title">Recent searches</h2>
            <ul class="recents">
                {#each providerSearch.recents as recent (recent)}
                    <li class="recent">
                        <button type="button" class="recent-run" onclick={() => providerSearch.useRecent(recent)}>
                            {recent}
                        </button>
                        <button
                            type="button"
                            class="recent-remove"
                            aria-label="Remove “{recent}” from recent searches"
                            onclick={() => providerSearch.removeRecent(recent)}
                        >
                            <XIcon class="recent-x" />
                        </button>
                    </li>
                {/each}
            </ul>
        </section>
    {/if}

    {#if played.length > 0}
        <section>
            <h2 class="section-title">Played from search</h2>
            <p class="section-hint">Songs you played from here. Save the ones worth keeping.</p>
            <ul class="played">
                {#each played as track (track.id)}
                    {@const current = player.isCurrent(track.id)}
                    {@const kept = track.inLibrary || filed.includes(track.id)}
                    <li class="played-row" class:current>
                        <button
                            type="button"
                            class="played-main"
                            aria-label="{current && player.state === 'playing' ? 'Pause' : 'Play'} {track.title}"
                            onclick={() => play(track)}
                        >
                            <span class="relative shrink-0">
                                <CoverArt
                                    seed={coverSeed(track)}
                                    coverKey={track.coverKey}
                                    src={track.remoteThumbnailUrl}
                                    class="size-10 rounded-md"
                                    glyph={false}
                                />
                                {#if current}
                                    <span class="overlay" aria-hidden="true">
                                        <PlayingBars animate={player.state === "playing"} accent={adaptive.accents} />
                                    </span>
                                {/if}
                            </span>
                            <span class="played-text">
                                <span class="played-title">{track.title}</span>
                                <span class="played-by">
                                    <span class="mark">{sourceMark(track.source)}</span>
                                    <span class="truncate">{track.artist ?? "Unknown artist"}</span>
                                </span>
                            </span>
                        </button>
                        {#if kept}
                            <span class="played-saved" title="In your library"><CheckIcon class="played-icon" /></span>
                        {:else}
                            <button
                                type="button"
                                class="played-save"
                                title="Add to your library"
                                aria-label="Add {track.title} to your library"
                                disabled={saving === track.id}
                                onclick={() => save(track)}
                            >
                                <PlusIcon class="played-icon" />
                            </button>
                        {/if}
                        <span class="played-duration">{formatDuration(track.durationSecs) ?? ""}</span>
                    </li>
                {/each}
            </ul>
        </section>
    {/if}
</div>

<style>
    .start {
        display: flex;
        flex-direction: column;
        gap: 28px;
        padding: 8px 12px 0;
    }

    .section-title {
        font-size: 15px;
        font-weight: 600;
    }

    .section-hint {
        margin-top: 2px;
        color: var(--muted-foreground);
        font-size: 12px;
    }

    .recents {
        display: flex;
        flex-wrap: wrap;
        gap: 8px;
        margin-top: 10px;
    }

    /* A chip: the query to run again, and its own × to forget it. */
    .recent {
        display: flex;
        height: 30px;
        align-items: center;
        border-radius: 999px;
        background: color-mix(in oklch, var(--foreground) 8%, transparent);
        transition: background-color 120ms var(--ease-standard);
    }

    .recent:hover {
        background: color-mix(in oklch, var(--foreground) 12%, transparent);
    }

    .recent-run {
        height: 100%;
        border-radius: 999px 0 0 999px;
        padding: 0 6px 0 12px;
        font-size: 13px;
    }

    .recent-remove {
        display: grid;
        width: 22px;
        height: 22px;
        margin-right: 4px;
        place-items: center;
        border-radius: 999px;
        color: var(--muted-foreground);
    }

    .recent-remove:hover {
        background: color-mix(in oklch, var(--foreground) 12%, transparent);
        color: var(--foreground);
    }

    .recent-run:focus-visible,
    .recent-remove:focus-visible,
    .played-main:focus-visible,
    .played-save:focus-visible {
        outline: none;
        box-shadow: 0 0 0 2px var(--ring);
    }

    .recent :global(.recent-x) {
        width: 12px;
        height: 12px;
    }

    .played {
        display: flex;
        flex-direction: column;
        margin: 8px -12px 0;
    }

    .played-row {
        display: flex;
        align-items: center;
        gap: 12px;
        border-radius: 8px;
        padding: 0 16px 0 12px;
        transition: background-color 120ms var(--ease-standard);
    }

    .played-row:hover {
        background: color-mix(in oklch, var(--foreground) 4%, transparent);
    }

    .played-row.current {
        background: color-mix(in oklch, var(--foreground) 5.5%, transparent);
    }

    .played-main {
        display: flex;
        min-width: 0;
        flex: 1;
        align-items: center;
        gap: 12px;
        border-radius: 6px;
        padding-block: 10px;
        text-align: left;
    }

    .overlay {
        position: absolute;
        inset: 0;
        display: grid;
        place-items: center;
        border-radius: 6px;
        background: rgb(0 0 0 / 0.55);
        color: white;
    }

    .played-text {
        display: flex;
        min-width: 0;
        flex-direction: column;
        gap: 3px;
    }

    .played-title {
        overflow: hidden;
        font-size: 13px;
        line-height: 1.25;
        text-overflow: ellipsis;
        white-space: nowrap;
    }

    .current .played-title {
        font-weight: 500;
    }

    .played-by {
        display: flex;
        min-width: 0;
        align-items: center;
        gap: 6px;
        color: var(--muted-foreground);
        font-size: 11px;
        line-height: 1.25;
    }

    /* The source mark: letters, monochrome, a hairline box. */
    .mark {
        flex-shrink: 0;
        padding: 0 4px;
        border: 1px solid color-mix(in oklab, var(--foreground) 22%, transparent);
        border-radius: 3px;
        font-size: 9px;
        font-weight: 600;
        line-height: 13px;
        letter-spacing: 0.04em;
    }

    .played-save,
    .played-saved {
        display: grid;
        width: 32px;
        height: 32px;
        flex-shrink: 0;
        place-items: center;
        border-radius: 6px;
        color: var(--muted-foreground);
    }

    .played-save {
        opacity: 0;
        transition: opacity 120ms var(--ease-standard);
    }

    .played-row:hover .played-save,
    .played-save:focus-visible {
        opacity: 1;
    }

    .played-save:hover {
        background: var(--accent);
        color: var(--foreground);
    }

    .played-saved {
        color: var(--foreground);
    }

    .played-row :global(.played-icon) {
        width: 16px;
        height: 16px;
    }

    .played-duration {
        width: 48px;
        flex-shrink: 0;
        padding-right: 8px;
        color: var(--muted-foreground);
        font-size: 12px;
        font-variant-numeric: tabular-nums;
        text-align: right;
    }
</style>
