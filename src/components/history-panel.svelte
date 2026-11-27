<script lang="ts">
    import { onMount } from "svelte";
    import PageShell from "$components/page-shell.svelte";
    import ListHeader from "$components/list-header.svelte";
    import EmptyState from "$components/empty-state.svelte";
    import TrackRow from "$components/track-row.svelte";
    import VirtualList from "$components/virtual-list.svelte";
    import { ROW_HEIGHT } from "$lib/virtual.svelte";
    import { historyStore, type Play } from "$lib/history.svelte";
    import { collapseRuns } from "$lib/history-runs";
    import { cacheStore } from "$lib/cache.svelte";
    import { playlistStore } from "$lib/playlists.svelte";
    import { player } from "$lib/player.svelte";
    import { formatTotal } from "$lib/duration";
    import HistoryIcon from "@lucide/svelte/icons/history";
    import SearchIcon from "@lucide/svelte/icons/search";

    /**
     * The listening history (refresh S39d; port S15 W2.3): every play from
     * the core's log (migration 0031), newest first, under day headings
     * (Today, Yesterday, then the date). Back-to-back plays of one song are
     * one row with a count, at the latest play, never across a heading
     * (history S1; `history-runs.ts`). Each row says when it played and
     * where from, in the row's detail column. The field searches
     * the whole log by title or artist, not only the rows read so far; older
     * plays are read as the list nears its end.
     *
     * Clear history asks first: the core deletes the log at once and there
     * is nothing to undo it from. Play counts and last played stay.
     */

    const HEADING_HEIGHT = 40;

    type Item =
        | { kind: "heading"; key: string; label: string }
        | { kind: "play"; key: string; play: Play; count: number; index: number };

    function startOfDay(at: Date): number {
        return new Date(at.getFullYear(), at.getMonth(), at.getDate()).getTime();
    }

    function dayLabel(playedAt: number, now: Date): string {
        const day = new Date(playedAt * 1000);
        const days = Math.round((startOfDay(now) - startOfDay(day)) / 86_400_000);
        if (days <= 0) return "Today";
        if (days === 1) return "Yesterday";
        return day.toLocaleDateString(undefined, {
            weekday: "long",
            day: "numeric",
            month: "long",
            year: day.getFullYear() === now.getFullYear() ? undefined : "numeric",
        });
    }

    /**
     * The source mark: the kind the core logged, in its own words, and a
     * playlist by its name (as it is now, else as it was when it played).
     *
     * Not the queue's name otherwise: the core names contexts that are not
     * sources ("where you left off" after a restored session, "recently
     * played"), and those read as where a play came from when they are not.
     * An unknown play shows nothing, unless its name is a playlist's.
     */
    function from(play: Play): string | null {
        switch (play.source) {
            case "library":
                return "Library";
            case "radio":
                return "Radio";
            case "queue":
                return "Queue";
            case "search":
                return "Search";
            case "playlist": {
                const now = playlistStore.playlists.find((p) => p.id === play.playlistId);
                return now?.name ?? play.contextName ?? "A playlist";
            }
            default:
                return playlistStore.playlists.find((p) => p.name === play.contextName)?.name ?? null;
        }
    }

    function detail(play: Play, count: number) {
        const time = new Date(play.playedAt * 1000).toLocaleTimeString(undefined, {
            hour: "2-digit",
            minute: "2-digit",
        });
        const when = count > 1 ? `${time} ×${count}` : time;
        const times = count > 1 ? `, ${count} times in a row` : "";
        const mark = from(play);
        return {
            text: mark ? `${when} · ${mark}` : when,
            title: mark ? `Played at ${time}${times}, from ${mark}` : `Played at ${time}${times}`,
        };
    }

    const plays = $derived(historyStore.plays);

    /** The rows shown: the plays with back-to-back repeats folded, per day. */
    const runs = $derived.by(() => {
        const now = new Date();
        return collapseRuns(plays, (play) => dayLabel(play.playedAt, now));
    });

    const items = $derived.by((): Item[] => {
        const now = new Date();
        const out: Item[] = [];
        let last: string | null = null;
        runs.forEach(({ play, count }, index) => {
            const label = dayLabel(play.playedAt, now);
            if (label !== last) {
                out.push({ kind: "heading", key: `day-${play.id}`, label });
                last = label;
            }
            out.push({ kind: "play", key: `play-${play.id}`, play, count, index });
        });
        return out;
    });

    /**
     * Playing a row carries on into what was played before it, in the order
     * shown: one entry per row, so a folded repeat is queued once.
     */
    const queueIds = $derived(runs.map((r) => r.play.track.id));

    /** Each song once, newest play first: what Play and Shuffle put on. */
    const songs = $derived.by(() => {
        const seen = new Set<number>();
        return plays.map((p) => p.track).filter((t) => !seen.has(t.id) && seen.add(t.id));
    });
    const songIds = $derived(songs.map((t) => t.id));

    /**
     * How many of these would survive going offline.
     *
     * Counted from the live cache rather than assumed: an entry can be evicted
     * between one render and the next, and a stale count here would promise
     * something the player cannot deliver.
     */
    const offline = $derived(
        songs.filter(
            (t) =>
                t.state === "downloaded" ||
                t.state === "present" ||
                cacheStore.isCached(t.id),
        ).length,
    );

    const total = $derived(plays.length);
    const totalSecs = $derived(songs.reduce((sum, t) => sum + (t.durationSecs ?? 0), 0));
    const searching = $derived(historyStore.matching.trim() !== "");

    async function shuffle() {
        if (songIds.length === 0) return;
        if (!player.shuffle) await player.toggleShuffle();
        await player.playQueue(
            songIds,
            Math.floor(Math.random() * songIds.length),
            "recently played",
        );
    }

    let searchTimer: ReturnType<typeof setTimeout> | undefined;

    function search(text: string) {
        historyStore.matching = text;
        clearTimeout(searchTimer);
        searchTimer = setTimeout(() => void historyStore.reloadPlays(false), 150);
    }

    let confirming = $state(false);

    async function clearHistory() {
        confirming = false;
        await historyStore.clear();
    }

    /** Reads the next page when the end of the list comes into view. */
    function nearEnd(node: HTMLElement) {
        const observer = new IntersectionObserver(
            ([entry]) => {
                if (entry.isIntersecting) void historyStore.loadMore();
            },
            { rootMargin: "600px 0px" },
        );
        observer.observe(node);
        return () => observer.disconnect();
    }

    onMount(() => {
        void historyStore.reloadPlays(false);
        return () => {
            clearTimeout(searchTimer);
            historyStore.stopPaging();
        };
    });
