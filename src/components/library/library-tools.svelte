<script lang="ts">
    import ChoiceMenu from "./choice-menu.svelte";
    import LibraryFilter from "./library-filter.svelte";
    import TagsPopover from "./tags-popover.svelte";
    import {
        directional,
        libraryView,
        naturalDirection,
        type LibraryLayout,
    } from "$lib/library-view.svelte";
    import { SORT_OPTIONS, sortLabel, sortOption, type Direction, type Sort } from "$lib/sorting";
    import ArrowDownWideNarrowIcon from "@lucide/svelte/icons/arrow-down-wide-narrow";
    import ArrowUpNarrowWideIcon from "@lucide/svelte/icons/arrow-up-narrow-wide";
    import ChevronDownIcon from "@lucide/svelte/icons/chevron-down";
    import Disc3Icon from "@lucide/svelte/icons/disc-3";
    import ListIcon from "@lucide/svelte/icons/list";
    import UsersIcon from "@lucide/svelte/icons/users";

    /**
     * The library toolbar's right group (refresh S29a-d, S34c), after the
     * lab's `LibraryHeader`: the filter, then Tags, Sort and View. Nothing is
     * disabled by another control: grouping takes the filtered, sorted list.
     *
     * Compact labels (S34c, a constant): View is its icon (the current view's)
     * with its name in the tooltip; Sort keeps its word, the one thing an
     * icon cannot say.
     */

    const option = $derived(sortOption(libraryView.sort));

    /** Sort by, then (only when the field has two directions) its own words, the natural one first. */
    const sortGroups = $derived.by(() => {
        const groups = [
            {
                label: "Sort by",
                options: SORT_OPTIONS.map((o) => ({
                    value: o.id as string,
                    label: sortLabel(o.id, libraryView.searching),
                    hint: o.hint,
                })),
                value: libraryView.sort as string,
                onselect: (v: string) => libraryView.pickSort(v as Sort),
            },
        ];
        if (directional(libraryView.sort)) {
            const natural = naturalDirection(libraryView.sort);
            const other: Direction = natural === "asc" ? "desc" : "asc";
            groups.push({
                label: "Order",
                options: [natural, other].map((d) => ({
                    value: d,
                    label: d === "asc" ? option.asc : option.desc,
                    hint: undefined,
                })),
                value: libraryView.direction,
                onselect: (v: string) => libraryView.setSort(libraryView.sort, v as Direction),
            });
        }
        return groups;
    });

    const layouts: { value: LibraryLayout; label: string }[] = [
        { value: "flat", label: "Flat list" },
        { value: "artist", label: "By artist" },
        { value: "album", label: "By album" },
    ];

    const layoutLabel = $derived(
        layouts.find((l) => l.value === libraryView.layout)?.label ?? "Flat list",
    );

    /**
     * The layout, then what rows carry (refresh S30c, S29h): density is a
     * matter of taste, so each stays one click away. Sort detail is the
     * sorted date or count beside the duration (refresh S29g).
     */
    const viewGroups = $derived([
        {
            label: "View",
            options: layouts,
            value: libraryView.layout,
            onselect: (v: LibraryLayout) => libraryView.setLayout(v),
        },
        {
            kind: "checkbox" as const,
            label: "Show in rows",
            options: [
                { value: "tags", label: "Tags", checked: libraryView.showTags },
                {
                    value: "detail",
                    label: "Sort detail",
                    checked: libraryView.showDetail,
                    hint: "The sorted value (date added, last played, plays) when the row does not already show it.",
                },
                {
                    value: "rail",
                    label: "Letter rail",
                    checked: libraryView.letterRail,
                    hint: "A – Z down the list's edge while it runs by title, artist or album.",
                },
            ],
            ontoggle: (v: string) => {
                if (v === "tags") libraryView.toggleShowTags();
                else if (v === "detail") libraryView.toggleShowDetail();
                else libraryView.toggleLetterRail();
            },
        },
    ]);
</script>

<LibraryFilter
    value={libraryView.query}
    label="Filter library"
    oninput={(v) => libraryView.setQuery(v)}
/>

<TagsPopover />

<ChoiceMenu
    label="Sort: {sortLabel(libraryView.sort, libraryView.searching)}"
    groups={sortGroups}
    width={224}
>
    {#snippet trigger()}
        {#if directional(libraryView.sort)}
            {#if libraryView.direction === "desc"}
                <ArrowDownWideNarrowIcon class="text-muted-foreground size-4" />
            {:else}
                <ArrowUpNarrowWideIcon class="text-muted-foreground size-4" />
            {/if}
        {/if}
        <!-- Both words in one cell, the other one hidden: Default reads Artist at rest and
             Best match while filtering, and the pill keeps the wider one's width either way. -->
        <span class="sort-word">
            {#each [false, true] as searching (searching)}
                <span
                    class:unseen={searching !== libraryView.searching}
                    aria-hidden={searching !== libraryView.searching}
                >
                    {sortLabel(libraryView.sort, searching)}
                </span>
            {/each}
        </span>
        <ChevronDownIcon class="text-muted-foreground size-3.5" />
    {/snippet}
</ChoiceMenu>

<ChoiceMenu label="View: {layoutLabel}" groups={viewGroups} width={192} square>
    {#snippet trigger()}
        {#if libraryView.layout === "artist"}
            <UsersIcon class="size-4" />
        {:else if libraryView.layout === "album"}
            <Disc3Icon class="size-4" />
        {:else}
            <ListIcon class="size-4" />
        {/if}
    {/snippet}
</ChoiceMenu>

<style>
    .sort-word {
        display: grid;
    }

    .sort-word > span {
        grid-area: 1 / 1;
    }

    .unseen {
        visibility: hidden;
    }
</style>
