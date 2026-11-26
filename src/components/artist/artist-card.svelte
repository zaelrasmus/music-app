<script lang="ts">
    import CoverArt from "$components/cover-art.svelte";
    import PlayIcon from "@lucide/svelte/icons/play";

    /**
     * A release, playlist or video on the artist page (the artboard's
     * `.card`), from `collection-row.svelte`'s parts: the cover, the name
     * over what it is, and the whole card one control that opens it (a
     * page, for a release; a video plays). A release's corner plays it
     * without opening it (`onplay`), on hover or focus.
     *
     * `focusKey` marks it so Back from the page it opened can focus it again.
     */
    interface Props {
        title: string;
        /** What it is: "Album · 2022", "Video · 4.1M views". */
        line: string;
        seed: string;
        src: string | null;
        /** A 16:9 frame (a video, a YouTube upload) rather than square art. */
        wide?: boolean;
        /** The overview's latest release or upload: a larger name. */
        feature?: boolean;
        focusKey?: string;
        /** What opening it does, for its accessible name ("Play" for a video). */
        verb?: string;
        onopen: () => void;
        onplay?: () => void;
    }

    let { title, line, seed, src, wide = false, feature = false, focusKey, verb, onopen, onplay }: Props = $props();
</script>

<div class="card" class:wide class:feature>
    <div class="art-box">
        <CoverArt {seed} {src} class="art" glyph={false} />
    </div>
    <button
        type="button"
        class="open"
        data-focus-key={focusKey}
        aria-label="{verb ? `${verb} ` : ''}{title}, {line}"
        onclick={onopen}
    >
        <span class="t" title={title}>{title}</span>
        <span class="s">{line}</span>
    </button>
    {#if onplay}
        <button type="button" class="play-dot" aria-label="Play {title}" title="Play {title}" onclick={onplay}>
            <PlayIcon class="size-4 fill-current" />
        </button>
    {/if}
</div>

<style>
    .card {
        container-type: inline-size;
        position: relative;
        display: flex;
        min-width: 0;
        flex-direction: column;
        gap: 8px;
        border-radius: 10px;
        padding: 8px;
        transition: background-color 120ms var(--ease-standard);
    }

    .card:hover,
    .card:focus-within {
        background: color-mix(in oklch, var(--fill-ink) calc(6% * var(--fill-boost)), transparent);
    }

    .card:has(.open:focus-visible) {
        box-shadow: inset 0 0 0 2px var(--ring);
    }

    .art-box {
        position: relative;
        aspect-ratio: 1;
        overflow: hidden;
        border-radius: 8px;
        box-shadow: 0 8px 24px -14px rgb(0 0 0 / 0.7);
    }

    .wide .art-box {
        aspect-ratio: 16 / 9;
    }

    .art-box :global(.art) {
        width: 100%;
        height: 100%;
    }

    .open {
        display: flex;
        min-width: 0;
        flex-direction: column;
        gap: 3px;
        text-align: left;
    }

    /* The whole card is the button's target. */
    .open::after {
        content: "";
        position: absolute;
        inset: 0;
        border-radius: 10px;
    }

    .open:focus-visible {
        outline: none;
    }

    .t,
    .s {
        overflow: hidden;
        text-overflow: ellipsis;
        white-space: nowrap;
    }

    .t {
        font-size: 13px;
        font-weight: 500;
        line-height: 1.25;
    }

    .feature .t {
        font-size: 15px;
        font-weight: 600;
    }

    .s {
        color: var(--muted-foreground);
        font-size: 11px;
        line-height: 1.25;
    }

    /* Over the art's corner, the card's own width (cqw) placing it. */
    .play-dot {
        position: absolute;
        z-index: 1;
        top: calc(8px + 100cqw - 44px);
        right: 16px;
        display: grid;
        width: 36px;
        height: 36px;
        place-items: center;
        border-radius: 50%;
        background: var(--primary);
        color: var(--primary-foreground);
        box-shadow: 0 6px 16px -6px rgb(0 0 0 / 0.6);
        opacity: 0;
        transform: translateY(4px);
        transition:
            opacity 150ms var(--ease-standard),
            transform 150ms var(--ease-standard);
    }

    .wide .play-dot {
        top: calc(8px + 100cqw * 9 / 16 - 44px);
    }

    .card:hover .play-dot,
    .card:focus-within .play-dot {
        opacity: 1;
        transform: none;
    }

    .play-dot:focus-visible {
        outline: 2px solid var(--ring);
        outline-offset: 2px;
    }

    @media (prefers-reduced-motion: reduce) {
        .play-dot {
            transition-duration: 1ms;
        }
    }
</style>
