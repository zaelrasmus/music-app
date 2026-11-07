<script lang="ts">
    import { untrack, type Component } from "svelte";
    import ListMusicIcon from "@lucide/svelte/icons/list-music";
    import XIcon from "@lucide/svelte/icons/x";
    import QueueTab from "$components/right-panel/queue-tab.svelte";
    import { reducedMotion } from "$lib/fullscreen/motion.svelte";
    import {
        CARD_GAP,
        DURATION,
        MAX_WIDTH,
        MIN_WIDTH,
        rightPanel,
        TAB_LABELS,
        TABS,
        type PanelTab,
    } from "$lib/right-panel.svelte";
    import { titlebar } from "$lib/titlebar.svelte";

    /**
     * The right panel, ported from the lab's `RightPanel` (refresh S7,
     * S10-S16, S41d): one surface with icon tabs, resizable from its left
     * edge. Queue is its only tab for now; Lyrics, Details and Sound join
     * with their own tasks (port T16, T18, T19).
     *
     * Rendered as the last children of the box the open view sits in: a
     * spacer that takes the docked panel's width from the view, and the
     * panel itself, always positioned at the box's right edge. Docked, the
     * spacer is as wide as the panel plus its gaps and the two slide
     * together; floating, the spacer is 0 and the panel lies over the view
     * with a shadow. Hybrid (S7, a constant): docked while the view keeps
     * `MIN_CONTENT`, floating otherwise. A switch between the two only
     * changes the spacer, the shadow and the edge, never the open state, so
     * it does not close and reopen. Only opening and closing animate.
     *
     * Docked, Settings → Appearance → Right panel → Tabs decides its place
     * and look (S41d; never a line, refresh L9: the panel lists the same
     * rows as the view, so it needs some separation, and a tone is enough):
     * - In the title bar: a region of the window, full height and flush
     *   right like the sidebar on the left, set apart by a 3% tone only,
     *   with one 8px rounded corner (square read as rigid, 12px as too
     *   soft, S14-S15). It starts at the window's top edge, under the bar,
     *   and its header is the bar's height, the tabs in the bar's row. The
     *   header stops short of the bar's own buttons, which stay on top
     *   (`titlebar.buttonsEnd`); its empty space drags the window, since no
     *   part of the bar does there (`titlebar.svelte`).
     * - Below it: under the bar, inset `CARD_GAP`, 12px radius, a 4% lift.
     * Floating is always a card with a shadow and a faint edge: it really
     * lies over the content, and the different shape says so.
     *
     * No cover tint behind Queue (S15, 0%, a constant): it matches the rest
     * of the app. The close button stays in a raised header too: the lab
     * closed it from a title bar button, which this app does not have.
     *
     * Floating: Escape closes (`+layout.svelte`); a click outside does not,
     * it is a companion, not a menu.
     */
    interface Props {
        /** The width the open view and a docked panel share, measured by the layout. */
        available: number;
    }

    let { available }: Props = $props();

    /** A tab's icon and the gap between tabs in a raised header, px. */
    const TAB_ICON = 16;
    const RAISED_TAB_GAP = 2;
    /** A tab's side padding: 7px when there is room, never under 3px. */
    const TAB_PAD = 7;
    const TAB_PAD_MIN = 3;
    /** The longest label (about 56px), its margins and a little air. */
    const LABEL_ROOM = 70;
    /** The close button and the gap before it, px. */
    const CLOSE_ROOM = 28 + 8;
    /** Air between a raised header and the bar's buttons, px. */
    const RESERVE_AIR = 4;

    /** The player bar's own icons, so the button that opened a tab and the tab look alike. */
    const TAB_ICONS: Record<PanelTab, Component<{ class?: string }>> = {
        queue: ListMusicIcon,
    };

    const floating = $derived(rightPanel.floats(available));
    /** A floating panel keeps a margin inside a narrow window. */
    const width = $derived(
        floating ? Math.max(Math.min(rightPanel.width, available - 2 * CARD_GAP), 0) : rightPanel.width,
    );
    const open = $derived(rightPanel.open);
    /** Floating is always a card; docked follows the setting: in the bar a region, below it a card. */
    const card = $derived(floating || rightPanel.tabsPlace === "below");
    const inset = $derived(card ? CARD_GAP : 0);
    const raised = $derived(!card);
    const bar = $derived(titlebar.height);

    /** What a raised header leaves free on its right: the bar's buttons, and a little air. */
    const reserve = $derived(titlebar.buttonsEnd + RESERVE_AIR);
    /** A raised header shows the selected tab's label only from this width. */
    const raisedLabelWidth = $derived(
        reserve + 8 + CLOSE_ROOM + TABS.length * (TAB_ICON + 2 * TAB_PAD) + (TABS.length - 1) * RAISED_TAB_GAP + LABEL_ROOM,
    );
    const labels = $derived(!raised || width >= raisedLabelWidth);
    /** A raised header has only what the reserve leaves: the tabs' padding shrinks to share it. */
    const tabPad = $derived.by(() => {
        if (!raised) return TAB_PAD;
        const room = width - reserve - 8 - CLOSE_ROOM - TABS.length * TAB_ICON - (TABS.length - 1) * RAISED_TAB_GAP;
        return Math.max(TAB_PAD_MIN, Math.min(TAB_PAD, Math.floor(room / (2 * TABS.length))));
    });

    $effect(() => {
        rightPanel.raisedNow = raised && open;
    });

    $effect(() => {
        rightPanel.floatingNow = floating;
    });

    // Motion: only an open or a close animates; a resize or a hybrid switch is instant.
    const reduced = $derived(reducedMotion.current);
    const ms = $derived(reduced ? 100 : DURATION);
    let moving = $state(false);
    let movingTimer = 0;
    let lastOpen = untrack(() => rightPanel.open);
    $effect(() => {
        if (open === lastOpen) return;
        lastOpen = open;
        moving = true;
        clearTimeout(movingTimer);
        movingTimer = window.setTimeout(() => (moving = false), ms + 40);
    });
    $effect(() => () => clearTimeout(movingTimer));

    const animate = $derived(moving && !rightPanel.resizing);
    const ease = "var(--ease-standard)";

    /**
     * Docked slides in from beyond the window's edge (past its gap too), so
     * its gap to the view opens with it; floating slides a little and fades;
     * reduced motion only fades.
     */
    const transform = $derived(
        open || reduced ? "none" : floating ? "translateX(16px)" : `translateX(calc(100% + ${inset}px))`,
    );
    const opacity = $derived(open ? 1 : floating || reduced ? 0 : 1);

    // ---- Tabs

    const tabButtons: Record<PanelTab, HTMLButtonElement | null> = $state({ queue: null });

    function tabKey(event: KeyboardEvent) {
        const i = TABS.indexOf(rightPanel.tab);
        let next: PanelTab | null = null;
        if (event.key === "ArrowRight") next = TABS[(i + 1) % TABS.length];
        else if (event.key === "ArrowLeft") next = TABS[(i - 1 + TABS.length) % TABS.length];
        else if (event.key === "Home") next = TABS[0];
        else if (event.key === "End") next = TABS[TABS.length - 1];
        if (!next) return;
        event.preventDefault();
        rightPanel.setTab(next);
        tabButtons[next]?.focus();
    }

    // ---- Closing

    let aside = $state<HTMLElement | null>(null);

    /** Focus inside a panel that goes inert would be lost: hand it to the player bar's button. */
    function close() {
        const hadFocus = aside?.contains(document.activeElement) ?? false;
        rightPanel.setOpen(false);
        if (hadFocus) document.getElementById("right-panel-queue-button")?.focus();
    }

    // ---- Resizing, from the panel's left edge

    let handle = $state<HTMLDivElement | null>(null);

    function startResize(event: PointerEvent) {
        handle?.setPointerCapture(event.pointerId);
        rightPanel.resizing = true;
        event.preventDefault();
    }

    function moveResize(event: PointerEvent) {
        if (!rightPanel.resizing || !aside) return;
        rightPanel.drag(aside.getBoundingClientRect().right - event.clientX);
    }

    function endResize(event: PointerEvent) {
        if (!rightPanel.resizing) return;
        handle?.releasePointerCapture(event.pointerId);
        rightPanel.commit();
    }

    /** The edge is on the left: ArrowLeft widens. */
    function keyResize(event: KeyboardEvent) {
        const step = event.shiftKey ? 32 : 8;
        if (event.key === "ArrowLeft") rightPanel.drag(rightPanel.width + step);
        else if (event.key === "ArrowRight") rightPanel.drag(rightPanel.width - step);
        else if (event.key === "Home") rightPanel.resetWidth();
        else return;
        event.preventDefault();
        rightPanel.commit();
    }
