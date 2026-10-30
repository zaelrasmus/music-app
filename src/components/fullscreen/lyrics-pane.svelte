<script lang="ts">
    import { tick, untrack } from "svelte";
    import { fade } from "svelte/transition";
    import ArrowDownIcon from "@lucide/svelte/icons/arrow-down";
    import ArrowUpIcon from "@lucide/svelte/icons/arrow-up";
    import AudioLinesIcon from "@lucide/svelte/icons/audio-lines";
    import InfoIcon from "@lucide/svelte/icons/info";
    import LoaderIcon from "@lucide/svelte/icons/loader-circle";
    import Mic2Icon from "@lucide/svelte/icons/mic-2";
    import Instrumental from "$components/fullscreen/instrumental.svelte";
    import LyricGap from "$components/fullscreen/lyric-gap.svelte";
    import { fullscreen } from "$lib/fullscreen/fullscreen.svelte";
    import { DURATION, easeEmphasized, onFrame, reducedMotion } from "$lib/fullscreen/motion.svelte";
    import type { Palette } from "$lib/fullscreen/palette";
    import { advance, freshClock, lyricsStore, type LyricLine } from "$lib/lyrics.svelte";
    import { player } from "$lib/player.svelte";

    /**
     * The lyrics pane, on the app's lyrics store: the same lines, active line,
     * offset and manual-scroll hold as the lyrics panel, drawn the lab's way.
     *
     * - Synced: every line is a button (hover shows its time, click seeks).
     *   The active line is full size, bold and bright with a soft glow in the
     *   cover's colour, brightening left to right with the line's progress (an
     *   estimate: LRC has no word timing); the others are smaller, past ones
     *   dimmer than upcoming, blurred by distance (0 / 1 / 2 / 3 px). The list
     *   scrolls with an eased tween to keep the active line at 40% of the
     *   pane. Gaps are three dots.
     * - Manual scroll (wheel, touch, paging keys) holds the view the way the
     *   panel does (`scrolledManually`), sharpens every line for reading and
     *   offers "Back to the current line".
     * - Unsynced: a static, readable page with a "Not synced" note.
     * - Instrumental, still looking, several matches, nothing found: each its
     *   own state; picking between matches happens in the lyrics panel.
     *
     * Ported from the design lab (`design/src/screens/fullscreen/mix/MixLyrics.svelte`).
     */
    interface Props {
        palette: Palette;
        /** The track's length, for the last line's progress. */
        durationSecs: number | null;
    }

    let { palette, durationSecs }: Props = $props();

    const lyrics = $derived(lyricsStore.lyrics);
    const status = $derived(lyricsStore.status);
    const synced = $derived(lyricsStore.synced);
    const lines = $derived(lyricsStore.visibleLines);
    const active = $derived(synced ? lyricsStore.activeIndex : -1);
    const following = $derived(lyricsStore.following);
    const looking = $derived(lyrics === null && (status === "reading" || status === "searching"));

    const originLabel = $derived.by(() => {
        const origin = lyrics?.origin;
        if (!origin) return null;
        if (origin === "sidecar") return "a .lrc file";
        if (origin === "embedded") return "this file's tags";
        return origin;
    });

    let scroller = $state<HTMLDivElement | null>(null);
    /** Where the active line is while browsing, for the return button's arrow. */
    let activeAbove = $state(false);

    let tween: { from: number; to: number; start: number; duration: number } | null = null;

    function targetFor(index: number): number | null {
        if (!scroller) return null;
        const line = scroller.querySelector<HTMLElement>(`[data-line="${Math.max(0, index)}"]`);
        if (!line) return null;
        const top = line.offsetTop + line.offsetHeight / 2 - scroller.clientHeight * 0.4;
        return Math.max(0, Math.min(top, scroller.scrollHeight - scroller.clientHeight));
    }

    function follow(animate: boolean) {
        if (!scroller || !synced) return;
        const to = targetFor(active);
        if (to === null) return;
        if (!animate || reducedMotion.current) {
            tween = null;
            scroller.scrollTop = to;
            return;
        }
        tween = { from: scroller.scrollTop, to, start: performance.now(), duration: DURATION.slow * 2.5 };
    }

    // A new line, or following again after a manual scroll: glide to it.
    $effect(() => {
        void active;
        if (following) untrack(() => follow(true));
    });

    // New lyrics (another track, a pick, romaji on or off): start over at once.
    $effect(() => {
        void lines;
        untrack(() => {
            tween = null;
            tick().then(() => {
                tween = null;
                if (scroller && !synced) scroller.scrollTop = 0;
                else follow(false);
            });
        });
    });

    $effect(() => {
        if (!scroller) return;
        const observer = new ResizeObserver(() => {
            if (lyricsStore.following) follow(false);
        });
        observer.observe(scroller);
        return () => observer.disconnect();
    });

    /*
     * The active line's progress, from a clock of its own carried forward by
     * wall time between the player's 5 Hz ticks -- the same `advance` the
     * store highlights with, so the two never disagree by more than a frame.
     */
    const clock = freshClock();

    /** When the line after `index` starts, in lyric time, or the song's end. */
    function nextAt(index: number): number | null {
        for (let i = index + 1; i < lines.length; i++) {
            const at = lines[i].atMs;
            if (at !== null) return at;
        }
        return durationSecs ? durationSecs * 1000 + lyricsStore.offsetMs : null;
    }

    onFrame((now) => {
        if (!scroller) return;
        if (tween && synced) {
            const k = Math.min(1, (now - tween.start) / tween.duration);
            scroller.scrollTop = tween.from + (tween.to - tween.from) * easeEmphasized(k);
            if (k >= 1) tween = null;
        }
        if (!synced || active < 0) return;
        const authoritative = player.scrubbing ? player.scrubSecs : player.positionSecs;
        const moving = player.state === "playing" && !player.scrubbing;
        const ms = advance(clock, authoritative, moving, now) + lyricsStore.offsetMs;
        const at = lines[active]?.atMs ?? null;
        const end = nextAt(active);
        let p = 1;
        if (at !== null && end !== null && end > at) p = Math.min(1, Math.max(0, (ms - at) / (end - at)));
        scroller.style.setProperty("--fs-line-p", p.toFixed(4));
    });

    function browse() {
        if (!synced) return;
        tween = null;
        lyricsStore.scrolledManually();
    }

    function onkeydown(event: KeyboardEvent) {
        if (["PageUp", "PageDown", "Home", "End", "ArrowUp", "ArrowDown"].includes(event.key)) browse();
    }

    function onscroll() {
        if (following || !scroller) return;
        const to = targetFor(active);
        if (to !== null) activeAbove = to < scroller.scrollTop;
    }

    function seekTo(line: LyricLine) {
        const at = lyricsStore.audioTimeOf(line);
        if (at === null) return;
        lyricsStore.resumeFollowing();
        void player.commitScrub(at);
    }

    function formatTime(secs: number) {
        const total = Math.floor(Math.max(0, secs));
        return `${Math.floor(total / 60)}:${String(total % 60).padStart(2, "0")}`;
    }

    function blurFor(index: number): number {
        if (!following) return 0;
        return Math.min(3, Math.abs(index - active));
    }

    /** Leaves for the lyrics panel, which can search and pick. */
    function openPanel() {
        fullscreen.exit();
        lyricsStore.open = true;
        lyricsStore.startClock();
    }

    const mask = "linear-gradient(to bottom, transparent 0, black 14%, black 80%, transparent 100%)";
    const quiet =
        "border-foreground/15 bg-foreground/8 hover:bg-foreground/14 focus-visible:ring-ring inline-flex h-10 items-center gap-2 rounded-full border px-4 text-sm font-medium transition-colors duration-(--fs-quick) ease-(--fs-ease) focus-visible:ring-2 focus-visible:outline-none";
