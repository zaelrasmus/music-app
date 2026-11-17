<script lang="ts">
    import * as playlists from "$lib/api/playlists";
    import { onMount, tick, untrack, type Snippet } from "svelte";
    import { openUrl } from "@tauri-apps/plugin-opener";
    import { toast } from "svelte-sonner";
    import PageFrame from "$components/page/page-frame.svelte";
    import PageHeader from "$components/page/page-header.svelte";
    import ChoiceMenu from "$components/library/choice-menu.svelte";
    import LibraryFilter from "$components/library/library-filter.svelte";
    import CoverArt from "$components/cover-art.svelte";
    import CollectionRow from "$components/collection-row.svelte";
    import VirtualList from "$components/virtual-list.svelte";
    import SearchHeader from "$components/search/search-header.svelte";
    import SearchRow from "$components/search/search-row.svelte";
    import SearchStart from "$components/search/search-start.svelte";
    import ResultTitle from "$components/search/result-title.svelte";
    import PlaylistBackdrop from "$components/playlist/playlist-backdrop.svelte";
    import { imageTones } from "$components/playlist/cover-tones.svelte";
    import { BACKDROP, REACH } from "$components/playlist/playlist-look";
    import { followerNoun, formatCount, providerName, songs, sourceMark } from "$components/search/format";
    import { ROW_HEIGHT } from "$lib/virtual.svelte";
    import { historyStore } from "$lib/history.svelte";
    import { nav } from "$lib/nav.svelte";
    import { playlistStore } from "$lib/playlists.svelte";
    import { titlebar } from "$lib/titlebar.svelte";
    import { KIND_LABELS, providerSearch, type SearchResult } from "$lib/provider-search.svelte";
    import CheckIcon from "@lucide/svelte/icons/check";
    import EllipsisIcon from "@lucide/svelte/icons/ellipsis";
    import LoaderIcon from "@lucide/svelte/icons/loader-circle";
    import PlayIcon from "@lucide/svelte/icons/play";
    import PlusIcon from "@lucide/svelte/icons/plus";
    import ShuffleIcon from "@lucide/svelte/icons/shuffle";

    /**
     * The Search page for online songs (refresh S40; port S12), ported from
     * the lab's `SearchView` onto the shared page frame and head
     * (`page/page-frame.svelte`, `page/page-header.svelte`), so the title
     * scrolls away and the toolbar docks in the title bar or pins under it
     * exactly as on every page. State is the app's search store
     * (`provider-search.svelte.ts`): one source and one kind per request, the
     * app's 450 ms debounce, answers cached per source + kind + query.
     *
     * What the list shows:
     * - Nothing typed (S40h): Recent searches and Played from search
     *   (`search/search-start.svelte`).
     * - Results: songs as `search/search-row.svelte`, playlists and artists
     *   as `collection-row.svelte`. While typing or switching, the last
     *   answer stays, dimmed, the spinner in the field (S40i): no empty
     *   flash. A first search dims the start the same way.
     * - No results (S40d): "Nothing for “x” on YT Music", then one button per
     *   other source that answers this kind ("Try YouTube"): one request, on
     *   click, the query kept.
     * - An error: the head's line with Retry (S40i), nothing under it.
     * - An opened playlist or artist (S40g): its own page in the playlist
     *   page's design (`search/result-title.svelte`): Play, Shuffle, a
     *   filter for its songs, Save to library (a playlist of your own, its
     *   songs kept out of the library, `importCollection`) and ⋯ (Open on
     *   <service>). The results' scroll is kept and restored on Back (the
     *   link over the cover, Alt+Left, the mouse's back button).
     *   Behind it, the playlist page's backdrop and fade (its look in
     *   `playlist/playlist-look.ts`), read from the result's cover address
     *   (`imageTones`): none while it is read or when it cannot be (CORS),
     *   and the toolbar clear over it at rest, its surface coming in as it
     *   sticks, as there. Not the Hint glow.
     */

    let scroller = $state<HTMLElement>();
    let pin = $state(0);
    let lastLine = $state<HTMLElement | null>(null);
    /** The opened page's songs filter; empty again on every opening. */
    let filter = $state("");

    const opened = $derived(providerSearch.opened);
    const answer = $derived(providerSearch.answer);
    const blank = $derived(providerSearch.query.trim() === "");
    /** Typed, but nothing answered yet: the start stays, dimmed. */
    const waitingFirst = $derived(!blank && !answer && !providerSearch.error);

    /**
     * The backend's cap on how many tracks a collection expands to.
     *
     * Asked for rather than hardcoded: the number is a judgement about how
     * long an expansion may take, and that judgement lives with the code that
     * pays for it.
     */
    let maxExpanded = $state(200);

    onMount(async () => {
        // Results survive leaving this page, and the library can change while
        // they are gone — a track removed from it elsewhere must not still be
        // wearing an "In library" badge on the way back.
        void providerSearch.refreshFiled();
        // Played from search reads the history, which plays elsewhere change.
        void historyStore.load();

        try {
            maxExpanded = await playlists.maxExpandedTracks();
        } catch {
            // Cosmetic — it only decides whether "first N" is said.
        }
    });

    // --- Opening a result, and Back ---------------------------------------

    /**
     * Which page was shown last, by the opened result's URL (null: the
     * results). Opening comes from a row, from a song's ⋯ (Go to artist,
     * with its picker) or from elsewhere in the app (an artist link), so the
     * scroll is kept and restored here, around the store's change, rather
     * than in each of those.
     */
    let shownUrl: string | null = untrack(() => providerSearch.opened?.collection.url ?? null);

    // Before the swap: the results' scroll, while they are still in the list.
    $effect.pre(() => {
        const url = providerSearch.opened?.collection.url ?? null;
        untrack(() => {
            if (url !== null && shownUrl === null && scroller) {
                providerSearch.resultsScroll = scroller.scrollTop;
            }
        });
    });

    // After it: an opened page starts at its top; Back returns to where the results were.
    $effect(() => {
        const url = providerSearch.opened?.collection.url ?? null;
        untrack(() => {
            if (url === shownUrl) return;
            const back = shownUrl !== null && url === null;
            shownUrl = url;
            filter = "";
            if (!scroller) return;
            if (url !== null) {
                scroller.scrollTop = 0;
            } else if (back) {
                scroller.scrollTop = providerSearch.resultsScroll;
                // The field again, where the search was left.
                scroller.querySelector<HTMLInputElement>("input[type=search]")?.focus({ preventScroll: true });
            }
        });
    });

    async function back() {
        if (!providerSearch.opened) return;
        providerSearch.back();
        await tick();
    }

    /** Alt+Left and the mouse's back button: Back, on an opened page. */
    function onkeydown(event: KeyboardEvent) {
        if (event.altKey && event.key === "ArrowLeft" && providerSearch.opened) {
            event.preventDefault();
            void back();
        }
    }

    function onmouseup(event: MouseEvent) {
        if (event.button === 3 && providerSearch.opened) {
            event.preventDefault();
            void back();
        }
    }

    // --- The opened page ----------------------------------------------------

    const openedSongs = $derived.by(() => {
        if (!opened) return [];
        const words = filter.toLowerCase().split(/\s+/).filter(Boolean);
        if (words.length === 0) return opened.tracks;
        return opened.tracks.filter((t) =>
            words.every((w) => `${t.title} ${t.channel ?? ""}`.toLowerCase().includes(w)),
        );
    });

    const total = $derived(opened?.tracks.length ?? 0);
    const filtering = $derived(filter.trim() !== "");

    /**
     * Whether the list was cut off.
     *
     * Compared against the backend's own cap rather than a number repeated
     * here, so the two cannot disagree about what "the first N" means.
     */
    const truncated = $derived(opened !== null && total >= maxExpanded);

    const openedMeta = $derived.by(() => {
        if (!opened) return "";
        if (providerSearch.expanding && total === 0) return "Opening…";
        if (filtering) return `${openedSongs.length} of ${songs(total)}`;
        const c = opened.collection;
        const parts: string[] = [];
        if (c.kind === "artist" && c.followerCount) {
            parts.push(`${formatCount(c.followerCount)} ${followerNoun(c.provider)}`);
        }
        if (c.kind !== "artist" && c.uploader) parts.push(`by ${c.uploader}`);
        // Said plainly: a list silently cut at 200 looks like a service that lost the rest.
        parts.push(truncated ? `the first ${songs(total)}` : songs(total));
        return parts.join(" · ");
    });

    const busyWithCollection = $derived(
        providerSearch.importing || providerSearch.expanding || total === 0,
    );

    /** This playlist or artist already kept as a playlist of your own, by its address. */
    const savedAs = $derived(
        opened ? (playlistStore.playlists.find((p) => p.sourceUrl === opened.collection.url) ?? null) : null,
    );

    function openSaved() {
        if (!savedAs) return;
        nav.go("playlists");
        void playlistStore.openPlaylist(savedAs.id);
    }

    const moreGroups = $derived(
        opened
            ? [
                  {
                      kind: "action" as const,
                      label: opened.collection.kind === "artist" ? "Artist" : "Playlist",
                      options: [{ value: "open", label: `Open on ${providerName(opened.collection.provider)}` }],
                      onselect: async () => {
                          try {
                              await openUrl(opened.collection.url);
                          } catch (e) {
                              toast.error(String(e));
                          }
                      },
                  },
              ]
            : [],
    );

    /** The solid control: one per screen, on the action everyone came for (S34, L53). */
    const solid =
        "h-(--lib-control) rounded-(--lib-radius) bg-(--lib-primary) px-(--lib-pad) text-(--lib-primary-fg) inline-flex shrink-0 items-center gap-2 text-[13px] font-medium transition-opacity hover:opacity-90 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-40";

    /** Results: YT Music's mark, else the service's. Inside an opened page, the service's. */
    function markOf(result: SearchResult) {
        return opened ? sourceMark(result.provider) : sourceMark(answer?.source ?? result.provider);
    }

    /** A plain YouTube search returns video frames, not album art: 16:9, as before. */
    const wideResults = $derived(answer?.source === "youtube");
    const wideOpened = $derived(opened?.collection.provider === "youtube");

    // --- The opened page's backdrop (as `playlist/playlist-page.svelte`'s) ---

    /** The playlist page's: the px it fades out over, the band's ramp to its surface, the scroller's gutter. */
    const REACH_FADE = 160;
    const CAP_RAMP = 48;
    const GUTTER = 10;

    let titleHeight = $state(0);
    /** The band's top in the column, px (where it is at rest, its sticky top once stuck). */
    let bandTop = $state(0);
    /** How far the band has taken on the plain surface, 0 at rest to 1 once stuck. */
    let capped = $state(0);

    const docking = $derived(titlebar.whenScrolling === "bar");
    /** The cover's seed and address, as its `CoverArt` draws it. */
    const tones = $derived(
        !opened || BACKDROP === "off"
            ? undefined
            : imageTones(
                  opened.collection.thumbnailUrl,
                  `${opened.collection.uploader ?? ""}::${opened.collection.title}`,
              ),
    );
    const kind = $derived(BACKDROP === "off" ? "blur" : BACKDROP);
    const headEnd = $derived(titleHeight + pin);
    const reachEnd = $derived(headEnd + REACH);
    const mask = $derived(
        kind === "tint"
            ? null
            : `linear-gradient(to bottom, #000 ${reachEnd - REACH_FADE}px, transparent ${reachEnd}px)`,
    );
    const scrim = $derived(!!tones && kind === "blur");
    const bandFill = $derived(!tones ? null : "transparent");

    function onscroll() {
        if (!scroller || !opened) return;
        const under = docking ? 0 : titlebar.height;
        const top = scroller.scrollTop;
        capped = Math.min(1, Math.max(0, (top - (titleHeight - under - CAP_RAMP)) / CAP_RAMP));
        bandTop = Math.max(under, titleHeight - top);
    }

    $effect(() => {
        void titleHeight;
        void docking;
        void titlebar.height;
        void opened;
        onscroll();
    });
