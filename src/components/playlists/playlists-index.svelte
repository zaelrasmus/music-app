<script lang="ts">
    import { tick, type Snippet } from "svelte";
    import { toast } from "svelte-sonner";
    import PageFrame from "$components/page/page-frame.svelte";
    import PageHeader from "$components/page/page-header.svelte";
    import ChoiceMenu from "$components/library/choice-menu.svelte";
    import PlaylistCard from "./playlist-card.svelte";
    import PlaylistListRow from "./playlist-list-row.svelte";
    import NameField from "./name-field.svelte";
    import PlaylistsTools from "./playlists-tools.svelte";
    import { nav } from "$lib/nav.svelte";
    import { player } from "$lib/player.svelte";
    import { playlistStore, type Playlist } from "$lib/playlists.svelte";
    import { queueStore } from "$lib/queue.svelte";
    import { providerSearch } from "$lib/provider-search.svelte";
    import { transferStore } from "$lib/transfer.svelte";
    import ChevronDownIcon from "@lucide/svelte/icons/chevron-down";
    import ListMusicIcon from "@lucide/svelte/icons/list-music";
    import PlusIcon from "@lucide/svelte/icons/plus";

    /**
     * The Playlists index (refresh S38; port S11), on the shared page frame
     * and head (`page/page-frame.svelte`, `page/page-header.svelte`), so the
     * title scrolls away and the toolbar docks in the title bar or sticks
     * under it exactly as the library's does. No backdrop: there is no one
     * cover to take it from.
     *
     * Head (S38a): "Playlists", meta "9 playlists · 512 songs" (while the
     * filter or the kind narrows, "3 of 9 playlists"); docked, "Playlists ·
     * 9" (the shown count while narrowing).
     *
     * Toolbar: the primary is New playlist (nothing to play here: Play and
     * Shuffle belong to a list of songs), split with a ▾ for the imports the
     * core really does: a provider's playlist (the search's Playlists tab,
     * only for the providers that have one) and a `.musicapp` file. Then the
     * free space (the docked name) and the right group
     * (`playlists-tools.svelte`).
     *
     * Grid (S38b): cards auto-fill the width at 176px (the rest of a row
     * shared out, so a wider window gets more columns, not bigger cards).
     * List (S38c): library-like rows. A card or row opens the playlist's
     * page; its Play plays it from the top without opening it
     * (`playlistStore.playPlaylist`), or pauses and resumes the playing one;
     * ⋯ has Rename (in place), Pin to sidebar / Unpin (the sidebar shows it
     * at once) and Delete (at once: the core has no undo, and the list never
     * asked before). A pinned playlist carries a small pin. The playing
     * playlist is the one the sidebar marks: it started the queue, and the
     * queue still carries its name.
     *
     * New playlist (S38d): a card first in the grid (a row first in the list)
     * with its name field focused, no dialog (it replaces the old prompt).
     * Enter makes an empty playlist through the core and stays here, focus
     * on its new card, with Open in the notice; Escape cancels; an empty
     * name is refused. If the kind or the filter would hide it, they are
     * cleared first, so what you made is in view.
     *
     * Empty (S38f): no playlists at all says so with New playlist; nothing
     * matching the filter or the kind offers Clear filters.
     *
     * Keyboard (S38e): the cards' and rows' buttons (`data-nav`) take the
     * arrows: Left / Right step through the order, Up / Down move to the card
     * above or below (the nearest by x in the next row of the grid, so it
     * follows what is on screen at any column count), Home / End to the first
     * and last; Enter opens, Space plays (or pauses the playing one).
     */
    let pin = $state(0);
    let metaLine = $state<HTMLElement | null>(null);
    let collection = $state<HTMLElement | null>(null);
    let newButton = $state<HTMLButtonElement | null>(null);
    let scroller = $state<HTMLElement>();

    /** The New playlist field is open. */
    let creating = $state(false);
    /** The card or row whose name is a field. */
    let renaming = $state<number | null>(null);
    /** A create is on its way to the core: a second Enter makes nothing. */
    let making = false;

    const results = $derived(playlistStore.visiblePlaylists);
    const grid = $derived(playlistStore.view === "grid");

    /** The playlist that started what is playing, as the sidebar reads it. */
    const playingFrom = $derived.by(() => {
        if (player.trackId === null) return null;
        const from = player.playlistContext;
        return from && queueStore.contextName === from.name ? from.id : null;
    });
    const playing = $derived(player.state === "playing");

    const total = $derived(playlistStore.playlists.length);
    const shown = $derived(playlistStore.visiblePlaylists.length);
    const songTotal = $derived(playlistStore.playlists.reduce((sum, p) => sum + p.trackCount, 0));
    const plural = (n: number) => `${n} ${n === 1 ? "playlist" : "playlists"}`;

    const meta = $derived(
        playlistStore.narrowing
            ? `${shown} of ${plural(total)}`
            : `${plural(total)} · ${songTotal} ${songTotal === 1 ? "song" : "songs"}`,
    );

    /** The providers whose playlists the search finds; each can be imported from there. */
    const importable = $derived(providerSearch.sources.filter((s) => s.kinds.includes("playlist")));

    const importGroups = $derived([
        {
            kind: "action" as const,
            label: "Import",
            options: [
                ...importable.map((s) => ({
                    value: s.id as string,
                    label: `Import from ${s.name}`,
                    hint: `Find a playlist on ${s.name}, open it and save it.`,
                })),
                {
                    value: "file",
                    label: "Import a .musicapp file",
                    hint: "Playlists and songs exported from this app.",
                },
            ],
            onselect: (value: string) => void importFrom(value),
        },
    ]);

    async function importFrom(value: string) {
        if (value === "file") {
            await transferStore.importFile();
            return;
        }
        const source = importable.find((s) => s.id === value);
        if (!source) return;
        nav.go("search");
        await providerSearch.setProvider(source.id);
        await providerSearch.setKind("playlist");
    }

    function startNew() {
        renaming = null;
        creating = true;
        scroller?.scrollTo({ top: 0 });
    }

    async function create(name: string) {
        if (making) return;
        making = true;
        const made = await playlistStore.create(name);
        making = false;
        if (!made) return;
        creating = false;
        if (playlistStore.kind !== "all" && playlistStore.kind !== "mine") playlistStore.kind = "all";
        const needle = playlistStore.listQuery.trim().toLowerCase();
        if (needle !== "" && !made.name.toLowerCase().includes(needle)) playlistStore.listQuery = "";
        toast(`Made “${made.name}”`, {
            action: { label: "Open", onClick: () => void playlistStore.openPlaylist(made.id) },
        });
        await focusCard(made.id);
    }

    function clearFilters() {
        playlistStore.listQuery = "";
        playlistStore.kind = "all";
    }

    async function focusCard(id: number) {
        await tick();
        collection?.querySelector<HTMLElement>(`[data-nav][data-id="${id}"]`)?.focus();
    }

    function play(playlist: Playlist) {
        if (playingFrom === playlist.id) void player.togglePlayPause();
        else void playlistStore.playPlaylist(playlist.id);
    }

    function rename(playlist: Playlist, name: string) {
        void playlistStore.rename(playlist.id, name);
    }

    /** The nearest by x among the cards in the next row up or down: the grid's own rows, at any column count. */
    function vertical(all: HTMLElement[], from: HTMLElement, down: boolean): HTMLElement | undefined {
        const r = from.getBoundingClientRect();
        const cx = r.left + r.width / 2;
        const beyond = all
            .map((el) => ({ el, r: el.getBoundingClientRect() }))
            .filter(({ r: o }) => (down ? o.top > r.top + 1 : o.top < r.top - 1));
        if (beyond.length === 0) return undefined;
        const rowTop = down ? Math.min(...beyond.map((b) => b.r.top)) : Math.max(...beyond.map((b) => b.r.top));
        return beyond
            .filter((b) => Math.abs(b.r.top - rowTop) < 1)
            .sort((a, b) => Math.abs(a.r.left + a.r.width / 2 - cx) - Math.abs(b.r.left + b.r.width / 2 - cx))[0]?.el;
    }

    function onkeydown(event: KeyboardEvent) {
        const target = event.target as HTMLElement;
        if (!target.matches("[data-nav]") || event.altKey || event.ctrlKey || event.metaKey) return;
        const playlist = results.find((p) => p.id === Number(target.dataset.id));
        const pressed = event.key;
        if (pressed === " ") {
            // Space plays; the button's own Space (a click on key up) would open it.
            event.preventDefault();
            if (playlist && !event.repeat) play(playlist);
            return;
        }
        const all = [...(collection?.querySelectorAll<HTMLElement>("[data-nav]") ?? [])];
        const at = all.indexOf(target);
        let next: HTMLElement | undefined;
        if (pressed === "ArrowRight") next = all[at + 1];
        else if (pressed === "ArrowLeft") next = all[at - 1];
        else if (pressed === "ArrowDown") next = grid ? vertical(all, target, true) : all[at + 1];
        else if (pressed === "ArrowUp") next = grid ? vertical(all, target, false) : all[at - 1];
        else if (pressed === "Home") next = all[0];
        else if (pressed === "End") next = all.at(-1);
        else return;
        event.preventDefault();
        next?.focus();
    }

    function onkeyup(event: KeyboardEvent) {
        if (event.key === " " && (event.target as HTMLElement).matches("[data-nav]")) event.preventDefault();
    }
