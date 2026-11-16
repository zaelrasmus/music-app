<script lang="ts">
    import PlayingBars from "$components/playing-bars.svelte";
    import { adaptive } from "$lib/adaptive.svelte";
    import { reducedMotion } from "$lib/fullscreen/motion.svelte";
    import PauseIcon from "@lucide/svelte/icons/pause";
    import PlayIcon from "@lucide/svelte/icons/play";

    /**
     * A playlist's play control on its cover (refresh S38b, c), ported from
     * the lab's `CoverPlay`: plays it from the top without opening it, with
     * the playlist as the player's context, so the sidebar and this index
     * both mark it. Hidden until the card or row is under the pointer or
     * holds focus (the parent shows it, `.cover-play`); the playlist playing
     * shows the playing bars in its place at rest (the app's CSS bars, still
     * while paused or under reduced motion), and under the pointer turns into Pause / Resume. An
     * empty playlist has nothing to play: no control.
     *
     * Not in the tab order: the card's own button takes Space for play
     * (S38e), so a second stop per card would only lengthen Tab.
     */
    interface Props {
        name: string;
        count: number;
        /** This playlist started what is playing. */
        from: boolean;
        /** And it is playing, not paused. */
        playing: boolean;
        /** "grid": a round 40px button on the cover's corner; "list": over the 40px cover, as a track row's. */
        variant: "grid" | "list";
        onplay: () => void;
    }

    let { name, count, from, playing, variant, onplay }: Props = $props();
</script>

{#if count > 0}
    {#if from}
        <span class={variant === "grid" ? "bars-badge" : "bars-cover"} aria-hidden="true">
            <PlayingBars animate={playing && !reducedMotion.current} accent={adaptive.accents} />
        </span>
    {/if}
    <button
        type="button"
        tabindex="-1"
        class="cover-play {variant}"
        aria-label={playing ? `Pause ${name}` : from ? `Resume ${name}` : `Play ${name}`}
        title={playing ? "Pause" : "Play"}
        onclick={(e) => {
            e.stopPropagation();
            onplay();
        }}
    >
        {#if playing}
            <PauseIcon class="size-4 fill-current" />
        {:else}
            <PlayIcon class="size-4 fill-current" />
        {/if}
    </button>
{/if}

<style>
    /* Grid: the app's white primary, round, on the cover's bottom-right corner. */
    .cover-play.grid {
        position: absolute;
        right: 8px;
        bottom: 8px;
        display: grid;
        width: 40px;
        height: 40px;
        place-items: center;
        border-radius: 999px;
        background: var(--primary);
        color: var(--primary-foreground);
        box-shadow: 0 6px 16px -6px rgb(0 0 0 / 0.6);
        opacity: 0;
        translate: 0 6px;
        transition:
            opacity 140ms var(--ease-standard),
            translate 140ms var(--ease-standard),
            scale 120ms var(--ease-standard);
    }

    .cover-play.grid:hover {
        scale: 1.06;
    }

    /* The playing playlist's bars at rest, where Play appears. */
    .bars-badge {
        position: absolute;
        right: 8px;
        bottom: 8px;
        display: grid;
        width: 40px;
        height: 40px;
        place-items: center;
        border-radius: 999px;
        background: rgb(0 0 0 / 0.6);
        color: #fff;
        transition: opacity 140ms var(--ease-standard);
    }

    /* List: the track row's overlay, the whole 40px cover. */
    .cover-play.list,
    .bars-cover {
        position: absolute;
        inset: 0;
        display: grid;
        place-items: center;
        border-radius: 6px;
        background: rgb(0 0 0 / 0.55);
        color: #fff;
    }

    .cover-play.list {
        opacity: 0;
        transition: opacity 120ms var(--ease-standard);
    }

    .cover-play:focus-visible {
        outline: none;
        box-shadow: 0 0 0 2px var(--ring);
    }

    @media (prefers-reduced-motion: reduce) {
        .cover-play.grid {
            translate: none;
            transition-duration: 1ms;
        }
    }
</style>