</script>

<svelte:window {onkeydown} {onmouseup} />

{#snippet results()}
    {#if answer}
        {@const count = answer.kind === "track" ? answer.tracks.length : answer.collections.length}
        {@const sourceName = providerSearch.sources.find((s) => s.id === answer.source)?.name ?? providerSearch.providerName}
        {#if count === 0}
            <div class="state">
                <p class="text-sm font-medium">Nothing for “{answer.query.trim()}” on {sourceName}</p>
                <p class="text-muted-foreground text-[13px]">
                    {providerSearch.alternatives.length > 0
                        ? "Each source has its own catalogue: try the same search on another."
                        : "Try fewer words."}
                </p>
                {#if providerSearch.alternatives.length > 0}
                    <div class="mt-3 flex flex-wrap gap-2">
                        {#each providerSearch.alternatives as alt (alt.id)}
                            <button type="button" class="page-button try" onclick={() => providerSearch.setProvider(alt.id)}>
                                Try {alt.name}
                            </button>
                        {/each}
                    </div>
                {/if}
            </div>
        {:else if answer.kind === "track"}
            <ul class="list" aria-label="Songs on {sourceName}">
                {#each answer.tracks as result (result.remoteUrl)}
                    <li>
                        <SearchRow
                            {result}
                            mark={markOf(result)}
                            wide={wideResults}
                            onplay={() => providerSearch.playResult(result)}
                        />
                    </li>
                {/each}
            </ul>
        {:else}
            <ul class="list" aria-label="{KIND_LABELS[answer.kind]} on {sourceName}">
                {#each answer.collections as collection (collection.url)}
                    <li>
                        <CollectionRow {collection} onopen={() => providerSearch.openCollection(collection)} />
                    </li>
                {/each}
            </ul>
        {/if}
    {/if}
{/snippet}

{#snippet searchBody()}
    <div class="body" class:dimmed={providerSearch.busy} aria-busy={providerSearch.busy}>
        {#if blank || waitingFirst}
            <SearchStart />
        {:else}
            {@render results()}
        {/if}
    </div>
{/snippet}

{#snippet openedBody()}
    <div class="body">
        {#if providerSearch.expanding && total === 0}
            <div class="state">
                <p class="text-muted-foreground text-sm">Opening… this takes a few seconds for a long playlist.</p>
            </div>
        {:else if openedSongs.length === 0}
            <div class="state">
                <p class="text-sm font-medium">
                    {filtering ? `No songs match “${filter.trim()}”` : "Nothing in here"}
                </p>
            </div>
        {:else if opened}
            <VirtualList
                rows={openedSongs}
                estimateSize={ROW_HEIGHT}
                key={(result) => result.remoteUrl}
                resetKey="{opened.collection.url} {filter}"
            >
                {#snippet row(result)}
                    <SearchRow
                        {result}
                        mark={markOf(result)}
                        wide={wideOpened}
                        onplay={() => providerSearch.playFromHere(result)}
                    />
                {/snippet}
            </VirtualList>
        {/if}
    </div>
{/snippet}

{#snippet openedTitle()}
    {#if opened}
        <ResultTitle
            collection={opened.collection}
            meta={openedMeta}
            query={answer?.query ?? ""}
            onback={back}
            {scrim}
            bind:lastLine
        />
    {/if}
{/snippet}

{#snippet thumb()}
    {#if opened}
        <CoverArt
            seed={`${opened.collection.uploader ?? ""}::${opened.collection.title}`}
            src={opened.collection.thumbnailUrl}
            class="size-5 {opened.collection.kind === 'artist' ? 'rounded-full' : 'rounded-[4px]'}"
            glyph={false}
        />
    {/if}
{/snippet}

<!-- Play, Shuffle, the free space (the docked name), then the filter, Save and ⋯. -->
{#snippet openedRow(free: Snippet)}
    <button type="button" class={solid} disabled={busyWithCollection} onclick={() => providerSearch.playAll()}>
        {#if providerSearch.importing}
            <LoaderIcon class="size-4 animate-spin" />
        {:else}
            <PlayIcon class="size-4 fill-current" />
        {/if}
        Play
    </button>
    <button
        type="button"
        class="page-button disabled:opacity-40"
        disabled={busyWithCollection}
        aria-label="Shuffle"
        onclick={() => providerSearch.shuffleAll()}
    >
        <ShuffleIcon class="size-4" />
        <span class="label">Shuffle</span>
    </button>

    {@render free()}

    <div class="flex shrink-0 items-center gap-2">
        {#if opened}
            <LibraryFilter
                value={filter}
                label={opened.collection.kind === "artist" ? "Filter songs" : "Filter playlist"}
                oninput={(v) => (filter = v)}
            />
        {/if}
        <!--
          Saving keeps the *list*, as a playlist of your own. The songs inside
          stay out of the library exactly as an audition does: importing an
          album is not a decision to file fifty songs.
        -->
        {#if savedAs}
            <button
                type="button"
                class="page-button"
                aria-pressed="true"
                title="In your playlists as “{savedAs.name}”: open it"
                onclick={openSaved}
            >
                <CheckIcon class="size-4" />
                <span class="label">Saved</span>
            </button>
        {:else}
            <button
                type="button"
                class="page-button disabled:opacity-40"
                disabled={busyWithCollection}
                title="Keep it as a playlist of your own. Its songs stay out of your library until you add them."
                onclick={() => providerSearch.importCollection()}
            >
                <PlusIcon class="size-4" />
                <span class="label">Save to library</span>
            </button>
        {/if}
        {#if opened}
            <ChoiceMenu label="More for {opened.collection.title}" groups={moreGroups} width={192} square>
                {#snippet trigger()}
                    <EllipsisIcon class="size-4" />
                {/snippet}
            </ChoiceMenu>
        {/if}
    </div>
{/snippet}

<!-- The plain surface the band takes as it sticks. -->
{#snippet bandNeutral()}
    <div class="band-neutral" style:opacity={capped}></div>
{/snippet}

{#snippet backdrop()}
    {#if tones}
        <PlaylistBackdrop
            {tones}
            {kind}
            {headEnd}
            {mask}
            rows={kind === "blur" ? { band: titleHeight, top: headEnd } : null}
        />
        <!-- The band's fill and surface under the scrollbar's gutter, which the scroller cannot paint. -->
        <div
            class="page-gutter"
            style:top="{bandTop}px"
            style:width="{GUTTER}px"
            style:height="{pin}px"
            style:background={bandFill}
        >
            <div class="band-neutral" style:opacity={capped}></div>
        </div>
    {/if}
{/snippet}

<div
    class="contents"
    style:--muted-foreground={tones ? "color-mix(in oklch, var(--foreground) 78%, transparent)" : undefined}
>
<PageFrame {pin} bind:scroller {onscroll} backdrop={tones ? backdrop : undefined} backdropScrolls>
    {#if opened}
        <PageHeader
            title={openedTitle}
            row={openedRow}
            watch={lastLine}
            docked={{
                name: opened.collection.title,
                meta: songs(filtering ? openedSongs.length : total),
                cover: thumb,
            }}
            {bandFill}
            bandLayer={tones ? bandNeutral : undefined}
            bind:pinHeight={pin}
            bind:titleHeight
        >
            {@render openedBody()}
        </PageHeader>
    {:else}
        <SearchHeader bind:pinHeight={pin}>
            {@render searchBody()}
        </SearchHeader>
    {/if}
</PageFrame>
</div>

<style>
    /* The rows' left edge on the title's (32px): their own 12px padding comes out of it. */
    .body {
        padding: 0 20px 32px;
        transition: opacity 120ms var(--ease-standard);
    }

    /* What was on screen stays while the next answer comes (S40i). */
    .body.dimmed {
        opacity: 0.5;
    }

    .list {
        display: flex;
        flex-direction: column;
    }

    .state {
        display: flex;
        flex-direction: column;
        align-items: flex-start;
        gap: 4px;
        padding: 24px 12px;
    }

    .try:focus-visible {
        outline: none;
        box-shadow: 0 0 0 2px var(--ring);
    }

    /* Only carries the muted text's colour over a backdrop. */
    .contents {
        display: contents;
    }

    .page-gutter {
        position: absolute;
        right: 0;
        overflow: hidden;
    }

    .band-neutral {
        position: absolute;
        inset: 0;
        background: var(--background);
    }
</style>
