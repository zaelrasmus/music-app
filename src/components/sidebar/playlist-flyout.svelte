<script lang="ts">
    import CoverArt from "$components/cover-art.svelte";
    import { drawsAsArtist, playlistStore, type Playlist } from "$lib/playlists.svelte";
    import ArrowRightIcon from "@lucide/svelte/icons/arrow-right";
    import PinIcon from "@lucide/svelte/icons/pin";
    import SearchIcon from "@lucide/svelte/icons/search";
    import { tick, untrack } from "svelte";

    /**
     * Every playlist, beside the rail, opened from its Playlists icon: a search,
     * the pinned ones (in pin order), then the other playlists by name. Each
     * appears once (refresh S5: "only once"); a pin toggle moves it between
     * the groups and changes the sidebar live. It overlays the view rather
     * than pushing it, sits next to its trigger, and stays inside the
     * sidebar's height (the window between title bar and player bar).
     *
     * Ported from the design lab (`design/src/screens/desktop/sidebar/PlaylistFlyout.svelte`).
     *
     * Always mounted, so it can fade out in place; closed, it is hidden, inert
     * and ignores the pointer. Opening, hover intent and closing belong to the
     * sidebar; this only reports the pointer and the focus.
     */
    let {
        open,
        anchor,
        edge,
        bounds,
        ms,
        reduced,
        current,
        trigger,
        onpick,
        onhover,
        onengage,
        onclose,
    }: {
        open: boolean;
        /** The trigger's box, relative to the sidebar. */
        anchor: { top: number; bottom: number; right: number };
        /** The sidebar's right edge; the flyout starts a gap beyond it. */
        edge: number;
        /** The sidebar's height: the flyout never leaves it. */
        bounds: number;
        ms: number;
        reduced: boolean;
        /** The open playlist, if any. */
        current: number | null;
        trigger: HTMLElement | null;
        /** A playlist, or `null` for the Playlists view. */
        onpick: (id: number | null) => void;
        onhover: (inside: boolean) => void;
        /** The user started typing in it: hover must no longer close it. */
        onengage: () => void;
        /** Focus left it for something else. */
        onclose: () => void;
    } = $props();

    const GAP = 8;
    const WIDTH = 288;

    let query = $state("");
    let root = $state<HTMLElement | null>(null);
    let panel = $state<HTMLElement | null>(null);
    let list = $state<HTMLElement | null>(null);
    let input = $state<HTMLInputElement | null>(null);
    let height = $state(0);

    // A fresh search each time it opens.
    $effect(() => {
        if (!open) return;
        untrack(() => {
            query = "";
            list?.scrollTo({ top: 0 });
        });
    });

    const needle = $derived(query.trim().toLowerCase());
    const matches = (p: Playlist) => needle === "" || p.name.toLowerCase().includes(needle);
    const pinned = $derived(playlistStore.pinned);
    const pinnedShown = $derived(pinned.filter(matches));
    const othersShown = $derived(
        playlistStore.playlists
            .filter((p) => !p.pinned)
            .sort((a, b) => a.name.localeCompare(b.name))
            .filter(matches),
    );

    /** Pin or unpin, and keep the focus on the toggle as its row changes group. */
    async function togglePin(playlist: Playlist, event: MouseEvent) {
        const hadFocus = document.activeElement === event.currentTarget;
        await playlistStore.setPinned(playlist.id, !playlist.pinned);
        if (!hadFocus) return;
        await tick();
        const toggle = panel?.querySelector<HTMLElement>(`[data-pin-toggle="${playlist.id}"]`);
        toggle?.focus();
        toggle?.scrollIntoView({ block: "nearest" });
    }

    const left = $derived(edge + GAP);
    const maxHeight = $derived(Math.max(160, Math.min(520, bounds - 2 * GAP)));
    /** Level with the trigger's top, pushed back inside the sidebar's height. */
    const top = $derived(Math.max(GAP, Math.min(anchor.top - GAP, bounds - height - GAP)));

    /** The gap between trigger and flyout counts as the flyout, for hover. */
    const bridge = $derived({
        left: anchor.right,
        width: Math.max(0, left - anchor.right),
        top: Math.min(anchor.top, top),
        height: Math.max(anchor.bottom, top + height) - Math.min(anchor.top, top),
    });

    const dur = $derived(reduced ? 100 : Math.round(ms * 0.6));

    /** For the sidebar: put the caret in the search (opened by click or keyboard). */
    export async function focusSearch() {
        await tick();
        input?.focus({ preventScroll: true });
    }

    /** For the sidebar's click-outside test. */
    export function contains(node: Node | null): boolean {
        return !!node && !!root?.contains(node);
    }

    /** Arrows move between rows (and from the search into the list); Tab still reaches the pin toggles. */
    function onkeydown(event: KeyboardEvent) {
        if (!panel || !["ArrowDown", "ArrowUp", "Home", "End"].includes(event.key)) return;
        const rows = [...panel.querySelectorAll<HTMLElement>("[data-flyout-row]")];
        if (rows.length === 0) return;
        const active = document.activeElement as HTMLElement | null;
        const inSearch = active === input;
        if (inSearch && (event.key === "Home" || event.key === "End")) return;
        const row = active?.closest<HTMLElement>("[data-flyout-item]")?.querySelector<HTMLElement>("[data-flyout-row]");
        const at = row ? rows.indexOf(row) : -1;
        let next: HTMLElement | null = null;
        if (event.key === "Home") next = rows[0];
        else if (event.key === "End") next = rows[rows.length - 1];
        else if (event.key === "ArrowDown") next = inSearch || at === -1 ? rows[0] : rows[Math.min(at + 1, rows.length - 1)];
        else if (at === 0) next = input;
        else if (at > 0) next = rows[at - 1];
        if (!next) return;
        event.preventDefault();
        next.focus();
        next.scrollIntoView({ block: "nearest" });
    }

    function onfocusout(event: FocusEvent) {
        const to = event.relatedTarget as Node | null;
        if (open && to && !root?.contains(to) && to !== trigger) onclose();
    }
