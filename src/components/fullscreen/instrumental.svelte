<script lang="ts">
    import AudioLinesIcon from "@lucide/svelte/icons/audio-lines";
    import { fullscreen } from "$lib/fullscreen/fullscreen.svelte";
    import { reducedMotion } from "$lib/fullscreen/motion.svelte";
    import { player } from "$lib/player.svelte";

    /**
     * Lyrics pane for a track without words: seven bars, a heading, one line
     * of copy and a way into the visualizer.
     *
     * In the lab the bars follow the analyser. Here the audio feed runs only
     * while the visualizer is on screen, so they breathe on their own while
     * the music plays and rest when it stops (or when motion is reduced).
     */
    const BARS = 7;
    const moving = $derived(player.state === "playing" && !reducedMotion.current);
</script>

<div class="flex h-full flex-col items-center justify-center text-center">
    <div class="flex h-24 items-center gap-2" aria-hidden="true" data-moving={moving}>
        {#each Array.from({ length: BARS }, (_, i) => i) as i (i)}
            <span class="bar bg-foreground/85 block w-2.5 rounded-full" style:--i={i}></span>
        {/each}
    </div>
    <h3 class="mt-8 text-3xl font-bold tracking-tight">Instrumental</h3>
    <p class="text-muted-foreground mt-2 max-w-sm text-base">
        No words in this one. Just listen, or let the visualizer draw it.
    </p>
    <button
        type="button"
        class="border-foreground/15 bg-foreground/8 hover:bg-foreground/14 focus-visible:ring-ring mt-7 inline-flex h-10 items-center gap-2 rounded-full border px-4 text-sm font-medium transition-colors duration-(--fs-quick) ease-(--fs-ease) focus-visible:ring-2 focus-visible:outline-none"
        onclick={() => (fullscreen.mode = "visualizer")}
    >
        <AudioLinesIcon class="size-4" />
        Open the visualizer
        <kbd
            class="border-foreground/15 text-muted-foreground grid min-w-5 place-items-center rounded border px-1 font-sans text-[11px]"
            >3</kbd
        >
    </button>
</div>

<style>
    /* Height, not scaleY: the pills keep their round ends. */
    .bar {
        height: 16%;
        transition: height var(--fs-slow) var(--fs-ease);
    }

    [data-moving="true"] .bar {
        animation: rise 1.6s ease-in-out infinite alternate;
        /* Each bar its own phase and reach, so the row never moves in step. */
        animation-delay: calc(var(--i) * -0.37s);
        animation-duration: calc(1.1s + var(--i) * 0.13s);
    }

    @keyframes rise {
        from {
            height: 18%;
        }
        to {
            height: 72%;
        }
    }
</style>
