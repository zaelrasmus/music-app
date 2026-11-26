<script lang="ts">
    import CoverArt from "$components/cover-art.svelte";
    import type { Collection } from "$lib/provider-search.svelte";
    import { followerNoun, formatCount, songs } from "$components/search/format";
    import ChevronRightIcon from "@lucide/svelte/icons/chevron-right";

    interface Props {
        collection: Collection;
        onopen: () => void;
    }

    let { collection, onopen }: Props = $props();

    /**
     * A playlist or artist result (refresh S40f; port S12), ported from the
     * lab's `CollectionRow`, in the Playlists index's list look: cover, name
     * over what it is, then a detail cell and the count, and a chevron on
     * hover saying it opens (a page, not a play).
     *
     * An artist's picture is a face or a logo and reads as round; a
     * playlist's is cover art and reads as a card. Using one shape for both
     * would leave the two lists looking identical while meaning different
     * things. The second line is never empty: a row with a blank second line
     * looks broken rather than sparse, and the kind is always true.
     *
     * Only what the core sends: followers or subscribers for an artist, the
     * song count when the search reports it. A playlist's total length is
     * not in a search answer, so its cell stays empty rather than guessed.
     */
    const artist = $derived(collection.kind === "artist");

    const what = $derived(
        artist ? "Artist" : collection.uploader ? `Playlist · ${collection.uploader}` : "Playlist",
    );

    /** Never shown as zero: a missing count is not an empty artist. */
    const followers = $derived(
        artist && collection.followerCount
            ? `${formatCount(collection.followerCount)} ${followerNoun(collection.provider)}`
            : "",
    );

    const count = $derived(collection.itemCount === null ? "" : songs(collection.itemCount));
</script>

<!-- The query's container: a box cannot query its own width. -->
<div class="row-box">
    <button
        type="button"
        class="row"
        onclick={onopen}
        aria-label={[collection.title, what, count].filter(Boolean).join(", ")}
    >
        <CoverArt
            seed={`${collection.uploader ?? ""}::${collection.title}`}
            src={collection.thumbnailUrl}
            class="size-10 {artist ? 'rounded-full' : 'rounded-md'}"
            glyph={false}
        />
        <span class="name-cell">
            <span class="name" title={collection.title}>{collection.title}</span>
            <span class="what">{what}</span>
        </span>
        <span class="cell">{followers}</span>
        <span class="cell count">{count}</span>
        <ChevronRightIcon class="chevron" />
    </button>
</div>

<style>
    .row-box {
        container: collection-row / inline-size;
    }

    .row {
        display: grid;
        width: 100%;
        grid-template-columns: 40px minmax(0, 1fr) 128px 80px 16px;
        align-items: center;
        column-gap: 12px;
        border-radius: 8px;
        padding: 8px 16px 8px 12px;
        text-align: left;
        transition: background-color 120ms var(--ease-standard);
    }

    .row:hover {
        background: color-mix(in oklch, var(--fill-ink) calc(4% * var(--fill-boost)), transparent);
    }

    .row:focus-visible {
        outline: none;
        box-shadow: inset 0 0 0 2px var(--ring);
    }

    .name-cell {
        display: flex;
        min-width: 0;
        flex-direction: column;
        gap: 3px;
    }

    .name,
    .what,
    .cell {
        overflow: hidden;
        text-overflow: ellipsis;
        white-space: nowrap;
    }

    .name {
        font-size: 13px;
        line-height: 1.25;
    }

    .what {
        color: var(--muted-foreground);
        font-size: 11px;
        line-height: 1.25;
    }

    .cell {
        color: var(--muted-foreground);
        font-size: 12px;
        font-variant-numeric: tabular-nums;
        text-align: right;
    }

    .row :global(.chevron) {
        width: 16px;
        height: 16px;
        color: var(--muted-foreground);
        opacity: 0;
        transition: opacity 120ms var(--ease-standard);
    }

    .row:hover :global(.chevron),
    .row:focus-visible :global(.chevron) {
        opacity: 1;
    }

    @container collection-row (max-width: 480px) {
        .row {
            grid-template-columns: 40px minmax(0, 1fr) 80px 16px;
        }

        .cell:not(.count) {
            display: none;
        }
    }
</style>