</script>

{#snippet row(playlist: Playlist)}
    {@const isCurrent = current === playlist.id}
    {@const isPinned = playlist.pinned}
    <li
        data-flyout-item
        class="group/row flex items-center rounded-md transition-colors duration-quick ease-standard focus-within:bg-foreground/[0.05] hover:bg-foreground/[0.05]"
    >
        <button
            type="button"
            data-flyout-row
            class="flex min-w-0 flex-1 items-center gap-2.5 rounded-md py-1.5 pl-2 text-left focus-visible:outline-none {isCurrent
                ? 'text-foreground'
                : 'text-muted-foreground group-focus-within/row:text-foreground group-hover/row:text-foreground'}"
            onclick={() => onpick(playlist.id)}
        >
            <CoverArt
                seed={`playlist::${playlist.name}`}
                coverKey={playlist.coverKey}
                src={playlist.coverKey || !drawsAsArtist(playlist) ? null : playlist.artistRules[0].avatarUrl}
                class="size-7 shrink-0 shadow-sm {drawsAsArtist(playlist) ? 'rounded-full' : 'rounded-[5px]'}"
                glyph={false}
            />
            <span class="min-w-0 flex-1 truncate text-[13px] {isCurrent ? 'font-medium' : ''}">{playlist.name}</span>
            <span class="text-muted-foreground shrink-0 text-[11px] tabular-nums">{playlist.trackCount}</span>
        </button>
        <button
            type="button"
            class="focus-visible:ring-ring/50 mr-1 ml-1 grid size-7 shrink-0 place-items-center rounded-md transition-[opacity,color] duration-quick ease-standard hover:bg-foreground/[0.06] focus-visible:opacity-100 focus-visible:ring-1 focus-visible:outline-none {isPinned
                ? 'text-foreground'
                : 'text-muted-foreground hover:text-foreground opacity-0 group-focus-within/row:opacity-100 group-hover/row:opacity-100'}"
            aria-label={isPinned ? `Unpin ${playlist.name}` : `Pin ${playlist.name}`}
            aria-pressed={isPinned}
            title={isPinned ? "Unpin" : "Pin to the sidebar"}
            data-pin-toggle={playlist.id}
            onclick={(event) => togglePin(playlist, event)}
        >
            <PinIcon class="size-3.5 {isPinned ? 'fill-current' : ''}" stroke-width={1.8} />
        </button>
    </li>
{/snippet}

