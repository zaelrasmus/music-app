<script lang="ts">
    import CoverArt from "$components/cover-art.svelte";
    import { catalogCountNoun, formatCount, formatDay } from "$components/search/format";
    import { providerSearch } from "$lib/provider-search.svelte";
    import {
        releaseLine,
        songNoun,
        tabLabel,
        type ArtistPage,
        type ArtistTab,
        type CatalogTrack,
        type Release,
    } from "$lib/artist-page.svelte";
    import type { Collection } from "$lib/provider-search.svelte";
    import ChevronRightIcon from "@lucide/svelte/icons/chevron-right";
    import ArtistCard from "./artist-card.svelte";
    import ArtistError from "./artist-error.svelte";
    import ArtistPlaceholder from "./artist-placeholder.svelte";
    import ArtistSong from "./artist-song.svelte";

    /**
     * The Overview tab (odd/tasks/artist-page.md S5; the artboard's
     * `overview()`): a compact summary of the others. The first popular
     * songs beside the newest release or upload, then a row of releases,
     * of playlists or videos, and the artists fans also like (YouTube
     * Music), each opening its own artist page. "All …" switches to the
     * section's tab. A section the core could not load (`errors`) shows its
     * error and Retry in its place; the rest stands.
     */
    interface Props {
        page: ArtistPage;
        onselect: (tab: ArtistTab) => void;
    }

    let { page, onselect }: Props = $props();

    const POPULAR = 5;
    const ROW = 5;
    const VIDEO_ROW = 3;

    const overview = $derived(page.overview);
    const source = $derived(page.source);
    const noun = $derived(catalogCountNoun(source ?? page.collection.provider));
    const popular = $derived(overview?.popular.slice(0, POPULAR) ?? []);
    const has = (tab: ArtistTab) => page.tabs.includes(tab);

    function trackLine(track: CatalogTrack, what: string) {
        const parts = [what];
        if (track.uploadedAt !== null) parts.push(formatDay(track.uploadedAt));
        if (track.viewCount !== null) parts.push(`${formatCount(track.viewCount)} ${noun}`);
        return parts.join(" · ");
    }

    function openArtist(artist: Collection) {
        page.returnFocus = artist.url;
        void providerSearch.openArtist(artist);
    }
</script>

