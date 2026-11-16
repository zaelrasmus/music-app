<script lang="ts">
    import TagChip from "$components/tag-chip.svelte";
    import type { TagMode } from "$lib/bindings/TagMode";
    import { libraryView } from "$lib/library-view.svelte";
    import { tagHue } from "$lib/tag-colors";
    import { tagStore } from "$lib/tags.svelte";
    import MinusIcon from "@lucide/svelte/icons/minus";
    import XIcon from "@lucide/svelte/icons/x";
    import type { TagFilterSource } from "./tags-popover.svelte";

    /**
     * The active tag filters under the toolbar (refresh S29e), only while
     * tags filter: the closed Tags pill shows a count, this strip says which
     * tags and lets each go with its ×. Included first, then the left-out
     * ones (a minus and a struck name), Untagged, the match word once two or
     * more are included, then Clear.
     */
    interface Props {
        /** Whose filter this is (default: the library's). */
        filter?: TagFilterSource;
    }

    let { filter = libraryView }: Props = $props();

    const words: Record<TagMode, string> = {
        all: "all of them",
        any: "any of them",
        exact: "exactly these",
    };

    const shownTags = (ids: number[]) =>
        ids.map((id) => tagStore.shown.find((t) => t.id === id)).filter((t) => t !== undefined);
    const included = $derived(shownTags(filter.selectedTagIds));
    const excluded = $derived(shownTags(filter.excludedTagIds ?? []));
    const untagged = $derived(filter.untagged ?? false);
</script>

{#if included.length > 0 || excluded.length > 0 || untagged}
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
        {#each excluded as tag (tag.id)}
            <!-- The Dot chip's md look, marked: TagChip has no left-out state. -->
            <span class="chip excluded" style:--tag-h={tagHue(tag.id, tag.color)} title="Without {tag.name}">
                <MinusIcon class="size-3 shrink-0" stroke-width={2.4} aria-label="Without" />
                <span class="dot" aria-hidden="true"></span>
                <span class="name">{tag.name}</span>
                <button
                    type="button"
                    class="remove"
                    aria-label="Remove filter without {tag.name}"
                    onclick={() => filter.toggleExclude?.(tag.id)}
                >
                    <XIcon class="size-3" />
                </button>
            </span>
        {/each}
        {#if untagged}
            <span class="chip">
                <span class="name">Untagged</span>
                <button
                    type="button"
                    class="remove"
                    aria-label="Remove filter Untagged"
                    onclick={() => filter.toggleUntagged?.()}
                >
                    <XIcon class="size-3" />
                </button>
            </span>
        {/if}
        {#if included.length >= 2}
            <span class="text-muted-foreground px-1 text-xs">{words[filter.mode]}</span>
        {/if}
        <button type="button" class="clear" onclick={() => filter.clearTags()}>Clear</button>
    </div>
{/if}

<style>
    /* TagChip's md Dot look, for the chips it cannot draw: left out, and Untagged (not a tag). */
    .chip {
        display: inline-flex;
        max-width: 14rem;
        align-items: center;
        gap: 4px;
        border: 1px solid transparent;
        border-radius: 999px;
        background: color-mix(in oklch, var(--foreground) 6%, transparent);
        padding: 2px 10px;
        color: var(--muted-foreground);
        font-size: 12px;
        font-weight: 500;
    }

    .dot {
        width: 6px;
        height: 6px;
        flex-shrink: 0;
        border-radius: 999px;
        background: oklch(0.7 0.15 var(--tag-h));
    }

    .name {
        min-width: 0;
        overflow: hidden;
        text-overflow: ellipsis;
        white-space: nowrap;
    }

    .excluded .name {
        text-decoration: line-through;
        text-decoration-color: color-mix(in oklch, currentColor 55%, transparent);
    }

    .remove {
        margin-right: -2px;
        flex-shrink: 0;
        border-radius: 999px;
        opacity: 0.6;
        transition: opacity 120ms var(--ease-standard);
    }

    .remove:hover,
    .remove:focus-visible {
        opacity: 1;
        outline: none;
    }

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