</script>

{#snippet message(title: string, body: string)}
    <div class="flex h-full flex-col items-center justify-center text-center">
        <span class="bg-foreground/8 grid size-14 place-items-center rounded-full">
            <Mic2Icon class="text-foreground/80 size-6" />
        </span>
        <h3 class="mt-6 text-2xl font-bold tracking-tight">{title}</h3>
        <p class="text-muted-foreground mt-2 max-w-sm text-base">{body}</p>
        <div class="mt-7 flex flex-wrap justify-center gap-2">
            <button type="button" class={quiet} onclick={openPanel}>
                {status === "choosing" ? "Choose in the lyrics panel" : "Search in the lyrics panel"}
            </button>
            <button type="button" class={quiet} onclick={() => (fullscreen.mode = "visualizer")}>
                <AudioLinesIcon class="size-4" />
                Open the visualizer
            </button>
        </div>
    </div>
{/snippet}

<div class="relative h-full w-full">
    {#if player.trackId === null}
        <div class="text-muted-foreground grid h-full place-items-center">Nothing playing</div>
    {:else if looking}
        <div class="text-muted-foreground flex h-full flex-col items-center justify-center gap-3">
            <LoaderIcon class="size-6 animate-spin opacity-70" />
            <p class="text-sm">{status === "searching" ? "Searching for lyrics…" : "Looking for lyrics…"}</p>
        </div>
    {:else if status === "choosing"}
        {@render message(
            "Which one is this?",
            `${lyricsStore.candidates.length} possible matches, and nothing separated them. Pick the right one in the lyrics panel.`,
        )}
    {:else if lyrics?.kind === "instrumental"}
        <Instrumental />
    {:else if !lyrics || lines.length === 0}
        {@render message(
            "No lyrics found",
            "Nothing matched this track closely enough to be sure it is the same recording.",
        )}
    {:else}
        <!-- A scroll region: wheel, touch and paging keys only mark that the reader took over. -->
        <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
        <div
            bind:this={scroller}
            class="relative h-full overflow-y-auto overscroll-contain outline-none [scrollbar-width:none]"
            style:mask-image={mask}
            role="region"
            aria-label="Lyrics"
            tabindex="-1"
            onwheel={browse}
            ontouchmove={browse}
            {onkeydown}
            {onscroll}
        >
            {#if synced}
                <ol class="pt-[40cqh]">
                    {#each lines as line, i (i)}
                        {@const isActive = i === active}
                        {@const past = i < active}
                        {@const gap = line.text.trim() === ""}
                        {@const at = lyricsStore.audioTimeOf(line)}
                        <li>
                            <button
                                type="button"
                                data-line={i}
                                class="group/line focus-visible:ring-ring/70 relative block w-full origin-left rounded-xl py-[0.28em] text-left text-[clamp(2.25rem,3.1cqw,3rem)] leading-[1.18] font-bold tracking-tight text-balance transition-[opacity,scale,filter] duration-(--fs-slow) ease-(--fs-ease) hover:opacity-100! hover:blur-none! focus-visible:opacity-100! focus-visible:ring-2 focus-visible:blur-none! focus-visible:outline-none"
                                class:line-active={isActive}
                                style:scale={isActive ? 1 : 0.84}
                                style:opacity={isActive ? 1 : !following ? 0.62 : past ? 0.3 : 0.5}
                                style:filter={isActive
                                    ? `drop-shadow(0 0 28px ${palette.vividAlpha(0.32)})`
                                    : `blur(${blurFor(i)}px)`}
                                aria-current={isActive ? "true" : undefined}
                                aria-label={gap && at !== null ? `Instrumental break at ${formatTime(at)}` : undefined}
                                disabled={at === null}
                                onclick={() => seekTo(line)}
                            >
                                <!-- Its time, shown on hover or focus, in the gutter left of the line. -->
                                {#if at !== null}
                                    <span
                                        class="bg-foreground/12 text-foreground pointer-events-none absolute top-1/2 right-full mr-3 -translate-y-1/2 rounded-md px-1.5 py-0.5 text-xs font-semibold tabular-nums opacity-0 transition-opacity duration-(--fs-quick) ease-(--fs-ease) group-hover/line:opacity-100 group-focus-visible/line:opacity-100"
                                        aria-hidden="true"
                                    >
                                        {formatTime(at)}
                                    </span>
                                {/if}
                                {#if gap}
                                    <LyricGap
                                        active={isActive}
                                        still={reducedMotion.current || player.state !== "playing"}
                                    />
                                {:else}
                                    <span class="sung">{line.text}</span>
                                {/if}
                            </button>
                        </li>
                    {/each}
                </ol>
            {:else}
                <div class="pt-[max(8cqh,4.5rem)]">
                    <p
                        class="border-foreground/12 bg-foreground/6 text-muted-foreground mb-8 inline-flex items-center gap-2 rounded-full border px-3 py-1 text-xs font-medium"
                    >
                        <InfoIcon class="size-3.5" />
                        Not synced · these lyrics have no timing, so they don't follow the song
                    </p>
                    {#each lines as line, i (i)}
                        {#if line.text.trim() === ""}
                            <div class="h-[1.1em] text-[clamp(1.375rem,2cqw,1.875rem)]" aria-hidden="true"></div>
                        {:else}
                            <p
                                class="selectable text-foreground/90 text-[clamp(1.375rem,2cqw,1.875rem)] leading-snug font-semibold tracking-tight"
                            >
                                {line.text}
                            </p>
                        {/if}
                    {/each}
                </div>
            {/if}
            {#if originLabel}
                <p class="text-muted-foreground mt-10 text-xs font-medium">Lyrics from {originLabel}</p>
            {/if}
            <!-- Room for the last line to reach the follow point; less on a static page. -->
            <div class={synced ? "h-[50cqh]" : "h-[18cqh]"} aria-hidden="true"></div>
        </div>

        {#if synced && !following}
            <button
                type="button"
                class="bg-foreground text-background focus-visible:ring-ring absolute bottom-4 left-1/2 inline-flex h-9 -translate-x-1/2 items-center gap-2 rounded-full px-4 text-sm font-semibold shadow-[0_10px_30px_-8px_oklch(0_0_0/0.7)] transition-[scale] duration-(--fs-quick) ease-(--fs-ease) hover:scale-[1.03] focus-visible:ring-2 focus-visible:ring-offset-2 focus-visible:ring-offset-transparent focus-visible:outline-none"
                transition:fade={{ duration: DURATION.quick }}
                onclick={() => lyricsStore.resumeFollowing()}
            >
                {#if activeAbove}<ArrowUpIcon class="size-4" />{:else}<ArrowDownIcon class="size-4" />{/if}
                Back to the current line
            </button>
        {/if}
    {/if}
</div>

<style>
    /* The sung part of the active line: full white, the rest a step softer. */
    .line-active .sung {
        color: transparent;
        background-image: linear-gradient(
            90deg,
            var(--foreground) 0%,
            var(--foreground) calc(var(--fs-line-p, 0) * 100%),
            color-mix(in oklab, var(--foreground) 66%, transparent) calc(var(--fs-line-p, 0) * 100% + 14%)
        );
        -webkit-background-clip: text;
        background-clip: text;
    }
</style>
