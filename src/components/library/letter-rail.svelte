<script lang="ts">
    import { scrollContainer } from "$lib/scroll-container.svelte";

    /** The rail's top and bottom air inside the visible list, px. */
    const TOP_AIR = 8;
    const BOTTOM_AIR = 24;

    /**
     * The letter rail (refresh S29h), ported from the lab's `LetterRail`: A–Z
     * and "#" down the list's right edge while the list runs alphabetically
     * (title, artist or album), so a long library is one click from any
     * letter. Letters with no rows are dimmed and inert. A click, or a press
     * dragged along the rail, asks the page to put the first row filed under
     * that letter at the top of the list (`onjump`, handed the page's
     * scroller, which only what renders inside the frame can see), under the
     * pinned toolbar (refresh S30a).
     *
     * The page frame has no place beside its scroller, so the rail rides
     * inside it: a sticky anchor of no height at the list's top, stuck under
     * the pinned toolbar (`--page-pin`), the rail hanging from it over the
     * rows' right padding. At rest it starts below the head, as the lab's
     * does; its height follows what of the list is on screen, measured on
     * scroll and resize.
     *
     * One tab stop: arrows move between the letters that have rows, Enter
     * jumps (as a click does).
     */
    interface Props {
        /** Letters with at least one row. */
        present: Set<string>;
        /** The list runs Z–A: so does the rail. */
        descending?: boolean;
        onjump: (letter: string, scroller: HTMLElement) => void;
    }

    let { present, descending = false, onjump }: Props = $props();

    const ALPHABET = ["#", ..."ABCDEFGHIJKLMNOPQRSTUVWXYZ"];
    const letters = $derived(descending ? [...ALPHABET].reverse() : ALPHABET);

    const container = scrollContainer();

    let anchor = $state<HTMLElement | null>(null);
    let rail = $state<HTMLElement | null>(null);
    let focused = $state<string | null>(null);
    let height = $state(0);
    let dragging = false;

    const tabStop = $derived(
        focused && present.has(focused)
            ? focused
            : (letters.find((l) => present.has(l)) ?? null),
    );

    /** From the anchor (stuck or at rest) to the scroller's foot. */
    $effect(() => {
        const scroller = container?.element;
        const node = anchor;
        if (!scroller || !node) return;
        const update = () => {
            const bottom = scroller.getBoundingClientRect().bottom;
            height = Math.max(0, bottom - node.getBoundingClientRect().top - TOP_AIR - BOTTOM_AIR);
        };
        const observer = new ResizeObserver(update);
        observer.observe(scroller);
        scroller.addEventListener("scroll", update, { passive: true });
        update();
        return () => {
            observer.disconnect();
            scroller.removeEventListener("scroll", update);
        };
    });

    function jump(letter: string) {
        const scroller = container?.element;
        if (scroller && present.has(letter)) onjump(letter, scroller);
    }

    /** The letter under the pointer, from the rail's own box (pointer capture moves events off the buttons). */
    function letterAt(y: number): string | null {
        if (!rail) return null;
        const box = rail.getBoundingClientRect();
        const at = Math.floor(((y - box.top) / box.height) * letters.length);
        return letters[Math.min(letters.length - 1, Math.max(0, at))] ?? null;
    }

    function onpointerdown(event: PointerEvent) {
        if (event.button !== 0) return;
        dragging = true;
        rail?.setPointerCapture(event.pointerId);
        const letter = letterAt(event.clientY);
        if (letter) jump(letter);
    }

    function onpointermove(event: PointerEvent) {
        if (!dragging) return;
        const letter = letterAt(event.clientY);
        if (letter) jump(letter);
    }

    function stop(event: PointerEvent) {
        dragging = false;
        if (rail?.hasPointerCapture(event.pointerId)) rail.releasePointerCapture(event.pointerId);
    }

    function onkeydown(event: KeyboardEvent) {
        const live = letters.filter((l) => present.has(l));
        const at = live.indexOf(tabStop ?? "");
        let next: string | undefined;
        if (event.key === "ArrowDown") next = live[Math.min(live.length - 1, at + 1)];
        else if (event.key === "ArrowUp") next = live[Math.max(0, at - 1)];
        else if (event.key === "Home") next = live[0];
        else if (event.key === "End") next = live[live.length - 1];
        else if (event.key === "Enter" || event.key === " ") {
            event.preventDefault();
            if (tabStop) jump(tabStop);
            return;
        } else return;
        event.preventDefault();
        if (!next) return;
        focused = next;
        rail
            ?.querySelector<HTMLElement>(`[data-rail-letter="${CSS.escape(next)}"]`)
            ?.focus({ preventScroll: true });
    }
</script>

<div class="anchor" bind:this={anchor}>
    <div
        bind:this={rail}
        class="rail"
        style:top="{TOP_AIR}px"
        style:height="{height}px"
        role="toolbar"
        aria-orientation="vertical"
        aria-label="Jump to letter"
        tabindex="-1"
        {onpointerdown}
        {onpointermove}
        onpointerup={stop}
        onpointercancel={stop}
        {onkeydown}
    >
        {#each letters as letter (letter)}
            {@const live = present.has(letter)}
            <button
                type="button"
                class="letter"
                class:live
                data-rail-letter={letter}
                disabled={!live}
                tabindex={letter === tabStop ? 0 : -1}
                aria-label={letter === "#" ? "Jump to numbers and symbols" : `Jump to ${letter}`}
                onfocus={() => (focused = letter)}
            >
                {letter}
            </button>
        {/each}
    </div>
</div>

<style>
    /* Takes no room; stuck under the pinned toolbar, above the rows and their sticky headings. */
    .anchor {
        position: sticky;
        top: var(--page-pin, 0px);
        z-index: 2;
        height: 0;
    }

    /*
     * Over the rows' right padding (the shell's 20px and the page's 16px
     * while the rail shows), 12px in from the list's edge.
     */
    .rail {
        position: absolute;
        right: -24px;
        display: flex;
        width: 20px;
        flex-direction: column;
        justify-content: center;
        touch-action: none;
        user-select: none;
    }

    .letter {
        display: grid;
        min-height: 0;
        max-height: 17px;
        flex: 1 1 0;
        place-items: center;
        border-radius: 4px;
        color: color-mix(in oklch, var(--muted-foreground) 45%, transparent);
        font-size: 10px;
        font-weight: 600;
        line-height: 1;
        transition:
            color 120ms var(--ease-standard),
            background-color 120ms var(--ease-standard);
    }

    .letter.live {
        color: var(--foreground);
    }

    /* A press can start on a dimmed letter: the rail takes it. */
    .letter:not(.live) {
        pointer-events: none;
    }

    .letter.live:hover,
    .letter.live:focus-visible {
        background: var(--accent);
        outline: none;
    }
</style>
