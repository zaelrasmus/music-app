<script lang="ts">
    import { untrack } from "svelte";
    import { fade } from "svelte/transition";
    import Minimize2Icon from "@lucide/svelte/icons/minimize-2";
    import Backdrop from "$components/fullscreen/backdrop.svelte";
    import Controls from "$components/fullscreen/controls.svelte";
    import CoverSource from "$components/fullscreen/cover-source.svelte";
    import Halo from "$components/fullscreen/halo.svelte";
    import Hero from "$components/fullscreen/hero.svelte";
    import LyricsPane from "$components/fullscreen/lyrics-pane.svelte";
    import ModeSwitch from "$components/fullscreen/mode-switch.svelte";
    import OffsetControl from "$components/fullscreen/offset-control.svelte";
    import QueuePane from "$components/fullscreen/queue-pane.svelte";
    import { coverSeed } from "$lib/cover";
    import { covers } from "$lib/covers.svelte";
    import { readArtworkPalette } from "$lib/fullscreen/artwork-palette";
    import { fullscreen } from "$lib/fullscreen/fullscreen.svelte";
    import {
        asleep,
        DURATION,
        EASE,
        flipPlay,
        flipSnapshot,
        reducedMotion,
        type FlipSnapshot,
    } from "$lib/fullscreen/motion.svelte";
    import type { NowPlaying } from "$lib/fullscreen/now-playing.svelte";
    import { paletteFor, type Palette } from "$lib/fullscreen/palette";
    import { playlistCover } from "$lib/fullscreen/playlist-cover";
    import { lyricsStore } from "$lib/lyrics.svelte";
    import { player } from "$lib/player.svelte";
    import { useVisualizer } from "$lib/visualizer-hub.svelte";

    /**
     * The fullscreen player's layout: the design lab's direction 04 "Mix".
     *
     * Lyrics and queue: the player column on the left (cover, title, seek,
     * transport, volume) vertically centred, the mode's pane on the right with
     * the mode switch at its bottom centre (in lyrics, the lyric offset sits
     * level with it on the pane's left edge). Visualizer: the column glides to
     * the centre, the cover grows and gains a glowing border, the spectrum
     * bars and their line wave run along the bottom edge, and the mode switch
     * sits above the seek. Exit is bottom-right in every mode. The glide is FLIP: positions are snapshot before the DOM
     * switches layout and every `[data-flip]` element animates from there.
     *
     * Idle (lyrics and visualizer; never in the queue, where you are working
     * with the list): transport, volume, mode switch, offset and exit fade
     * out slowly; the visualizer also lets the seek go. Nothing fades while a
     * control has keyboard focus.
     *
     * While a playlist with its own cover is playing, a small toggle on the
     * cover's corner (shown on hover or focus, asleep with the rest) picks
     * the song's or the playlist's artwork; the choice is the one `art`
     * below, so the hero, the backdrop and the palette always agree.
     */
    interface Props {
        idle: boolean;
        track: NowPlaying | null;
    }

    let { idle, track }: Props = $props();

    const PANEL_ID = "fullscreen-panel";

    const seed = $derived(track ? coverSeed(track) : "untitled");
    /** The playing playlist's own cover; null in any other context. */
    const fromPlaylist = $derived(playlistCover());
    /**
     * The one cover URL for the hero, the backdrop and the palette: the
     * playlist's when chosen and offered, else the song's (stored artwork
     * first, then the provider's thumbnail).
     */
    const art = $derived(
        fromPlaylist && fullscreen.cover === "playlist" && track
            ? fromPlaylist.url
            : track
              ? (covers.url(covers.latest(player.trackId, track.coverKey)) ?? track.remoteThumbnailUrl)
              : null,
    );
    // A saved song's stored cover may predate the larger copies; the core
    // fetches and stores a sharper one, and `art` follows once it lands.
    $effect(() => {
        if (track) covers.upgrade(player.trackId, track);
    });
    const centred = $derived(fullscreen.mode === "visualizer");

    /*
     * Colours from the artwork's pixels when they can be read, else from the
     * seed. Until the new cover is read the previous answer stays, so a track
     * change does not flash the seed's colours between two covers.
     */
    let measured = $state<{ art: string; palette: Palette } | null>(null);
    $effect(() => {
        const url = art;
        const fallback = paletteFor(seed);
        if (url === null) return;
        let current = true;
        void readArtworkPalette(url).then((found) => {
            if (current) measured = { art: url, palette: found ?? fallback };
        });
        return () => {
            current = false;
        };
    });
    const palette = $derived(art !== null && measured ? measured.palette : paletteFor(seed));

    let layout = $state<HTMLElement | null>(null);
    let controlsHeight = $state(0);
    let keyboardFocus = $state(false);

    const sleeping = $derived(idle && fullscreen.mode !== "queue" && !keyboardFocus);

    /*
     * The visualizer holds the shared audio feed only while it is on screen:
     * subscribed on entering the mode, released on leaving it, on closing
     * fullscreen (which flips `open` before the leave transition ends) and on
     * unmount.
     */
    const feed = useVisualizer(() => fullscreen.open && centred);

    // FLIP: snapshot before the DOM changes layout, play once it has.
    let snapshot: FlipSnapshot | null = null;
    $effect.pre(() => {
        void centred;
        untrack(() => {
            if (layout) snapshot = flipSnapshot(layout);
        });
    });
    $effect(() => {
        void centred;
        untrack(() => {
            const before = snapshot;
            snapshot = null;
            if (before) {
                flipPlay(before, {
                    duration: DURATION.slow * 2,
                    easing: EASE.emphasized,
                    reduced: reducedMotion.current,
                });
            }
        });
    });

    function onfocusin(event: FocusEvent) {
        keyboardFocus = (event.target as HTMLElement | null)?.matches?.(":focus-visible") ?? false;
    }

    const glide = "duration-[640ms] ease-(--fs-ease-emph) motion-reduce:duration-0";
