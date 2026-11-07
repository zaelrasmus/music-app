<script lang="ts" module>
    import { CARD_GAP, CARD_HEADER } from "$lib/right-panel.svelte";

    /**
     * The toolbar's row at rest, px: the lab's 36 whatever the controls'
     * size, so smaller controls sit centred in it and the title, the row's
     * centre line and the first row of the list never move with the size. A
     * page row taller than it (Search's field) lifts by half the difference
     * under the bar, so its centre stays on the same line.
     */
    const ROW = 36;
    /** Presence Always: the title's top, px under the bar, on every page (refresh S42c). */
    const ALWAYS_TOP = 24;
    /** Blends with the page, right panel tabs below the bar: the title's cap line on the card's tab row (S30b). */
    const BLEND_TOP = 12;
    /**
     * Blends with the page, right panel tabs in the bar (S30b): the panel's
     * first row under the bar is Queue's Up next / Recently played, a 13px
     * line centred ~15px below the bar, and the title's cap centre sits
     * 17.6px below its line box's top, so the heading alone is pulled up 3px
     * (its ink still starts under the bar).
     */
    const RAISED_TOP = -3;
    /**
     * Under the bar: the air over a pinned toolbar's 36px row, px (S42b, d),
     * whatever the right panel: the row centred on a card's tab row (the
     * card's gap and half its header, less half the row), 16px over 28px
     * controls. With the panel's tabs in the bar it keeps the same air: its
     * first row centres ~15px under the bar, too close to the bar's line for
     * a toolbar to centre on it.
     */
    const UNDER_AIR = CARD_GAP + CARD_HEADER / 2 - ROW / 2;
    /** The title and the toolbar, and the toolbar and the list, px apart at rest. */
    const GAP = 16;
    /** The least free space the docked name shows in, px: "Library" and an ellipsis. */
    const NAME_ROOM = 72;
    /** The title bar's sidebar toggle ends here, px from the window's left edge, and 8px of air past it. */
    const TOGGLE_END = 44 + 8;
    /** The page's gutter, px (`px-8`). */
    const GUTTER = 32;

    /** The nearest ancestor that scrolls: the page's scroller, the observers' root. */
    function scrollParent(node: HTMLElement): HTMLElement | null {
        for (let at = node.parentElement; at; at = at.parentElement) {
            if (/auto|scroll/.test(getComputedStyle(at).overflowY)) return at;
        }
        return null;
    }
</script>

