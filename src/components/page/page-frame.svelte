<script lang="ts" module>
    import { getContext, setContext } from "svelte";

    /**
     * What the page's head tells its frame (refresh S42a): the toolbar is
     * stuck (docked in the bar or pinned under it), whether that is docked in
     * the bar, and whether its pinned band wears the Toolbar tone (S43a). The
     * frame shows the gutter's cap and band from it.
     */
    export type FrameState = { stuck: boolean; docked: boolean; toned: boolean };

    const FRAME = Symbol("page-frame");

    /** The enclosing frame's state, for the head (none outside a frame). */
    export function pageFrame(): FrameState | undefined {
        return getContext<FrameState | undefined>(FRAME);
    }
</script>

<script lang="ts">
    import type { Snippet } from "svelte";
    import { provideScrollContainer } from "$lib/scroll-container.svelte";
    import { titlebar } from "$lib/titlebar.svelte";
    import { TOOLBAR_PADDING, TOOLBAR_RADIUS, TOOLBAR_SIZE, TOOLBAR_TONE } from "./page-look";

    /**
     * A page's frame, ported from the lab's `PageFrame` (refresh S35, S41):
     * the root that carries the toolbar's look, and the page's one scroller.
     *
     * The look (S34) is custom properties on the root, read by the head's
     * controls and by the page's own buttons in the same shape
     * (`.page-button`): `--lib-control` (height), `--lib-radius`, `--lib-pad`,
     * `--lib-pad-start` and `--lib-pad-end`, and the Filled colours
     * `--lib-fill` and its hover and open steps, `--lib-primary` and
     * `--lib-primary-fg` (Play). Filled mixes the theme's foreground into its
     * background rather than naming colours, so the light theme gets the same
     * steps the other way round. The `library` class is the lab's name for
     * the root, kept so the parts style against it.
     *
     * The head goes inside the scroller with the rows (`page-header.svelte`),
     * so the pinned toolbar is sticky in it. The scroller has no side padding
     * of its own, so the pinned toolbar spans its full width; `pin` is the
     * pinned block's height; where the block ends (`pinEnd`), as
     * `scroll-padding-top`, keeps jumps and keyboard focus clear of it. The scroller keeps its scrollbar's gutter
     * while the list is too short to scroll, or the pinned toolbar would widen
     * by it and its right end slide over.
     *
     * Title bar (S41f): every page reaches up under the title bar by its
     * height, whatever the Presence and When scrolling settings: the column
     * starts at the window top, and so does the scroller, its scrollbar's
     * track starting under the bar. The root carries `stuck` while the head
     * reports its toolbar stuck (S42a). The scroller cannot paint in its
     * scrollbar's gutter, so the bar's backdrop goes on there as a cap of the
     * same look (`gutter-cap`), or the bar's hairline would stop 10px short of
     * the column's edge.
     *
     * The Toolbar tone (S42b, S43a, `--toolbar-tone`): the foreground at the
     * tone's share, laid over the surface of the toolbar's band only while it
     * is pinned under the bar (`toned`). The same layer goes over the gutter
     * (`gutter-band`, from the bar's foot down the pinned block), or the band
     * would end 10px short in a plain strip; translucent, it leaves the
     * scrollbar's thumb visible under it.
     *
     * Not ported from the lab: the page backdrop (the playlist page's, P7)
     * and the aside beside the scroller (the library's letter rail, P3).
     */
    interface Props {
        /** The pinned block's height, px (scroll padding). */
        pin?: number;
        /** The scroller's contents: the head, then the rows. */
        children: Snippet;
    }

    let { pin = 0, children }: Props = $props();

    /** How far the page reaches up under the title bar: the bar's height. */
    const reach = $derived(titlebar.height);

    let scroller = $state<HTMLElement>();
    provideScrollContainer(() => scroller);

    /** Set by the head: Dynamic shows the bar's backdrop only while the toolbar is stuck. */
    const frame = $state<FrameState>({ stuck: false, docked: false, toned: false });
    setContext(FRAME, frame);
    const capShown = $derived(titlebar.presence === "always" || frame.stuck);
    /** Under the bar: the pinned band's tone beside it, while the band wears it. */
    const bandShown = $derived(frame.toned && pin > reach);
    /**
     * Where the pinned block ends, px from the scroller's top, for the rows'
     * own sticky headings (`--page-pin`): docked, the band from the window top;
     * under the bar, the band from the bar's foot; no band, the bar's foot.
     */
    const pinEnd = $derived(pin > 0 && titlebar.whenScrolling === "bar" ? pin : reach + pin);
</script>

