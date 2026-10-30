<script lang="ts">
    import { tick } from "svelte";
    import { cubicIn, cubicOut } from "svelte/easing";
    import WindowControls from "$components/window-controls.svelte";
    import Stage from "$components/fullscreen/stage.svelte";
    import { fullscreen, MODES } from "$lib/fullscreen/fullscreen.svelte";
    import { Idle, reducedMotion } from "$lib/fullscreen/motion.svelte";
    import { useNowPlaying } from "$lib/fullscreen/now-playing.svelte";
    import { lyricsStore } from "$lib/lyrics.svelte";
    import { player } from "$lib/player.svelte";

    /*
     * The fullscreen player's shell. It covers the whole window -- the rail,
     * the view and the player bar -- and draws its own drag strip and window
     * controls along the top, so the window stays movable and closable.
     *
     * The shell owns what behaves the same whatever the look:
     * - Enter and leave: F toggles from anywhere outside a text field, Esc
     *   leaves. Focus goes back to whatever opened it.
     * - Modes: 1 / 2 / 3, or L / Q / V.
     * - Playback: Space plays or pauses, Left / Right seek 5 s (Shift: 15 s),
     *   Up / Down change the volume, M mutes, N / P next and previous,
     *   [ / ] nudge the lyrics in lyrics mode.
     * - Idle: after 2.6 s without input the pointer hides and `idle` turns
     *   true; the view decides what else fades.
     * - Lyrics: loaded and clocked while open, through the app's lyrics store,
     *   so the panel and this share one answer and one offset.
     *
     * Ported from the design lab (`design/src/screens/fullscreen/FullscreenPlayer.svelte`).
     */

    const idle = new Idle();
    const now = useNowPlaying();

    let root = $state<HTMLElement | null>(null);
    /** Focus goes back here on leave (the button that opened it). */
    let opener: HTMLElement | null = null;

    $effect(() => {
        if (!fullscreen.open) {
            idle.stop();
            return;
        }
        opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
        idle.poke();
        tick().then(() => root?.focus({ preventScroll: true }));
        return () => {
            const back = opener;
            opener = null;
            // After the shell behind stops being inert, or focus has nowhere to land.
            tick().then(() => back?.focus({ preventScroll: true }));
        };
    });

    /*
     * The lyrics store's clock only runs while something shows lyrics. The
     * panel may still want it after this closes, so it is left running then.
     */
    $effect(() => {
        if (!fullscreen.open) return;
        lyricsStore.startClock();
        return () => {
            if (!lyricsStore.open) lyricsStore.stopClock();
        };
    });

    /*
     * With the panel closed the layout clears the lyrics on every track
     * change ("idle"), so idle while open means: fetch them for this track.
     */
    $effect(() => {
        if (!fullscreen.open) return;
        const id = player.trackId;
        if (id !== null && lyricsStore.status === "idle") void lyricsStore.load(id);
    });

    function ignored(event: KeyboardEvent): boolean {
        if (event.ctrlKey || event.metaKey || event.altKey) return true;
        const target = event.target as HTMLElement | null;
        return Boolean(target?.closest("input, textarea, select, [contenteditable]"));
    }

    function seekBy(secs: number) {
        const total = now.track?.durationSecs ?? 0;
        if (total <= 0 || player.trackId === null || player.state === "stopped") return;
        void player.commitScrub(Math.min(Math.max(player.positionSecs + secs, 0), total));
    }

    function volumeBy(step: number) {
        const from = player.muted ? 0 : player.volume;
        void player.setVolume(Math.min(Math.max(from + step, 0), 1));
    }

    function onkeydown(event: KeyboardEvent) {
        // A focused slider or tablist already used the key.
        if (event.defaultPrevented || ignored(event)) return;
        const key = event.key.toLowerCase();

        if (!fullscreen.open) {
            if (key === "f" && player.trackId !== null) {
                event.preventDefault();
                fullscreen.claim(event);
                fullscreen.enter();
            }
            return;
        }

        idle.poke(event);
        const onButton = (event.target as HTMLElement | null)?.closest("button, [role='slider'], a");
        let handled = true;
        if (key === "escape" || key === "f") fullscreen.exit();
        else if (key === "1" || key === "2" || key === "3") fullscreen.mode = MODES[Number(key) - 1];
        else if (key === "l") fullscreen.mode = "lyrics";
        else if (key === "q") fullscreen.mode = "queue";
        else if (key === "v") fullscreen.mode = "visualizer";
        // Space and arrows belong to a focused button or slider first.
        else if (key === " " && !onButton) void player.togglePlayPause();
        else if (key === "arrowleft" && !onButton) seekBy(event.shiftKey ? -15 : -5);
        else if (key === "arrowright" && !onButton) seekBy(event.shiftKey ? 15 : 5);
        else if (key === "arrowup" && !onButton) volumeBy(0.05);
        else if (key === "arrowdown" && !onButton) volumeBy(-0.05);
        else if (key === "m") void player.toggleMute();
        else if (key === "n") void player.next();
        else if (key === "p") void player.previous();
        else if ((key === "[" || key === "]") && fullscreen.mode === "lyrics" && lyricsStore.synced)
            void lyricsStore.nudge(key === "[" ? 1 : -1);
        else handled = false;
        if (handled) {
            event.preventDefault();
            fullscreen.claim(event);
        }
    }

    /** Grows out of the window while fading in; only fades when motion is reduced. */
    function enter(_node: Element) {
        const still = reducedMotion.current;
        return {
            duration: 320,
            easing: cubicOut,
            css: (t: number) => (still ? `opacity: ${t}` : `opacity: ${t}; transform: scale(${0.97 + 0.03 * t})`),
        };
    }

    function leave(_node: Element) {
        const still = reducedMotion.current;
        return {
            duration: 200,
            easing: cubicIn,
            css: (t: number) => (still ? `opacity: ${t}` : `opacity: ${t}; transform: scale(${0.985 + 0.015 * t})`),
        };
    }
</script>

<svelte:window {onkeydown} />

{#if fullscreen.open}
    <!--
      `dark` pins the dark tokens: the backdrop is a dark tint of the cover in
      either theme, and light text is what stays readable over it.
    -->
    <div
        bind:this={root}
        class="fs-root dark absolute inset-0 z-40 overflow-hidden text-foreground outline-none"
        class:cursor-none={idle.idle}
        role="dialog"
        aria-modal="true"
        aria-label="Now playing"
        tabindex="-1"
        data-idle={idle.idle}
        onpointermove={idle.poke}
        onpointerdown={idle.poke}
        onwheel={idle.poke}
        in:enter
        out:leave
    >
        <Stage idle={idle.idle} track={now.track} />

        <!-- The window's own strip: drag anywhere along it, controls on the right. -->
        <div class="absolute inset-x-0 top-0 z-30 flex h-(--fs-titlebar-h)">
            <div data-tauri-drag-region class="h-full flex-1"></div>
            <div data-keep-awake>
                <WindowControls />
            </div>
        </div>
    </div>
{/if}

<style>
    .fs-root {
        --fs-titlebar-h: 2.25rem;
        --fs-control: 110ms;
        --fs-quick: 150ms;
        --fs-base: 200ms;
        --fs-slow: 320ms;
        --fs-ease: cubic-bezier(0.2, 0, 0, 1);
        --fs-ease-emph: cubic-bezier(0.05, 0.7, 0.1, 1);
    }
</style>
