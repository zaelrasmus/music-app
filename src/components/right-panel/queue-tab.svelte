<script lang="ts" module>
    import type { QueueEntry } from "$lib/queue.svelte";

    /** What a row draws: a queue entry, or a history track under the same names. */
    type RowTrack = Pick<
        QueueEntry,
        "trackId" | "title" | "artist" | "durationSecs" | "state" | "source" | "coverKey" | "remoteThumbnailUrl"
    >;

    function formatDuration(secs: number | null) {
        if (secs === null) return "";
        const m = Math.floor(secs / 60);
        const s = secs % 60;
        return `${m}:${String(s).padStart(2, "0")}`;
    }
</script>

<script lang="ts">
    import type { Snippet } from "svelte";
    import { toast } from "svelte-sonner";
    import GripVerticalIcon from "@lucide/svelte/icons/grip-vertical";
    import ListRestartIcon from "@lucide/svelte/icons/list-restart";
    import PlayIcon from "@lucide/svelte/icons/play";
    import XIcon from "@lucide/svelte/icons/x";
    import ArtistLink from "$components/artist-link.svelte";
    import SleepFooter from "$components/right-panel/sleep-footer.svelte";
    import CoverArt from "$components/cover-art.svelte";
    import PlayingBars from "$components/playing-bars.svelte";
    import SourceBadge from "$components/source-badge.svelte";
    import VirtualList from "$components/virtual-list.svelte";
    import { adaptive } from "$lib/adaptive.svelte";
    import { cacheStore } from "$lib/cache.svelte";
    import { coverSeed } from "$lib/cover";
    import { songs } from "$lib/fullscreen/queue-summary";
    import { historyStore } from "$lib/history.svelte";
    import { collapseRuns } from "$lib/history-runs";
    import { nav } from "$lib/nav.svelte";
    import { player } from "$lib/player.svelte";
    import { queueStore } from "$lib/queue.svelte";
    import { rightPanel, type QueueView } from "$lib/right-panel.svelte";

    /**
     * The right panel's Queue tab, ported from the lab's `QueueTab` on the
     * app's two-tier queue (it replaces `queue-panel.svelte`): one timeline
     * seen from either end (refresh S9).
     *
     * Up next: Now playing, then the tracks queued by hand (the reorderable
     * tier: drag a row, hover for Remove; Clear empties it, with an undo;
     * the loop button loops it alone), then what follows from the playing
     * list. A click on a row plays from there. Nothing is optimistic: rows
     * redraw from the queue the core sends back.
     *
     * Recently played: the newest `RECENT_PLAYS` plays of the core's log
     * (migration 0031), back-to-back plays of one song as one row with a
     * count (history S1), and "See all", which opens the full history page.
     * Playing from it queues these rows in their order, each once, so
     * playback carries on into what came before.
     *
     * The sleep timer is the tab's fixed footer, under both views
     * (`sleep-footer.svelte`, refresh S28a): the list scrolls above it.
     *
     * The full grouped history with its search and Clear history (refresh
     * S39d) is the history page's, not the tab's (refresh S9's "See all").
     */

    const views: { value: QueueView; label: string }[] = [
        { value: "next", label: "Up next" },
        { value: "history", label: "Recently played" },
    ];

    // ---- Up next

    /** Index being dragged, and the index it is hovering over. */
    let dragFrom = $state<number | null>(null);
    let dragOver = $state<number | null>(null);

    async function drop(toIndex: number) {
        const from = dragFrom;
        dragFrom = null;
        dragOver = null;

        if (from === null || from === toIndex) return;

        // Addressed by entry id, not by index: the front of the queue pops
        // whenever a track ends, so the row under the cursor may not be the
        // row this index meant by the time the drop lands.
        const entryId = queueStore.manual[from]?.entryId;
        if (entryId === null || entryId === undefined) return;

        await queueStore.reorder(entryId, toIndex);
    }

    function clear() {
        const removed = queueStore.manual.map((entry) => entry.trackId);
        if (removed.length === 0) return;
        void queueStore.clear();
        toast(`Cleared ${songs(removed.length)} from your queue`, {
            action: {
                label: "Undo",
                onClick: async () => {
                    // Only into the empty queue it left, or the order would be a guess.
                    if (queueStore.manual.length > 0) return;
                    for (const trackId of removed) await player.addToQueue(trackId);
                },
            },
        });
    }

    const contextHeading = $derived(queueStore.contextName ? `Next from ${queueStore.contextName}` : "Next up");

    /**
     * One flat list, because there is one scroller.
     *
     * The tab reads as three sections, but virtualising three lists inside a
     * single scrolling element means telling each one how far down the
     * content it begins — an offset that has to be re-measured every time
     * anything above it changes height. Flattened into one sequence of typed
     * rows, there is one virtualizer and one coordinate space, and the
     * headings scroll with the rows they head because they *are* rows.
     */
    type PanelRow =
        | { kind: "heading"; key: string; text: string; queue?: boolean }
        | { kind: "note"; key: string; text: string }
        | { kind: "entry"; key: string; entry: QueueEntry; current: true }
        | {
              kind: "entry";
              key: string;
              entry: QueueEntry;
              current?: false;
              play: () => void;
              /** Manual rows only — the queue is the reorderable tier. */
              index?: number;
          };

    const rows = $derived.by(() => {
        const built: PanelRow[] = [];

        if (queueStore.current) {
            built.push({ kind: "heading", key: "h-now", text: "Now playing" });
            built.push({ kind: "entry", key: "now", entry: queueStore.current, current: true });
        }

        built.push({
            kind: "heading",
            key: "h-queue",
            text: player.loopQueue ? "Queue · on a loop" : "Queue",
            queue: true,
        });

        if (queueStore.manual.length === 0) {
            built.push({
                kind: "note",
                key: "queue-empty",
                text: "Nothing queued. Use “Play next” or “Add to queue” on any track and it jumps ahead of whatever is playing next.",
            });
        } else {
            queueStore.manual.forEach((entry, index) => {
                built.push({
                    kind: "entry",
                    key: `m-${entry.entryId}`,
                    entry,
                    index,
                    play: () => entry.entryId !== null && queueStore.playEntry(entry.entryId),
                });
            });
        }

        built.push({ kind: "heading", key: "h-next", text: contextHeading });

        if (queueStore.upNext.length === 0) {
            built.push({ kind: "note", key: "next-empty", text: "Nothing follows — the list ends here." });
        } else {
            queueStore.upNext.forEach((entry, index) => {
                built.push({
                    kind: "entry",
                    key: `u-${entry.trackId}-${index}`,
                    entry,
                    play: () => queueStore.playUpcoming(index),
                });
            });

            if (queueStore.contextRemaining > 0) {
                built.push({ kind: "note", key: "more", text: `and ${queueStore.contextRemaining} more` });
            }
        }

        if (player.shuffle) {
            built.push({ kind: "note", key: "shuffled", text: "Shuffled — this is the order it will actually play." });
        }

        return built;
    });

    /** Rough, and corrected by measurement the moment a row is drawn. */
    function estimate(index: number) {
        const row = rows[index];
        if (row?.kind === "heading") return 34;
        if (row?.kind === "note") return 34;
        return 52;
    }

    /** The tab's own scroller: the panel is not inside a `PageShell`. */
    let scroller = $state<HTMLElement>();

    // ---- Recently played

    const recent = $derived(historyStore.recent);
    const recentRuns = $derived(collapseRuns(recent));
    const historyIds = $derived(recentRuns.map((r) => r.play.track.id));

    // The store reloads on every track change; this catches up with plays made elsewhere.
    $effect(() => {
        if (rightPanel.queueView === "history") void historyStore.load();
    });

    function seeAll() {
        nav.go("history");
    }
