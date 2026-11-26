<script lang="ts">
    import CoverArt from "$components/cover-art.svelte";
    import LibraryFilter from "$components/library/library-filter.svelte";
    import VirtualList from "$components/virtual-list.svelte";
    import { plural } from "$components/search/format";
    import { ROW_HEIGHT } from "$lib/virtual.svelte";
    import { providerSearch } from "$lib/provider-search.svelte";
    import {
        basisLabel,
        releaseKindLabel,
        songNoun,
        type ArtistPage,
        type CatalogTrack,
        type ReleaseGroup,
    } from "$lib/artist-page.svelte";
    import ChevronRightIcon from "@lucide/svelte/icons/chevron-right";
    import PlayIcon from "@lucide/svelte/icons/play";
    import ArtistError from "./artist-error.svelte";
    import ArtistPlaceholder from "./artist-placeholder.svelte";
    import ArtistSong from "./artist-song.svelte";
    import SortMenu from "./sort-menu.svelte";

    /**
     * The Songs tab (Tracks on SoundCloud, Uploads on a channel;
     * odd/tasks/artist-page.md S5, the artboard's `songsPanel()`): every
     * song loaded, a sort with what this provider can give (the others
     * disabled with their reason), the existing filter and a line saying
     * how many and in what order. By release groups the songs under each
     * release's head (cover, title, what it is and its year, Play, Open).
     *
     * A row plays the list from itself exactly as it is shown, sorted and
     * filtered (`page.shown`). More loads with the provider's continuation;
     * a list cut at the cap with no way to page says so.
     */
    interface Props {
        page: ArtistPage;
    }

    let { page }: Props = $props();

    /** A By release head's height before measurement, px. */
    const HEAD_HEIGHT = 64;

    type Row =
        | { kind: "head"; group: ReleaseGroup; key: string }
        | { kind: "song"; track: CatalogTrack; key: string };

    const section = $derived(page.songs);
    const data = $derived(section.data);
    const noun = $derived(songNoun(page.source));
    const shown = $derived(page.shown);
    const total = $derived(data?.tracks.length ?? 0);
    const current = $derived(page.sorts.find((o) => o.sort === page.sort) ?? null);

    const rows = $derived.by<Row[]>(() => {
        const groups = page.groups;
        if (!groups) return shown.map((track) => ({ kind: "song", track, key: track.remoteUrl }));
        return groups.flatMap((group): Row[] => [
            { kind: "head", group, key: `head:${group.release?.id ?? "none"}` },
            ...group.tracks.map((track): Row => ({ kind: "song", track, key: track.remoteUrl })),
        ]);
    });

    const countLine = $derived.by(() => {
        if (!data) return "";
        const count = page.filtering ? `${shown.length} of ${plural(total, noun)}` : plural(total, noun);
        const more = data.continuation !== null ? " so far" : "";
        return current ? `${count}${more} · ${basisLabel(current.basis)}` : `${count}${more}`;
    });

    function groupLine(group: ReleaseGroup) {
        const card = group.release ? page.releaseById(group.release.id) : null;
        const parts: string[] = [];
        if (card) parts.push(releaseKindLabel(card.kind));
        if (group.release?.year != null) parts.push(String(group.release.year));
        parts.push(plural(group.tracks.length, noun));
        return parts.join(" · ");
    }
</script>

