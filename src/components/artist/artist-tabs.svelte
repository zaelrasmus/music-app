<script lang="ts">
    import { tabLabel, type ArtistPage, type ArtistTab } from "$lib/artist-page.svelte";
    import { catalogName } from "$components/search/format";

    /**
     * The artist page's tabs (odd/tasks/artist-page.md S5; the artboard's
     * `.tabs`), pinned with the toolbar: the tabs this artist has, each
     * with how much is behind it when that is known, "…" while it loads.
     *
     * One tab stop: the selected tab. Arrows move and select, Home and End
     * jump (automatic activation, as the artboard).
     */
    interface Props {
        page: ArtistPage;
        onselect: (tab: ArtistTab) => void;
    }

    let { page, onselect }: Props = $props();

    let list = $state<HTMLElement | null>(null);

    function onkeydown(event: KeyboardEvent) {
        const tabs = page.tabs;
        const at = tabs.indexOf(page.tab);
        let next: number;
        if (event.key === "ArrowRight") next = (at + 1) % tabs.length;
        else if (event.key === "ArrowLeft") next = (at - 1 + tabs.length) % tabs.length;
        else if (event.key === "Home") next = 0;
        else if (event.key === "End") next = tabs.length - 1;
        else return;
        event.preventDefault();
        onselect(tabs[next]);
        list?.querySelector<HTMLElement>(`#artist-tab-${tabs[next]}`)?.focus({ preventScroll: true });
    }
</script>

<div
    bind:this={list}
    class="tabs"
    role="tablist"
    tabindex="-1"
    aria-label="{page.header.title} on {catalogName(page.source ?? page.collection.provider)}"
    {onkeydown}
>
    {#each page.tabs as tab (tab)}
        {@const selected = tab === page.tab}
        {@const section = page.section(tab)}
        {@const count = page.count(tab)}
        <button
            type="button"
            role="tab"
            class="tab"
            id="artist-tab-{tab}"
            aria-selected={selected}
            aria-controls="artist-panel"
            tabindex={selected ? 0 : -1}
            onclick={() => onselect(tab)}
        >
            {tabLabel(page.source, tab)}
            {#if section?.status === "loading"}
                <span class="n" aria-label="loading">…</span>
            {:else if count !== null}
                <span class="n">{count}</span>
            {/if}
        </button>
    {/each}
</div>

<style>
    .tabs {
        display: flex;
        gap: 4px;
        box-shadow: inset 0 -1px 0 var(--border);
    }

    .tabs:focus {
        outline: none;
    }

    .tab {
        position: relative;
        display: inline-flex;
        height: 40px;
        align-items: center;
        gap: 6px;
        border-radius: 6px 6px 0 0;
        padding: 0 12px;
        color: var(--muted-foreground);
        font-size: 13px;
        font-weight: 500;
        white-space: nowrap;
        transition:
            color 120ms var(--ease-standard),
            background-color 120ms var(--ease-standard);
    }

    .tab:hover {
        background: color-mix(in oklch, var(--fill-ink) calc(4% * var(--fill-boost)), transparent);
        color: var(--foreground);
    }

    .tab[aria-selected="true"] {
        color: var(--foreground);
    }

    /* The selected tab's underline, on the bar's hairline. */
    .tab[aria-selected="true"]::after {
        content: "";
        position: absolute;
        right: 12px;
        bottom: 0;
        left: 12px;
        height: 2px;
        border-radius: 2px;
        background: var(--foreground);
    }

    .tab:focus-visible {
        outline: none;
        box-shadow: inset 0 0 0 2px var(--ring);
    }

    .n {
        font-size: 11px;
        font-variant-numeric: tabular-nums;
        opacity: 0.7;
    }
</style>
