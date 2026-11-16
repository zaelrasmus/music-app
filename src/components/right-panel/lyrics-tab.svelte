<script lang="ts">
    import ArrowDownIcon from "@lucide/svelte/icons/arrow-down";
    import AudioLinesIcon from "@lucide/svelte/icons/audio-lines";
    import LoaderIcon from "@lucide/svelte/icons/loader-circle";
    import MicVocalIcon from "@lucide/svelte/icons/mic-vocal";
    import TimerOffIcon from "@lucide/svelte/icons/timer-off";
    import LyricsPicker from "$components/right-panel/lyrics-picker.svelte";
    import LyricsToolbar from "$components/right-panel/lyrics-toolbar.svelte";
    import { adaptive } from "$lib/adaptive.svelte";
    import { fullscreen } from "$lib/fullscreen/fullscreen.svelte";
    import { reducedMotion } from "$lib/fullscreen/motion.svelte";
    import { lyricsStore, type LyricLine } from "$lib/lyrics.svelte";
    import { player } from "$lib/player.svelte";
    import { queueStore } from "$lib/queue.svelte";
    import { rightPanel } from "$lib/right-panel.svelte";

    /**
     * The right panel's Lyrics tab, ported from the lab's `LyricsTab` on the
     * app's lyrics store (refresh S8). It replaces the lyrics screen that
     * covered the view (`lyrics-view.svelte`) with all of its tools: Synced /
     * Not synced, romanised, the offset (also `[` `]`, `+layout.svelte`),
     * "Back to the current line" and "Which one is this?" as a sub-view.
     *
     * The song is a quiet column, the line being sung bright and kept in view
     * (the store's `activeIndex`, offset applied). A click on a synced line
     * seeks there. Scrolling by hand (wheel, drag, keys) holds the view still
     * for a few seconds, or until "Back to the current line" (the store's
     * hold, shared with the fullscreen player). Unsynced lyrics are a static
     * page; instrumental tracks say so.
     *
     * The clock runs while this tab shows (or the fullscreen player does), and
     * lyrics load when it opens on a track nothing has looked up yet.
     *
     * Backdrop (Settings → Appearance → Right panel → Lyrics background):
     * Cover and Mono are drawn by the panel behind everything; Spotlight is
     * drawn here, a soft band of the foreground centred on the sung line
     * wherever it is, moving with it, lit only while the view follows the
     * line. Every backdrop fades the column's top and bottom edges, so lines
     * dissolve instead of being cut.
     *
     * Adaptive colour's Accents light the Spotlight in the playing cover's
     * colour (`--adaptive`, a little stronger than the foreground's light so
     * the hue reads); the lines keep their greys. Cover, Mono and Plain are
     * left as they are.
     */

    /** Where the sung line is kept, as a share of the column's height. */
    const FOLLOW_AT = 0.4;

    /** Keys that scroll the column; pressing one is a manual scroll. */
    const SCROLL_KEYS = new Set(["ArrowUp", "ArrowDown", "PageUp", "PageDown", "Home", "End", " "]);

    /** Spotlight's height: about three lines. */
    const SPOT_HEIGHT = 170;
    const SPOT_INK = "color-mix(in oklab, var(--foreground) 9%, transparent)";
    const SPOT_ADAPTIVE = "color-mix(in oklab, var(--adaptive) 14%, transparent)";

    const showing = $derived(rightPanel.showing("lyrics"));

    $effect(() => {
        if (!showing) return;
        lyricsStore.startClock();
        return () => {
            if (!fullscreen.open) lyricsStore.stopClock();
        };
    });

    /*
     * With the tab hidden the layout clears the lyrics on every track change
     * ("idle"), so idle while it shows means: fetch them for this track.
     */
    $effect(() => {
        if (!showing) return;
        const id = player.trackId;
        if (id !== null && lyricsStore.status === "idle") void lyricsStore.load(id);
    });

    /** The picker's opening question; the same guard as the old lyrics screen's backdrop. */
    const track = $derived(queueStore.current?.trackId === player.trackId ? queueStore.current : null);
    const seed = $derived(track ? `${track.artist ?? ""} ${track.title}`.trim() : "");

    const status = $derived(lyricsStore.status);
    const lyrics = $derived(lyricsStore.lyrics);
    const synced = $derived(lyricsStore.synced);
    /** Romanised lines share the originals' timestamps, so switching never moves the highlight. */
    const lines = $derived(lyricsStore.visibleLines);
    const active = $derived(synced ? lyricsStore.activeIndex : -1);
    const following = $derived(lyricsStore.following);

    /** The picker: asked for, or the lookup could not decide (and stays up while a pick loads). */
    const picking = $derived(
        lyricsStore.browsing ||
            status === "choosing" ||
            (status === "searching" && lyricsStore.candidates.length > 0),
    );

    const originLabel = $derived.by(() => {
        const origin = lyrics?.origin;
        if (!origin) return null;
        if (origin === "sidecar") return "from a .lrc file";
        if (origin === "embedded") return "from this file's tags";
        return `from ${origin}`;
    });

    let scroller = $state<HTMLElement | null>(null);
    /** The box the scroller fills, for Spotlight's position. */
    let column = $state<HTMLElement | null>(null);

    /** Spotlight's centre, in px from the column's top; null when there is no line to light. */
    let spotY = $state<number | null>(null);

    function measureSpot() {
        if (!scroller || !column || rightPanel.lyricsBackdrop !== "spotlight") return;
        const line = scroller.querySelector<HTMLElement>(`[data-line="${Math.max(active, 0)}"]`);
        if (!line) {
            spotY = null;
            return;
        }
        const r = line.getBoundingClientRect();
        spotY = r.top - column.getBoundingClientRect().top + r.height / 2;
    }

    $effect(() => {
        const node = scroller;
        if (!node) return;
        node.addEventListener("scroll", measureSpot, { passive: true });
        const observer = new ResizeObserver(measureSpot);
        observer.observe(node);
        return () => {
            node.removeEventListener("scroll", measureSpot);
            observer.disconnect();
        };
    });

    // A new sung line, new lines, or the backdrop switched on: measure again.
    $effect(() => {
        void active;
        void lines;
        void rightPanel.lyricsBackdrop;
        const frame = requestAnimationFrame(measureSpot);
        return () => cancelAnimationFrame(frame);
    });

    /**
     * A wheel, a drag or a scroll key means the user is reading ahead. Read
     * from those rather than from `scroll`, which our own `scrollTo` also
     * fires: that would make the view stop following itself.
     */
    function manual() {
        if (synced) lyricsStore.scrolledManually();
    }

    function onScrollKey(event: KeyboardEvent) {
        if (SCROLL_KEYS.has(event.key)) manual();
    }

    // Listened for by hand: on the region element itself they would read as a
    // non-interactive element taking input, though they only watch it.
    $effect(() => {
        const node = scroller;
        if (!node) return;
        const pointer = () => manual();
        node.addEventListener("wheel", pointer, { passive: true });
        node.addEventListener("pointerdown", pointer);
        node.addEventListener("touchmove", pointer, { passive: true });
        node.addEventListener("keydown", onScrollKey);
        return () => {
            node.removeEventListener("wheel", pointer);
            node.removeEventListener("pointerdown", pointer);
            node.removeEventListener("touchmove", pointer);
            node.removeEventListener("keydown", onScrollKey);
        };
    });

    /**
     * Follows the sung line. Runs on a line change rather than on a clock:
     * the store publishes `activeIndex` only when it moves, so a smooth
     * scroll never has to interrupt itself.
     */
    $effect(() => {
        if (!synced || !following || !scroller) return;
        // Read so a new set of lines (a pick, the romanised switch) re-centres too.
        void lines;
        const line = scroller.querySelector<HTMLElement>(`[data-line="${Math.max(active, 0)}"]`);
        if (!line) return;
        // A little above the middle; centred by hand rather than with
        // `scrollIntoView`, which would also scroll the panel's ancestors.
        const target = line.offsetTop - scroller.clientHeight * FOLLOW_AT + line.offsetHeight / 2;
        scroller.scrollTo({ top: Math.max(target, 0), behavior: reducedMotion.current ? "auto" : "smooth" });
    });

    function seekTo(line: LyricLine) {
        const at = lyricsStore.audioTimeOf(line);
        if (at === null) return;
        lyricsStore.resumeFollowing();
        void player.commitScrub(at);
    }

    /** Opens the picker with the question already asked. */
    function openPicker() {
        void lyricsStore.search(seed || undefined);
    }

    /** Back from the picker: focus returns to the button that opened it. */
    function closePicker() {
        lyricsStore.stopBrowsing();
        requestAnimationFrame(() => document.getElementById("lyrics-search")?.focus());
    }
