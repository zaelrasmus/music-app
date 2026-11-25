<script lang="ts">
    import { tick } from "svelte";
    import { fullscreen } from "$lib/fullscreen/fullscreen.svelte";
    import { TOOLBAR_SIZE } from "$components/page/page-look";
    import ListFilterIcon from "@lucide/svelte/icons/list-filter";
    import SearchIcon from "@lucide/svelte/icons/search";
    import XIcon from "@lucide/svelte/icons/x";

    /**
     * The field's width, px, shown and opened alike: the lab field's basis,
     * 15rem, so the button opens to the very field the wider toolbar shows.
     */
    const FIELD_WIDTH = 240;
    /** The toolbar's gap, px (`gap-2`). */
    const GAP = 8;

    /**
     * The library's filter (refresh S29a, S34d, port S9 "Filter", L11),
     * ported from the lab's `PageHeader`, both of its variants.
     *
     * A field (the lab's `field`): "Filter library" at 15rem in the right
     * group's left end, always showing while the toolbar has room for it.
     * Escape clears it. `Ctrl+F` anywhere and `/` outside a field focus it,
     * text selected.
     *
     * A button on a narrow toolbar (the lab's `button`, S34d): a search square
     * that opens the same field leftwards, over the free space between Shuffle
     * and the right group. The field is laid over the button, anchored at its
     * right edge, and only its width changes, so nothing in the row moves
     * (refresh S30a: no layout shift). It opens to 15rem, or to the whole free
     * space when that is narrower: it covers the docked name, on an opaque
     * backing, and never pushes. It stays open while it holds focus or text;
     * leaving it empty closes it. Escape clears it, closes it and puts focus
     * back on the button. The shortcuts open it. Its width eases over 200ms
     * (at once with reduced motion).
     *
     * Which one shows is the toolbar's width alone (a container query on the
     * page head, `page-header.svelte`), never the filter's state: typing,
     * clearing, focus, docking or pinning never move or resize anything.
     *
     * The free space is the page head's (`page-header.svelte`, `.free`), the
     * element just before the row's right group; measured from here, since
     * the head hands it to the row without its width.
     *
     * The field's backing is the page's surface, so it reads the same on any
     * toolbar. Over a cover backdrop (the playlist page and an opened search
     * result, the hybrid design) the page sets `--filter-backing` to
     * transparent, and the field is the toolbar's fill alone, see-through
     * like the buttons beside it. The narrow button's opened field keeps the
     * surface: it covers the docked name.
     */
    interface Props {
        value: string;
        /** The field's name, placeholder and tooltip. */
        label: string;
        oninput: (value: string) => void;
    }

    let { value, label, oninput }: Props = $props();

    let root = $state<HTMLElement | null>(null);
    let field = $state<HTMLInputElement | null>(null);
    let button = $state<HTMLButtonElement | null>(null);
    /** The field holds focus, or is being opened. */
    let searching = $state(false);
    let freeWidth = $state(0);

    /** The button's field is open; the wide toolbar's field ignores it. */
    const expanded = $derived(searching || value !== "");
    /** Up to the field's width, never past the free space (the button's own square and the gap before it count). */
    const openWidth = $derived(Math.min(FIELD_WIDTH, freeWidth + GAP + TOOLBAR_SIZE));

    /** The toolbar is narrow: the container query shows the button (it has no box otherwise). */
    function iconMode() {
        return !!button && button.getClientRects().length > 0;
    }

    /** The head's free space: the sibling just before the group holding this filter. */
    $effect(() => {
        if (!root) return;
        let free: Element | null = null;
        for (let at: Element | null = root; at && !free; at = at.parentElement) {
            if (at.previousElementSibling?.classList.contains("free")) {
                free = at.previousElementSibling;
            }
        }
        if (!free) return;
        const target = free;
        const observer = new ResizeObserver(() => (freeWidth = target.clientWidth));
        observer.observe(target);
        return () => observer.disconnect();
    });

    async function focusField() {
        if (!expanded) {
            searching = true;
            await tick();
        }
        // The field rides in the sticky band: a plain focus() would scroll the list to its place in the flow.
        field?.focus({ preventScroll: true });
        field?.select();
    }

    function collapse() {
        oninput("");
        searching = false;
        button?.focus({ preventScroll: true });
    }

    /** Escape: the button's field clears and closes; the wide field clears, and lets an empty one's Escape through. */
    function onescape(event: KeyboardEvent) {
        if (iconMode()) collapse();
        else if (value !== "") oninput("");
        else return;
        event.preventDefault();
        event.stopPropagation();
    }

    /** `Ctrl+F` anywhere, `/` when not already typing: the filter, text selected. */
    function onkeydown(event: KeyboardEvent) {
        if (event.defaultPrevented || fullscreen.open) return;
        const ctrlF =
            (event.ctrlKey || event.metaKey) &&
            !event.altKey &&
            !event.shiftKey &&
            event.key.toLowerCase() === "f";
        const slash = event.key === "/" && !event.ctrlKey && !event.metaKey && !event.altKey;
        if (!ctrlF && !slash) return;
        const target = event.target as HTMLElement | null;
        if (target?.closest("[role='dialog']")) return;
        if (slash && target?.closest("input, textarea, select, [contenteditable]")) return;
        event.preventDefault();
        void focusField();
    }
