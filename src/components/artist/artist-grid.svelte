<script lang="ts">
    import { catalogCountNoun, formatCount, formatDay, plural } from "$components/search/format";
    import { providerSearch } from "$lib/provider-search.svelte";
    import { releaseLine, type ArtistPage, type CatalogTrack, type Release, type ReleaseFilter } from "$lib/artist-page.svelte";
    import ArtistCard from "./artist-card.svelte";
    import ArtistError from "./artist-error.svelte";
    import ArtistPlaceholder from "./artist-placeholder.svelte";

    /**
     * A grid tab (odd/tasks/artist-page.md S5; the artboard's `gridPanel()`):
     * Releases (Albums on SoundCloud) and Playlists as square cards that open
     * like a playlist (`providerSearch.openRelease`, Back returning here),
     * their corner playing them; Videos (YouTube Music) as 16:9 cards that
     * play the videos from the one clicked. Releases with both albums and
     * singles get the artboard's All / Albums / Singles & EPs pills.
     */
    interface Props {
        page: ArtistPage;
        tab: "releases" | "playlists" | "videos";
    }

    let { page, tab }: Props = $props();

    const GRID = "grid gap-1 px-1 grid-cols-[repeat(auto-fill,minmax(160px,1fr))]";
    const WIDE_GRID = "grid gap-1 px-1 grid-cols-[repeat(auto-fill,minmax(240px,1fr))]";

    const section = $derived(page.section(tab)!);
    const wide = $derived(tab === "videos");
    const releases = $derived<Release[]>(
        tab === "releases" ? page.releaseCards.shown : tab === "playlists" ? (page.playlists.data?.releases ?? []) : [],
    );
    const videos = $derived<CatalogTrack[]>(tab === "videos" ? (page.videos.data?.tracks ?? []) : []);
    const noun = $derived(catalogCountNoun(page.source ?? page.collection.provider));

    const label = $derived.by(() => {
        if (tab === "releases") return "Newest first";
        if (tab === "videos") return plural(videos.length, "video");
        return plural(releases.length, "playlist");
    });

    const pills = $derived<{ value: ReleaseFilter; label: string; count: number }[]>(
        tab === "releases" && page.releaseCards.split
            ? [
                  { value: "all", label: "All", count: page.releaseCards.all.length },
                  { value: "album", label: "Albums", count: page.releaseCards.albums.length },
                  { value: "single", label: "Singles & EPs", count: page.releaseCards.singles.length },
              ]
            : [],
    );

    function videoLine(video: CatalogTrack) {
        const parts = ["Video"];
        if (video.uploadedAt !== null) parts.push(formatDay(video.uploadedAt));
        if (video.viewCount !== null) parts.push(`${formatCount(video.viewCount)} ${noun}`);
        return parts.join(" · ");
    }
</script>

{#if section.status === "error" && !section.data}
    <ArtistError title="Couldn't load this tab" message={section.error ?? ""} onretry={() => page.retryTab(tab)} />
{:else if !section.data}
    <div class="sec-head"><span class="note loading">Loading…</span></div>
    <ArtistPlaceholder kind="cards" count={wide ? 6 : 10} {wide} class={wide ? WIDE_GRID : GRID} />
{:else}
    <div class="sec-head">
        <span class="note">{label}</span>
        <span class="flex-1"></span>
        {#if pills.length > 0}
            <div class="flex gap-1" role="group" aria-label="Show releases">
                {#each pills as pill (pill.value)}
                    <button
                        type="button"
                        class="pill"
                        aria-pressed={page.releaseFilter === pill.value}
                        onclick={() => (page.releaseFilter = pill.value)}
                    >
                        {pill.label}<span class="n"> {pill.count}</span>
                    </button>
                {/each}
            </div>
        {/if}
    </div>

    {#if wide}
        <div class={WIDE_GRID}>
            {#each videos as video, i (video.remoteUrl)}
                <ArtistCard
                    title={video.title}
                    line={videoLine(video)}
                    seed={`${video.channel ?? ""}::${video.title}`}
                    src={video.thumbnailUrl}
                    wide
                    verb="Play"
                    onopen={() => providerSearch.playList(videos, i, page.header.title)}
                />
            {/each}
        </div>
    {:else if releases.length === 0}
        <p class="note">Nothing here.</p>
    {:else}
        <div class={GRID}>
            {#each releases as release (release.id)}
                <ArtistCard
                    title={release.title}
                    line={releaseLine(release)}
                    seed={`${page.header.title}::${release.title}`}
                    src={release.thumbnailUrl}
                    focusKey={release.id}
                    onopen={() => providerSearch.openRelease(release)}
                    onplay={() => providerSearch.playRelease(release)}
                />
            {/each}
        </div>
    {/if}

    {#if section.data.continuation !== null}
        <div class="flex items-center gap-3 px-3 pt-3">
            <button type="button" class="page-button more" disabled={section.more} onclick={() => page.loadMore(tab)}>
                {section.more ? "Loading…" : "Show more"}
            </button>
            {#if section.error}
                <span class="text-muted-foreground text-xs">Couldn't load more: {section.error}</span>
            {/if}
        </div>
    {/if}
{/if}

<style>
    .sec-head {
        display: flex;
        min-height: 32px;
        align-items: center;
        gap: 12px;
        padding: 0 12px 8px;
    }

    .note {
        padding: 4px 0;
        color: var(--muted-foreground);
        font-size: 12px;
        white-space: nowrap;
    }

    p.note {
        padding: 12px;
    }

    .loading::before {
        content: "";
        display: inline-block;
        width: 6px;
        height: 6px;
        margin-right: 6px;
        border-radius: 50%;
        background: currentColor;
        vertical-align: middle;
        animation: pulse 1.4s ease-in-out infinite;
    }

    @keyframes pulse {
        50% {
            opacity: 0.4;
        }
    }

    /* A filter of the tab's own: the toolbar's fill, a step more when on (never the solid colour). */
    .pill {
        height: var(--lib-control);
        border-radius: 999px;
        padding: 0 10px;
        color: var(--muted-foreground);
        font-size: 12px;
        font-weight: 500;
        transition:
            background-color 120ms var(--ease-standard),
            color 120ms var(--ease-standard);
    }

    .pill:hover {
        background: var(--lib-fill);
        color: var(--foreground);
    }

    .pill[aria-pressed="true"] {
        background: var(--lib-fill-open);
        color: var(--foreground);
    }

    .pill:focus-visible,
    .more:focus-visible {
        outline: none;
        box-shadow: 0 0 0 2px var(--ring);
    }

    .n {
        font-variant-numeric: tabular-nums;
        opacity: 0.7;
    }

    .more:disabled {
        opacity: 0.6;
    }

    @media (prefers-reduced-motion: reduce) {
        .loading::before {
            animation: none;
        }
    }
</style>