</script>

<PageShell>
    {#snippet hero()}
        <ListHeader
            eyebrow="History"
            title="Recently played"
            empty={total === 0}
            meta={[
                `${total}${historyStore.exhausted ? "" : "+"} ${total === 1 ? "play" : "plays"}`,
                `${songs.length} ${songs.length === 1 ? "song" : "songs"}`,
                formatTotal(totalSecs),
                total > 0 ? `${offline} playable offline` : null,
            ]}
            onPlay={() => player.playQueue(songIds, 0, "recently played")}
            onShuffle={shuffle}
        >
            {#snippet actions()}
                {#if confirming}
                    <span class="flex items-center gap-2 text-xs" role="group" aria-label="Clear history">
                        <span class="text-muted-foreground">Clear every play? This cannot be undone.</span>
                        <button
                            type="button"
                            class="hover:bg-destructive/15 text-destructive h-7 rounded-md px-2.5 font-medium transition-colors duration-quick ease-standard"
                            onclick={clearHistory}
                        >
                            Clear
                        </button>
                        <button
                            type="button"
                            class="hover:bg-foreground/10 h-7 rounded-md px-2.5 transition-colors duration-quick ease-standard"
                            onclick={() => (confirming = false)}
                        >
                            Cancel
                        </button>
                    </span>
                {:else}
                    <button
                        type="button"
                        class="text-muted-foreground hover:bg-foreground/10 hover:text-foreground h-7 rounded-md px-2.5 text-xs transition-colors duration-quick ease-standard disabled:pointer-events-none disabled:opacity-40"
                        title="Play counts and last played stay"
                        disabled={total === 0 && !searching}
                        onclick={() => (confirming = true)}
                    >
                        Clear history
                    </button>
                {/if}
            {/snippet}
            {#snippet toolbar()}
                <label class="relative flex w-64 items-center">
                    <SearchIcon class="text-muted-foreground pointer-events-none absolute left-2 size-3.5" />
                    <input
                        value={historyStore.matching}
                        type="search"
                        placeholder="Search history"
                        aria-label="Search history by title or artist"
                        class="text-foreground placeholder:text-muted-foreground focus:border-input h-8 w-full rounded-md border border-transparent bg-foreground/[0.05] pr-2 pl-7 text-[12px] transition-colors duration-quick ease-standard outline-none"
                        oninput={(event) => search(event.currentTarget.value)}
                        onkeydown={(event) => {
                            // Escape clears a search first.
                            if (event.key === "Escape" && historyStore.matching !== "") {
                                event.stopPropagation();
                                search("");
                            }
                        }}
                    />
                </label>
            {/snippet}
        </ListHeader>
    {/snippet}

    {#if total === 0}
        {#if searching}
            <EmptyState
                icon={SearchIcon}
                title="No plays match “{historyStore.matching.trim()}”"
                hint="The search reads titles and artists across the whole history."
            />
        {:else}
            <EmptyState
                icon={HistoryIcon}
                title="Nothing here yet"
                hint="Play something for half a minute, or to the end, and it will show up."
            />
        {/if}
    {:else}
        <VirtualList
            rows={items}
            estimateSize={(index) => (items[index]?.kind === "heading" ? HEADING_HEIGHT : ROW_HEIGHT)}
            key={(item) => item.key}
            resetKey={historyStore.matching}
        >
            {#snippet row(item)}
                {#if item.kind === "heading"}
                    <h2 class="text-muted-foreground px-2 pt-4 pb-1.5 text-xs font-semibold">{item.label}</h2>
                {:else}
                    <TrackRow
                        track={item.play.track}
                        {queueIds}
                        index={item.index}
                        contextName="recently played"
                        detail={detail(item.play, item.count)}
                    />
                {/if}
            {/snippet}
        </VirtualList>
        {#if !historyStore.exhausted}
            <div class="h-px" aria-hidden="true" {@attach nearEnd}></div>
        {/if}
    {/if}
</PageShell>