<div
    class="library filled flex min-h-0 flex-col"
    class:stuck={frame.stuck}
    style:--lib-control="{TOOLBAR_SIZE}px"
    style:--lib-radius="{TOOLBAR_RADIUS}px"
    style:--lib-pad="{TOOLBAR_PADDING.pad}px"
    style:--lib-pad-start="{TOOLBAR_PADDING.start}px"
    style:--lib-pad-end="{TOOLBAR_PADDING.end}px"
    style:--toolbar-tone="color-mix(in srgb, var(--foreground) {TOOLBAR_TONE}%, transparent)"
    style:--page-pin="{pinEnd}px"
    style:margin-top="{-reach}px"
    style:height="calc(100% + {reach}px)"
>
    <div class="relative min-h-0 flex-1">
        <div
            bind:this={scroller}
            class="scroller h-full overflow-y-auto"
            style:scroll-padding-top="{pinEnd}px"
            style:--reach="{reach}px"
        >
            {@render children()}
        </div>

        <div data-tauri-drag-region class="gutter-cap" class:shown={capShown} style:height="{reach}px" aria-hidden="true"></div>
        <div
            class="gutter-band"
            class:shown={bandShown}
            style:top="{reach}px"
            style:height="{Math.max(0, pin - reach)}px"
            aria-hidden="true"
        ></div>
    </div>
</div>

<style>
    /*
     * Filled (S34b): no border (kept transparent, so the controls measure as
     * an outlined one would), the foreground at 8% under every control, a
     * step more on hover and another while pressed or open. Play stays the
     * theme's primary (L53).
     */
    .library {
        --lib-border: transparent;
        --lib-fill: color-mix(in oklch, var(--foreground) 8%, transparent);
        --lib-fill-hover: color-mix(in oklch, var(--foreground) 12%, transparent);
        --lib-fill-open: color-mix(in oklch, var(--foreground) 16%, transparent);
        --lib-primary: var(--primary);
        --lib-primary-fg: var(--primary-foreground);
    }

    /* A page's own button in the toolbar's size, corners and look (S33, S34b). */
    .library :global(.page-button) {
        display: inline-flex;
        flex-shrink: 0;
        align-items: center;
        justify-content: center;
        gap: 8px;
        height: var(--lib-control);
        border: 1px solid var(--lib-border);
        border-radius: var(--lib-radius);
        background: var(--lib-fill);
        padding-inline: var(--lib-pad);
        font-size: 13px;
        font-weight: 500;
        transition: background-color var(--default-transition-duration, 150ms) var(--ease-standard);
    }

    .library :global(.page-button:hover) {
        background: var(--lib-fill-hover);
    }

    .library :global(.page-button:active),
    .library :global(.page-button[aria-expanded="true"]),
    .library :global(.page-button[aria-pressed="true"]) {
        background: var(--lib-fill-open);
    }

    /* A square one, for an icon alone. */
    .library :global(.page-button.square) {
        width: var(--lib-control);
        padding-inline: 0;
    }

    /* Held while nothing overflows: the toolbar's width never depends on the list's length. */
    .scroller {
        scrollbar-gutter: stable;
    }

    /* The app's scrollbar (`layout.css`): a floating thumb, no track. */
    .scroller::-webkit-scrollbar {
        width: 10px;
    }

    /* Reaching: the thumb never runs up into the title bar. */
    .scroller::-webkit-scrollbar-track {
        background: transparent;
        margin-top: var(--reach);
    }

    .scroller::-webkit-scrollbar-thumb {
        background-color: color-mix(in oklch, var(--foreground) 18%, transparent);
        border-radius: 999px;
        border: 3px solid transparent;
        background-clip: content-box;
    }

    .scroller::-webkit-scrollbar-thumb:hover {
        background-color: color-mix(in oklch, var(--foreground) 32%, transparent);
    }

    /* The bar's backdrop over the scrollbar's gutter, shown as the head's `bar-shade` is (S41b). */
    .gutter-cap {
        position: absolute;
        top: 0;
        right: 0;
        z-index: 3;
        width: 10px;
        background: var(--background);
        box-shadow: inset 0 -1px 0 color-mix(in oklch, var(--border) 60%, transparent);
        opacity: 0;
        pointer-events: none;
        transition: opacity 150ms var(--ease-standard);
    }

    /* Shown, it is the bar: it drags the window. */
    .gutter-cap.shown {
        opacity: 1;
        pointer-events: auto;
    }

    /* The pinned band's Toolbar tone over the scrollbar's gutter (S43a); never a target (the thumb is under it). */
    .gutter-band {
        position: absolute;
        right: 0;
        z-index: 3;
        width: 10px;
        background: var(--toolbar-tone);
        opacity: 0;
        pointer-events: none;
        transition: opacity 150ms var(--ease-standard);
    }

    .gutter-band.shown {
        opacity: 1;
    }
</style>
