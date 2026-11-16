<script lang="ts">
    import { Button } from "$components/ui/button";
    import SelectionBar from "$components/selection-bar.svelte";
    import PageShell from "$components/page-shell.svelte";
    import ListHeader from "$components/list-header.svelte";
    import EmptyState from "$components/empty-state.svelte";
    import TrackRow from "$components/track-row.svelte";
    import VirtualList from "$components/virtual-list.svelte";
    import LibraryTools from "$components/library/library-tools.svelte";
    import LetterRail from "$components/library/letter-rail.svelte";
    import ActiveFilters from "$components/library/active-filters.svelte";
    import { formatLibraryTotal } from "$components/library/total";
    import { sortDetail } from "$components/library/when";
    import { ROW_HEIGHT } from "$lib/virtual.svelte";
    import { directional, letterOf, libraryView } from "$lib/library-view.svelte";
    import { library } from "$lib/library.svelte";
    import { trackStore } from "$lib/tracks.svelte";
    import { player } from "$lib/player.svelte";
    import { cacheStore } from "$lib/cache.svelte";
    import { nav } from "$lib/nav.svelte";
    import LibraryIcon from "@lucide/svelte/icons/library";
    import FolderPlusIcon from "@lucide/svelte/icons/folder-plus";
    import SearchIcon from "@lucide/svelte/icons/search";

    /**
     * The library page (refresh S29-S30, S32; port S9): one toolbar row
     * (Play, Shuffle, then the filter, Tags, Sort and View, in the page
     * toolbar's look), the active tag filters under it while tags filter,
     * and the list, flat or under artist or album headings.
     *
     * The list is the store's one query, filtered and sorted; grouping lays
     * that same answer out under headings, so the queue a row plays into is
     * exactly what is displayed, in display order: playing from inside one
     * artist continues into the next rather than stopping.
     */
    const grouped = $derived(libraryView.layout !== "flat");
    const shown = $derived(libraryView.shown);
    const ids = $derived(shown.map((t) => t.id));
    const total = $derived(ids.length);

    /** Where each group starts within the displayed order. */
    const groupOffsets = $derived.by(() => {
        const offsets: number[] = [];
        let running = 0;
        for (const group of libraryView.groups) {
            offsets.push(running);
            running += group.tracks.length;
        }
        return offsets;
    });

    /**
     * The first row (flat: its index) or group per letter, in display order,
     * for the letter rail (refresh S29h).
     */
    const firsts = $derived.by(() => {
        const field = libraryView.letterField;
        const map = new Map<string, number>();
        if (field === null) return map;
        const mark = (at: number, text: string | null) => {
            const letter = letterOf(text);
            if (!map.has(letter)) map.set(letter, at);
        };
        if (grouped) libraryView.groups.forEach((group, at) => mark(at, group.title));
        else libraryView.results.forEach((track, at) => mark(at, track[field]));
        return map;
    });

    const present = $derived(new Set(firsts.keys()));

    /** The View menu's Sort detail (refresh S29g): the row as it is without a sorted value. */
    function detailOf(track: (typeof shown)[number]) {
        return libraryView.showDetail ? sortDetail(track, libraryView.sort) : null;
    }

    const railShown = $derived(
        libraryView.letterRail && libraryView.letterField !== null && total > 30,
    );

    /** Z–A lists get a Z–A rail. Album groups always run A–Z. */
    const descending = $derived(
        libraryView.direction === "desc" &&
            directional(libraryView.sort) &&
            (!grouped || (libraryView.layout === "artist" && libraryView.sort === "artist")),
    );

    let rows = $state<HTMLElement | null>(null);

    /**
     * Puts a letter's first row or group right under the pinned toolbar (the
     * scroller's `scroll-padding-top`). The flat list is virtualised, so its
     * row may not be drawn yet: the jump goes to the row's estimated place,
     * then corrects by the row's real place once it is drawn.
     */
    function jump(letter: string, element: HTMLElement) {
        const at = firsts.get(letter);
        if (!rows || at === undefined) return;
        const pinned = parseFloat(getComputedStyle(element).scrollPaddingTop) || 0;
        const offset = (node: Element) =>
            node.getBoundingClientRect().top - element.getBoundingClientRect().top - pinned;

        if (grouped) {
            const section = rows.querySelector(`[data-group="${at}"]`);
            if (section) element.scrollTo({ top: Math.max(0, element.scrollTop + offset(section)) });
            return;
        }

        const list = rows.querySelector("ul");
        if (!list) return;
        element.scrollTo({ top: Math.max(0, element.scrollTop + offset(list) + at * ROW_HEIGHT) });
        requestAnimationFrame(() =>
            requestAnimationFrame(() => {
                const row = list.querySelector(`[data-index="${at}"]`);
                if (!row) return;
                const off = offset(row);
                if (Math.abs(off) > 1) element.scrollTo({ top: Math.max(0, element.scrollTop + off) });
            }),
        );
    }

    const totalSecs = $derived(
        shown.reduce((sum, t) => sum + (t.durationSecs ?? 0), 0),
    );

    /** Only worth saying once some of the library actually needs a connection. */
    const offline = $derived(
        shown.filter(
            (t) =>
                t.state === "downloaded" ||
                t.state === "present" ||
                cacheStore.isCached(t.id),
        ).length,
    );
    const anyStreamed = $derived(shown.some((t) => t.source !== "local"));

    /**
     * Shuffle starts from a random point as well as shuffling what follows.
     *
     * Turning shuffle on and starting at track 1 every time is the classic
     * version of this that nobody wants.
     */
    async function shuffleAll() {
        if (total === 0) return;
        if (!player.shuffle) await player.toggleShuffle();
        await player.playQueue(
            ids,
            Math.floor(Math.random() * total),
            "your library",
            { kind: "library" },
        );
    }

    /**
     * A number that moves, rather than a spinner that might mean anything.
     *
     * A thousand files takes long enough that "Scanning…" alone is
     * indistinguishable from a hang -- which is exactly how it was
     * reported. The count only appears once the walk has finished and a
     * total is actually known; before that the honest word is the verb.
     */
    const scanLabel = $derived.by(() => {
        const progress = trackStore.progress;
        if (!progress || progress.total === 0) return "Scanning…";
        return `Scanning ${progress.done} of ${progress.total}…`;
    });

    /**
     * The file being read right now.
     *
     * Shown under the button while a scan runs, so a count that stops
     * moving names what it stopped on. "It froze at 743" is a number; "it
     * froze on this file" is a lead.
     */
    const scanFile = $derived(
        trackStore.progress?.file?.split(/[\/]/).pop() ?? null,
    );