</script>

{#snippet title()}
    <h1 class="truncate text-[28px] leading-[1.15] font-bold tracking-[-0.02em]">Playlists</h1>
    <p bind:this={metaLine} class="text-muted-foreground mt-1 truncate text-[13px]">{meta}</p>
{/snippet}

<!-- New playlist, then the free space the head hands it, then the right-hand group. -->
{#snippet toolbarRow(free: Snippet)}
    <div class="new-split">
        <button bind:this={newButton} type="button" class="new-main" onclick={startNew}>
            <PlusIcon class="size-4" />
            New playlist
        </button>
        <ChoiceMenu label="Import a playlist" groups={importGroups} align="start" width={224} square>
            {#snippet trigger()}
                <ChevronDownIcon class="size-3.5" />
            {/snippet}
        </ChoiceMenu>
    </div>

    {@render free()}

    <div class="flex shrink-0 items-center gap-2">
        <PlaylistsTools />
    </div>
{/snippet}

<PageFrame {pin} bind:scroller>
    <PageHeader
        {title}
        row={toolbarRow}
        watch={metaLine}
        docked={{ name: "Playlists", meta: String(playlistStore.narrowing ? shown : total) }}
        bind:pinHeight={pin}
    >
        <div class="body" class:grid>
            {#if total === 0 && !creating}
                <!-- S38f: nothing at all. -->
                <div class="state">
                    <ListMusicIcon class="state-icon" />
                    <p class="text-sm font-medium">No playlists yet</p>
                    <p class="text-muted-foreground text-[13px]">
                        Make one and add songs from your library, or import one with the arrow beside New playlist.
                    </p>
                    <button type="button" class="page-button mt-3" onclick={startNew}>
                        <PlusIcon class="size-4" />
                        New playlist
                    </button>
                </div>
            {:else if results.length === 0 && !creating}
                <!-- S38f: nothing matches the filter or the kind. -->
                <div class="state">
                    <p class="text-sm font-medium">
                        {playlistStore.listQuery.trim() !== ""
                            ? `No playlists match “${playlistStore.listQuery.trim()}”`
                            : "No playlists of this kind"}
                    </p>
                    <p class="text-muted-foreground text-[13px]">
                        {playlistStore.listQuery.trim() !== "" && playlistStore.kind !== "all"
                            ? "Try a shorter name, or show every kind."
                            : playlistStore.listQuery.trim() !== ""
                              ? "Try a shorter name."
                              : "Show every kind, or make one."}
                    </p>
                    <button type="button" class="page-button mt-3" onclick={clearFilters}>Clear filters</button>
                </div>
            {:else}
                <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
                <ul bind:this={collection} class={grid ? "cards" : "rows"} aria-label="Playlists" {onkeydown} {onkeyup}>
                    {#if creating}
                        <li>
                            <div class={grid ? "new-card" : "new-row"}>
                                <span class="new-cover" class:small={!grid} aria-hidden="true">
                                    <PlusIcon class={grid ? "size-8" : "size-4"} />
                                </span>
                                <NameField
                                    class="new-field"
                                    label="New playlist name"
                                    placeholder="Name your playlist"
                                    leave="keep"
                                    onsave={(name) => {
                                        void create(name);
                                    }}
                                    oncancel={(via) => {
                                        creating = false;
                                        // Back to what opened it, the toolbar's New playlist (it rides in the band: no scroll).
                                        if (via === "key") newButton?.focus({ preventScroll: true });
                                    }}
                                />
                                <span class="new-hint">Enter to make it · Esc to cancel</span>
                            </div>
                        </li>
                    {/if}
                    {#each results as playlist (playlist.id)}
                        {@const props = {
                            playlist,
                            from: playingFrom === playlist.id,
                            playing: playingFrom === playlist.id && playing,
                            renaming: renaming === playlist.id,
                            onopen: () => playlistStore.openPlaylist(playlist.id),
                            onplay: () => play(playlist),
                            onrenamestart: () => {
                                creating = false;
                                renaming = playlist.id;
                            },
                            onrename: (name: string) => rename(playlist, name),
                            onrenameend: (refocus: boolean) => {
                                renaming = null;
                                if (refocus) void focusCard(playlist.id);
                            },
                            ondelete: () => void playlistStore.remove(playlist.id),
                        }}
                        <li>
                            {#if grid}
                                <PlaylistCard {...props} />
                            {:else}
                                <PlaylistListRow {...props} />
                            {/if}
                        </li>
                    {/each}
                </ul>
            {/if}
        </div>
    </PageHeader>
</PageFrame>

<style>
    /* The covers' and rows' left edge on the title's (32px): the cards' 8px box and the rows' 12px padding come out of it. */
    .body {
        padding: 0 20px 32px;
    }

    .body.grid {
        padding-inline: 24px;
    }

    .cards {
        display: grid;
        grid-template-columns: repeat(auto-fill, minmax(176px, 1fr));
        gap: 8px;
    }

    .rows {
        display: flex;
        flex-direction: column;
    }

    /* A card's or row's open menu over the ones after it. */
    .cards > li:has(:global(.pill.open)),
    .rows > li:has(:global(.pill.open)) {
        position: relative;
        z-index: 2;
    }

    .state {
        display: flex;
        flex-direction: column;
        align-items: flex-start;
        gap: 4px;
        padding: 24px 12px;
    }

    .state :global(.state-icon) {
        width: 28px;
        height: 28px;
        margin-bottom: 8px;
        color: var(--muted-foreground);
    }

    /* New playlist: a card in the grid's first place, the cover's square drawn as a dashed outline. */
    .new-card {
        display: flex;
        flex-direction: column;
        gap: 10px;
        padding: 8px;
    }

    .new-cover {
        display: grid;
        aspect-ratio: 1;
        place-items: center;
        border-radius: 8px;
        border: 1.5px dashed color-mix(in oklch, var(--foreground) 28%, transparent);
        background: color-mix(in oklch, var(--foreground) 4%, transparent);
        color: var(--muted-foreground);
    }

    .new-cover.small {
        width: 40px;
        height: 40px;
        border-radius: 6px;
    }

    .new-card :global(.new-field),
    .new-row :global(.new-field) {
        padding-inline: 2px;
        font-size: 13px;
        font-weight: 600;
        line-height: 18px;
    }

    .new-hint {
        padding-inline: 2px;
        color: var(--muted-foreground);
        font-size: 12px;
        line-height: 16px;
    }

    .new-card .new-hint {
        margin-top: -8px;
    }

    .new-row {
        display: grid;
        grid-template-columns: 40px minmax(0, 18rem) auto;
        align-items: center;
        column-gap: 12px;
        border-radius: 8px;
        background: color-mix(in oklch, var(--foreground) 4%, transparent);
        padding: 8px 16px 8px 12px;
    }

    .new-split {
        display: flex;
        flex-shrink: 0;
        align-items: center;
        gap: 1px;
    }

    /* The page's primary, as Play: the theme's white, its corners and size; the ▾ shares the shape. */
    .new-main {
        display: inline-flex;
        height: var(--lib-control);
        align-items: center;
        gap: 8px;
        border-radius: var(--lib-radius) 0 0 var(--lib-radius);
        background: var(--lib-primary);
        padding-inline: var(--lib-pad);
        color: var(--lib-primary-fg);
        font-size: 13px;
        font-weight: 500;
        white-space: nowrap;
        transition: opacity 120ms var(--ease-standard);
    }

    .new-split :global(.pill) {
        min-width: 0;
        width: calc(var(--lib-control) - 4px);
        border: none;
        border-radius: 0 var(--lib-radius) var(--lib-radius) 0;
        background: var(--lib-primary);
        padding: 0;
        color: var(--lib-primary-fg);
        transition: opacity 120ms var(--ease-standard);
    }

    .new-main:hover,
    .new-split :global(.pill:hover),
    .new-split :global(.pill.open) {
        background: var(--lib-primary);
        opacity: 0.9;
    }

    .new-main:focus-visible {
        outline: none;
        box-shadow: 0 0 0 2px var(--ring);
    }
</style>