<script lang="ts">
    import type { Snippet } from "svelte";
    import { titlebar } from "$lib/titlebar.svelte";
    import { rightPanel } from "$lib/right-panel.svelte";
    import DockedName from "./docked-name.svelte";
    import { pageFrame } from "./page-frame.svelte";

    /**
     * A page's head, ported from the lab's `PageHeader` (refresh S35, S41-S43)
     * in its Scroll mode, the lab's default: the page's title block over its
     * toolbar, rendered inside the page's scroller before the rows. The title
     * block scrolls away with them; the toolbar is sticky, opaque, above the
     * rows. The page brings the title (`title`), its toolbar row (`row`, handed
     * the free space that holds the docked name), what goes under the row
     * (`strip`) and the words for its docked name. The toolbar's contents stay
     * each page's own until its redesign (P3+); the lab's Play, Shuffle and
     * filter are not here.
     *
     * Top spacing (S30b, S42), from the settings alone, never from whether
     * the right panel is open or floating, so opening or closing it never
     * moves the page: Presence Always puts the title 24px under the bar;
     * Blends with the page 12px with the panel's tabs below the bar, and
     * pulls the heading up 3px with them in the bar (`--head-top` below 0
     * moves the title block's `h1` only). A toolbar pinned under the bar
     * keeps `UNDER_AIR` over its row.
     *
     * The title bar (S41): the page reaches up under the bar in every setting
     * (`page-frame.svelte`) and the head pads its title down by the bar's
     * height, so at rest everything sits under the bar. The bar's backdrop
     * (`bar-shade`: the window's surface, the bar's height, a hairline at its
     * foot) lies over the rows and under the pinned toolbar: always (Always)
     * or only once the toolbar is stuck, fading in over 150ms (Blends, S42a).
     * The head tells the frame (`pageFrame()`), which shows the gutter's cap
     * from it. Shown, the backdrop takes the pointer and drags the window.
     *
     * When scrolling, Toolbar under the bar: the toolbar sticks at the bar's
     * foot, and while it is stuck there its band wears the Toolbar tone
     * (S43a), fading in over 150ms.
     *
     * When scrolling, Toolbar in the bar (S32): the pinned block is the
     * docked band, the row as tall as the bar (the row centred in it) and the
     * strip under it, opaque on the window's surface, no line. Scrolling
     * carries it up until it docks at the window top, where its row is the
     * bar's row (the bar grew to fit it, S41a), over the bar's backdrop. It is
     * the same element all along, so a field keeps focus and a menu stays
     * open through the handoff, and nothing in it changes size or x: its ends
     * keep the bar's buttons clear at rest too, or a docked right panel with
     * its tabs in the bar, open or closed, so opening the panel never moves
     * the toolbar. The title and the empty top
     * are plain space, so the bar over them still drags the window.
     *
     * Docked name (S34e, docking only): once the page's title has scrolled
     * out (`watch`, its last line), its name and meta fade into the free
     * space the row was handed, an ellipsis before what follows. The free
     * space is there in every mode, so the name takes no room and moves
     * nothing.
     *
     * A page without a toolbar has no band: the bar's backdrop shows with
     * Blends once its title block has passed under the bar.
     */
    interface Props {
        /** The page's title block. */
        title: Snippet;
        /** The toolbar's row; renders the free space it is handed between its two ends. */
        row?: Snippet<[Snippet]>;
        /** Under the row, pinned with it (filters, notes). */
        strip?: Snippet;
        /** The title block's last line: the docked name waits until it has scrolled out. */
        watch?: HTMLElement | null;
        /** Docking: the name and meta the band shows once the title is out (null: none). */
        docked?: { name: string; meta: string } | null;
        /** The rows, after the pinned toolbar (a sticky toolbar needs them as siblings). */
        children?: Snippet;
        /** The pinned block's height, px. */
        pinHeight?: number;
    }

    let {
        title,
        row,
        strip,
        watch = null,
        docked = null,
        children,
        pinHeight = $bindable(0),
    }: Props = $props();

    const banded = $derived(!!row || !!strip);
    const bar = $derived(titlebar.height);
    const docking = $derived(titlebar.whenScrolling === "bar" && banded);
    const shadeAlways = $derived(titlebar.presence === "always");

    /** The row's own height, px: 28 for the shared controls, more for a page's taller ones. */
    let rowHeight = $state(ROW);
    const slack = $derived(Math.max(0, (ROW - rowHeight) / 2));
    const lift = $derived(Math.max(0, (rowHeight - ROW) / 2));
    const dockPad = $derived(Math.max(0, (bar - rowHeight) / 2));
    const headTop = $derived(
        shadeAlways ? ALWAYS_TOP : rightPanel.tabsPlace === "bar" ? RAISED_TOP : BLEND_TOP,
    );

    /**
     * Docking: the band's ends keep the bar's buttons clear, at rest too, so
     * they never move on scroll. From the window's right edge the end keeps
     * the buttons and 12px, or a docked panel in the bar and the gutter; the
     * part a docked panel already takes from the page is not kept twice.
     */
    const panelReserve = $derived(
        rightPanel.tabsPlace === "bar" && !rightPanel.floatingNow ? rightPanel.width : 0,
    );
    const dockStart = $derived(Math.max(GUTTER, TOGGLE_END - titlebar.pageLeft));
    const dockEnd = $derived(
        Math.max(GUTTER, Math.max(titlebar.buttonsEnd + 12, panelReserve + GUTTER) - titlebar.pageRight),
    );

    let freeWidth = $state(0);
    let titleOut = $state(false);
    const nameShown = $derived(titleOut && freeWidth >= NAME_ROOM);

    /**
     * The toolbar is stuck (S42a): its band has reached its sticky top (the
     * bar's foot, or the window top when it docks). A 1px probe at the band's
     * place in the flow is watched against the scroller shrunk by that top:
     * the band sticks exactly when the probe passes above that line, so the
     * bar's backdrop shows with the band, never as soon as the list leaves
     * the top. Without a band the probe follows the title block and is
     * watched against the bar's foot.
     *
     * The line sits 2px below that top. A filter reset scrolls the band to
     * exactly its sticky place, where the probe would only touch the line,
     * and the observer counts touching as intersecting: the band would read
     * as not stuck and the Blends backdrop would fade out while it is stuck.
     */
    let probe = $state<HTMLElement | null>(null);
    let stuck = $state(false);
    const tonedNow = $derived(stuck && banded && !docking);
    const shadeShown = $derived(shadeAlways || stuck);
    const frame = pageFrame();

    $effect(() => {
        const node = probe;
        if (!node) {
            stuck = false;
            return;
        }
        const top = docking ? 0 : bar;
        const observer = new IntersectionObserver(
            ([entry]) => {
                const line = entry.rootBounds?.top ?? -Infinity;
                stuck = !entry.isIntersecting && entry.boundingClientRect.top < line;
            },
            { root: scrollParent(node), rootMargin: `${-top - 2}px 0px 0px 0px` },
        );
        observer.observe(node);
        return () => observer.disconnect();
    });

    $effect(() => {
        if (!frame) return;
        frame.stuck = stuck;
        frame.docked = stuck && docking;
        frame.toned = tonedNow;
        return () => {
            frame.stuck = false;
            frame.docked = false;
            frame.toned = false;
        };
    });

    /**
     * Watch the title's last line against the scroller: out once no pixel of
     * it shows. The scroller reaches the window top and the band docks only
     * after the title has passed it, so the scroller's own edge is the line.
     */
    $effect(() => {
        if (!docking || !docked || !watch) {
            titleOut = false;
            return;
        }
        const observer = new IntersectionObserver(([entry]) => (titleOut = !entry.isIntersecting), {
            root: scrollParent(watch),
        });
        observer.observe(watch);
        return () => observer.disconnect();
    });
