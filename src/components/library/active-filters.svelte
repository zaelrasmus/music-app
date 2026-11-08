<script lang="ts">
    import TagChip from "$components/tag-chip.svelte";
    import { libraryView } from "$lib/library-view.svelte";
    import { tagStore } from "$lib/tags.svelte";
    import type { TagFilterSource } from "./tags-popover.svelte";

    /**
     * The active tag filters under the toolbar (refresh S29e), only while
     * tags filter: the closed Tags pill shows a count, this strip says which
     * tags and lets each go with its ×. The chips, the match word once two or
     * more are included, then Clear. No left-out chips until the core filters
     * by them (P10).
     */
    interface Props {
        /** Whose filter this is (default: the library's). */
        filter?: TagFilterSource;
    }

    let { filter = libraryView }: Props = $props();

    const words = { all: "all of them", any: "any of them" } as const;

    const included = $derived(
        filter.selectedTagIds
            .map((id) => tagStore.shown.find((t) => t.id === id))
            .filter((t) => t !== undefined),
    );
</script>

{#if included.length > 0}
    <div class="flex flex-wrap items-center gap-1.5" role="group" aria-label="Tag filters">
        {#each included as tag (tag.id)}
            <TagChip
                id={tag.id}
                name={tag.name}
                color={tag.color}
                size="md"
                look="dot"
                onremove={() => filter.toggleTag(tag.id)}
            />
        {/each}
        {#if included.length >= 2}
            <span class="text-muted-foreground px-1 text-xs">{words[filter.mode]}</span>
        {/if}
        <button type="button" class="clear" onclick={() => filter.clearTags()}>Clear</button>
    </div>
{/if}

<style>
    .clear {
        height: 26px;
        border-radius: 6px;
        padding: 0 6px;
        color: var(--muted-foreground);
        font-size: 12px;
        font-weight: 500;
        transition: color 120ms var(--ease-standard);
    }

    .clear:hover,
    .clear:focus-visible {
        color: var(--foreground);
        outline: none;
        text-decoration: underline;
        text-underline-offset: 3px;
    }
</style>