</script>

<svelte:window {onkeydown} />

<div
    bind:this={root}
    class="search"
    class:expanded
    style:--field-width="{FIELD_WIDTH}px"
    style:--open-width="{openWidth}px"
>
    <button
        bind:this={button}
        type="button"
        class="page-button square"
        aria-label={label}
        aria-keyshortcuts="Control+F /"
        aria-expanded={expanded}
        title="{label} (Ctrl+F or /)"
        tabindex={expanded ? -1 : 0}
        onclick={focusField}
    >
        <SearchIcon class="size-4" />
    </button>

    <div class="search-field">
        <!-- The lab's icons: a filter's on the field, the button's own once it opens from it. -->
        <ListFilterIcon
            class="field-icon wide text-muted-foreground pointer-events-none absolute top-1/2 left-(--field-icon) size-4 -translate-y-1/2"
        />
        <SearchIcon
            class="field-icon narrow text-muted-foreground pointer-events-none absolute top-1/2 left-(--field-icon) size-4 -translate-y-1/2"
        />
        <input
            bind:this={field}
            {value}
            placeholder={label}
            aria-label={label}
            aria-keyshortcuts="Control+F /"
            title="{label} (Ctrl+F or /)"
            class="input placeholder:text-muted-foreground w-full min-w-0 text-sm outline-none"
            oninput={(e) => oninput(e.currentTarget.value)}
            onfocus={() => (searching = true)}
            onblur={() => (searching = false)}
            onkeydown={(e) => {
                if (e.key === "Escape") onescape(e);
            }}
        />
        {#if value !== ""}
            <button
                type="button"
                class="clear text-muted-foreground hover:bg-accent hover:text-foreground absolute top-1/2 grid size-6 -translate-y-1/2 place-items-center rounded-full transition-colors"
                aria-label="Clear filter"
                onclick={() => {
                    oninput("");
                    field?.focus({ preventScroll: true });
                }}
            >
                <XIcon class="size-3.5" />
            </button>
        {/if}
    </div>
</div>

<style>
    /*
     * The field's place in the row, a fixed 15rem whatever it holds. The
     * button and the button's icon have no box here.
     */
    .search {
        position: relative;
        flex-shrink: 0;
        width: var(--field-width);
        height: var(--lib-control);
    }

    .search > .page-button,
    .search :global(.field-icon.narrow) {
        display: none;
    }

    /* Its icon at the pills' start padding, the text 8px past it (the lab's field). */
    .search-field {
        position: absolute;
        top: 0;
        right: 0;
        width: 100%;
        border-radius: var(--lib-radius);
        background: var(--filter-backing, var(--background));
        --field-icon: var(--lib-pad-start);
    }

    /*
     * Narrow: the button. Below 640px of toolbar the row would not hold the
     * field: Play (~75px), Shuffle without its word (40px, words go at 720px),
     * the 240px field, Tags and View (28px each), Sort at its widest ("Date
     * uploaded", ~150px) and the row's six gaps (48px) come to ~610px, so 640
     * keeps ~30px of free space before the field would squeeze or the row wrap
     * (560px). Below it the button and the right group need ~400px.
     */
    @container page-head (max-width: 640px) {
        /* The button's square in the row: the field's anchor. */
        .search {
            width: var(--lib-control);
        }

        .search > .page-button {
            display: inline-flex;
        }

        .search :global(.field-icon.narrow) {
            display: block;
        }

        .search :global(.field-icon.wide) {
            display: none;
        }

        /*
         * The field, laid over the button and anchored at its right edge:
         * closed it is the button's square (hidden, so it takes no focus), open
         * it grows leftwards. Its icon sits where the button's does, so it
         * slides out of the button as the field opens. Hidden only once it has
         * closed. The backing is the page's surface, so the docked name under
         * it never shows through the field's translucent fill.
         */
        .search-field {
            width: var(--lib-control);
            background: var(--background);
            visibility: hidden;
            --field-icon: calc((var(--lib-control) - 16px) / 2);
            transition:
                width 200ms var(--ease-standard),
                visibility 0s linear 200ms;
        }

        .expanded .search-field {
            width: var(--open-width);
            visibility: visible;
            transition: width 200ms var(--ease-standard);
        }
    }

    /*
     * Filled (refresh S34b): no border, the faint fill, a step more under the
     * pointer and another while typing. Focus is the deeper fill, the caret
     * and a 1px inset line, not the 3px ring, which read as a heavy frame
     * against the fills.
     */
    .input {
        height: var(--lib-control);
        border-radius: var(--lib-radius);
        background: var(--lib-fill);
        padding-right: var(--lib-control);
        padding-left: calc(var(--field-icon) + 24px);
        transition: background-color 120ms var(--ease-standard);
    }

    .input:hover {
        background: var(--lib-fill-hover);
    }

    .input:focus {
        background: var(--lib-fill-open);
    }

    .input:focus-visible {
        box-shadow: inset 0 0 0 1px color-mix(in oklch, var(--foreground) 22%, transparent);
    }

    .clear {
        right: calc((var(--lib-control) - 24px) / 2);
    }

    @media (prefers-reduced-motion: reduce) {
        .search-field,
        .search.expanded .search-field {
            transition-duration: 1ms;
            transition-delay: 0s;
        }
    }
</style>