</script>

<div
    class="stage bg-background text-foreground relative size-full overflow-hidden"
    class:centred
    data-idle={idle}
    style:container-type="size"
    {onfocusin}
    onfocusout={() => (keyboardFocus = false)}
>
    <Backdrop {palette} {seed} {art} />

    {#if centred}
        <div class="absolute inset-0" transition:fade={{ duration: DURATION.slow * 2 }}>
            <Halo {palette} {feed} />
        </div>
    {/if}

    <!-- A soft scrim behind the lyrics or queue pane keeps text over bright blobs at AA. -->
    <div
        class="pointer-events-none absolute inset-y-0 right-0 w-[64%] bg-gradient-to-l from-black/22 via-black/10 to-transparent transition-opacity duration-(--fs-slow) ease-(--fs-ease) {centred
            ? 'opacity-0'
            : 'opacity-100'}"
        aria-hidden="true"
    ></div>

    <div bind:this={layout} class="absolute inset-0">
        <!-- The player column. -->
        <section class="column absolute flex flex-col justify-center" aria-label="Player">
            <!-- One structure in both layouts, so the same nodes glide (FLIP). -->
            <div class="flex min-h-0 justify-center {centred ? 'flex-1 items-center' : ''}">
                <Hero {centred} {track} {art} {palette}>
                    {#snippet overlay()}
                        {#if fromPlaylist && track}
                            <div
                                class="absolute right-3 bottom-3 z-10 {asleep(sleeping)}"
                                data-keep-awake
                                transition:fade={{ duration: DURATION.base }}
                            >
                                <div
                                    class="opacity-0 transition-opacity duration-(--fs-quick) ease-(--fs-ease) group-hover/cover:opacity-100 focus-within:opacity-100"
                                >
                                    <CoverSource playlistName={fromPlaylist.name} />
                                </div>
                            </div>
                        {/if}
                    {/snippet}
                </Hero>
            </div>
            <!-- Where the mode switch sits in the visualizer; drawn by the root so it can glide. -->
            <div
                class="shrink-0 {centred ? 'h-[4.5rem]' : 'h-[clamp(1.25rem,3.5cqh,2.25rem)]'}"
                aria-hidden="true"
            ></div>
            <div bind:clientHeight={controlsHeight} class="flex shrink-0 justify-center">
                <Controls {centred} {track} hidden={sleeping} hideSeek={sleeping && centred} />
            </div>
        </section>

        <!-- The mode's pane. -->
        {#if !centred}
            <div
                id={PANEL_ID}
                class="pane absolute"
                role="tabpanel"
                aria-label={fullscreen.mode === "lyrics" ? "Lyrics" : "Queue"}
                transition:fade={{ duration: DURATION.base }}
            >
                {#key fullscreen.mode}
                    <div
                        class="absolute inset-0"
                        in:fade={{ duration: DURATION.slow, delay: DURATION.quick }}
                    >
                        {#if fullscreen.mode === "lyrics"}
                            <LyricsPane />
                        {:else}
                            <QueuePane />
                        {/if}
                    </div>
                {/key}
            </div>
        {:else}
            <div id={PANEL_ID} class="sr-only" role="tabpanel" aria-label="Visualizer">
                A visualizer drawn from the music along the bottom of the screen.
            </div>
        {/if}
    </div>

    <!-- Lyric offset: bottom-left of the lyrics pane, level with the mode switch. -->
    {#if fullscreen.mode === "lyrics" && lyricsStore.synced}
        <div
            class="offset pointer-events-none absolute z-10"
            data-keep-awake
            transition:fade={{ duration: DURATION.base }}
        >
            <div class={asleep(sleeping)}>
                <OffsetControl />
            </div>
        </div>
    {/if}

    <!-- Mode switch: bottom centre of the pane, or above the seek in the visualizer. -->
    <div
        class="switch pointer-events-none absolute z-10 -translate-x-1/2 transition-[left,bottom] {glide}"
        style:--fs-controls-h="{controlsHeight}px"
        data-keep-awake
    >
        <div class={asleep(sleeping)}>
            <ModeSwitch panelId={PANEL_ID} />
        </div>
    </div>

    <!-- Exit. -->
    <div class="exit absolute z-10 {asleep(sleeping)}" data-keep-awake>
        <button
            type="button"
            class="text-foreground/70 hover:bg-foreground/10 hover:text-foreground focus-visible:ring-ring grid size-11 place-items-center rounded-full transition-[background-color,color] duration-(--fs-quick) ease-(--fs-ease) focus-visible:ring-2 focus-visible:outline-none"
            aria-label="Exit fullscreen (Esc)"
            title="Exit fullscreen (Esc)"
            onclick={() => fullscreen.exit()}
        >
            <Minimize2Icon class="size-5" />
        </button>
    </div>
</div>

<style>
    .stage {
        --fs-pad-x: clamp(2rem, 5.5cqw, 6rem);
        --fs-pad-t: calc(var(--fs-titlebar-h, 0px) + clamp(1rem, 3cqh, 2.5rem));
        --fs-pad-b: clamp(1.25rem, 3.5cqh, 2.5rem);
        --fs-gap: clamp(2.5rem, 6cqw, 7rem);
        /* The switch's own height plus the space above it. */
        --fs-switch-zone: 4.25rem;
        --fs-cover: min(42cqh, 29cqw);
    }

    .stage.centred {
        --fs-cover: min(44cqh, 36cqw, calc(100cqh - 27rem));
    }

    .column {
        top: var(--fs-pad-t);
        bottom: var(--fs-pad-b);
        left: var(--fs-pad-x);
        width: var(--fs-cover);
    }

    .centred .column {
        left: var(--fs-pad-x);
        right: var(--fs-pad-x);
        width: auto;
        align-items: center;
    }

    .pane {
        top: var(--fs-pad-t);
        bottom: calc(var(--fs-pad-b) + var(--fs-switch-zone));
        left: calc(var(--fs-pad-x) + var(--fs-cover) + var(--fs-gap));
        right: var(--fs-pad-x);
    }

    /* The pane's left edge; centred on the switch's 48px row. */
    .offset {
        left: calc(var(--fs-pad-x) + var(--fs-cover) + var(--fs-gap));
        bottom: calc(var(--fs-pad-b) + 6px);
    }

    /* Centre of the pane: halfway between its left edge and the right padding. */
    .switch {
        left: calc((var(--fs-cover) + var(--fs-gap) + 100cqw) / 2);
        bottom: var(--fs-pad-b);
    }

    .centred .switch {
        left: 50%;
        bottom: calc(var(--fs-pad-b) + var(--fs-controls-h) + 0.75rem);
    }

    .exit {
        right: var(--fs-pad-x);
        bottom: calc(var(--fs-pad-b) + 3px);
    }
</style>
