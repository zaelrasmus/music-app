<script lang="ts">
    import { nav, type View } from "$lib/nav.svelte";
    import {
        sidebar,
        DURATION,
        ICON_WIDTH,
        KIND_LABELS,
        MIN_WIDTH,
        MAX_WIDTH,
        type PlaylistOrder,
        type PlaylistShow,
    } from "$lib/sidebar.svelte";
    import { drawsAsArtist, playlistStore } from "$lib/playlists.svelte";
    import { cacheStore, formatBytes } from "$lib/cache.svelte";
    import { libraryView } from "$lib/library-view.svelte";
    import { player } from "$lib/player.svelte";
    import { queueStore } from "$lib/queue.svelte";
    import { fullscreen } from "$lib/fullscreen/fullscreen.svelte";
    import { reducedMotion } from "$lib/fullscreen/motion.svelte";
    import CoverArt from "$components/cover-art.svelte";
    import SidebarRow from "$components/sidebar/sidebar-row.svelte";
    import PlaylistFlyout from "$components/sidebar/playlist-flyout.svelte";
    import PlaylistListMenu from "$components/sidebar/playlist-list-menu.svelte";
    import LibraryIcon from "@lucide/svelte/icons/library";
    import SearchIcon from "@lucide/svelte/icons/search";
    import ListMusicIcon from "@lucide/svelte/icons/list-music";
    import HistoryIcon from "@lucide/svelte/icons/history";
    import SettingsIcon from "@lucide/svelte/icons/settings";
    import HardDriveIcon from "@lucide/svelte/icons/hard-drive";
    import ChevronDownIcon from "@lucide/svelte/icons/chevron-down";
    import PinIcon from "@lucide/svelte/icons/pin";
    import { onMount, untrack, type Component } from "svelte";

    /**
     * The sidebar in two modes (expanded, icons), drawn one of two
     * ways (Settings → Appearance → Sidebar icons). Ported from the design lab
     * (`design/src/screens/desktop/sidebar/AppSidebar.svelte`):
     *
     * - Top (`continuity`): one column that only changes width. The nav sits
     *   at the top in every mode and the rail is the expanded sidebar with its
     *   labels clipped off, the playlists included (as covers).
     * - Centered (`calm`): the rail is the nav alone, centred vertically; a
     *   translate glides it between the top and the centre while the width
     *   animates and the labels and the playlists fade.
     *
     * Both: no border and no panel (one surface with the window), every row
     * the same anatomy (`SidebarRow`), and the content held at the expanded
     * width while the container animates, so there is no swap of trees.
     *
     * Playlists: in a region that scrolls on its own (the nav never scrolls
     * away), however many there are (refresh S5: "limiting the pinned
     * playlist dont work, we can just to make it scrollable"). Expanded, the
     * section heading is a menu: the pinned ones or all of them (pinned first,
     * marked), sort them, group all of them by kind. Pinned with nothing
     * pinned lists all, so the list is never empty. Top's rail shows the pins
     * as covers in pin order, whatever the menu says, and then, if Settings →
     * Appearance → Rail playlists says so, every other playlist in the
     * expanded list's order (recently played for pin order). The rail's Playlists
     * icon opens a flyout with every playlist on hover, the pinned ones first
     * with pin toggles, and a click still goes to Playlists.
     *
     * Foot: Settings, in the nav's row style; Ctrl+, opens it in either mode.
     * The cache meter shows above it only when the cache is
     * nearly full.
     *
     * Recently played is a nav row after Playlists, reversing refresh S39c:
     * history turned out to be visited often, and behind the right panel's
     * Queue tab it competed with Lyrics and Sound. The Queue tab still shows
     * the latest plays, and its "See all" opens the same view. No count: the
     * history store holds a page of plays, not a total.
     *
     * Rhythm (refresh S26): the playing source's row (Library, or the playing
     * playlist, expanded or as a rail cover) shows the rhythm backdrop while
     * hovered (`SidebarRow`); the label and count stay clear of it.
     */

    type Item = {
        view: View;
        label: string;
        icon: Component<{ class?: string; "stroke-width"?: number }>;
        /** A quiet number on the right; absent rather than zero when empty. */
        count?: number;
    };

    const items = $derived<Item[]>([
        {
            view: "library",
            label: "Library",
            icon: LibraryIcon,
            count: libraryView.results.length || undefined,
        },
        { view: "search", label: "Search", icon: SearchIcon },
        {
            view: "playlists",
            label: "Playlists",
            icon: ListMusicIcon,
            count: playlistStore.playlists.length || undefined,
        },
        { view: "history", label: "Recently played", icon: HistoryIcon },
    ]);

    /** The open playlist, if the Playlists view shows one. */
    const openPlaylist = $derived(nav.view === "playlists" ? (playlistStore.open?.playlist.id ?? null) : null);

    /**
     * What is playing from: `"library"`, a playlist's id, or null (history, a
     * search, radio, nothing). A playlist only while the queue still carries
     * its name, as the fullscreen cover toggle reads it (`playlistCover`).
     */
    const playingFrom = $derived.by((): "library" | number | null => {
        if (player.trackId === null) return null;
        const from = player.playlistContext;
        if (from && queueStore.contextName === from.name) return from.id;
        return queueStore.contextName === "your library" ? "library" : null;
    });

    function open(playlistId: number) {
        nav.go("playlists");
        void playlistStore.openPlaylist(playlistId);
    }

    const hasPins = $derived(playlistStore.playlists.some((playlist) => playlist.pinned));

    // The core sorts: a reload of the playlists (a new one, a play under
    // "Recently played") or a new order asks again. Pin order needs no asking,
    // unless Top's rail lists every playlist: its rest then needs `allOrder`,
    // which is the expanded list's order whenever that one is not pin order.
    $effect(() => {
        void playlistStore.playlists;
        const order = sidebar.railShow === "all" ? sidebar.allOrder : sidebar.effectiveOrder(hasPins);
        untrack(() => void sidebar.loadOrder(order));
    });

    // --- What the playlist region lists ------------------------------------
    //
    // Expanded follows the menu; Top's rail shows the pins in pin order
    // whatever the menu says, then the rest if Rail playlists is All. A change
    // of list (a menu choice, the first pin,
    // or Top collapsing to the rail) crossfades: out, swap, in. Pins changing
    // inside the same list update in place.

    type ListSpec = { show: PlaylistShow; order: PlaylistOrder; grouped: boolean };

    const menuSpec = $derived<ListSpec>({
        show: sidebar.effectiveShow(hasPins),
        order: sidebar.effectiveOrder(hasPins),
        grouped: sidebar.grouped,
    });
    const wanted = $derived<ListSpec>(
        // Centered's rail hides the region, so it keeps the expanded list: nothing to swap.
        sidebar.direction === "continuity" &&
            sidebar.mode === "icons"
            ? { show: sidebar.railShow, order: "pins", grouped: false }
            : menuSpec,
    );
    const specKey = (spec: ListSpec) => `${spec.show} ${spec.order} ${spec.show === "all" && spec.grouped}`;

    let shown = $state<ListSpec>(untrack(() => wanted));
    let swapping = $state(false);
    let swapTimer = 0;
    const swapMs = $derived(reducedMotion.current ? 60 : 90);

    $effect(() => {
        const next = wanted;
        untrack(() => {
            clearTimeout(swapTimer);
            if (specKey(next) === specKey(shown)) {
                swapping = false;
                return;
            }
            if (!ready) {
                shown = next;
                return;
            }
            swapping = true;
            swapTimer = window.setTimeout(() => {
                shown = next;
                swapping = false;
                scroller?.scrollTo({ top: 0 });
            }, swapMs);
        });
    });

    const sections = $derived(sidebar.sections(playlistStore.playlists, shown.show, shown.order, shown.grouped));
    const listedCount = $derived(sections.reduce((n, section) => n + section.items.length, 0));
    /** Pin marks only where unpinned rows sit beside the pinned ones. */
    const markPins = $derived(shown.show === "all");

    // --- The foot -----------------------------------------------------------

    /** The share of the limit from which the cache meter shows. */
    const CACHE_NEAR_FULL = 0.9;

    const cacheFraction = $derived(
        cacheStore.limitBytes === 0 ? 0 : Math.min(cacheStore.usedBytes / cacheStore.limitBytes, 1),
    );
    /** Only near full: a reading nobody acts on is noise beside Settings, which holds it anyway. */
    const cacheNearFull = $derived(cacheFraction >= CACHE_NEAR_FULL);
    const cacheReading = $derived(
        `${formatBytes(cacheStore.usedBytes)} of ${formatBytes(cacheStore.limitBytes)}`,
    );

    const settingsCurrent = $derived(nav.view === "settings");

    const calm = $derived(sidebar.direction === "calm");
    /** The rail: labels clipped away, tooltips and the playlists flyout instead. */
    const rail = $derived(sidebar.mode === "icons");

    // Motion. Reduced motion: no width animation and no glide, only a short fade.
    const ms = $derived(reducedMotion.current ? 0 : DURATION);
    const widthMs = $derived(sidebar.resizing && !sidebar.snapping ? 0 : ms);
    const fadeMs = $derived(reducedMotion.current ? 100 : Math.round(DURATION * 0.6));

    /** Top clips its labels away; Centered also fades them, since its rows are on the move. */
    const labelOpacity = $derived(calm && rail ? 0 : 1);
    /** Centered's rail is the nav alone. */
    const playlistsShown = $derived(!(calm && rail));

    /** Rows are as wide as the expanded column, minus its 10px gutters. */
    const contentWidth = $derived(sidebar.width - 20);

    /** The heading's hairline starts 8px after the word and its chevron. */
    let headingWidth = $state(0);
    const ruleLeft = $derived(headingWidth + 6);

    // --- Centered's glide ---------------------------------------------------

    /** The column above the footer, and the nav in it (12px top padding included). */
    let areaHeight = $state(0);
    let navHeight = $state(0);

    /**
     * No glide until the first layout is measured: Centered starting in the
     * rail should not slide into place. Two frames, because a frame runs its
     * rAF callbacks before ResizeObserver.
     */
    let ready = $state(false);
    onMount(() => {
        let frame = requestAnimationFrame(() => (frame = requestAnimationFrame(() => (ready = true))));
        return () => cancelAnimationFrame(frame);
    });

    /** Centered centres the nav while it is a rail, and stays centred while it hides from one. */
    const glide = $derived(calm && rail ? Math.max(0, Math.round((areaHeight - (navHeight - 12)) / 2) - 12) : 0);

    // --- The playlist region: scrolls, with soft edges where there is more --

    let scroller = $state<HTMLElement | null>(null);
    let moreAbove = $state(false);
    let moreBelow = $state(false);

    function measureScroll() {
        if (!scroller) return;
        moreAbove = scroller.scrollTop > 1;
        moreBelow = scroller.scrollTop + scroller.clientHeight < scroller.scrollHeight - 1;
    }

    $effect(() => {
        if (!scroller) return;
        const observer = new ResizeObserver(measureScroll);
        observer.observe(scroller);
        if (scroller.firstElementChild) observer.observe(scroller.firstElementChild);
        return () => observer.disconnect();
    });

    const FADE = 20;
    const scrollMask = $derived(
        `linear-gradient(to bottom, ${moreAbove ? "transparent" : "#000"} 0, #000 ${FADE}px, #000 calc(100% - ${FADE}px), ${moreBelow ? "transparent" : "#000"} 100%)`,
    );

    // --- Rail tooltips ------------------------------------------------------

    let aside = $state<HTMLElement | null>(null);
    /** Drawn outside the clipping column, so it is not cut off at the rail's edge. */
    let tip = $state<{ text: string; y: number } | null>(null);
    /** Where the label sits: beside the rail, or beside the resize edge. */
    let tipX = $state(ICON_WIDTH - 2);
    /**
     * What the label last showed, and where. Kept after `tip` clears so the
     * label fades out in place: falling back to the top made it flash there
     * for the length of the fade.
     */
    let tipText = $state("");
    let tipY = $state(0);
    /** A pinned playlist's label ends in the pin, as its expanded row does. */
    let tipPinned = $state(false);

    function showTip(row: HTMLElement | null, text: string, pinned = false) {
        if (!row || !aside || !rail) {
            tip = null;
            return;
        }
        const r = row.getBoundingClientRect();
        const a = aside.getBoundingClientRect();
        tip = { text, y: r.top + r.height / 2 - a.top };
        tipText = text;
        tipY = tip.y;
        tipX = ICON_WIDTH - 2;
        tipPinned = pinned;
    }

    // --- The resize edge's label (sidebar-navigation S2) ------------------
    //
    // The edge is the mouse's way to collapse and expand now that the title
    // bar has no toggle, and it is invisible until touched: resting on it
    // says what it does, beside the pointer.

    const EDGE_TIP_DELAY = 1000;
    let edgeTimer = 0;

    function edgeEnter(event: PointerEvent) {
        clearTimeout(edgeTimer);
        if (sidebar.resizing || !aside) return;
        const y = event.clientY - aside.getBoundingClientRect().top;
        edgeTimer = window.setTimeout(() => {
            if (sidebar.resizing) return;
            tipText = rail ? "Drag to expand · Ctrl+B" : "Drag to resize · Ctrl+B";
            tipY = y;
            tipX = sidebar.effectiveWidth + 6;
            tipPinned = false;
            tip = { text: tipText, y };
        }, EDGE_TIP_DELAY);
    }

    function edgeLeave() {
        clearTimeout(edgeTimer);
        if (tipX !== ICON_WIDTH - 2) tip = null;
    }

    // --- Resizing -----------------------------------------------------------

    let handle = $state<HTMLDivElement | null>(null);

    function startResize(event: PointerEvent) {
        // Pointer capture, not a window listener: the pointer routinely leaves
        // the 6px handle within the first frame of a drag, and capture is what
        // keeps the events coming to us instead of to whatever is underneath.
        handle?.setPointerCapture(event.pointerId);
        sidebar.resizing = true;
        clearTimeout(edgeTimer);
        tip = null;
        closeFlyout(false);
        event.preventDefault();
    }

    function moveResize(event: PointerEvent) {
        if (!sidebar.resizing || !aside) return;
        // Measured from the sidebar's own left edge, so nothing beside it can
        // put the pointer's x off.
        sidebar.drag(event.clientX - aside.getBoundingClientRect().left);
    }

    function endResize(event: PointerEvent) {
        if (!sidebar.resizing) return;
        handle?.releasePointerCapture(event.pointerId);
        sidebar.commit();
    }

    /** Keyboard resizing, because a 6px drag target is not an accessible one. */
    function keyResize(event: KeyboardEvent) {
        const step = event.shiftKey ? 32 : 8;
        if (event.key === "ArrowLeft") sidebar.drag(sidebar.effectiveWidth - step);
        else if (event.key === "ArrowRight") sidebar.drag(sidebar.effectiveWidth + step);
        else if (event.key === "Home") sidebar.reset();
        else return;
        event.preventDefault();
        sidebar.commit();
    }

    // --- The playlists flyout, from the rail's Playlists icon ---------------
    //
    // Icons mode only; expanded lists the playlists and its Playlists row only
    // navigates.
    //
    // Resting on the icon for OPEN_DELAY opens the flyout without taking
    // focus; leaving icon, bridge and flyout for CLOSE_GRACE closes it, and
    // coming back in time cancels that. A click on the icon (Enter, Space)
    // navigates to Playlists, as everywhere else; ArrowRight on the focused
    // icon opens it from the keyboard. Opened by key it is "sticky": the
    // search takes focus, and only Escape, a click outside or a choice closes
    // it, returning focus to the icon. Typing in a hover-opened flyout makes
    // it sticky too.

    const OPEN_DELAY = 150;
    const CLOSE_GRACE = 300;

    let trigger = $state<HTMLButtonElement | null>(null);
    let flyout = $state<ReturnType<typeof PlaylistFlyout> | null>(null);
    let flyoutOpen = $state(false);
    /** Opened by a key (true), or by resting the pointer (false). */
    let sticky = $state(false);
    /** The hover intent timer is running: the icon's tooltip holds back. */
    let pending = $state(false);
    let anchor = $state({ top: 0, bottom: 0, right: 0 });
    let asideHeight = $state(0);
    let openTimer = 0;
    let closeTimer = 0;

    function cancelOpen() {
        clearTimeout(openTimer);
        pending = false;
    }

    function openFlyout(asSticky: boolean, focus: boolean) {
        cancelOpen();
        clearTimeout(closeTimer);
        if (!trigger || !aside || !rail) return;
        const t = trigger.getBoundingClientRect();
        const a = aside.getBoundingClientRect();
        anchor = { top: t.top - a.top, bottom: t.bottom - a.top, right: t.right - a.left };
        flyoutOpen = true;
        sticky = asSticky;
        tip = null;
        if (focus) void flyout?.focusSearch();
    }

    function closeFlyout(returnFocus: boolean) {
        cancelOpen();
        clearTimeout(closeTimer);
        if (!flyoutOpen) return;
        flyoutOpen = false;
        if (returnFocus && sticky) trigger?.focus({ preventScroll: true });
    }

    /** The list of playlists, as the flyout's footer: an open playlist closes (S4). */
    function playlistsClick() {
        closeFlyout(false);
        playlistStore.close();
        nav.go("playlists");
    }

    function playlistsKey(event: KeyboardEvent) {
        if (!rail || event.key !== "ArrowRight") return;
        event.preventDefault();
        openFlyout(true, true);
    }

    function playlistsHover(inside: boolean) {
        if (!rail) return;
        if (inside) {
            clearTimeout(closeTimer);
            if (!flyoutOpen) {
                cancelOpen();
                pending = true;
                openTimer = window.setTimeout(() => openFlyout(false, false), OPEN_DELAY);
            }
        } else {
            cancelOpen();
            closeSoon();
        }
    }

    /** The icon's tooltip, never on top of its own flyout (open or about to open). */
    function playlistsTip(row: HTMLElement | null, label: string) {
        showTip(flyoutOpen || pending ? null : row, `${label} · → to browse`);
    }

    function flyoutHover(inside: boolean) {
        if (inside) clearTimeout(closeTimer);
        else closeSoon();
    }

    function closeSoon() {
        if (!flyoutOpen || sticky) return;
        clearTimeout(closeTimer);
        closeTimer = window.setTimeout(() => closeFlyout(false), CLOSE_GRACE);
    }

    /** A playlist, or the Playlists view itself (the flyout's footer). */
    function pick(id: number | null) {
        if (id === null) {
            playlistStore.close();
            nav.go("playlists");
        } else {
            open(id);
        }
        closeFlyout(true);
    }

    // --- The heading's list menu (expanded only) ---------------------------

    let listMenu = $state<ReturnType<typeof PlaylistListMenu> | null>(null);
    let headingButton = $state<HTMLButtonElement | null>(null);
    let menuOpen = $state(false);
    let menuAnchor = $state({ left: 0, top: 0 });

    function openMenu() {
        if (!headingButton || !aside || rail) return;
        const b = headingButton.getBoundingClientRect();
        const a = aside.getBoundingClientRect();
        menuAnchor = { left: b.left - a.left - 4, top: b.bottom - a.top + 4 };
        menuOpen = true;
        void listMenu?.focusFirst();
    }

    function closeMenu(returnFocus: boolean) {
        if (!menuOpen) return;
        menuOpen = false;
        if (returnFocus) headingButton?.focus({ preventScroll: true });
    }

    function headingKey(event: KeyboardEvent) {
        if (event.key !== "ArrowDown") return;
        event.preventDefault();
        openMenu();
    }

    // Collapsing takes the heading away: the menu goes with it.
    $effect(() => {
        if (rail) untrack(() => closeMenu(false));
    });

    function onkeydown(event: KeyboardEvent) {
        if (event.key === "Escape" && flyoutOpen) {
            event.preventDefault();
            closeFlyout(true);
            return;
        }
        // Ctrl+, (Cmd+, on a Mac), the desktop convention for preferences: it
        // opens Settings with the sidebar in either mode. Not
        // under the fullscreen player, which would hide the view it opens.
        if ((event.ctrlKey || event.metaKey) && !event.altKey && !event.shiftKey && event.key === ",") {
            if (fullscreen.open) return;
            event.preventDefault();
            closeFlyout(false);
            nav.go("settings");
        }
    }

    function onpointerdown(event: PointerEvent) {
        if (!flyoutOpen) return;
        const target = event.target as Node | null;
        if (flyout?.contains(target) || trigger?.contains(target)) return;
        closeFlyout(false);
    }

    // A mode or direction change moves the icon: close rather than chase it.
    let lastLayout = untrack(() => `${sidebar.mode} ${sidebar.direction}`);
    $effect(() => {
        const layout = `${sidebar.mode} ${sidebar.direction}`;
        if (layout === lastLayout) return;
        lastLayout = layout;
        untrack(() => closeFlyout(false));
    });

    onMount(() => () => {
        clearTimeout(openTimer);
        clearTimeout(closeTimer);
        clearTimeout(swapTimer);
        clearTimeout(edgeTimer);
    });
