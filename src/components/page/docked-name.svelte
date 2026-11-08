<script lang="ts">
    /**
     * A page's name in its docked band (refresh S34e), ported from the lab's
     * `DockedName`: "Library · 1000 songs", the name then its meta, one line
     * that ends in an ellipsis before whatever follows it.
     *
     * It fills a box the head keeps for it (absolutely, so it takes no room
     * and nothing moves when it shows), and only fades: no slide, no size
     * change, so it is never a layout shift. The head decides when it shows
     * (the page's title out of view, room for it). It is never a target:
     * pointers pass through to the band under it, which drags the window,
     * and it is hidden from assistive tech, which reads the page's own title.
     *
     * A page with a cover (the playlist page, refresh S35b) puts a 20px copy
     * of it before the name (`cover`, marked `data-docked-cover`); the whole
     * line is `data-docked-name`, as wide as what it shows. The head centres
     * the Hint glow on one or the other (S43c, S44a).
     */
    import type { Snippet } from "svelte";

    interface Props {
        name: string;
        /** Read after the name, muted ("1000 songs"); nothing when empty. */
        meta?: string;
        /** The page's cover, drawn 20px before the name. */
        cover?: Snippet;
        shown: boolean;
    }

    let { name, meta = "", cover, shown }: Props = $props();
</script>

<div class="docked-name" class:shown aria-hidden="true">
    <span class="line" data-docked-name
        >{#if cover}<span class="thumb" data-docked-cover>{@render cover()}</span>{/if}<span class="name">{name}</span>{#if meta}<span class="meta">{` · ${meta}`}</span>{/if}</span
    >
</div>

<style>
    .docked-name {
        position: absolute;
        inset: 0;
        overflow: hidden;
        opacity: 0;
        pointer-events: none;
        font-size: 13px;
        line-height: var(--lib-control, 36px);
        text-overflow: ellipsis;
        white-space: nowrap;
        user-select: none;
        transition: opacity 200ms var(--ease-standard);
    }

    .shown {
        opacity: 1;
    }

    /* As wide as what it shows, never past the box; the ellipsis is its own. */
    .line {
        display: inline-block;
        max-width: 100%;
        overflow: hidden;
        text-overflow: ellipsis;
        vertical-align: top;
    }

    .name {
        font-weight: 600;
    }

    /* On the text's middle; 8px to the name, as the toolbar's gap. */
    .thumb {
        display: inline-block;
        width: 20px;
        height: 20px;
        margin-right: 8px;
        overflow: hidden;
        border-radius: 4px;
        vertical-align: middle;
        translate: 0 -1px;
    }

    .meta {
        color: var(--muted-foreground);
    }

    @media (prefers-reduced-motion: reduce) {
        .docked-name {
            transition-duration: 1ms;
        }
    }
</style>