</script>

{#snippet free()}
    <div class="free" data-tauri-drag-region bind:clientWidth={freeWidth}>
        {#if docking && docked}
            <DockedName name={docked.name} meta={docked.meta} shown={nameShown} />
        {/if}
    </div>
{/snippet}

{#snippet toolbar()}
    {#if row}
        <div class="toolbar" style:--slack="{docking ? 0 : slack}px">
            <div class="row" bind:clientHeight={rowHeight}>
                {@render row(free)}
            </div>
        </div>
    {/if}
    {#if strip}
        <div class="flex flex-col gap-2" class:mt-3={!!row}>
            {@render strip()}
        </div>
    {/if}
{/snippet}

<!-- The bar's backdrop (S41b): sticky at the scroller's top, taking no room. -->
<div
    data-tauri-drag-region
    class="bar-shade"
    class:shown={shadeShown}
    style:--shade-height="{bar}px"
    aria-hidden="true"
></div>

<div
    data-tauri-drag-region
    class="title-block"
    class:docking
    class:banded
    style:--bar="{bar}px"
    style:--head-top="{headTop}px"
    style:--pin-top="{UNDER_AIR}px"
    style:--pin-lift="{lift}px"
    style:--slack="{slack}px"
    style:--dock-pad="{dockPad}px"
>
    {@render title()}
</div>

<!-- At the band's place in the flow, 1px; it passes the band's sticky top as the band sticks (S42a). -->
<div class="stuck-probe" bind:this={probe} aria-hidden="true"></div>

{#if banded}
    {#if docking}
        <div
            data-tauri-drag-region
            class="pinned docked"
            style:--dock-pad="{dockPad}px"
            style:--dock-start="{dockStart}px"
            style:--dock-end="{dockEnd}px"
            bind:clientHeight={pinHeight}
        >
            {@render toolbar()}
        </div>
        <div style:height="{Math.max(0, GAP - (dockPad - slack))}px" aria-hidden="true"></div>
    {:else}
        <div
            class="pinned"
            style:top="{bar}px"
            style:--pin-top="{UNDER_AIR}px"
            style:--pin-lift="{lift}px"
            bind:clientHeight={pinHeight}
        >
            <div class="band-tone" class:shown={tonedNow} aria-hidden="true"></div>
            {@render toolbar()}
        </div>
    {/if}
{/if}

{@render children?.()}

<style>
    /*
     * The bar's backdrop (S41b): the window's surface and a hairline, the
     * bar's height, sticky at the scroller's top, over the rows and under the
     * pinned toolbar (3); it takes no room (the negative margin). Blends:
     * hidden until the toolbar sticks, then it fades in (S42a). The plain
     * surface, never the Toolbar tone (S43a).
     */
    .bar-shade {
        position: sticky;
        top: 0;
        z-index: 2;
        height: var(--shade-height);
        margin-bottom: calc(-1 * var(--shade-height));
        background: var(--background);
        box-shadow: inset 0 -1px 0 color-mix(in oklch, var(--border) 60%, transparent);
        opacity: 0;
        pointer-events: none;
        transition: opacity 150ms var(--ease-standard);
    }

    .bar-shade.shown {
        opacity: 1;
        pointer-events: auto;
    }

    /*
     * The title block, the scroller's first content, under the bar (S41).
     * With a band, its bottom padding and the band's top padding make the
     * 16px gap; without one, the gap to the list is its own.
     */
    .title-block {
        padding: calc(var(--bar) + max(var(--head-top), 0px)) 32px 16px;
    }

    /* A spacing below 0 (the raised panel's first row, S30b) moves the heading only, never the toolbar. */
    .title-block :global(h1:first-child) {
        margin-top: min(var(--head-top), 0px);
    }

    .title-block.banded {
        padding-bottom: calc(16px - var(--pin-top) + var(--pin-lift));
    }

    /*
     * Docking: the band's top padding comes out of the gap under the title
     * (16px and the row's slack), so at rest the toolbar sits where it does
     * under the bar. Not text to select: a drag on it while it passes under
     * the bar moves the window.
     */
    .title-block.docking {
        padding-bottom: max(0px, calc(16px + var(--slack) - var(--dock-pad)));
        cursor: default;
        user-select: none;
    }

    /* Takes no room: the band that follows starts where it does. */
    .stuck-probe {
        height: 1px;
        margin-bottom: -1px;
        pointer-events: none;
    }

    /*
     * Pinned at the bar's foot, full width so no row shows at its sides,
     * opaque and above the rows; its popovers ride in its own stack. Its top
     * padding is the air under the bar (S42b).
     */
    .pinned {
        container: page-head / inline-size;
        position: sticky;
        top: 0;
        z-index: 3;
        padding: calc(var(--pin-top) - var(--pin-lift)) 32px 16px;
        background: var(--background);
    }

    /*
     * Docking: the band. Its row is the bar's height (the row centred), the
     * strip under it; at the window top it is the title bar's row, on the
     * window's plain surface as the bar's is (S43a), so it reads as the bar.
     */
    .pinned.docked {
        padding: var(--dock-pad) var(--dock-end) var(--dock-pad) var(--dock-start);
    }

    /* Under the bar, stuck: the Toolbar tone over the band's surface (S43a). */
    .band-tone {
        position: absolute;
        inset: 0;
        z-index: -1;
        background: var(--toolbar-tone);
        opacity: 0;
        pointer-events: none;
        transition: opacity 150ms var(--ease-standard);
    }

    .band-tone.shown {
        opacity: 1;
    }

    /* The 36px row at rest, the row centred in it; docked, no slack (the band's padding centres it). */
    .toolbar {
        padding-block: var(--slack);
    }

    .row {
        display: flex;
        align-items: center;
        gap: 8px;
    }

    /* Takes what the row leaves (basis 0, so it never pushes what follows); holds the docked name. */
    .free {
        position: relative;
        flex: 1 1 0;
        min-width: 0;
        align-self: stretch;
    }

    /* Narrow: the row's words go before anything wraps (`.label`, S34c). */
    @container page-head (max-width: 720px) {
        .toolbar :global(.label) {
            display: none;
        }
    }

    @container page-head (max-width: 560px) {
        .row {
            flex-wrap: wrap;
        }
    }
</style>