</script>

<!-- Under the toolbar, pinned with it, only while tags filter (refresh S29e). -->
{#snippet filters()}
    <ActiveFilters />
{/snippet}

<PageShell>
    {#snippet hero()}
        <ListHeader
            title="Library"
            empty={total === 0}
            meta={[
                `${total} ${total === 1 ? "song" : "songs"}`,
                formatLibraryTotal(totalSecs),
                anyStreamed && total > 0 ? `${offline} playable offline` : null,
            ]}
            onPlay={() => player.playQueue(ids, 0, "your library", { kind: "library" })}
            onShuffle={shuffleAll}
            toolbar={libraryView.tagFiltering ? filters : undefined}
        >
            {#snippet actions()}
                <LibraryTools />
            {/snippet}
        </ListHeader>
    {/snippet}

    {#if libraryView.loading && total === 0}
        <p class="text-muted-foreground px-3 py-6 text-sm">Loading…</p>
    {:else if libraryView.results.length === 0}
        {#if libraryView.filtering}
            <EmptyState
                icon={SearchIcon}
                title="Nothing matches"
                hint="Try a shorter search, or clear the tag filters."
            >
                <Button
                    variant="outline"
                    size="sm"
                    class="rounded-full"
                    onclick={() => libraryView.clearFilters()}
                >
                    Clear filters
                </Button>
            </EmptyState>
        {:else if library.folders.length === 0}
            <EmptyState
                icon={FolderPlusIcon}
                title="Your library is empty"
                hint="Point the app at a folder of music, or search YouTube and SoundCloud for something to save."
            >
                <div class="flex items-center gap-2">
                    <Button size="sm" class="rounded-full" onclick={() => library.addFromPicker()}>
                        <FolderPlusIcon data-icon="inline-start" />
                        Add a folder
                    </Button>
                    <Button
                        variant="outline"
                        size="sm"
                        class="rounded-full"
                        onclick={() => nav.go("search")}
                    >
                        <SearchIcon data-icon="inline-start" />
                        Search online
                    </Button>
                </div>
            </EmptyState>
        {:else}
            <EmptyState
                icon={LibraryIcon}
                title="No tracks found in your folders"
                hint="The folders are registered but nothing readable turned up. A rescan will pick up anything added since."
            >
                <Button
                    variant="outline"
                    size="sm"
                    class="rounded-full"
                    disabled={trackStore.scanning}
                    onclick={() => trackStore.rescan()}
                >
                    {trackStore.scanning ? scanLabel : "Rescan"}
                </Button>
            </EmptyState>
        {/if}
    {:else}
        <!-- The rows' right padding makes room for the rail while it shows (refresh S29h). -->
        <div class="relative" class:pr-4={railShown} bind:this={rows}>
            {#if railShown}
                <LetterRail {present} {descending} onjump={jump} />
            {/if}

            {#if grouped}
                <div class:opacity-60={libraryView.loading}>
                    <SelectionBar order={ids} />

                    <!-- Headings stick under the pinned toolbar (`--page-pin`, refresh S30a). -->
                    <div class="flex flex-col gap-5">
                        {#each libraryView.groups as group, groupIndex (group.key)}
                            <section class="flex flex-col gap-1" data-group={groupIndex}>
                                <h2
                                    class="text-muted-foreground bg-background sticky top-(--page-pin) z-[1] truncate px-3 py-1.5 text-[11px] font-semibold tracking-[0.07em] uppercase"
                                >
                                    <span class="text-foreground/80">{group.title}</span>
                                    {#if group.subtitle}
                                        <span class="opacity-70"> · {group.subtitle}</span>
                                    {/if}
                                    <span class="opacity-60">({group.tracks.length})</span>
                                </h2>
                                <ul class="flex flex-col">
                                    {#each group.tracks as track, trackIndex (track.id)}
                                        <li>
                                            <TrackRow
                                                {track}
                                                queueIds={ids}
                                                source={{ kind: "library" }}
                                                index={groupOffsets[groupIndex] + trackIndex}
                                                selectable={ids}
                                                showTags={libraryView.showTags}
                                                detail={detailOf(track)}
                                            />
                                        </li>
                                    {/each}
                                </ul>
                            </section>
                        {/each}
                    </div>
                </div>
            {:else}
                <!--
                  Virtualised: this is the list that holds an entire library, and it
                  is why the query behind it no longer stops at five hundred rows.
                -->
                <div class:opacity-60={libraryView.loading}>
                    <SelectionBar order={ids} />

                    <!--
                      Everything that decides *which* tracks are listed, and nothing
                      that decides how one of them looks. A rescan or an arriving
                      cover replaces the array without changing the answer to "what am
                      I looking at", and must not move the list.
                    -->
                    <VirtualList
                        rows={libraryView.results}
                        estimateSize={ROW_HEIGHT}
                        key={(track) => track.id}
                        resetKey="{libraryView.query} {libraryView.selectedTagIds.join(
                            ',',
                        )} -{libraryView.excludedTagIds.join(',')} {libraryView.untagged} {libraryView.mode} {libraryView.sort} {libraryView.direction}"
                    >
                        {#snippet row(track, index)}
                            <TrackRow
                                {track}
                                queueIds={ids}
                                source={{ kind: "library" }}
                                {index}
                                selectable={ids}
                                showTags={libraryView.showTags}
                                detail={detailOf(track)}
                            />
                        {/snippet}
                    </VirtualList>
                </div>
            {/if}
        </div>
    {/if}
</PageShell>
