<script lang="ts">
    import { openUrl } from "@tauri-apps/plugin-opener";
    import { toast } from "svelte-sonner";
    import CoverArt from "$components/cover-art.svelte";
    import PlayingBars from "$components/playing-bars.svelte";
    import { adaptive } from "$lib/adaptive.svelte";
    import TrackMenu from "$components/track-menu.svelte";
    import * as DropdownMenu from "$components/ui/dropdown-menu";
    import { player } from "$lib/player.svelte";
    import { providerSearch, type SearchResult } from "$lib/provider-search.svelte";
    import { countNoun, formatCount, formatDuration, providerName } from "./format";
    import CheckIcon from "@lucide/svelte/icons/check";
    import ExternalLinkIcon from "@lucide/svelte/icons/external-link";
    import LoaderIcon from "@lucide/svelte/icons/loader-circle";
    import PlayIcon from "@lucide/svelte/icons/play";
    import PlusIcon from "@lucide/svelte/icons/plus";
    import UserIcon from "@lucide/svelte/icons/user";

    /**
     * One song result (refresh S40f; port S12), ported from the lab's
     * `SearchRow`, in the library row's look (`track-row.svelte` takes a
     * library `Track`, with no room for a source, a count or a preview): the
     * cover is the play control (the overlay on hover), title over the source
     * mark and the artist, then the count, "+" and one end slot holding the
     * duration at rest and ⋯ on hover.
     *
     * - The source mark ("YTM", "YT", "SC") says the row streams, not yours.
     * - Views or plays, as the core sends them (`viewCount`); an empty cell
     *   when it does not, so the columns hold.
     * - "30s preview" where the core says SoundCloud serves only a snippet
     *   (`preview`, from its `SNIP` policy; never guessed from the length).
     * - "Live" in the duration's place for a live stream.
     * - "+" files it in the library (the one gesture that does, S40j), a ✓
     *   that stays once it is in (`providerSearch.isFiled`, asked of the core).
     * - ⋯ is the app's track menu (Play next, Add to queue, Add to playlist,
     *   Add to library, Measure loudness: the result is saved as a track
     *   first), plus Go to artist and Open on <service>.
     *
     * The row playing is marked as a library row is, when this session saved
     * it (`providerSearch.trackIdOf`); clicking it then pauses or resumes.
     */
    interface Props {
        result: SearchResult;
        /** "YTM", "YT" or "SC". */
        mark: string;
        /** A 16:9 video frame rather than square art (a plain YouTube search). */
        wide?: boolean;
        /**
         * One more cell before the count, where the list has the room: the
         * release a song is on, or the day it was uploaded (the artist page,
         * a YT Music search). Left off, the row has no such column.
         */
        cell?: string | null;
        /** What the count counts, when the provider's word is not the one (YouTube Music counts plays). */
        noun?: string;
        onplay: () => void;
    }

    let { result, mark, wide = false, cell, noun, onplay }: Props = $props();

    const counted = $derived(noun ?? countNoun(result.provider));

    let menuOpen = $state(false);

    const busy = $derived(providerSearch.saving === result.remoteId);
    const filed = $derived(providerSearch.isFiled(result));
    const trackId = $derived(providerSearch.trackIdOf(result));
    const current = $derived(trackId !== null && player.isCurrent(trackId));
    const playing = $derived(current && player.state === "playing");
    const duration = $derived(formatDuration(result.durationSecs));
    const service = $derived(providerName(result.provider));
    /** Whether Go to artist leads anywhere: a page, or several credits to choose from. */
    const followable = $derived(
        result.channelUrl !== null || result.artists.length > 1 || result.collaboration,
    );
    const artist = $derived(
        result.channel ?? (result.provider === "soundcloud" ? "Unknown uploader" : "Unknown channel"),
    );

    function play() {
        if (current) void player.togglePlayPause();
        else onplay();
    }

    async function openOn() {
        try {
            await openUrl(result.remoteUrl);
        } catch (e) {
            toast.error(String(e));
        }
    }
</script>