{#snippet groupHead(group: ReleaseGroup)}
    {@const release = group.release}
    <div class="group-head">
        {#if release}
            <CoverArt
                seed={`${page.header.title}::${release.title}`}
                src={page.releaseById(release.id)?.thumbnailUrl ?? null}
                class="size-10 rounded-md"
                glyph={false}
            />
        {/if}
        <span class="flex min-w-0 flex-col gap-0.5">
            <span class="g-title truncate">{release ? release.title : page.source === "soundcloud" ? "Not on an album" : "Not on a release"}</span>
            <span class="g-sub truncate">{release ? groupLine(group) : `${plural(group.tracks.length, noun)}, newest first`}</span>
        </span>
        <span class="flex-1"></span>
        <button
            type="button"
            class="page-button square"
            aria-label="Play {release?.title ?? 'these'}"
            title="Play {release?.title ?? 'these'}"
            onclick={() => providerSearch.playList(group.tracks, 0, release?.title ?? page.header.title)}
        >
            <PlayIcon class="size-4 fill-current" />
        </button>
        {#if release}
            <button
                type="button"
                class="link"
                data-focus-key={release.id}
                aria-label="Open {release.title}"
                onclick={() => providerSearch.openRelease(release)}
            >
                Open
                <ChevronRightIcon class="size-3.5" />
            </button>
        {/if}
    </div>
{/snippet}

<div class="tools">
    <SortMenu
        source={page.source}
        sorts={page.sorts}
        value={page.sort}
        disabled={!data}
        onselect={(sort) => page.setSort(sort)}
    />
    <LibraryFilter value={page.filter} label="Filter {noun}s" oninput={(v) => (page.filter = v)} />
    <span class="count" aria-live="polite">{countLine}</span>
</div>

{#if section.status === "error" && !data}
    <ArtistError
        title="Couldn't load the {noun}s"
        message={section.error ?? ""}
        onretry={() => page.retryTab("songs")}
    />
{:else if !data}
    <p class="note loading">
        {page.source === "youtube" ? "Loading uploads… a channel takes a few seconds" : `Loading ${noun}s…`}
    </p>
    <ArtistPlaceholder kind="rows" count={8} wide={page.source === "youtube"} />
{:else if shown.length === 0}
    <div class="flex flex-col items-start gap-1 px-3 py-6">
        {#if page.filtering}
            <p class="text-sm font-medium">No {noun}s match “{page.filter.trim()}”</p>
            <p class="text-muted-foreground text-[13px]">The filter looks at titles and release names.</p>
            <button type="button" class="page-button clear mt-2" onclick={() => (page.filter = "")}>Clear filter</button>
        {:else}
            <p class="text-sm font-medium">No {noun}s here</p>
        {/if}
    </div>
{:else}
    <VirtualList
        {rows}
        estimateSize={(i) => (rows[i]?.kind === "head" ? HEAD_HEIGHT : ROW_HEIGHT)}
        key={(row) => row.key}
        resetKey="{page.sort} {page.filter}"
    >
        {#snippet row(item)}
            {#if item.kind === "head"}
                {@render groupHead(item.group)}
            {:else}
                <ArtistSong {page} track={item.track} list={shown} cell={!page.groups || item.track.release === null} />
            {/if}
        {/snippet}
    </VirtualList>

    {#if data.continuation !== null}
        <div class="flex items-center gap-3 px-3 pt-2">
            <button
                type="button"
                class="page-button more"
                disabled={section.more}
                onclick={() => page.loadMore("songs")}
            >
                {section.more ? "Loading…" : `More ${noun}s`}
            </button>
            {#if section.error}
                <span class="text-muted-foreground text-xs">Couldn't load more: {section.error}</span>
            {/if}
        </div>
    {:else if data.capped}
        <p class="note">
            The first {plural(total, noun)}: {page.source === "youtube" ? "YouTube" : "the provider"} gives no more
            of this list without paging, which it cannot do here.
        </p>
    {/if}
{/if}

<style>
    .tools {
        display: flex;
        align-items: center;
        gap: 8px;
        padding: 0 12px 12px;
    }

    .count {
        min-width: 0;
        margin-left: 4px;
        overflow: hidden;
        color: var(--muted-foreground);
        font-size: 12px;
        text-overflow: ellipsis;
        white-space: nowrap;
    }

    .note {
        padding: 4px 12px 8px;
        color: var(--muted-foreground);
        font-size: 12px;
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

    .group-head {
        display: flex;
        align-items: center;
        gap: 12px;
        padding: 16px 16px 6px 12px;
    }

    .g-title {
        font-size: 14px;
        font-weight: 600;
    }

    .g-sub {
        color: var(--muted-foreground);
        font-size: 11px;
    }

    .link {
        display: inline-flex;
        align-items: center;
        gap: 2px;
        border-radius: 6px;
        padding: 4px 6px;
        color: var(--muted-foreground);
        font-size: 12px;
        font-weight: 500;
        transition:
            color 120ms var(--ease-standard),
            background-color 120ms var(--ease-standard);
    }

    .link:hover {
        background: color-mix(in oklch, var(--fill-ink) calc(6% * var(--fill-boost)), transparent);
        color: var(--foreground);
    }

    .link:focus-visible,
    .more:focus-visible,
    .clear:focus-visible {
        outline: none;
        box-shadow: 0 0 0 2px var(--ring);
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
