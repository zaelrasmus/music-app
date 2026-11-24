<script lang="ts">
    import { untrack, type Component } from "svelte";
    import AudioLinesIcon from "@lucide/svelte/icons/audio-lines";
    import Disc3Icon from "@lucide/svelte/icons/disc-3";
    import ListMusicIcon from "@lucide/svelte/icons/list-music";
    import MicVocalIcon from "@lucide/svelte/icons/mic-vocal";
    import XIcon from "@lucide/svelte/icons/x";
    import DetailsTab from "$components/right-panel/details-tab.svelte";
    import LyricsTab from "$components/right-panel/lyrics-tab.svelte";
    import QueueTab from "$components/right-panel/queue-tab.svelte";
    import SoundTab from "$components/right-panel/sound-tab.svelte";
    import { adaptive } from "$lib/adaptive.svelte";
    import { coverGradient, coverSeed } from "$lib/cover";
    import { covers } from "$lib/covers.svelte";
    import { reducedMotion } from "$lib/fullscreen/motion.svelte";
    import { player } from "$lib/player.svelte";
    import { queueStore } from "$lib/queue.svelte";
    import {
        barRowRoom,
        CARD_GAP,
        CLOSE_ROOM,
        DURATION,
        MAX_WIDTH,
        MIN_WIDTH,
        RAISED_TAB_GAP,
        rightPanel,
        TAB_ICON,
        TAB_LABELS,
        TAB_PAD,
        TAB_PAD_MIN,
        TABS,
        type PanelTab,
    } from "$lib/right-panel.svelte";
    import { titlebar } from "$lib/titlebar.svelte";

    /**
     * The right panel, ported from the lab's `RightPanel` (refresh S7,
     * S10-S16, S41d): one surface with icon tabs, resizable from its left
     * edge. Queue, Lyrics, Details and Sound; Sound is always its own tab
     * (port T19, a constant).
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
     *   header stops short of the window controls, which stay on top
     *   (`titlebar.buttonsEnd`); its empty space drags the window, since no
     *   part of the bar does there (`titlebar.svelte`). The panel is never
     *   narrower than the bar's row needs for every tab as an icon
     *   (`rightPanel.minWidth`, from the live measurement); before, a
     *   narrower panel dropped them to a row under it ("when its smaller the
     *   icons stays under the bar"). Since the downloads button left the bar
     *   ("i was thinking in delete the download button completely"), the
     *   controls and air take 136px and four tabs need 238px (no close button in that row), so the floor is
     *   normally the plain 280px. That row stays as the fallback for buttons
     *   too wide to leave room within `MAX_WIDTH`.
     *   Only the width decides, never the tab, so switching tabs moves nothing.
     * - Below it: under the bar, inset `CARD_GAP`, 12px radius, a 4% lift.
     * Floating is always a card with a shadow and a faint edge: it really
     * lies over the content, and the different shape says so.
     *
     * No cover tint behind Queue or Details (S15, 0%, a constant): they match the rest
     * of the app. Behind Lyrics, Settings → Appearance → Right panel → Lyrics
     * background (S11, S17): Cover and Mono draw the playing cover blurred
     * past recognition behind the whole panel, tabs included, as the old
     * lyrics screen did (90px blur, bleeding 6rem past the edges; the cover's
     * generated gradient when it has no artwork); Mono in greyscale and
     * weaker, since grey reads heavier than colour. Spotlight and Plain draw
     * nothing here (Spotlight lights the sung line inside the tab). It fades
     * with the tab. The close button stays in a raised header too: the lab
     * closed it from a title bar button, which this app does not have.
     *
     * Adaptive colour's Accents + Ambient adds a faint tint of the playing
     * cover's colour over every tab, strongest at the top
     * (`--adaptive-panel-tint`) and half that at the foot; it crossfades with
     * the rest on a song change, over the Lyrics backdrop.
     *
     * Floating: Escape closes (`+layout.svelte`); a click outside does not,
     * it is a companion, not a menu.
     */
    interface Props {
        /** The width the open view and a docked panel share, measured by the layout. */
        available: number;
    }

    let { available }: Props = $props();

    /** The longest label (about 56px), its margins and a little air. */
    const LABEL_ROOM = 70;
    /** A header row of its own: its side padding and the gap between tabs, px. */
    const ROW_PADS = 12 + 8;
    const ROW_TAB_GAP = 4;

    /** The blurred cover behind Lyrics, %: Cover as the old lyrics screen, Mono weaker. */
    const COVER_TINT = 40;
    const MONO_TINT = 25;
    /** A generated gradient is flat colour, so it is drawn at this share of the artwork's strength. */
    const GRADIENT_SHARE = 25 / 40;

    /** The player bar's own icons, so the button that opened a tab and the tab look alike. */
    const TAB_ICONS: Record<PanelTab, Component<{ class?: string }>> = {
        queue: ListMusicIcon,
        lyrics: MicVocalIcon,
        details: Disc3Icon,
        sound: AudioLinesIcon,
    };

    const floating = $derived(rightPanel.floats(available));
    /** A floating panel keeps a margin inside a narrow window; docked, never under `minWidth`. */
    const width = $derived(
        floating ? Math.max(Math.min(rightPanel.width, available - 2 * CARD_GAP), 0) : rightPanel.dockedWidth,
    );
    const open = $derived(rightPanel.open);
    /** Floating is always a card; docked follows the setting: in the bar a region, below it a card. */
    const card = $derived(floating || rightPanel.tabsPlace === "below");
    const inset = $derived(card ? CARD_GAP : 0);
    const raised = $derived(!card);
    const bar = $derived(titlebar.height);

    /** What a raised header leaves free on its right: the window controls, and a little air. */
    const reserve = $derived(rightPanel.reserve);

    /**
     * The tab strip's budget, px. In the bar's row: the reserve and
     * `barRowRoom` at the narrowest padding (no close button in the bar's
     * row). With 136px of window controls and air that is 214 for three tabs
     * and 238 for four, under the 280px a
     * docked panel in the bar is never narrower than (`rightPanel.minWidth`). In a row of its own (a
     * card, or the fallback of a raised panel whose bar's row would need more
     * than `MAX_WIDTH`): every tab at full padding, the close button and the
     * selected tab's label, 224 for three tabs and 258 for four, so even four
     * keep the label at 280px.
     */
    const OWN_ROW_ROOM =
        ROW_PADS + CLOSE_ROOM + TABS.length * (TAB_ICON + 2 * TAB_PAD) + (TABS.length - 1) * ROW_TAB_GAP + LABEL_ROOM;

    /** Raised and wide enough: the tabs sit in the bar's row; otherwise in a row under it. */
    const inBarRow = $derived(raised && width >= reserve + barRowRoom(TAB_PAD_MIN));
    /** The selected tab shows its label only from these widths; the others are icons with a tooltip. */
    const labels = $derived(
        inBarRow ? width >= reserve + barRowRoom(TAB_PAD) + LABEL_ROOM : width >= OWN_ROW_ROOM,
    );
    /** The bar's row has only what the reserve leaves: the tabs' padding shrinks to share it. */
    const tabPad = $derived.by(() => {
        if (!inBarRow) return TAB_PAD;
        const room = width - reserve - 8 - TABS.length * TAB_ICON - (TABS.length - 1) * RAISED_TAB_GAP;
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

    // ---- The Lyrics backdrop

    /** Only the cover is read, and only when it is the playing track's. */
    const playing = $derived(queueStore.current?.trackId === player.trackId ? queueStore.current : null);
    const artwork = $derived(covers.url(playing?.coverKey) ?? playing?.remoteThumbnailUrl ?? null);
    const backdropImage = $derived(
        artwork ? `url("${artwork}")` : playing ? coverGradient(coverSeed(playing)) : null,
    );
    const backdrop = $derived(rightPanel.lyricsBackdrop);
    const coverStrength = $derived(
        rightPanel.tab !== "lyrics"
            ? 0
            : (backdrop === "cover" ? COVER_TINT : backdrop === "mono" ? MONO_TINT : 0) *
                  (artwork ? 1 : GRADIENT_SHARE),
    );

    // ---- Tabs

    const tabButtons: Record<PanelTab, HTMLButtonElement | null> = $state({
        queue: null,
        lyrics: null,
        details: null,
        sound: null,
    });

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

    /** Focus inside a panel that goes inert would be lost: hand it to the tab's player bar button. */
    function close() {
        const hadFocus = aside?.contains(document.activeElement) ?? false;
        const tab = rightPanel.tab;
        rightPanel.setOpen(false);
        if (!hadFocus) return;
        const button =
            document.getElementById(`right-panel-${tab}-button`) ?? document.getElementById("right-panel-queue-button");
        button?.focus();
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
        // From the width on screen: from a stored width under the docked floor,
        // a step would land below the floor and visibly do nothing.
        const from = floating ? rightPanel.width : rightPanel.dockedWidth;
        if (event.key === "ArrowLeft") rightPanel.drag(from + step);
        else if (event.key === "ArrowRight") rightPanel.drag(from - step);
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

    {#if backdropImage}
        <div
            class="pointer-events-none absolute -inset-24 bg-cover bg-center blur-[90px] transition-opacity duration-slow ease-standard {backdrop ===
            'mono'
                ? 'grayscale'
                : 'saturate-150'}"
            style:background-image={backdropImage}
            style:opacity={coverStrength / 100}
            aria-hidden="true"
        ></div>
    {/if}

    {#if adaptive.ambient}
        <div
            class="pointer-events-none absolute inset-0"
            style:background-image="linear-gradient(to bottom, color-mix(in oklab, var(--adaptive-glow) var(--adaptive-panel-tint), transparent), color-mix(in oklab, var(--adaptive-glow) calc(var(--adaptive-panel-tint) / 2), transparent))"
            aria-hidden="true"
        ></div>
    {/if}

    <!--
      Raised but too narrow for the bar's row: the bar's height stays empty and
      drags the window. `minWidth` keeps a docked panel wide enough, so this is
      only the fallback for window buttons too wide to fit within MAX_WIDTH.
    -->
    {#if raised && !inBarRow}
        <div data-tauri-drag-region class="relative shrink-0" style:height="{bar}px"></div>
    {/if}

    <header
        data-tauri-drag-region
        class="relative flex shrink-0 items-center gap-2 {inBarRow ? 'pl-2' : 'h-11 pr-2 pl-3'}"
        style:height={inBarRow ? `${bar}px` : undefined}
        style:padding-right={inBarRow ? `${reserve}px` : undefined}
    >
        <div
            data-tauri-drag-region
            class="flex min-w-0 flex-1 items-center {inBarRow ? 'gap-0.5' : 'gap-1'}"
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
        <!-- In a row of its own only: in the bar it sat beside the window's close (`barRowRoom`). -->
        {#if !inBarRow}
            <button
                type="button"
                class="text-muted-foreground hover:bg-foreground/10 hover:text-foreground focus-visible:ring-ring grid size-7 shrink-0 place-items-center rounded-md transition-colors duration-quick ease-standard focus-visible:ring-2 focus-visible:outline-none"
                aria-label="Close the side panel"
                title="Close"
                onclick={close}
            >
                <XIcon class="size-4" />
            </button>
        {/if}
    </header>

    <div
        id="right-panel-tabpanel"
        role="tabpanel"
        aria-labelledby="right-panel-tab-{rightPanel.tab}"
        class="relative min-h-0 flex-1 overflow-hidden"
    >
        {#if rightPanel.tab === "queue"}
            <QueueTab />
        {:else if rightPanel.tab === "lyrics"}
            <LyricsTab />
        {:else if rightPanel.tab === "details"}
            <DetailsTab />
        {:else if rightPanel.tab === "sound"}
            <SoundTab />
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
        aria-valuemin={floating ? MIN_WIDTH : rightPanel.minWidth}
        aria-valuemax={MAX_WIDTH}
        aria-valuenow={floating ? rightPanel.width : rightPanel.dockedWidth}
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