<div class="row" class:current class:menu-open={menuOpen}>
    <button
        type="button"
        class="main"
        aria-label={playing ? `Pause ${result.title}` : `Play ${result.title}`}
        title="{result.title}: streams from {service}"
        disabled={busy}
        onclick={play}
    >
        <span class="cover-box" class:wide>
            <CoverArt
                seed={`${result.channel ?? ""}::${result.title}`}
                src={result.thumbnailUrl}
                class="cover-art"
                glyph={false}
            />
            {#if busy}
                <span class="overlay shown" aria-hidden="true"><LoaderIcon class="play-icon animate-spin" /></span>
            {:else if current}
                <span class="overlay shown" aria-hidden="true"><PlayingBars animate={playing} accent={adaptive.accents} /></span>
            {:else}
                <span class="overlay" aria-hidden="true"><PlayIcon class="play-icon fill-current" /></span>
            {/if}
        </span>
        <span class="text">
            <!-- Full title as its tooltip: the tail is often what tells an edit from the original. -->
            <span class="title selectable" title={result.title}>{result.title}</span>
            <span class="byline">
                <span class="mark" aria-label={service}>{mark}</span>
                <span class="artist">{artist}</span>
                {#if result.preview}
                    <!-- Worth saying before the click: this plays fine, it just stops at 0:30. -->
                    <span
                        class="preview"
                        title="A 30-second snippet: SoundCloud plays only this much of a Go+ upload. Another upload of the same song may be full length."
                    >
                        30s preview
                    </span>
                {/if}
            </span>
        </span>
    </button>

    {#if cell !== undefined}
        <span class="cell" title={cell ?? undefined}>{cell ?? ""}</span>
    {/if}

    <span
        class="plays"
        title={result.viewCount === null ? undefined : `${result.viewCount.toLocaleString("en")} ${counted}`}
    >
        {#if result.viewCount !== null}
            {formatCount(result.viewCount)} {counted}
        {/if}
    </span>

    <span class="add-slot">
        {#if filed}
            <span class="filed" title="In your library" aria-label="{result.title} is in your library">
                <CheckIcon class="add-icon" />
            </span>
        {:else}
            <button
                type="button"
                class="add"
                class:shown={busy}
                aria-label="Add {result.title} to your library"
                title="Add to your library. Playing a song does not add it."
                disabled={busy}
                onclick={() => providerSearch.addToLibrary(result)}
            >
                <PlusIcon class="add-icon" />
            </button>
        {/if}
    </span>

    <!-- One slot, two things: the duration at rest, ⋯ on hover (as a library row). -->
    <span class="end">
        {#if result.isLive}
            <span class="duration live">Live</span>
        {:else}
            <span class="duration">{duration ?? ""}</span>
        {/if}
        <span class="more">
            <!-- Saved as a track first: the queue and playlists hold track ids, and a result is not a track yet. -->
            <TrackMenu
                bind:open={menuOpen}
                resolveTrackId={() => providerSearch.saveResult(result)}
                label="More for {result.title}"
            >
                {#snippet extra()}
                    {#if followable}
                        <DropdownMenu.Item onSelect={() => providerSearch.chooseArtistOf(result)}>
                            <UserIcon />
                            <span class="truncate">Go to {artist}</span>
                        </DropdownMenu.Item>
                    {/if}
                    <DropdownMenu.Item onSelect={openOn}>
                        <ExternalLinkIcon />
                        Open on {service}
                    </DropdownMenu.Item>
                {/snippet}
            </TrackMenu>
        </span>
    </span>
</div>

<style>
    .row {
        container: search-row / inline-size;
        position: relative;
        display: flex;
        align-items: center;
        gap: 12px;
        border-radius: 8px;
        padding: 0 16px 0 12px;
        transition: background-color 120ms var(--ease-standard);
    }

    .row:hover,
    .row.menu-open {
        background: color-mix(in oklch, var(--fill-ink) calc(4% * var(--fill-boost)), transparent);
    }

    .row.current {
        background: color-mix(in oklch, var(--fill-ink) calc(5.5% * var(--fill-boost)), transparent);
    }

    .row:has(.main:focus-visible),
    .row:has(.add:focus-visible) {
        box-shadow: 0 0 0 2px var(--ring);
    }

    .main {
        display: flex;
        min-width: 0;
        flex: 1;
        align-items: center;
        gap: 12px;
        padding-block: 12px;
        text-align: left;
    }

    .main:focus-visible {
        outline: none;
    }

    .cover-box {
        position: relative;
        width: 40px;
        height: 40px;
        flex-shrink: 0;
    }

    .cover-box.wide {
        width: 71px;
    }

    .cover-box :global(.cover-art) {
        width: 100%;
        height: 100%;
        border-radius: 6px;
    }

    .overlay {
        position: absolute;
        inset: 0;
        display: grid;
        place-items: center;
        border-radius: 6px;
        background: rgb(0 0 0 / 0.55);
        color: white;
        opacity: 0;
        transition: opacity 120ms var(--ease-standard);
    }

    .overlay.shown,
    .row:hover .overlay,
    .row:has(.main:focus-visible) .overlay {
        opacity: 1;
    }

    .overlay :global(.play-icon) {
        width: 16px;
        height: 16px;
    }

    .text {
        display: flex;
        min-width: 0;
        flex: 1;
        flex-direction: column;
        gap: 3px;
    }

    .title {
        overflow: hidden;
        font-size: 13px;
        line-height: 1.25;
        text-overflow: ellipsis;
        white-space: nowrap;
    }

    .current .title {
        font-weight: 500;
    }

    .byline {
        display: flex;
        min-width: 0;
        align-items: center;
        gap: 6px;
        color: var(--muted-foreground);
        font-size: 11px;
        line-height: 1.25;
    }

    .artist {
        overflow: hidden;
        text-overflow: ellipsis;
        white-space: nowrap;
    }

    /* The source mark: letters, monochrome, a hairline box. */
    .mark {
        flex-shrink: 0;
        padding: 0 4px;
        border: 1px solid color-mix(in oklab, var(--foreground) 22%, transparent);
        border-radius: 3px;
        font-size: 9px;
        font-weight: 600;
        line-height: 13px;
        letter-spacing: 0.04em;
    }

    .preview {
        flex-shrink: 0;
        padding: 0 6px;
        border-radius: 999px;
        background: color-mix(in oklch, var(--foreground) 8%, transparent);
        font-size: 10px;
        line-height: 15px;
    }

    /* The release or the upload day, in the count's type; the first to go when the row narrows. */
    .cell {
        width: 168px;
        flex-shrink: 0;
        overflow: hidden;
        color: var(--muted-foreground);
        font-size: 12px;
        font-variant-numeric: tabular-nums;
        text-overflow: ellipsis;
        white-space: nowrap;
    }

    .plays {
        width: 7rem;
        flex-shrink: 0;
        overflow: hidden;
        color: var(--muted-foreground);
        font-size: 12px;
        font-variant-numeric: tabular-nums;
        text-align: right;
        text-overflow: ellipsis;
        white-space: nowrap;
    }

    .add-slot {
        display: grid;
        width: 32px;
        height: 32px;
        flex-shrink: 0;
        place-items: center;
    }

    .add,
    .filed {
        display: grid;
        width: 32px;
        height: 32px;
        place-items: center;
        border-radius: 6px;
        color: var(--muted-foreground);
    }

    .add {
        opacity: 0;
        transition:
            opacity 120ms var(--ease-standard),
            background-color 120ms var(--ease-standard),
            color 120ms var(--ease-standard);
    }

    .row:hover .add,
    .add.shown,
    .add:focus-visible {
        opacity: 1;
    }

    .add:hover {
        background: var(--accent);
        color: var(--foreground);
    }

    .add:focus-visible {
        outline: none;
    }

    .filed {
        color: var(--foreground);
    }

    .add-slot :global(.add-icon) {
        width: 16px;
        height: 16px;
    }

    .end {
        position: relative;
        display: grid;
        width: 48px;
        height: 32px;
        flex-shrink: 0;
        align-items: center;
        justify-items: end;
    }

    .duration,
    .more {
        grid-area: 1 / 1;
    }

    .duration {
        padding-right: 8px;
        color: var(--muted-foreground);
        font-size: 12px;
        font-variant-numeric: tabular-nums;
        transition: opacity 120ms var(--ease-standard);
    }

    .duration.live {
        color: var(--destructive);
        font-weight: 600;
        letter-spacing: 0.02em;
    }

    .more {
        opacity: 0;
        transition: opacity 120ms var(--ease-standard);
    }

    .row:hover .more,
    .row:focus-within .more,
    .row.menu-open .more {
        opacity: 1;
    }

    .row:hover .duration,
    .row:focus-within .duration,
    .row.menu-open .duration {
        opacity: 0;
    }

    @container search-row (max-width: 680px) {
        .cell {
            display: none;
        }
    }

    @container search-row (max-width: 520px) {
        .plays {
            display: none;
        }
    }
</style>