</script>

<div class="relative flex h-full flex-col">
    {#if player.trackId === null}
        <p class="text-muted-foreground py-6 text-center text-[13px]">Nothing playing.</p>
    {:else if picking}
        <LyricsPicker {seed} onback={closePicker} />
    {:else if status === "searching"}
        <div class="text-muted-foreground flex flex-col items-center gap-3 py-10">
            <LoaderIcon class="size-5 animate-spin opacity-60" />
            <p class="text-[13px]">Searching lrclib…</p>
        </div>
    {:else if status === "idle" || status === "reading"}
        <!-- The local read takes milliseconds: a spinner for it would only flicker. -->
    {:else if !lyrics || (lyrics.kind !== "instrumental" && lines.length === 0)}
        <div class="flex flex-col items-center gap-2 px-5 py-10 text-center">
            <MicVocalIcon class="text-muted-foreground size-6 opacity-40" />
            <p class="text-[15px] font-semibold">No lyrics found</p>
            <p class="text-muted-foreground text-[13px]">
                Nothing matched this track closely enough to be sure it is the same recording.
            </p>
            <button
                type="button"
                class="border-border mt-1 rounded-md border px-3 py-1.5 text-xs transition-colors duration-quick ease-standard hover:bg-foreground/[0.06] focus-visible:bg-foreground/[0.06] focus-visible:outline-none"
                onclick={openPicker}
            >
                Search for lyrics
            </button>
        </div>
    {:else}
        <LyricsToolbar onsearch={openPicker} />

        <!--
          No `tabindex`: synced lines are buttons, so tabbing walks the lyrics
          and scrolls them; the region itself would be a stop that lands
          nowhere.
        -->
        <div bind:this={column} class="relative min-h-0 flex-1">
            <!-- Spotlight: a soft band of light on the sung line. Off while reading ahead. -->
            {#if rightPanel.lyricsBackdrop === "spotlight" && spotY !== null}
                <div
                    class="pointer-events-none absolute inset-x-0 motion-safe:transition-[top,opacity] motion-safe:duration-slow motion-safe:ease-standard"
                    style:top="{spotY - SPOT_HEIGHT / 2}px"
                    style:height="{SPOT_HEIGHT}px"
                    style:background-image="radial-gradient(ellipse 60% 50% at 50% 50%, {adaptive.accents ? SPOT_ADAPTIVE : SPOT_INK}, transparent)"
                    style:opacity={synced && following && active >= 0 ? 1 : 0}
                    aria-hidden="true"
                ></div>
            {/if}
            <div
                bind:this={scroller}
                class="relative h-full overflow-y-auto px-5 pt-2 pb-16"
                style:mask-image="linear-gradient(to bottom, transparent, black 20px, black calc(100% - 56px), transparent)"
                style:scrollbar-width="none"
                role="region"
                aria-label="Lyrics"
            >
                {#if lyrics.kind === "instrumental"}
                    <!-- A positive answer, worded like one: the provider said this track has no words. -->
                    <div class="flex flex-col items-center gap-1 py-10 text-center">
                        <AudioLinesIcon class="text-muted-foreground mb-2 size-6 opacity-50" />
                        <p class="text-[15px] font-semibold">Instrumental</p>
                        <p class="text-muted-foreground text-[13px]">This track has no words.</p>
                    </div>
                {:else}
                    {#if !synced}
                        <!-- Plain lyrics are a good outcome; the notice says what they cannot do and what might fix it. -->
                        <div class="mb-4 flex flex-col gap-1 rounded-md bg-foreground/[0.04] px-3 py-2 text-xs">
                            <span class="flex items-center gap-1.5">
                                <TimerOffIcon class="text-muted-foreground size-3.5 shrink-0" />
                                These lyrics have no timings.
                            </span>
                            <button
                                type="button"
                                class="text-foreground self-start underline underline-offset-2 hover:no-underline"
                                onclick={openPicker}
                            >
                                Look for a synced version
                            </button>
                        </div>
                    {/if}
                    <ol class="relative flex flex-col gap-2.5">
                        {#each lines as line, i (i)}
                            {@const state = !synced ? "static" : i === active ? "active" : i < active ? "past" : "next"}
                            <li data-line={i}>
                                {#if line.text.trim() === ""}
                                    <!-- An instrumental gap: a quiet mark, so the highlight has somewhere to sit. -->
                                    <span
                                        class="block py-0.5 text-[15px] leading-snug transition-colors duration-quick ease-standard {state ===
                                        'active'
                                            ? 'text-foreground'
                                            : 'text-muted-foreground/50'}"
                                        aria-label="Instrumental break">♪</span
                                    >
                                {:else if synced}
                                    <button
                                        type="button"
                                        class="hover:text-foreground focus-visible:text-foreground block w-full rounded text-left text-[17px] leading-snug font-semibold transition-colors duration-base ease-standard focus-visible:outline-none {state ===
                                        'active'
                                            ? 'text-foreground'
                                            : state === 'past'
                                              ? 'text-muted-foreground/60'
                                              : 'text-muted-foreground'}"
                                        aria-current={state === "active" ? "true" : undefined}
                                        onclick={() => seekTo(line)}
                                    >
                                        {line.text}
                                    </button>
                                {:else}
                                    <p class="text-[15px] leading-snug">{line.text}</p>
                                {/if}
                            </li>
                        {/each}
                    </ol>
                {/if}
                {#if originLabel}
                    <p class="text-muted-foreground mt-8 text-[11px]">Lyrics {originLabel}</p>
                {/if}
            </div>
        </div>

        {#if synced && !following}
            <div class="pointer-events-none absolute inset-x-0 bottom-4 flex justify-center">
                <button
                    type="button"
                    class="bg-foreground text-background focus-visible:ring-ring focus-visible:ring-offset-background pointer-events-auto flex items-center gap-1.5 rounded-full px-3 py-1.5 text-xs font-medium shadow-lg transition-transform duration-quick ease-standard hover:scale-105 focus-visible:ring-2 focus-visible:ring-offset-2 focus-visible:outline-none"
                    onclick={() => lyricsStore.resumeFollowing()}
                >
                    <ArrowDownIcon class="size-3.5" />
                    Back to the current line
                </button>
            </div>
        {/if}
    {/if}
</div>
