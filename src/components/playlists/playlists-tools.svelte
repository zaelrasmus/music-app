<script lang="ts">
    import ChoiceMenu from "$components/library/choice-menu.svelte";
    import LibraryFilter from "$components/library/library-filter.svelte";
    import {
        PLAYLIST_GRID_SORTS,
        playlistStore,
        type KindFilter,
        type PlaylistSort,
        type PlaylistsView,
    } from "$lib/playlists.svelte";
    import { KIND_LABELS, PLAYLIST_KINDS } from "$lib/sidebar.svelte";
    import type { Direction } from "$lib/sorting";
    import ArrowDownWideNarrowIcon from "@lucide/svelte/icons/arrow-down-wide-narrow";
    import ArrowUpNarrowWideIcon from "@lucide/svelte/icons/arrow-up-narrow-wide";
    import ChevronDownIcon from "@lucide/svelte/icons/chevron-down";
    import LayoutGridIcon from "@lucide/svelte/icons/layout-grid";
    import ListIcon from "@lucide/svelte/icons/list";

    /**
     * The Playlists index toolbar's right group (refresh S38a), the library's
     * (`library-tools.svelte`) in its words: the filter ("Filter playlists",
     * by name, and by the artists an automatic playlist fills from), Kind
     * (All, then the sidebar's three kinds; not remembered), Sort (the
     * sidebar's four orders, sorted by the core, remembered) and View (Grid /
     * List, remembered; its icon only, as the library's View).
     *
     * Sort keeps today's way round (Order, the natural one first), which
     * the lab does not have. Kind and Sort hold every word they can show in
     * one cell, the others unseen, so picking one never resizes the pill
     * and nothing left of it moves.
     */

    const kinds: { value: KindFilter; label: string }[] = [
        { value: "all", label: "All kinds" },
        ...PLAYLIST_KINDS.map((k) => ({ value: k as KindFilter, label: KIND_LABELS[k] })),
    ];

    const kindLabel = $derived(kinds.find((k) => k.value === playlistStore.kind)?.label ?? "All kinds");
    const kindGroups = $derived([
        {
            label: "Kind",
            options: kinds.map((k) => ({ value: k.value, label: k.value === "all" ? "All" : k.label })),
            value: playlistStore.kind,
            onselect: (v: KindFilter) => (playlistStore.kind = v),
        },
    ]);

    const option = $derived(
        PLAYLIST_GRID_SORTS.find((o) => o.id === playlistStore.gridSort) ?? PLAYLIST_GRID_SORTS[0],
    );
    /** The way each order reads first, as the sidebar has it. */
    const natural = (sort: PlaylistSort): Direction => (sort === "name" ? "asc" : "desc");

    const sortGroups = $derived.by(() => {
        const first = natural(playlistStore.gridSort);
        const other: Direction = first === "asc" ? "desc" : "asc";
        return [
            {
                label: "Sort by",
                options: PLAYLIST_GRID_SORTS.map((o) => ({ value: o.id as string, label: o.label })),
                value: playlistStore.gridSort as string,
                onselect: (v: string) => {
                    if (v !== playlistStore.gridSort) void playlistStore.setGridSort(v as PlaylistSort);
                },
            },
            {
                label: "Order",
                options: [first, other].map((d) => ({
                    value: d as string,
                    label: d === "asc" ? option.asc : option.desc,
                })),
                value: playlistStore.gridDirection as string,
                onselect: (v: string) => void playlistStore.setGridSort(playlistStore.gridSort, v as Direction),
            },
        ];
    });

    const views: { value: PlaylistsView; label: string }[] = [
        { value: "grid", label: "Grid" },
        { value: "list", label: "List" },
    ];
    const viewLabel = $derived(playlistStore.view === "grid" ? "Grid" : "List");
    const viewGroups = $derived([
        {
            label: "View",
            options: views,
            value: playlistStore.view,
            onselect: (v: PlaylistsView) => playlistStore.setView(v),
        },
    ]);
</script>

<LibraryFilter
    value={playlistStore.listQuery}
    label="Filter playlists"
    oninput={(v) => (playlistStore.listQuery = v)}
/>

<ChoiceMenu label="Kind: {kindLabel}" groups={kindGroups} width={176}>
    {#snippet trigger()}
        <span class="words">
            {#each kinds as k (k.value)}
                <span class:unseen={k.value !== playlistStore.kind} aria-hidden={k.value !== playlistStore.kind}>
                    {k.label}
                </span>
            {/each}
        </span>
        <ChevronDownIcon class="text-muted-foreground size-3.5" />
    {/snippet}
</ChoiceMenu>

<ChoiceMenu label="Sort: {option.label}" groups={sortGroups} width={208}>
    {#snippet trigger()}
        {#if playlistStore.gridDirection === "desc"}
            <ArrowDownWideNarrowIcon class="text-muted-foreground size-4" />
        {:else}
            <ArrowUpNarrowWideIcon class="text-muted-foreground size-4" />
        {/if}
        <span class="words">
            {#each PLAYLIST_GRID_SORTS as o (o.id)}
                <span class:unseen={o.id !== playlistStore.gridSort} aria-hidden={o.id !== playlistStore.gridSort}>
                    {o.label}
                </span>
            {/each}
        </span>
        <ChevronDownIcon class="text-muted-foreground size-3.5" />
    {/snippet}
</ChoiceMenu>

<ChoiceMenu label="View: {viewLabel}" groups={viewGroups} width={160} square>
    {#snippet trigger()}
        {#if playlistStore.view === "grid"}
            <LayoutGridIcon class="size-4" />
        {:else}
            <ListIcon class="size-4" />
        {/if}
    {/snippet}
</ChoiceMenu>

<style>
    .words {
        display: grid;
    }

    .words > span {
        grid-area: 1 / 1;
    }

    .unseen {
        visibility: hidden;
    }
</style>
