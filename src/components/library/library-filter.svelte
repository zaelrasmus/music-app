<script lang="ts">
    import { tick } from "svelte";
    import { fullscreen } from "$lib/fullscreen/fullscreen.svelte";
    import { TOOLBAR_SIZE } from "$components/page/page-look";
    import SearchIcon from "@lucide/svelte/icons/search";
    import XIcon from "@lucide/svelte/icons/x";

    /** The field's width once open, px: its own basis, 15rem. */
    const OPEN_WIDTH = 240;
    /** The toolbar's gap, px (`gap-2`). */
    const GAP = 8;

    /**
     * The library's filter (refresh S29a, S34d, ported from the lab's
     * `PageHeader`): a search button at the right group's left end that opens
     * the field leftwards, over the free space between Shuffle and the right
     * group. The field is laid over the button, anchored at its right edge,
     * and only its width changes, so nothing in the row moves (refresh S30a:
     * no layout shift). It opens to 15rem, or to the whole free space when
     * that is narrower: it covers the docked name, on an opaque backing, and
     * never pushes.
     *
     * It stays open while it holds focus or text; leaving it empty closes
     * it. Escape clears it, closes it and puts focus back on the button.
     * `Ctrl+F` anywhere and `/` outside a field open it, text selected. Its
     * width eases over 200ms (at once with reduced motion).
     *
     * The free space is the page head's (`page-header.svelte`, `.free`), the
     * element just before the row's right group; measured from here, since
     * the head hands it to the row without its width.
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

    const expanded = $derived(searching || value !== "");
    /** Up to the field's width, never past the free space (the button's own square and the gap before it count). */
    const openWidth = $derived(Math.min(OPEN_WIDTH, freeWidth + GAP + TOOLBAR_SIZE));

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

<div bind:this={root} class="search" class:expanded style:--open-width="{openWidth}px">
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
        <SearchIcon
            class="text-muted-foreground pointer-events-none absolute top-1/2 left-(--field-icon) size-4 -translate-y-1/2"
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
                if (e.key !== "Escape") return;
                e.preventDefault();
                e.stopPropagation();
                collapse();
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
    /* The button's square in the row: the field's anchor. */
    .search {
        position: relative;
        flex-shrink: 0;
        width: var(--lib-control);
        height: var(--lib-control);
    }

    /*
     * The field, laid over the button and anchored at its right edge: closed
     * it is the button's square (hidden, so it takes no focus), open it grows
     * leftwards. Its icon sits where the button's does, so it slides out of
     * the button as the field opens. Hidden only once it has closed. The
     * backing is the page's surface, so the docked name under it never shows
     * through the field's translucent fill.
     */
    .search-field {
        position: absolute;
        top: 0;
        right: 0;
        width: var(--lib-control);
        border-radius: var(--lib-radius);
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
        .expanded .search-field {
            transition-duration: 1ms;
            transition-delay: 0s;
        }
    }
</style>