</script>

<svelte:window {onkeydown} {onpointerdown} />

<aside
    bind:this={aside}
    bind:clientHeight={asideHeight}
    class="relative z-10 shrink-0"
    style:width="{sidebar.effectiveWidth}px"
    style:transition="width {widthMs}ms var(--ease-standard)"
    aria-label="Main"
>
    <!-- The clip: the column inside keeps its expanded width while this one animates. -->
    <div class="absolute inset-0 overflow-hidden">
        <div class="flex h-full flex-col" style:width="{sidebar.width}px">
            <div class="relative flex min-h-0 flex-1 flex-col" bind:clientHeight={areaHeight}>
                <!-- The nav never scrolls; in Centered's rail it glides to the centre. -->
                <nav
                    class="relative z-10 flex shrink-0 flex-col gap-1 px-2.5 pt-3"
                    bind:clientHeight={navHeight}
                    style:transform="translateY({glide}px)"
                    style:transition={ready ? `transform ${ms}ms var(--ease-standard)` : "none"}
                >
                    {#each items as item (item.view)}
                        {@const current = nav.view === item.view}
                        {@const isPlaylists = item.view === "playlists"}
                        <SidebarRow
                            bind:element={() => (isPlaylists ? trigger : null), (el) => isPlaylists && (trigger = el)}
                            label={item.label}
                            {current}
                            engaged={isPlaylists && flyoutOpen}
                            {rail}
                            {contentWidth}
                            {widthMs}
                            {labelOpacity}
                            labelMs={fadeMs}
                            spectrum={item.view === "library" && playingFrom === "library"}
                            keyshortcuts={isPlaylists && rail ? "ArrowRight" : undefined}
                            onclick={isPlaylists ? playlistsClick : () => nav.go(item.view)}
                            onhover={isPlaylists ? playlistsHover : undefined}
                            onkeydown={isPlaylists ? playlistsKey : undefined}
                            ontip={isPlaylists ? playlistsTip : showTip}
                        >
                            {#snippet lead()}
                                <span class="relative grid size-10 place-items-center">
                                    <item.icon class="size-[19px] shrink-0" stroke-width={current ? 2.2 : 1.8} />
                                </span>
                            {/snippet}
                            <span class="min-w-0 flex-1 truncate text-[13px] {current ? 'font-medium' : ''}" data-rhythm-quiet>
                                {item.label}
                            </span>
                            {#if item.count !== undefined}
                                <span class="text-muted-foreground shrink-0 text-[11px] tabular-nums" data-rhythm-quiet>
                                    {item.count.toLocaleString("en-US")}
                                </span>
                            {/if}
                        </SidebarRow>
                    {/each}
                </nav>

                <!-- The playlists: Top's rail and every expanded sidebar. -->
                <div
                    class="flex min-h-0 flex-1 flex-col"
                    style:opacity={playlistsShown ? 1 : 0}
                    style:transition="opacity {fadeMs}ms var(--ease-standard)"
                    inert={!playlistsShown}
                >
                    <!--
                      The heading folds into the hairline: in the rail the word fades
                      and the rule slides under the covers' centre, so the row keeps
                      its height and nothing below it moves.
                    -->
                    <div class="relative mx-2.5 mt-1 h-7 shrink-0" style:width="{contentWidth}px">
                        <!-- Expanded, the heading opens the list menu: quiet until hovered. -->
                        <h2
                            bind:clientWidth={headingWidth}
                            class="absolute top-1/2 left-0 -translate-y-1/2 {rail ? 'pointer-events-none' : ''}"
                            style:opacity={rail ? 0 : 1}
                            style:transition="opacity {Math.round(fadeMs / 2)}ms var(--ease-standard)"
                        >
                            <button
                                bind:this={headingButton}
                                type="button"
                                class="group/heading focus-visible:ring-ring/50 flex h-6 items-center gap-1 rounded-md px-1 text-[10px] font-semibold tracking-[0.08em] uppercase transition-colors duration-quick ease-standard hover:bg-foreground/[0.05] hover:text-foreground focus-visible:ring-1 focus-visible:outline-none {menuOpen
                                    ? 'text-foreground bg-foreground/[0.05]'
                                    : 'text-muted-foreground'}"
                                aria-haspopup="menu"
                                aria-expanded={menuOpen}
                                tabindex={rail ? -1 : 0}
                                onclick={() => (menuOpen ? closeMenu(false) : openMenu())}
                                onkeydown={headingKey}
                            >
                                {menuSpec.show === "all" ? "Playlists" : "Pinned"}
                                <ChevronDownIcon
                                    class="size-3 transition-[opacity,rotate] duration-quick ease-standard group-hover/heading:opacity-100 group-focus-visible/heading:opacity-100 {menuOpen
                                        ? 'rotate-180 opacity-100'
                                        : 'opacity-40'}"
                                    stroke-width={2.2}
                                    aria-hidden="true"
                                />
                            </button>
                        </h2>
                        <span
                            class="bg-border absolute top-1/2 h-px"
                            style:left={rail ? "2px" : `${ruleLeft}px`}
                            style:width={rail ? "36px" : `${contentWidth - ruleLeft}px`}
                            style:opacity={rail && listedCount === 0 ? 0 : 1}
                            style:transition="left {widthMs}ms var(--ease-standard), width {widthMs}ms var(--ease-standard), opacity {fadeMs}ms var(--ease-standard)"
                        ></span>
                    </div>

                    <!-- Only this region scrolls; its edges soften where there is more. -->
                    <div
                        bind:this={scroller}
                        class="min-h-0 flex-1 overflow-x-hidden overflow-y-auto pb-2 {rail
                            ? '[scrollbar-width:none]'
                            : '[scrollbar-width:thin]'}"
                        style:mask-image={scrollMask}
                        onscroll={measureScroll}
                    >
                        <div
                            class="flex flex-col px-2.5"
                            style:opacity={swapping ? 0 : 1}
                            style:transition="opacity {swapMs}ms var(--ease-standard)"
                        >
                            {#each sections as section (section.kind ?? "all")}
                                {#if section.kind}
                                    <h3
                                        class="text-muted-foreground truncate px-1 pt-2 pb-1 text-[11px] font-medium whitespace-nowrap"
                                        style:width="{contentWidth}px"
                                    >
                                        {KIND_LABELS[section.kind]}
                                    </h3>
                                {/if}
                                <ul class="flex flex-col gap-0.5">
                                    {#each section.items as playlist, index (playlist.id)}
                                        {@const current = openPlaylist === playlist.id}
                                        {@const artist = drawsAsArtist(playlist)}
                                        {@const marked = markPins && playlist.pinned}
                                        {@const firstUnpinned =
                                            markPins && !playlist.pinned && index > 0 && section.items[index - 1].pinned}
                                        <li class={firstUnpinned ? "mt-1.5" : ""}>
                                            <SidebarRow
                                                label={marked ? `${playlist.name}, pinned` : playlist.name}
                                                {current}
                                                fill={false}
                                                {rail}
                                                {contentWidth}
                                                {widthMs}
                                                {labelOpacity}
                                                labelMs={fadeMs}
                                                spectrum={playingFrom === playlist.id}
                                                onclick={() => open(playlist.id)}
                                                ontip={(row) => showTip(row, playlist.name, marked)}
                                            >
                                                {#snippet lead()}
                                                    <span class="relative grid size-10 place-items-center">
                                                        <!-- An artist playlist borrows the artist's picture, as on the Playlists page. -->
                                                        <CoverArt
                                                            seed={`playlist::${playlist.name}`}
                                                            coverKey={playlist.coverKey}
                                                            src={playlist.coverKey || !artist
                                                                ? null
                                                                : playlist.artistRules[0].avatarUrl}
                                                            class="size-8 shrink-0 shadow-sm outline-offset-2 {artist
                                                                ? 'rounded-full'
                                                                : 'rounded-md'} {current
                                                                ? 'outline-foreground/70 outline-[1.5px] outline-solid'
                                                                : ''}"
                                                            glyph={false}
                                                        />
                                                        {#if marked}
                                                            <!--
                                                              Rail only (expanded has the pin after the name):
                                                              which covers are pins, once the rest follow them.
                                                              The ring is the window's surface, so it reads
                                                              on any cover and clears the current outline.
                                                            -->
                                                            <span
                                                                class="bg-muted text-foreground ring-background pointer-events-none absolute right-0 bottom-0 grid size-3.5 place-items-center rounded-full ring-2"
                                                                style:opacity={rail ? 1 : 0}
                                                                style:transition="opacity {fadeMs}ms var(--ease-standard)"
                                                                aria-hidden="true"
                                                            >
                                                                <PinIcon class="size-2 fill-current" stroke-width={2} />
                                                            </span>
                                                        {/if}
                                                    </span>
                                                {/snippet}
                                                <span
                                                    class="min-w-0 flex-1 truncate text-[13px] {current ? 'font-medium' : ''}"
                                                    data-rhythm-quiet
                                                >
                                                    {playlist.name}
                                                </span>
                                                {#if marked}
                                                    <PinIcon
                                                        class="text-muted-foreground/80 size-3 shrink-0 fill-current"
                                                        stroke-width={1.8}
                                                    />
                                                {/if}
                                                <span class="text-muted-foreground shrink-0 text-[11px] tabular-nums" data-rhythm-quiet>
                                                    {playlist.trackCount}
                                                </span>
                                            </SidebarRow>
                                        </li>
                                    {/each}
                                </ul>
                            {/each}

                            {#if listedCount === 0}
                                <!-- Expanded only: an empty rail says nothing. -->
                                <p
                                    class="text-muted-foreground px-1 text-[11px] leading-5 whitespace-nowrap"
                                    style:width="{contentWidth}px"
                                    style:opacity={rail ? 0 : 1}
                                    style:transition="opacity {fadeMs}ms var(--ease-standard)"
                                >
                                    None yet.
                                </p>
                            {/if}
                        </div>
                    </div>
                </div>
            </div>

            <div class="flex shrink-0 flex-col gap-1 px-2.5 pt-1 pb-2.5">
                {#if cacheNearFull}
                    <!--
                      Near full: a warning, so it says what is wrong; the
                      destructive tone is on the bar's fill only, the words stay in
                      the black and white identity. Opens Settings, where the cache is.
                    -->
                    <SidebarRow
                        label="Cache almost full, {cacheReading}. Open Settings"
                        height={44}
                        {rail}
                        {contentWidth}
                        {widthMs}
                        {labelOpacity}
                        labelMs={fadeMs}
                        onclick={() => nav.go("settings")}
                        ontip={(row) => showTip(row, `Cache almost full · ${cacheReading}`)}
                    >
                        {#snippet lead()}
                            <!-- The rail clips the bar away: a dot of the same tone says it there. -->
                            <span class="cache-lead">
                                <HardDriveIcon class="size-4" stroke-width={1.8} />
                                <span class="cache-dot" style:opacity={rail ? 1 : 0}></span>
                            </span>
                        {/snippet}
                        <span class="flex min-w-0 flex-1 flex-col gap-1.5">
                            <span class="flex items-center gap-2 text-[11px]">
                                <span class="text-foreground flex-1 truncate font-medium">Cache almost full</span>
                                <span class="text-muted-foreground shrink-0 tabular-nums">{cacheReading}</span>
                            </span>
                            <span class="bg-muted h-1 overflow-hidden rounded-full">
                                <span
                                    class="cache-fill-warning block h-full rounded-full"
                                    style:width="{cacheFraction * 100}%"
                                ></span>
                            </span>
                        </span>
                    </SidebarRow>
                {/if}

                <!-- Settings at the foot: the nav's row, current while Settings is open. -->
                <SidebarRow
                    label="Settings"
                    current={settingsCurrent}
                    {rail}
                    {contentWidth}
                    {widthMs}
                    {labelOpacity}
                    labelMs={fadeMs}
                    keyshortcuts="Control+,"
                    onclick={() => nav.go("settings")}
                    ontip={(row) => showTip(row, "Settings · Ctrl+,")}
                >
                    {#snippet lead()}
                        <span class="relative grid size-10 place-items-center">
                            <SettingsIcon class="size-[19px] shrink-0" stroke-width={settingsCurrent ? 2.2 : 1.8} />
                        </span>
                    {/snippet}
                    <span class="min-w-0 flex-1 truncate text-[13px] {settingsCurrent ? 'font-medium' : ''}">
                        Settings
                    </span>
                </SidebarRow>
            </div>
        </div>
    </div>

    <PlaylistFlyout
        bind:this={flyout}
        open={flyoutOpen}
        {anchor}
        edge={sidebar.effectiveWidth}
        bounds={asideHeight}
        {ms}
        reduced={reducedMotion.current}
        current={openPlaylist}
        {trigger}
        onpick={pick}
        onhover={flyoutHover}
        onengage={() => (sticky = true)}
        onclose={() => closeFlyout(false)}
    />

    <PlaylistListMenu
        bind:this={listMenu}
        open={menuOpen}
        anchor={menuAnchor}
        reduced={reducedMotion.current}
        trigger={headingButton}
        onclose={closeMenu}
    />

    <!-- The rail's label, and the resize edge's. A real element rather than
         `title`, which waits a second and then renders in the OS's font;
         outside the clip. -->
    <span
        class="bg-popover text-popover-foreground pointer-events-none absolute z-50 -translate-y-1/2 rounded-md border px-2 py-1 text-xs whitespace-nowrap shadow-md transition-opacity duration-control ease-standard"
        style:left="{tipX}px"
        style:top="{tipY}px"
        style:opacity={tip && (rail || tipX !== ICON_WIDTH - 2) ? 1 : 0}
        role="tooltip"
    >
        {tipText}
        {#if tipPinned}
            <PinIcon
                class="text-muted-foreground ml-1 inline size-3 -translate-y-px fill-current align-middle"
                stroke-width={1.8}
                aria-hidden="true"
            />
        {/if}
    </span>

    <!--
      The resize edge. Invisible until touched, and wider than the line it
      appears to be so it can actually be grabbed.

      Present in icons mode too, and not only for symmetry: a drag that
      collapses the sidebar would otherwise unmount its own handle
      mid-gesture, losing pointer capture and stranding `resizing` at true.
      Keeping it mounted means one continuous drag can collapse and expand
      again.
    -->
    <!--
      The linter treats `separator` as non-interactive, which is true of the
      decorative kind. This is the other kind: ARIA's window splitter, a
      focusable separator with valuenow/valuemin/valuemax that is *required*
      to be operable by keyboard. Both warnings describe the pattern being
      implemented correctly.
    -->
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <div
        bind:this={handle}
        role="separator"
        aria-orientation="vertical"
        aria-label="Resize sidebar"
        aria-valuenow={sidebar.effectiveWidth}
        aria-valuemin={MIN_WIDTH}
        aria-valuemax={MAX_WIDTH}
        tabindex="0"
        class="group/handle absolute inset-y-0 right-0 z-20 w-1.5 cursor-col-resize touch-none focus-visible:outline-none"
        onpointerdown={startResize}
        onpointermove={moveResize}
        onpointerup={endResize}
        onpointercancel={endResize}
        onpointerenter={edgeEnter}
        onpointerleave={edgeLeave}
        onkeydown={keyResize}
        ondblclick={() => sidebar.reset()}
    >
        <span
            class="bg-foreground absolute inset-y-0 right-0 w-[2px] opacity-0 transition-opacity duration-quick ease-standard group-hover/handle:opacity-40 group-focus-visible/handle:opacity-70
                   {sidebar.resizing ? '!opacity-70' : ''}"
        ></span>
    </div>
</aside>

<style>
    /*
     * The destructive token on the bar only: the one coloured mark in a black
     * and white sidebar is the thing that needs attention.
     */
    .cache-fill-warning {
        background-color: var(--destructive);
    }
    .cache-lead {
        position: relative;
        display: grid;
        place-items: center;
        color: var(--foreground);
    }
    .cache-dot {
        position: absolute;
        top: -2px;
        right: -3px;
        width: 6px;
        height: 6px;
        border-radius: 9999px;
        background-color: var(--destructive);
        transition: opacity 150ms ease;
    }
</style>