{#snippet head(id: string, title: string, note: string, tab: ArtistTab | null, link: string)}
    <div class="sec-head">
        <h2 {id}>{title}</h2>
        {#if note}<span class="note">{note}</span>{/if}
        <span class="flex-1"></span>
        {#if tab && has(tab)}
            <button type="button" class="link" onclick={() => onselect(tab)}>
                {link}
                <ChevronRightIcon class="size-3.5" />
            </button>
        {/if}
    </div>
{/snippet}

{#snippet releaseCard(release: Release, feature = false)}
    <ArtistCard
        title={release.title}
        line={releaseLine(release)}
        seed={`${page.header.title}::${release.title}`}
        src={release.thumbnailUrl}
        {feature}
        focusKey={release.id}
        onopen={() => providerSearch.openRelease(release)}
        onplay={() => providerSearch.playRelease(release)}
    />
{/snippet}

{#snippet cardRow(id: string, title: string, tab: ArtistTab, items: Release[], note: string)}
    {@const error = page.sectionError(tab)}
    {#if items.length > 0 || error}
        <section class="block" aria-labelledby={id}>
            {@render head(id, title, note, tab, page.count(tab) !== null ? `All ${page.count(tab)}` : "See all")}
            {#if items.length > 0}
                <div class="grid grid-cols-5 gap-1 px-1">
                    {#each items.slice(0, ROW) as release (release.id)}
                        {@render releaseCard(release)}
                    {/each}
                </div>
            {:else if error}
                <ArtistError title="Couldn't load {title.toLowerCase()}" message={error} onretry={() => page.retry()} />
            {/if}
        </section>
    {/if}
{/snippet}

{#if page.error && !overview}
    <ArtistError title="Couldn't open {page.header.title}" message={page.error} onretry={() => page.retry()} />
{:else if !overview}
    <div class="ov" aria-busy="true">
        <section aria-label="Loading">
            <div class="sec-head"><span class="note loading">Loading…</span></div>
            <ArtistPlaceholder kind="rows" count={POPULAR} wide={source === "youtube"} />
        </section>
        <ArtistPlaceholder kind="cards" count={1} />
    </div>
    <ArtistPlaceholder kind="cards" count={ROW} class="mt-8 grid grid-cols-5 gap-1 px-1" />
{:else}
    {@const songsError = page.sectionError("songs")}
    {@const latestRelease = overview.latestRelease}
    {@const latestTrack = overview.latestTrack}
    <div class="ov" class:single={!latestRelease && !latestTrack}>
        <section aria-labelledby="ov-popular">
            {@render head(
                "ov-popular",
                source === "youtube" ? "Most viewed" : "Popular",
                source === "youtube" ? "uploads, by views" : "by plays",
                "songs",
                `All ${tabLabel(source, "songs").toLowerCase()}`,
            )}
            {#if popular.length > 0}
                <ul class="list" aria-label={source === "youtube" ? "Most viewed" : "Popular"}>
                    {#each popular as track (track.remoteUrl)}
                        <li><ArtistSong {page} {track} list={popular} /></li>
                    {/each}
                </ul>
            {:else if songsError}
                <ArtistError title="Couldn't load the popular {songNoun(source)}s" message={songsError} onretry={() => page.retry()} />
            {:else}
                <p class="empty">No {songNoun(source)}s here yet.</p>
            {/if}
        </section>

        {#if latestRelease}
            <section aria-labelledby="ov-latest">
                {@render head("ov-latest", "Latest release", "", null, "")}
                {@render releaseCard(latestRelease, true)}
            </section>
        {:else if latestTrack}
            {@const what = source === "youtube" ? "Video" : "Track"}
            <section aria-labelledby="ov-latest">
                {@render head("ov-latest", source === "youtube" ? "Latest upload" : "Latest track", "", null, "")}
                <ArtistCard
                    title={latestTrack.title}
                    line={trackLine(latestTrack, what)}
                    seed={`${latestTrack.channel ?? ""}::${latestTrack.title}`}
                    src={latestTrack.thumbnailUrl}
                    wide={source === "youtube"}
                    feature
                    verb="Play"
                    onopen={() => providerSearch.playResult(latestTrack)}
                />
            </section>
        {/if}
    </div>

    {@render cardRow("ov-releases", tabLabel(source, "releases"), "releases", overview.releases, "Newest first")}
    {@render cardRow("ov-playlists", "Playlists", "playlists", overview.playlists, "")}

    {#if overview.videos.length > 0 || page.sectionError("videos")}
        {@const videosError = page.sectionError("videos")}
        <section class="block" aria-labelledby="ov-videos">
            {@render head("ov-videos", "Videos", "", "videos", "See all")}
            {#if overview.videos.length > 0}
                {@const videos = overview.videos.slice(0, VIDEO_ROW)}
                <div class="grid grid-cols-3 gap-1 px-1">
                    {#each videos as video, i (video.remoteUrl)}
                        <ArtistCard
                            title={video.title}
                            line={trackLine(video, "Video")}
                            seed={`${video.channel ?? ""}::${video.title}`}
                            src={video.thumbnailUrl}
                            wide
                            verb="Play"
                            onopen={() => providerSearch.playList(videos, i, page.header.title)}
                        />
                    {/each}
                </div>
            {:else if videosError}
                <ArtistError title="Couldn't load the videos" message={videosError} onretry={() => page.retry()} />
            {/if}
        </section>
    {/if}

    {#if overview.related.length > 0}
        <section class="block" aria-labelledby="ov-related">
            {@render head("ov-related", "Fans also like", "", null, "")}
            <div class="avatars">
                {#each overview.related as artist (artist.url)}
                    <button
                        type="button"
                        class="avatar"
                        data-focus-key={artist.url}
                        aria-label="{artist.title}, artist"
                        onclick={() => openArtist(artist)}
                    >
                        <CoverArt
                            seed={`::${artist.title}`}
                            src={artist.thumbnailUrl}
                            class="size-22 rounded-full"
                            glyph={false}
                        />
                        <span class="t" title={artist.title}>{artist.title}</span>
                        <span class="s">Artist</span>
                    </button>
                {/each}
            </div>
        </section>
    {/if}
{/if}

<style>
    /* The popular songs beside the latest release, as the artboard's `.ov`. */
    .ov {
        display: grid;
        grid-template-columns: minmax(0, 1fr) 248px;
        gap: 24px;
        align-items: start;
    }

    .ov.single {
        grid-template-columns: minmax(0, 1fr);
    }

    @container artist-panel (max-width: 640px) {
        .ov {
            grid-template-columns: minmax(0, 1fr);
        }
    }

    .block {
        margin-top: 32px;
    }

    .sec-head {
        display: flex;
        min-height: 32px;
        align-items: center;
        gap: 12px;
        padding: 0 12px 8px;
    }

    h2 {
        font-size: 18px;
        font-weight: 700;
        letter-spacing: -0.01em;
        white-space: nowrap;
    }

    .note {
        color: var(--muted-foreground);
        font-size: 12px;
        white-space: nowrap;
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

    .link {
        display: inline-flex;
        align-items: center;
        gap: 2px;
        border-radius: 6px;
        padding: 4px 6px;
        color: var(--muted-foreground);
        font-size: 12px;
        font-weight: 500;
        white-space: nowrap;
        transition:
            color 120ms var(--ease-standard),
            background-color 120ms var(--ease-standard);
    }

    .link:hover {
        background: color-mix(in oklch, var(--fill-ink) calc(6% * var(--fill-boost)), transparent);
        color: var(--foreground);
    }

    .link:focus-visible {
        outline: none;
        box-shadow: 0 0 0 2px var(--ring);
    }

    .list {
        display: flex;
        flex-direction: column;
    }

    .empty {
        padding: 12px;
        color: var(--muted-foreground);
        font-size: 13px;
    }

    /* An artist: round, as `collection-row.svelte`'s. */
    .avatars {
        display: flex;
        flex-wrap: wrap;
        gap: 4px;
        padding: 0 4px;
    }

    .avatar {
        display: flex;
        width: 112px;
        flex-direction: column;
        align-items: center;
        gap: 8px;
        border-radius: 10px;
        padding: 8px;
        text-align: center;
        transition: background-color 120ms var(--ease-standard);
    }

    .avatar:hover {
        background: color-mix(in oklch, var(--fill-ink) calc(6% * var(--fill-boost)), transparent);
    }

    .avatar:focus-visible {
        outline: none;
        box-shadow: inset 0 0 0 2px var(--ring);
    }

    .avatar .t {
        width: 100%;
        overflow: hidden;
        font-size: 12px;
        font-weight: 500;
        text-overflow: ellipsis;
        white-space: nowrap;
    }

    .avatar .s {
        color: var(--muted-foreground);
        font-size: 11px;
    }

    @media (prefers-reduced-motion: reduce) {
        .loading::before {
            animation: none;
        }
    }
</style>
