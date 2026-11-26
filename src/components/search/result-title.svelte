<script lang="ts">
    import CoverArt from "$components/cover-art.svelte";
    import { COVER_SIZE } from "$components/playlist/playlist-look";
    import type { Collection } from "$lib/provider-search.svelte";
    import ArrowLeftIcon from "@lucide/svelte/icons/arrow-left";

    /**
     * An opened playlist or artist's title block (refresh S40g; port S12),
     * ported from the lab's `ResultHeader` in the playlist page's design
     * (`playlist/playlist-title.svelte`, whose cover size it shares,
     * `COVER_SIZE`; that block takes a library playlist, with rename, kinds
     * and pickers a result does not have, so this is its own): the cover,
     * round for an artist; on its right the kind label ("Playlist on
     * YouTube"), the name and the meta, on the cover's bottom line.
     *
     * Back (S40g): a quiet link over the cover, "Results for “night”" (or
     * "Search" when nothing was searched, an artist opened from the
     * library), returning to the results with their scroll as they were.
     */
    interface Props {
        collection: Collection;
        meta: string;
        /** The words of the search behind this page ("" for none). */
        query: string;
        onback: () => void;
        /** The block's last line: the docked name waits until it has scrolled out. */
        lastLine?: HTMLElement | null;
        /** What it is, when the provider's own word is not enough ("Artist on YouTube Music", "Album on SoundCloud"). */
        kindLine?: string;
        /** Where Back goes, when it is not the results: the artist page a release was opened from. */
        backTo?: string;
    }

    let { collection, meta, query, onback, lastLine = $bindable(null), kindLine, backTo }: Props = $props();

    const artist = $derived(collection.kind === "artist");
    const service = $derived(collection.provider === "soundcloud" ? "SoundCloud" : "YouTube");
    const backLabel = $derived(backTo ?? (query ? `Results for “${query.trim()}”` : "Search"));
</script>

<button
    type="button"
    class="back"
    onclick={onback}
    title={backTo ? `Back to ${backTo} (Alt+Left)` : "Back to the results (Alt+Left)"}
>
    <ArrowLeftIcon class="back-icon" />
    <span class="truncate">{backLabel}</span>
</button>
<div class="title-row" style:--cover="{COVER_SIZE}px">
    <CoverArt
        seed={`${collection.uploader ?? ""}::${collection.title}`}
        src={collection.thumbnailUrl}
        class="cover {artist ? 'rounded-full' : 'rounded-[10px]'}"
        glyph={false}
    />
    <div class="flex min-w-0 flex-1 flex-col">
        <div class="text-block">
            <span class="kind">{kindLine ?? `${artist ? "Artist" : "Playlist"} on ${service}`}</span>
            <h1 class="name selectable" title={collection.title}>{collection.title}</h1>
            <p class="text-muted-foreground mt-1 truncate text-[13px]" bind:this={lastLine}>{meta}</p>
        </div>
    </div>
</div>

<style>
    /* Over the cover, a quiet link; a spacing below 0 (the raised panel's row, `--head-top`) moves it, never the toolbar. */
    .back {
        display: inline-flex;
        max-width: 100%;
        align-items: center;
        gap: 6px;
        margin: min(var(--head-top, 0px), 0px) 0 12px -6px;
        border-radius: 6px;
        padding: 3px 6px;
        color: var(--muted-foreground);
        font-size: 12px;
        font-weight: 500;
        white-space: nowrap;
        transition:
            background-color 120ms var(--ease-standard),
            color 120ms var(--ease-standard);
    }

    .back:hover {
        background: color-mix(in oklch, var(--foreground) 8%, transparent);
        color: var(--foreground);
    }

    .back:focus-visible {
        outline: none;
        box-shadow: 0 0 0 2px var(--ring);
    }

    .back :global(.back-icon) {
        width: 14px;
        height: 14px;
        flex-shrink: 0;
    }

    /* The playlist page's title row: the cover and the text on one bottom line. */
    .title-row {
        display: flex;
        align-items: flex-end;
        gap: 24px;
    }

    .title-row :global(.cover) {
        width: var(--cover);
        height: var(--cover);
        flex-shrink: 0;
        box-shadow: 0 10px 30px -12px rgb(0 0 0 / 0.55);
    }

    /* As wide as its text, as the playlist title's. */
    .text-block {
        display: flex;
        width: fit-content;
        min-width: 0;
        max-width: 100%;
        flex-direction: column;
    }

    .kind {
        color: var(--muted-foreground);
        font-size: 12px;
        font-weight: 500;
    }

    .name {
        margin-top: 2px;
        overflow: hidden;
        font-size: 36px;
        font-weight: 700;
        line-height: 1.15;
        letter-spacing: -0.02em;
        text-overflow: ellipsis;
        white-space: nowrap;
    }
</style>