{#snippet heading(text: string)}
    <h3 class="text-muted-foreground px-2 pt-2.5 pb-1 text-[10px] font-semibold tracking-[0.08em] uppercase">{text}</h3>
{/snippet}

<div class="contents" bind:this={root}>
    <!-- The hover bridge: the strip between the trigger and the flyout. -->
    {#if open}
        <div
            class="absolute z-40"
            style:left="{bridge.left}px"
            style:top="{bridge.top}px"
            style:width="{bridge.width}px"
            style:height="{bridge.height}px"
            onpointerenter={() => onhover(true)}
            onpointerleave={() => onhover(false)}
            aria-hidden="true"
        ></div>
    {/if}

    <div
        bind:this={panel}
        bind:clientHeight={height}
        class="bg-popover text-popover-foreground absolute z-50 flex flex-col overflow-hidden rounded-xl border shadow-xl"
        style:left="{left}px"
        style:top="{top}px"
        style:width="{WIDTH}px"
        style:max-height="{maxHeight}px"
        style:opacity={open ? 1 : 0}
        style:translate={open || reduced ? "0 0" : "-8px 0"}
        style:visibility={open ? "visible" : "hidden"}
        style:pointer-events={open ? "auto" : "none"}
        style:transition="opacity {dur}ms var(--ease-standard), translate {dur}ms var(--ease-standard), visibility 0s linear {open
            ? 0
            : dur}ms"
        role="dialog"
        aria-label="All playlists"
        inert={!open}
        tabindex="-1"
        onpointerenter={() => onhover(true)}
        onpointerleave={() => onhover(false)}
        {onkeydown}
        {onfocusout}
    >
        <div class="flex shrink-0 flex-col gap-2 px-3 pt-3 pb-2">
            <div class="flex items-baseline justify-between">
                <h2 class="text-[13px] font-semibold">Playlists</h2>
                <span class="text-muted-foreground text-[11px] tabular-nums">{playlistStore.playlists.length}</span>
            </div>
            <label class="relative flex items-center">
                <SearchIcon class="text-muted-foreground pointer-events-none absolute left-2 size-3.5" />
                <input
                    bind:this={input}
                    bind:value={query}
                    type="search"
                    placeholder="Search playlists"
                    aria-label="Search playlists"
                    class="text-foreground placeholder:text-muted-foreground focus:border-input h-8 w-full rounded-md border border-transparent bg-foreground/[0.05] pr-2 pl-7 text-[12px] transition-colors duration-quick ease-standard outline-none"
                    onfocus={onengage}
                    oninput={onengage}
                    onkeydown={(event) => {
                        // Escape clears a search first; the next one closes.
                        if (event.key === "Escape" && query !== "") {
                            event.stopPropagation();
                            query = "";
                        }
                    }}
                />
            </label>
        </div>

        <div bind:this={list} class="min-h-0 flex-1 overflow-y-auto px-1.5 pb-1.5 [scrollbar-width:thin]">
            {#if playlistStore.playlists.length === 0}
                <p class="text-muted-foreground px-2 py-3 text-[12px]">No playlists yet.</p>
            {:else if pinnedShown.length === 0 && othersShown.length === 0}
                <p class="text-muted-foreground px-2 py-3 text-[12px]">No playlists match “{query.trim()}”.</p>
            {:else}
                <!-- A group without matches loses its header. -->
                {#if pinnedShown.length > 0}
                    {@render heading("Pinned")}
                    <ul class="flex flex-col">
                        {#each pinnedShown as playlist (playlist.id)}
                            {@render row(playlist)}
                        {/each}
                    </ul>
                {:else if pinned.length === 0 && needle === ""}
                    <p class="text-muted-foreground px-2 pt-2.5 pb-1 text-[12px]">Pin a playlist to keep it in the sidebar.</p>
                {/if}

                {#if othersShown.length > 0}
                    {@render heading("Other playlists")}
                    <ul class="flex flex-col">
                        {#each othersShown as playlist (playlist.id)}
                            {@render row(playlist)}
                        {/each}
                    </ul>
                {/if}
            {/if}
        </div>

        <div class="border-border shrink-0 border-t p-1.5">
            <button
                type="button"
                class="text-muted-foreground hover:text-foreground flex h-8 w-full items-center gap-2 rounded-md px-2 text-left text-[12px] transition-colors duration-quick ease-standard hover:bg-foreground/[0.05]"
                onclick={() => onpick(null)}
            >
                <span class="flex-1">Open Playlists</span>
                <ArrowRightIcon class="size-3.5" />
            </button>
        </div>
    </div>
</div>
