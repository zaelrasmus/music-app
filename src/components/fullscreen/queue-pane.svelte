<script lang="ts">
    import { onDestroy } from "svelte";
    import { fly } from "svelte/transition";
    import { toast } from "svelte-sonner";
    import GripVerticalIcon from "@lucide/svelte/icons/grip-vertical";
    import ListEndIcon from "@lucide/svelte/icons/list-end";
    import ListPlusIcon from "@lucide/svelte/icons/list-plus";
    import ListStartIcon from "@lucide/svelte/icons/list-start";
    import ListXIcon from "@lucide/svelte/icons/list-x";
    import RadioIcon from "@lucide/svelte/icons/radio";
    import RepeatIcon from "@lucide/svelte/icons/repeat";
    import XIcon from "@lucide/svelte/icons/x";
    import CoverArt from "$components/cover-art.svelte";
    import PlayingBars from "$components/playing-bars.svelte";
    import { coverSeed } from "$lib/cover";
    import { DURATION, easeStandard, reducedMotion } from "$lib/fullscreen/motion.svelte";
    import { songs, summarise, summaryParts } from "$lib/fullscreen/queue-summary";
    import { historyStore } from "$lib/history.svelte";
    import { player } from "$lib/player.svelte";
    import { queueStore, type QueueEntry } from "$lib/queue.svelte";
    import { radio } from "$lib/radio.svelte";

    /**
     * The queue pane, on the app's two-tier queue, in three sections:
     * - History: the last tracks played anywhere in the library, newest first
     *   (`historyStore`, the app's `recentlyPlayed`, which the player reloads
     *   on every track change), dimmed, without the playing track. A click
     *   plays from there the way the History view does: the list becomes the
     *   context, so playback carries on into what came before.
     * - Now playing · From {context}: the now-playing card.
     * - Up next: the tracks queued by hand, then the context's continuation.
     *
     * Above them, one summary line, "Ends at 1:15 AM · 23 songs · 1 hr 24 min"
     * (the wall clock when the list runs out, the songs left counting this
     * one, the time left), and on the right the autoplay radio switch and
     * Clear. The list opens on the now-playing card; History is above it.
     *
     * Queued rows are the reorderable tier, as in the queue panel: drag the
     * handle (a drop line marks the slot) or focus it and use Up / Down;
     * hover or focus shows "Play next" and "Remove". Context rows play on
     * click and can be queued next. Clear empties the queued tier, with an
     * undo. Nothing is optimistic: rows redraw from the queue the core sends
     * back.
     *
     * Ported from the design lab (`design/src/screens/fullscreen/mix/MixQueue.svelte`).
     */

    let list = $state<HTMLDivElement | null>(null);
    let announce = $state("");

    const current = $derived(queueStore.current?.trackId === player.trackId ? queueStore.current : null);
    const manual = $derived(queueStore.manual);
    const upNext = $derived(queueStore.upNext);
    const playing = $derived(player.state === "playing");

    // The wall clock moves the end time even while paused.
    let now = $state(Date.now());
    const clock = setInterval(() => (now = Date.now()), 15_000);
    onDestroy(() => clearInterval(clock));

    const summary = $derived(
        summarise({
            current,
            positionSecs: player.positionSecs,
            queued: [...manual, ...upNext],
            hiddenCount: queueStore.contextRemaining,
            endless: player.repeat !== "off" || (player.loopQueue && manual.length > 0),
        }),
    );
    const parts = $derived(summaryParts(summary, now));

    /** How many History rows to show. */
    const HISTORY_ROWS = 10;
    /** History without the playing track, newest first; playing from it queues all of it. */
    const played = $derived(historyStore.tracks.filter((t) => t.id !== player.trackId));
    /** The newest rows, shown in the order they played: the last one sits right above the playing track. */
    const history = $derived(played.slice(0, HISTORY_ROWS).reverse());

    // The store is reloaded on every track change; this catches up with plays made while it was closed.
    void historyStore.load();

    function playFromHistory(trackId: number) {
        const ids = played.map((t) => t.id);
        void player.playQueue(ids, Math.max(0, ids.indexOf(trackId)), "recently played");
    }

    function formatTime(secs: number | null) {
        if (secs === null || !Number.isFinite(secs) || secs < 0) return "";
        const total = Math.floor(secs);
        return `${Math.floor(total / 60)}:${String(total % 60).padStart(2, "0")}`;
    }

    /** A command the store does not wrap itself; a refusal is the user's to see. */
    async function attempt(command: Promise<void>) {
        try {
            await command;
        } catch (e) {
            toast.error(String(e));
        }
    }

    function clear() {
        const removed = manual.map((entry) => entry.trackId);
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

    function remove(entry: QueueEntry) {
        if (entry.entryId === null) return;
        void queueStore.remove(entry.entryId);
        announce = `Removed ${entry.title} from the queue`;
    }

    function playNext(entry: QueueEntry) {
        if (entry.entryId === null) return;
        void queueStore.reorder(entry.entryId, 0);
        announce = `${entry.title} plays next`;
    }

    function queueNext(entry: { trackId: number; title: string }) {
        void player.playNext(entry.trackId);
        announce = `${entry.title} added to play next`;
    }

    // ---- Reorder: pointer drag on the handle, Up / Down on a focused handle.

    type Drag = { k: number; id: number; startY: number; dy: number; slot: number; tops: number[]; mids: number[] };
    let drag = $state<Drag | null>(null);
    /** The handle to focus once the moved row comes back from the core. */
    let refocus: number | null = null;

    function contentY(clientY: number): number {
        if (!list) return clientY;
        return clientY - list.getBoundingClientRect().top + list.scrollTop;
    }

    function rows(): HTMLElement[] {
        return list ? [...list.querySelectorAll<HTMLElement>("[data-queued-row]")] : [];
    }

    function dragStart(event: PointerEvent, k: number, id: number) {
        if (event.button !== 0) return;
        const all = rows();
        (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
        const lastRow = all.at(-1);
        drag = {
            k,
            id,
            startY: contentY(event.clientY),
            dy: 0,
            slot: k,
            tops: [...all.map((r) => r.offsetTop), (lastRow?.offsetTop ?? 0) + (lastRow?.offsetHeight ?? 0)],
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
        const { k, id, slot } = drag;
        drag = null;
        if (slot === k || slot === k + 1) return;
        const to = slot > k ? slot - 1 : slot;
        void queueStore.reorder(id, to);
        announce = `Moved to position ${to + 1} in the queue`;
    }

    function keyMove(event: KeyboardEvent, k: number, entry: QueueEntry) {
        const step = event.key === "ArrowUp" ? -1 : event.key === "ArrowDown" ? 1 : 0;
        if (step === 0 || entry.entryId === null) return;
        event.preventDefault();
        const to = k + step;
        if (to < 0 || to >= manual.length) return;
        refocus = entry.entryId;
        void queueStore.reorder(entry.entryId, to);
        announce = `${entry.title} moved to position ${to + 1} in the queue`;
    }

    $effect(() => {
        void manual;
        const id = refocus;
        if (id === null || !list) return;
        refocus = null;
        list.querySelector<HTMLElement>(`[data-handle="${id}"]`)?.focus();
    });

    function dropLineTop(d: Drag): number {
        return d.tops[Math.min(d.slot, d.tops.length - 1)] - 1;
    }

    /*
     * The list keeps its scroll on a track change; bring the now-playing
     * section back into view (History stays above it, a scroll away). The
     * first time, and when History arrives under it, it jumps there.
     */
    let placed = false;
    let lastRows = 0;
    $effect(() => {
        void player.trackId;
        const rows = history.length;
        const el = list;
        if (!el) return;
        const card = el.querySelector<HTMLElement>("[data-now]");
        if (!card) return;
        const to = Math.max(0, card.offsetTop - 8);
        const first = !placed;
        placed = true;
        if (first || rows !== lastRows || reducedMotion.current || Math.abs(el.scrollTop - to) < 4) {
            lastRows = rows;
            el.scrollTop = to;
            return;
        }
        const from = el.scrollTop;
        const start = performance.now();
        const duration = DURATION.slow * 1.5;
        let raf = 0;
        const step = (t: number) => {
            const k = Math.min(1, (t - start) / duration);
            el.scrollTop = from + (to - from) * easeStandard(k);
            if (k < 1) raf = requestAnimationFrame(step);
        };
        raf = requestAnimationFrame(step);
        return () => cancelAnimationFrame(raf);
    });

    const iconButton =
        "grid size-8 shrink-0 place-items-center rounded-full text-foreground/70 transition-colors duration-(--fs-quick) ease-(--fs-ease) hover:bg-foreground/12 hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none";
    const rowButton =
        "flex min-w-0 flex-1 items-center gap-3 rounded-lg py-1.5 text-left focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none";
    const reveal =
        "flex items-center opacity-0 transition-opacity duration-(--fs-quick) ease-(--fs-ease) group-hover/row:opacity-100 group-focus-within/row:opacity-100";
    const mask = "linear-gradient(to bottom, transparent 0, black 28px, black calc(100% - 56px), transparent 100%)";
</script>

{#snippet dot()}<span aria-hidden="true">{" · "}</span><span class="sr-only">, </span>{/snippet}

{#snippet rowText(entry: Pick<QueueEntry, "title" | "artist" | "coverKey" | "remoteThumbnailUrl">)}
    <CoverArt
        seed={coverSeed(entry)}
        coverKey={entry.coverKey}
        src={entry.remoteThumbnailUrl}
        class="size-10 rounded-md"
        glyph={false}
    />
    <span class="min-w-0 flex-1">
        <span class="block truncate text-[15px] font-medium">{entry.title}</span>
        <span class="text-muted-foreground block truncate text-[13px]">{entry.artist ?? "Unknown artist"}</span>
    </span>
{/snippet}

{#snippet sectionHeading(text: string, from?: string | null, hint?: string)}
    <div class="mb-2 flex items-baseline justify-between gap-4 px-2">
        <h4 class="text-muted-foreground truncate text-xs font-semibold">
            <span class="tracking-[0.14em] uppercase">{text}</span>{#if from}{@render dot()}From {from}{/if}
        </h4>
        {#if hint}
            <span class="text-muted-foreground shrink-0 text-xs">{hint}</span>
        {/if}
    </div>
{/snippet}

<div class="flex h-full w-full flex-col">
    <!-- Header: the summary line, then autoplay and Clear on the right. -->
    <header class="flex shrink-0 items-center justify-between gap-6 pb-3">
        <p class="text-muted-foreground min-w-0 truncate text-sm tabular-nums">
            {#each parts as part, i (i)}{#if i > 0}{@render dot()}{/if}{part}{/each}
        </p>
        <div class="flex shrink-0 items-center gap-2">
            <button
                type="button"
                class="focus-visible:ring-ring grid size-9 place-items-center rounded-full transition-colors duration-(--fs-quick) ease-(--fs-ease) focus-visible:ring-2 focus-visible:outline-none {radio.enabled
                    ? 'bg-foreground/14 text-foreground hover:bg-foreground/20'
                    : 'text-foreground/60 hover:bg-foreground/10 hover:text-foreground'}"
                aria-label="Autoplay radio"
                aria-pressed={radio.enabled}
                title={radio.enabled
                    ? "Autoplay radio is on: similar music plays when the queue runs out"
                    : "Autoplay radio is off: playback stops when the queue runs out"}
                onclick={() => radio.setEnabled(!radio.enabled)}
            >
                <RadioIcon class="size-4 {radio.busy ? 'motion-safe:animate-pulse' : ''}" />
            </button>
            <button
                type="button"
                class="border-foreground/15 text-foreground/85 hover:bg-foreground/10 hover:text-foreground focus-visible:ring-ring inline-flex h-9 shrink-0 items-center gap-2 rounded-full border px-3.5 text-sm font-medium transition-colors duration-(--fs-quick) ease-(--fs-ease) focus-visible:ring-2 focus-visible:outline-none disabled:pointer-events-none disabled:opacity-40"
                title="Clear the tracks you queued"
                disabled={manual.length === 0}
                onclick={clear}
            >
                <ListXIcon class="size-4" />
                Clear
            </button>
        </div>
    </header>

    <div
        bind:this={list}
        class="relative min-h-0 flex-1 overflow-y-auto overscroll-contain pt-4 pb-14 [scrollbar-width:none]"
        style:mask-image={mask}
    >
        <!-- History: dimmed, in the order played, the last one right above the playing track. -->
        {#if history.length > 0}
            <section class="mb-6" aria-label="History">
                {@render sectionHeading("History")}
                <ol aria-label="Recently played">
                    {#each history as track (track.id)}
                        <li
                            class="group/row hover:bg-foreground/8 focus-within:bg-foreground/8 relative flex items-center gap-1 rounded-xl pr-1 pl-8 opacity-55 transition-[background-color,opacity] duration-(--fs-quick) ease-(--fs-ease) focus-within:opacity-100 hover:opacity-100"
                        >
                            <button
                                type="button"
                                class={rowButton}
                                aria-label="Play {track.title}{track.artist ? ` by ${track.artist}` : ''} again"
                                onclick={() => playFromHistory(track.id)}
                            >
                                {@render rowText(track)}
                            </button>
                            <span class={reveal}>
                                <button
                                    type="button"
                                    class={iconButton}
                                    aria-label="Queue {track.title} to play next"
                                    title="Play next"
                                    onclick={() => queueNext({ trackId: track.id, title: track.title })}
                                >
                                    <ListPlusIcon class="size-4" />
                                </button>
                            </span>
                            <span class="text-muted-foreground w-11 shrink-0 text-right text-[13px] tabular-nums">
                                {formatTime(track.durationSecs)}
                            </span>
                        </li>
                    {/each}
                </ol>
            </section>
        {/if}

        <!-- Now playing. -->
        {#if current}
            <section data-now aria-label="Now playing">
                {@render sectionHeading("Now playing", queueStore.contextName)}
                <div
                    class="border-foreground/10 bg-foreground/8 relative flex items-center gap-4 overflow-hidden rounded-2xl border p-3 pr-4 shadow-[0_10px_40px_-18px_oklch(0_0_0/0.8)]"
                >
                    <CoverArt
                        seed={coverSeed(current)}
                        coverKey={current.coverKey}
                        src={current.remoteThumbnailUrl}
                        class="size-14 rounded-lg shadow-md"
                        glyph={false}
                    />
                    <div class="min-w-0 flex-1">
                        <p
                            class="text-foreground/75 flex items-center gap-2 text-[11px] font-semibold tracking-[0.14em] uppercase"
                        >
                            <PlayingBars animate={playing && !reducedMotion.current} class="text-foreground" />
                            {playing ? "Now playing" : "Paused"}
                        </p>
                        <p class="mt-1 truncate text-base font-semibold">{current.title}</p>
                        <p class="text-muted-foreground truncate text-sm">{current.artist ?? "Unknown artist"}</p>
                    </div>
                    <span class="text-muted-foreground text-xs tabular-nums">
                        {formatTime(player.displaySecs)}{#if current.durationSecs}{" / "}{formatTime(current.durationSecs)}{/if}
                    </span>
                    <!-- Progress along the card's bottom edge. -->
                    <span class="bg-foreground/10 absolute inset-x-0 bottom-0 h-[2px]" aria-hidden="true">
                        <span
                            class="bg-foreground/70 block h-full"
                            style:width="{current.durationSecs
                                ? Math.min(1, player.positionSecs / current.durationSecs) * 100
                                : 0}%"
                        ></span>
                    </span>
                </div>
            </section>
        {/if}

        <!-- Up next: queued by hand, then the context's continuation. -->
        <div class="mt-8">
            {@render sectionHeading(
                "Up next",
                null,
                manual.length > 0 ? (player.loopQueue ? "On a loop · drag to reorder" : "Drag to reorder") : undefined,
            )}
        </div>

        {#if manual.length === 0 && upNext.length === 0}
            <div
                class="border-foreground/15 flex flex-col items-center rounded-2xl border border-dashed px-6 py-10 text-center"
            >
                <span class="bg-foreground/8 grid size-12 place-items-center rounded-full">
                    <ListEndIcon class="text-foreground/80 size-5" />
                </span>
                <p class="mt-4 text-base font-semibold">Nothing up next</p>
                <p class="text-muted-foreground mt-1 max-w-xs text-sm">
                    {player.repeat !== "off"
                        ? "Repeat is on, so this keeps playing when the song ends."
                        : radio.enabled
                          ? "Autoplay radio is on, so similar music plays when this song ends."
                          : "Playback stops when this song ends. Queue songs from your library, or repeat the list."}
                </p>
                {#if player.repeat === "off"}
                    <button
                        type="button"
                        class="bg-foreground text-background focus-visible:ring-ring mt-5 inline-flex h-9 items-center gap-2 rounded-full px-4 text-sm font-semibold transition-[scale] duration-(--fs-quick) ease-(--fs-ease) hover:scale-[1.03] focus-visible:ring-2 focus-visible:ring-offset-2 focus-visible:ring-offset-transparent focus-visible:outline-none"
                        onclick={() => player.cycleRepeat()}
                    >
                        <RepeatIcon class="size-4" />
                        Repeat the list
                    </button>
                {/if}
            </div>
        {/if}

        <!-- Queued by hand: the reorderable tier. -->
        {#if manual.length > 0}
            <ol class="relative" aria-label="Queue">
                {#each manual as entry, k (entry.entryId)}
                    {@const dragged = drag !== null && drag.id === entry.entryId}
                    <li
                        data-queued-row
                        class="group/row relative flex items-center gap-1 rounded-xl pr-1 transition-[background-color,box-shadow] duration-(--fs-quick) ease-(--fs-ease) {dragged
                            ? 'bg-popover/95 z-10 shadow-[0_16px_40px_-12px_oklch(0_0_0/0.8)]'
                            : 'hover:bg-foreground/8 focus-within:bg-foreground/8'}"
                        class:opacity-50={entry.state === "missing"}
                        style:transform={dragged ? `translateY(${drag?.dy ?? 0}px) scale(1.01)` : undefined}
                    >
                        <button
                            type="button"
                            data-handle={entry.entryId}
                            class="text-foreground/60 hover:text-foreground focus-visible:ring-ring grid h-12 w-7 shrink-0 cursor-grab touch-none place-items-center rounded-md opacity-0 transition-opacity duration-(--fs-quick) ease-(--fs-ease) group-focus-within/row:opacity-100 group-hover/row:opacity-100 focus-visible:opacity-100 focus-visible:ring-2 focus-visible:outline-none active:cursor-grabbing {dragged
                                ? 'opacity-100'
                                : ''}"
                            aria-label="Reorder {entry.title}, position {k + 1} of {manual.length}. Up and Down arrows move it."
                            onpointerdown={(e) => entry.entryId !== null && dragStart(e, k, entry.entryId)}
                            onpointermove={dragMove}
                            onpointerup={dragEnd}
                            onpointercancel={dragEnd}
                            onkeydown={(e) => keyMove(e, k, entry)}
                        >
                            <GripVerticalIcon class="size-4" />
                        </button>
                        <button
                            type="button"
                            class={rowButton}
                            aria-label="Play {entry.title}{entry.artist ? ` by ${entry.artist}` : ''}"
                            onclick={() => entry.entryId !== null && attempt(queueStore.playEntry(entry.entryId))}
                        >
                            {@render rowText(entry)}
                        </button>
                        <span class={reveal}>
                            {#if k > 0}
                                <button
                                    type="button"
                                    class={iconButton}
                                    aria-label="Play {entry.title} next"
                                    title="Play next"
                                    onclick={() => playNext(entry)}
                                >
                                    <ListStartIcon class="size-4" />
                                </button>
                            {/if}
                            <button
                                type="button"
                                class={iconButton}
                                aria-label="Remove {entry.title} from the queue"
                                title="Remove"
                                onclick={() => remove(entry)}
                            >
                                <XIcon class="size-4" />
                            </button>
                        </span>
                        <span class="text-muted-foreground w-11 shrink-0 text-right text-[13px] tabular-nums">
                            {formatTime(entry.durationSecs)}
                        </span>
                    </li>
                {/each}
                {#if drag && drag.slot !== drag.k && drag.slot !== drag.k + 1}
                    <span
                        class="bg-foreground pointer-events-none absolute right-2 left-2 h-[2px] rounded-full"
                        style:top="{dropLineTop(drag)}px"
                        aria-hidden="true"
                    >
                        <span class="bg-foreground absolute -top-[3px] -left-1 size-2 rounded-full"></span>
                    </span>
                {/if}
            </ol>
        {/if}

        <!-- The context's continuation. -->
        {#if upNext.length > 0}
            {#if manual.length > 0}
                <p class="text-muted-foreground mt-4 mb-1 truncate px-2 text-xs first-letter:uppercase">
                    {queueStore.contextName ? `Then from ${queueStore.contextName}` : "After your queue"}
                </p>
            {/if}
            <ol aria-label="Next up">
                {#each upNext as entry, index (`${entry.trackId}-${index}`)}
                    <li
                        class="group/row hover:bg-foreground/8 focus-within:bg-foreground/8 relative flex items-center gap-1 rounded-xl pr-1 pl-8 transition-colors duration-(--fs-quick) ease-(--fs-ease)"
                        class:opacity-50={entry.state === "missing"}
                    >
                        <button
                            type="button"
                            class={rowButton}
                            aria-label="Play {entry.title}{entry.artist ? ` by ${entry.artist}` : ''}"
                            onclick={() => attempt(queueStore.playUpcoming(index))}
                        >
                            {@render rowText(entry)}
                        </button>
                        <span class={reveal}>
                            <button
                                type="button"
                                class={iconButton}
                                aria-label="Queue {entry.title} to play next"
                                title="Play next"
                                onclick={() => queueNext(entry)}
                            >
                                <ListPlusIcon class="size-4" />
                            </button>
                        </span>
                        <span class="text-muted-foreground w-11 shrink-0 text-right text-[13px] tabular-nums">
                            {formatTime(entry.durationSecs)}
                        </span>
                    </li>
                {/each}
            </ol>
            {#if queueStore.contextRemaining > 0}
                <p class="text-muted-foreground mt-3 px-2 text-xs">
                    and {songs(queueStore.contextRemaining)} more
                </p>
            {/if}
        {/if}

        {#if player.shuffle && (manual.length > 0 || upNext.length > 0)}
            <p class="text-muted-foreground mt-3 px-2 text-xs" in:fly={{ y: 4, duration: DURATION.base }}>
                Shuffled — this is the order it will actually play.
            </p>
        {/if}
    </div>

    <p class="sr-only" aria-live="polite">{announce}</p>
</div>