</script>

<!-- Takes the docked panel (and a card's two gaps) out of the open view. -->
<div
    class="shrink-0"
    aria-hidden="true"
    style:width="{open && !floating ? width + 2 * inset : 0}px"
    style:transition={animate && !reduced ? `width ${ms}ms ${ease}` : "none"}
></div>

<aside
    bind:this={aside}
    id="right-panel"
    class="bg-background absolute flex flex-col overflow-hidden {card ? 'rounded-xl' : 'rounded-tl-lg'} {floating
        ? 'ring-foreground/[0.08] z-30 shadow-[0_18px_48px_-12px_rgb(0_0_0/0.5)] ring-1'
        : 'z-10'}"
    style:top="{raised ? -bar : inset}px"
    style:right="{inset}px"
    style:bottom="{inset}px"
    style:width="{width}px"
    style:transform
    style:opacity
    style:transition={animate ? `transform ${ms}ms ${ease}, opacity ${ms}ms ${ease}` : "none"}
    aria-label="Side panel"
    aria-hidden={!open}
    inert={!open}
>
    <!-- The tone: a few percent of the foreground over the window's surface; a region's is quieter. -->
    <div
        class="pointer-events-none absolute inset-0 {card ? 'bg-foreground/[0.04]' : 'bg-foreground/[0.03]'}"
        aria-hidden="true"
    ></div>

    <header
        data-tauri-drag-region
        class="relative flex shrink-0 items-center gap-2 {raised ? 'pl-2' : 'h-11 pr-2 pl-3'}"
        style:height={raised ? `${bar}px` : undefined}
        style:padding-right={raised ? `${reserve}px` : undefined}
    >
        <div
            data-tauri-drag-region
            class="flex min-w-0 flex-1 items-center {raised ? 'gap-0.5' : 'gap-1'}"
            role="tablist"
            aria-label="Side panel"
        >
            {#each TABS as tab (tab)}
                {@const selected = rightPanel.tab === tab}
                {@const Icon = TAB_ICONS[tab]}
                <!--
                  The selected tab shows its label in a pill, the others are
                  icons with a tooltip (S10).
                -->
                <button
                    bind:this={tabButtons[tab]}
                    type="button"
                    role="tab"
                    id="right-panel-tab-{tab}"
                    aria-selected={selected}
                    aria-controls="right-panel-tabpanel"
                    tabindex={selected ? 0 : -1}
                    aria-label={TAB_LABELS[tab]}
                    title={selected ? undefined : TAB_LABELS[tab]}
                    class="focus-visible:ring-ring flex h-7 items-center rounded-full text-[13px] font-medium transition-colors duration-quick ease-standard focus-visible:ring-2 focus-visible:outline-none {selected
                        ? 'bg-foreground/10 text-foreground'
                        : 'text-muted-foreground hover:bg-foreground/[0.06] hover:text-foreground'}"
                    style:padding-inline="{tabPad}px"
                    onclick={() => rightPanel.setTab(tab)}
                    onkeydown={tabKey}
                >
                    <Icon class="size-4 shrink-0" />
                    <!-- The label slides open on the selected tab; reduced motion swaps it. -->
                    <span
                        class="overflow-hidden whitespace-nowrap motion-safe:transition-[max-width,opacity,margin] motion-safe:duration-base motion-safe:ease-standard {selected &&
                        labels
                            ? 'mr-1 ml-1.5 max-w-24 opacity-100'
                            : 'max-w-0 opacity-0'}"
                        aria-hidden="true">{TAB_LABELS[tab]}</span
                    >
                </button>
            {/each}
        </div>
        <button
            type="button"
            class="text-muted-foreground hover:bg-foreground/10 hover:text-foreground focus-visible:ring-ring grid size-7 shrink-0 place-items-center rounded-md transition-colors duration-quick ease-standard focus-visible:ring-2 focus-visible:outline-none"
            aria-label="Close the side panel"
            title="Close"
            onclick={close}
        >
            <XIcon class="size-4" />
        </button>
    </header>

    <div
        id="right-panel-tabpanel"
        role="tabpanel"
        aria-labelledby="right-panel-tab-{rightPanel.tab}"
        class="relative min-h-0 flex-1 overflow-hidden"
    >
        {#if rightPanel.tab === "queue"}
            <QueueTab />
        {/if}
    </div>

    <!--
      The resize edge: invisible until touched, wider than the line it shows.
      Double-click or Home: back to 320px. A window splitter, so focusable and
      keyboard-operable.
    -->
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <div
        bind:this={handle}
        role="separator"
        aria-orientation="vertical"
        aria-label="Resize the side panel"
        aria-valuemin={MIN_WIDTH}
        aria-valuemax={MAX_WIDTH}
        aria-valuenow={rightPanel.width}
        tabindex="0"
        class="group/handle absolute inset-y-0 left-0 z-20 w-1.5 cursor-col-resize touch-none focus-visible:outline-none"
        onpointerdown={startResize}
        onpointermove={moveResize}
        onpointerup={endResize}
        onpointercancel={endResize}
        onkeydown={keyResize}
        ondblclick={() => rightPanel.resetWidth()}
    >
        <span
            class="bg-foreground absolute inset-y-0 left-0 w-[2px] opacity-0 transition-opacity duration-quick ease-standard group-hover/handle:opacity-40 group-focus-visible/handle:opacity-70 {rightPanel.resizing
                ? 'opacity-70'
                : ''}"
        ></span>
    </div>
</aside>