</script>

{#snippet heading(text: string)}
    <h3 class="text-muted-foreground text-[10px] font-semibold tracking-[0.08em] uppercase">{text}</h3>
{/snippet}

{#snippet trackRow(
    track: RowTrack,
    current: boolean,
    onplay?: () => void,
    leading?: Snippet,
    trailing?: Snippet,
    count = 1,
)}
    {@const missing = track.state === "missing"}
    <div
        class="group/row relative flex items-center gap-3 rounded-md px-2 py-1.5 transition-colors duration-quick ease-standard hover:bg-fill-6"
        class:opacity-50={missing}
    >
        <!--
          The click target, stretched across the row and rendered first: it
          covers the artwork and the text, which paint beneath it, while the
          positioned controls after it stay on top, clickable.
        -->
        {#if onplay && !missing && !current}
            <button
                type="button"
                class="focus-visible:bg-fill-6 absolute inset-0 rounded-md focus-visible:outline-none"
                aria-label="Play {track.title}"
                onclick={onplay}
            ></button>
        {/if}

        {#if leading}
            <span class="relative flex shrink-0 items-center">
                {@render leading()}
            </span>
        {/if}

        <div class="relative shrink-0">
            <CoverArt
                seed={coverSeed(track)}
                coverKey={track.coverKey}
                src={track.remoteThumbnailUrl}
                class="size-10 rounded-md"
                glyph={false}
            />
            {#if onplay && !missing && !current}
                <span
                    class="absolute inset-0 grid place-items-center rounded-md bg-black/45 opacity-0 transition-opacity duration-quick ease-standard group-hover/row:opacity-100"
                    aria-hidden="true"
                >
                    <PlayIcon class="size-4 fill-white text-white" />
                </span>
            {/if}
        </div>

        <span class="flex min-w-0 flex-1 flex-col gap-0.5">
            <span class="flex min-w-0 items-baseline gap-1.5">
                <span class="truncate text-[13px] leading-tight font-medium">{track.title}</span>
                {#if count > 1}
                    <span
                        class="text-muted-foreground shrink-0 text-[11px] leading-tight tabular-nums"
                        title="Played {count} times in a row"
                    >
                        ×{count}
                    </span>
                {/if}
            </span>
            <span class="text-muted-foreground flex min-w-0 items-center gap-1.5 text-xs leading-tight">
                <ArtistLink trackId={track.trackId} artist={track.artist} source={track.source} class="relative" />
                <SourceBadge
                    source={track.source}
                    state={track.state}
                    durationSecs={track.durationSecs}
                    cached={cacheStore.isCached(track.trackId)}
                    compact
                />
            </span>
        </span>

        {#if current}
            <PlayingBars
                animate={player.state === "playing"}
                accent={adaptive.accents}
                class="text-foreground mr-1 shrink-0"
            />
        {:else}
            <span
                class="text-muted-foreground shrink-0 text-[11px] tabular-nums {trailing
                    ? 'group-focus-within/row:hidden group-hover/row:hidden'
                    : ''}"
            >
                {formatDuration(track.durationSecs)}
            </span>
        {/if}

        {#if trailing}
            <span class="relative hidden shrink-0 items-center group-focus-within/row:flex group-hover/row:flex">
                {@render trailing()}
            </span>
        {/if}
    </div>
{/snippet}

<div class="flex h-full flex-col">
    <!--
      Which end of the timeline: two words, the active one bright. A heading
      you can switch, not a second row of pills under the tabs (refresh L12,
      S15 "the quieter queue switch").
    -->
    <div class="flex shrink-0 items-center gap-4 px-4 pt-1.5 pb-1">
        <div class="flex items-center gap-4" role="group" aria-label="Queue view">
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
        {#if rightPanel.queueView === "history" && recent.length > 0}
            <button type="button" class="quiet-action ml-auto" onclick={seeAll}>See all</button>
        {/if}
    </div>

    <!-- The list scrolls on its own above the fixed sleep timer; its bottom edge fades instead of a line. -->
    <div bind:this={scroller} class="list-fade min-h-0 flex-1 overflow-y-auto px-2 pb-6">
        {#if rightPanel.queueView === "next"}
            <VirtualList {rows} estimateSize={estimate} scrollElement={scroller} key={(item) => item.key}>
                {#snippet row(item)}
                    {#if item.kind === "heading"}
                        <div class="flex items-center gap-2 px-2 pt-3 pb-1.5">
                            {@render heading(item.text)}
                            {#if item.queue && queueStore.manual.length > 0}
                                <!--
                                  Loop the queue, not the playlist: it acts on
                                  the tracks picked out by hand, which is why
                                  it sits beside them rather than being a
                                  fourth repeat mode in the player bar. Its own
                                  icon, so it does not promise what Repeat
                                  does. Shown only when there is a queue.
                                -->
                                <button
                                    type="button"
                                    class="ml-auto grid size-6 place-items-center rounded-md transition-colors duration-quick ease-standard {player.loopQueue
                                        ? 'bg-fill-10 text-foreground'
                                        : 'text-muted-foreground hover:bg-fill-6 hover:text-foreground'}"
                                    aria-label={player.loopQueue
                                        ? "Stop looping the queued tracks"
                                        : "Loop the queued tracks"}
                                    title={player.loopQueue
                                        ? "Looping these queued tracks — the playlist is paused behind them"
                                        : "Loop these queued tracks only. To repeat the playlist, use Repeat in the player bar."}
                                    aria-pressed={player.loopQueue}
                                    onclick={() => player.toggleLoopQueue()}
                                >
                                    <ListRestartIcon class="size-3.5" />
                                </button>
                                <button type="button" class="quiet-action" onclick={clear}>Clear</button>
                            {/if}
                        </div>
                    {:else if item.kind === "note"}
                        <p class="text-muted-foreground px-2 pb-1 text-[11px] leading-relaxed">{item.text}</p>
                    {:else if item.current}
                        {@render trackRow(item.entry, true)}
                    {:else if item.index !== undefined}
                        {@const entry = item.entry}
                        {@const index = item.index}
                        <!--
                          A queued row: reorderable and removable. The drag
                          handlers sit on the wrapper, because being draggable
                          is a fact about this list, not about the row.
                        -->
                        <!-- svelte-ignore a11y_no_static_element_interactions -->
                        <div
                            class="rounded-md {dragOver === index ? 'ring-foreground/30 bg-foreground/[0.06] ring-1' : ''}"
                            draggable="true"
                            ondragstart={(e) => {
                                // A drag with no payload is refused by every
                                // drop target. See `track-row.svelte`.
                                e.dataTransfer?.setData("text/plain", "row");
                                if (e.dataTransfer) e.dataTransfer.effectAllowed = "move";
                                dragFrom = index;
                            }}
                            ondragover={(e) => {
                                e.preventDefault();
                                if (e.dataTransfer) e.dataTransfer.dropEffect = "move";
                                dragOver = index;
                            }}
                            ondragleave={() => {
                                if (dragOver === index) dragOver = null;
                            }}
                            ondrop={(e) => {
                                e.preventDefault();
                                drop(index);
                            }}
                            ondragend={() => {
                                dragFrom = null;
                                dragOver = null;
                            }}
                        >
                            {#snippet grip()}
                                <GripVerticalIcon
                                    class="text-muted-foreground -mx-1 size-3.5 cursor-grab opacity-40 transition-opacity group-hover/row:opacity-80"
                                />
                            {/snippet}
                            {#snippet remove()}
                                <button
                                    type="button"
                                    class="text-muted-foreground hover:bg-fill-10 hover:text-foreground grid size-6 place-items-center rounded-md transition-colors duration-quick ease-standard"
                                    aria-label="Remove {entry.title} from the queue"
                                    onclick={() => entry.entryId !== null && queueStore.remove(entry.entryId)}
                                >
                                    <XIcon class="size-3.5" />
                                </button>
                            {/snippet}
                            {@render trackRow(entry, false, item.play, grip, remove)}
                        </div>
                    {:else}
                        {@render trackRow(item.entry, false, item.play)}
                    {/if}
                {/snippet}
            </VirtualList>
        {:else if recent.length > 0}
            <ul class="pt-1.5">
                {#each recentRuns as { play, count }, index (play.id)}
                    {@const track = play.track}
                    {@const current = track.id === player.trackId}
                    <li>
                        {@render trackRow(
                            { ...track, trackId: track.id },
                            current,
                            () => player.playQueue(historyIds, index, "recently played"),
                            undefined,
                            undefined,
                            count,
                        )}
                    </li>
                {/each}
            </ul>
        {:else}
            <p class="text-muted-foreground px-2 py-6 text-center text-[13px]">
                Nothing played yet. Tracks you listen to for half a minute, or to the end, show up here.
            </p>
        {/if}
    </div>
    <SleepFooter />
</div>

<style>
    /*
     * The list's last 24px fade out over whatever is behind (the panel's
     * tone), so it slips under the footer rather than meeting a line. A mask, not a gradient in the
     * panel colour, because the panel's surface is not one flat colour.
     * `pb-6` lets the last row scroll clear of it.
     */
    .list-fade {
        mask-image: linear-gradient(to bottom, black calc(100% - 24px), transparent);
    }

    /* The panel's quiet text buttons (Clear, See all). */
    .quiet-action {
        font-size: 12px;
        font-weight: 500;
        color: var(--muted-foreground);
        border-radius: 4px;
        cursor: pointer;
        transition: color 150ms ease;
    }

    .quiet-action:hover,
    .quiet-action:focus-visible {
        color: var(--foreground);
    }

    .quiet-action:focus-visible {
        outline: none;
        text-decoration: underline;
        text-underline-offset: 4px;
    }

    @media (prefers-reduced-motion: reduce) {
        .quiet-action {
            transition: none;
        }
    }
</style>
