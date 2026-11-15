<script lang="ts">
    import type { Snippet } from "svelte";
    import PageHeader from "$components/page/page-header.svelte";
    import SearchField from "$components/search-field.svelte";
    import { KIND_LABELS, KINDS, providerSearch } from "$lib/provider-search.svelte";

    /**
     * The Search page's head (refresh S40b, c, i; port S12), ported from the
     * lab's `SearchHeader` onto the shared `page/page-header.svelte`: the
     * same title block, band, docking and pinning as every page.
     *
     * Title "Search" and a meta line saying what the list is ("25 songs on YT
     * Music"; before typing, "Songs on YT Music"). The toolbar row: the hero
     * field first (`search-field.svelte`), the free space, then the source as
     * one segmented control, YT Music · YouTube · SoundCloud, as the backend
     * lists them (remembered; switching keeps the query and reruns it). The
     * head lifts the 36px row by half its extra height under the bar and
     * centres it in the bar docked, so its centre stays on the other pages'
     * line. No docked name: the field says where you are.
     *
     * Under the row, pinned with it (the library's active filters' place):
     * the kind chips Songs · Playlists · Artists, one always selected; a kind
     * the source cannot answer stays in its place, dimmed, with a tooltip
     * saying where it can be found (S40c), so nothing appears, disappears or
     * moves when the source changes. Errors: one line under the chips with
     * Retry (S40i).
     */
    interface Props {
        /** The results or the start, after the pinned toolbar. */
        children?: Snippet;
        pinHeight?: number;
        titleHeight?: number;
    }

    let { children, pinHeight = $bindable(0), titleHeight = $bindable(0) }: Props = $props();

    const answer = $derived(providerSearch.answer);

    const meta = $derived.by(() => {
        if (!answer) return `${KIND_LABELS[providerSearch.kind]} on ${providerSearch.providerName}`;
        const n = answer.kind === "track" ? answer.tracks.length : answer.collections.length;
        const word = KIND_LABELS[answer.kind].toLowerCase();
        const name = providerSearch.sources.find((s) => s.id === answer.source)?.name ?? providerSearch.providerName;
        return `${n === 0 ? "No" : n} ${n === 1 ? word.slice(0, -1) : word} on ${name}`;
    });
</script>

{#snippet title()}
    <h1 class="truncate text-[28px] leading-[1.15] font-bold tracking-[-0.02em]">Search</h1>
    <p class="text-muted-foreground mt-1 truncate text-[13px]">{meta}</p>
{/snippet}

{#snippet row(free: Snippet)}
    <SearchField
        value={providerSearch.query}
        label="Search {providerSearch.providerName}"
        busy={providerSearch.busy}
        oninput={(v) => providerSearch.queueSearch(v)}
        onenter={() => providerSearch.searchNow()}
    />

    {@render free()}

    <!-- The source: one choice, always one on (a segmented control). -->
    <div class="sources" role="radiogroup" aria-label="Search on">
        {#each providerSearch.sources as source (source.id)}
            {@const selected = providerSearch.source === source.id}
            <button
                type="button"
                role="radio"
                aria-checked={selected}
                class="source"
                class:selected
                onclick={() => providerSearch.setProvider(source.id)}
            >
                {source.name}
            </button>
        {/each}
    </div>
{/snippet}

{#snippet strip()}
    <div class="kinds" role="radiogroup" aria-label="Search for">
        {#each KINDS as kind (kind)}
            {@const can = providerSearch.canSearch(providerSearch.source, kind)}
            {@const selected = providerSearch.kind === kind}
            <!-- Not `disabled`: a disabled button shows no tooltip, and the tooltip is the point. -->
            <button
                type="button"
                role="radio"
                aria-checked={selected}
                aria-disabled={!can}
                class="kind"
                class:selected
                class:unavailable={!can}
                title={can ? undefined : providerSearch.whyNot(kind)}
                onclick={() => providerSearch.setKind(kind)}
            >
                {KIND_LABELS[kind]}
            </button>
        {/each}
    </div>
    {#if providerSearch.error}
        <p class="error" role="alert">
            <span class="selectable min-w-0 truncate" title={providerSearch.error}>
                {providerSearch.error}
            </span>
            <button type="button" class="retry" onclick={() => providerSearch.retry()}>Retry</button>
        </p>
    {/if}
{/snippet}

<PageHeader {title} {row} {strip} bind:pinHeight bind:titleHeight>
    {@render children?.()}
</PageHeader>

<style>
    /* The source: a segmented control in the toolbar's size and corners, at the row's right end. */
    .sources {
        display: flex;
        height: var(--lib-control, 28px);
        flex-shrink: 0;
        align-items: center;
        gap: 2px;
        border-radius: var(--lib-radius, 8px);
        background: var(--lib-fill, color-mix(in oklch, var(--foreground) 8%, transparent));
        padding: 2px;
    }

    .source {
        height: 100%;
        border-radius: calc(var(--lib-radius, 8px) - 2px);
        padding-inline: 10px;
        color: var(--muted-foreground);
        font-size: 13px;
        font-weight: 500;
        white-space: nowrap;
        transition:
            background-color 120ms var(--ease-standard),
            color 120ms var(--ease-standard);
    }

    .source:hover {
        color: var(--foreground);
    }

    .source.selected {
        background: var(--background);
        color: var(--foreground);
        box-shadow: 0 1px 2px rgb(0 0 0 / 0.3);
    }

    .source:focus-visible,
    .kind:focus-visible,
    .retry:focus-visible {
        outline: none;
        box-shadow: 0 0 0 2px var(--ring);
    }

    .kinds {
        display: flex;
        align-items: center;
        gap: 8px;
    }

    /* Round, as the app's filter chips; the selected one the theme's bright fill. */
    .kind {
        height: 28px;
        border-radius: 999px;
        background: color-mix(in oklch, var(--foreground) 8%, transparent);
        padding-inline: 12px;
        font-size: 13px;
        font-weight: 500;
        transition:
            background-color 120ms var(--ease-standard),
            opacity 120ms var(--ease-standard);
    }

    .kind:hover {
        background: color-mix(in oklch, var(--foreground) 12%, transparent);
    }

    .kind.selected {
        background: var(--foreground);
        color: var(--background);
    }

    .kind.unavailable {
        opacity: 0.38;
        cursor: not-allowed;
    }

    .kind.unavailable:hover {
        background: color-mix(in oklch, var(--foreground) 8%, transparent);
    }

    .error {
        display: flex;
        align-items: center;
        gap: 12px;
        color: var(--destructive);
        font-size: 13px;
    }

    .retry {
        flex-shrink: 0;
        border-radius: 6px;
        padding: 2px 8px;
        color: var(--foreground);
        font-weight: 600;
    }

    .retry:hover {
        background: color-mix(in oklch, var(--foreground) 10%, transparent);
    }
</style>
