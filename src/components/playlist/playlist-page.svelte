<script lang="ts">
    import { tick, type Snippet } from "svelte";
    import { toast } from "svelte-sonner";
    import PageFrame from "$components/page/page-frame.svelte";
    import PageHeader from "$components/page/page-header.svelte";
    import ActiveFilters from "$components/library/active-filters.svelte";
    import { formatLibraryTotal } from "$components/library/total";
    import CoverArt from "$components/cover-art.svelte";
    import SelectionBar from "$components/selection-bar.svelte";
    import TrackRow from "$components/track-row.svelte";
    import VirtualList from "$components/virtual-list.svelte";
    import * as DropdownMenu from "$components/ui/dropdown-menu";
    import PlaylistTitle from "./playlist-title.svelte";
    import PlaylistTools from "./playlist-tools.svelte";
    import PlaylistBackdrop from "./playlist-backdrop.svelte";
    import { playlistTones } from "./cover-tones.svelte";
    import {
        BACKDROP,
        GLOW_REACH,
        GLOW_SOURCE,
        GLOW_STRENGTH,
        SECOND_SPOT,
        SPOT_STRENGTH,
        TOOLBAR_BACKDROP,
    } from "./playlist-look";
    import type { BandGlow } from "$components/page/page-header.svelte";
    import { playlistLook, REACH_FADE } from "$lib/playlist-look.svelte";
    import { titlebar } from "$lib/titlebar.svelte";
    import { ROW_HEIGHT } from "$lib/virtual.svelte";
    import { drawsAsArtist, playlistStore, type PlaylistDetail } from "$lib/playlists.svelte";
    import { player } from "$lib/player.svelte";
    import { selection } from "$lib/selection.svelte";
    import PlayIcon from "@lucide/svelte/icons/play";
    import ShuffleIcon from "@lucide/svelte/icons/shuffle";
    import XIcon from "@lucide/svelte/icons/x";

    /**
     * A playlist's page (refresh S35; port S11), on the shared page frame and
     * head (`page/page-frame.svelte`, `page/page-header.svelte`), so the
     * title scrolls away and the toolbar docks in the title bar or sticks
     * under it exactly as the library's does. What it adds is the
     * playlist's own: its title block (`playlist-title.svelte`), the
     * toolbar's ⋯ (`playlist-tools.svelte`), its songs in their own order and
     * the ways to change that order and contents.
     *
     * Toolbar (S35b): Play, Shuffle, then the free space (the docked name:
     * a 20px cover, then "Late night drive · 42 songs"), then the filter,
     * Tags, Sort and ⋯. Play and the right-hand group are marked
     * (`data-glow-spot`) for the Hint's second spot.
     *
     * Custom order (S35c, the default sort): rows carry their place in the
     * playlist, which turns into a drag handle under the pointer; a row
     * dragged by it lands on the row it is dropped on, through the core's
     * reorder. Alt+Up and Alt+Down move the focused row one place. Under
     * another sort, or while filtering, the numbers and handles go (a row's
     * place on screen is not its place in the playlist), and a press-and-move
     * on a row, the gesture someone tries when they want to rearrange, gets
     * a quiet notice with the way back ("Switch to Custom order", or "Clear
     * filter") instead of doing nothing; the would-be click is swallowed, so
     * the row does not start playing.
     *
     * Rows play into what is displayed, as before. Remove from playlist, from
     * the row's ⋯ or the selection bar, takes the songs off the page at once
     * with Undo in the app's notice; the core removes them when the notice
     * closes (`playlistStore.removeLater`). An empty playlist says so and
     * offers the way to fill it (S35g).
     *
     * Backdrop (S36a, S37; its look is `playlist-look.ts`, pending T24, and
     * the user's Fine-tune, `$lib/playlist-look.svelte.ts`): the
     * cover blurred (or its colour, or a faint tint) behind the page's
     * column, in the frame's backdrop layer (never over the sidebar; under
     * the title bar, which the page reaches up under; an Always bar's
     * backdrop covers it there). Reference 1 (S37b): it scrolls with the
     * page under one even shade (just enough for the header's text to keep
     * AA, no patch behind the text), then gone (masked over its last
     * `REACH_FADE` px) the user's Fade end (`reach`) px below the toolbar's
     * bottom: past that the list sits on the page's own surface. Tint is the
     * header's only.
     *
     * The sheet (the hybrid, design/playlist-header/04-hybrid.html, the
     * user's "hybrid between A and B", at its default values until
     * fine-tuned): from the toolbar's top edge at rest down behind every
     * row, one translucent surface with a straight edge, so the toolbar and
     * the rows share it; the toolbar's band is clear over it at rest (port L20; the
     * band gets its surface only as it sticks, `capped`). It is drawn in the
     * backdrop (`playlist-backdrop.svelte`, `sheet`), so it scrolls with the
     * header and fades out with the picture: no second edge. Stuck, the
     * band's surface covers its edge. The filter field on it is see-through
     * too (`--filter-backing`), the toolbar's fill alone. The user's Space
     * above toolbar is the head's `gap`; the band's place at rest, and so the
     * sheet's top, is `titleHeight`, which follows it.
     *
     * The stuck band (S43b, Neutral and Hint): the backdrop leaves with the
     * page, so over the last `CAP_RAMP` px before the band sticks it takes
     * the plain surface (`capped`), and stuck it shows none of the
     * playlist's colour: the window's surface docked in the bar, the page's
     * under it with the Toolbar tone over it (S43a). Hint adds the glow of
     * the cover's colour behind the docked name (`page-header.svelte`'s
     * `glow`: Glow source, strength, reach, Second spot). The scroller cannot
     * paint in its scrollbar's gutter, so the band's fill and its surface go
     * on there too (`page-gutter`), following the band (`bandTop`). Over a
     * backdrop the page's muted text is the foreground at 78% rather than
     * the theme's grey, which needs a near-black ground for 4.5:1 (S36c).
     */
    interface Props {
        detail: PlaylistDetail;
    }

    let { detail }: Props = $props();

    const playlist = $derived(detail.playlist);
    const shown = $derived(playlistStore.shown);
    const ids = $derived(shown.map((t) => t.id));
    const filtering = $derived(playlistStore.filtering);

    /** The whole count: the core's while filtering, else what is shown (removals waiting for their notice already gone). */
    const totalCount = $derived(filtering ? playlist.trackCount : shown.length);
    const totalSecs = $derived(shown.reduce((sum, t) => sum + (t.durationSecs ?? 0), 0));
    const songs = (n: number) => `${n} ${n === 1 ? "song" : "songs"}`;

    /** Songs here not in the library; withheld while filtering (the command files the whole playlist). */
    const unclaimed = $derived(filtering ? 0 : shown.filter((t) => t.inLibrary === false).length);

    const inPlaylist = $derived(new Set(detail.tracks.map((t) => t.id)));

    /** Dragging belongs to the playlist's own order, unfiltered, and nothing else. */
    const reorderable = $derived(!filtering && !playlistStore.sorted);

    let title = $state<PlaylistTitle | null>(null);
    let lastLine = $state<HTMLElement | null>(null);
    let pin = $state(0);

    // --- Backdrop -------------------------------------------------------------

    /** The band takes on the plain surface over this many px before it sticks. */
    const CAP_RAMP = 48;
    /** The scroller's gutter (`page-frame.svelte`). */
    const GUTTER = 10;

    let scroller = $state<HTMLElement>();
    let titleHeight = $state(0);
    /** The band's top in the column, px (where it is at rest, its sticky top once stuck). */
    let bandTop = $state(0);
    /** How far the band has taken on the plain surface, 0 at rest to 1 once stuck. */
    let capped = $state(0);

    const docking = $derived(titlebar.whenScrolling === "bar");
    const tones = $derived(BACKDROP === "off" ? undefined : playlistTones(playlist));
    const kind = $derived(BACKDROP === "off" ? "blur" : BACKDROP);
    /** Where the toolbar ends at rest, px from the column's top. */
    const headEnd = $derived(titleHeight + pin);
    const reachEnd = $derived(headEnd + playlistLook.look.reach);
    const mask = $derived(
        kind === "tint"
            ? null
            : `linear-gradient(to bottom, #000 ${reachEnd - REACH_FADE}px, transparent ${reachEnd}px)`,
    );
    /** The band is clear over the backdrop at rest; its surface comes in only as it sticks (L20). */
    const bandFill = $derived(!tones ? null : "transparent");
    /** Hint (S43c, S44): the glow's colour behind the docked name, the second spot's its second colour. */
    const glow = $derived<BandGlow | null>(
        tones && TOOLBAR_BACKDROP === "hint"
            ? {
                  colour: tones.light,
                  strength: GLOW_STRENGTH,
                  reach: GLOW_REACH,
                  source: GLOW_SOURCE,
                  spot:
                      SECOND_SPOT === "off"
                          ? null
                          : { at: SECOND_SPOT, colour: tones.light2, strength: SPOT_STRENGTH },
              }
            : null,
    );

    function onscroll() {
        if (!scroller) return;
        // Under the bar, the band sticks at the bar's foot, `under` px sooner.
        const under = docking ? 0 : titlebar.height;
        const top = scroller.scrollTop;
        capped = Math.min(1, Math.max(0, (top - (titleHeight - under - CAP_RAMP)) / CAP_RAMP));
        bandTop = Math.max(under, titleHeight - top);
    }

    $effect(() => {
        void titleHeight;
        void docking;
        void titlebar.height;
        onscroll();
    });

    async function shuffle() {
        if (shown.length === 0) return;
        if (!player.shuffle) await player.toggleShuffle();
        await playlistStore.play(Math.floor(Math.random() * shown.length));
    }

    function removeSongs(trackIds: number[]) {
        const label =
            trackIds.length === 1
                ? `Removed “${shown.find((t) => t.id === trackIds[0])?.title ?? "song"}” from ${playlist.name}`
                : `Removed ${trackIds.length} songs from ${playlist.name}`;
        playlistStore.removeLater(playlist.id, trackIds, label);
        // A selection may not outlive its rows, hidden ones included.
        selection.retain(ids.filter((id) => !trackIds.includes(id)));
    }

    /** From the ⋯ menu: after the menu has handed focus back to its trigger, or the field would lose it at once. */
    function rename() {
        requestAnimationFrame(() => title?.startRename());
    }

    // --- Custom order: dragging ---------------------------------------------

    /** Index currently being dragged, and the index it is hovering over. */
    let dragFrom = $state<number | null>(null);
    let dragOver = $state<number | null>(null);

    /**
     * A shown song's place in the stored order: its index among every song,
     * those waiting to be removed included (they still hold their place in
     * the core until their notice closes). Unfiltered, so positions are dense.
     */
    function positionOf(trackId: number) {
        return detail.tracks.findIndex((t) => t.id === trackId);
    }

    async function drop(toIndex: number) {
        const from = dragFrom;
        dragFrom = null;
        dragOver = null;
        if (!reorderable || from === null || from === toIndex) return;
        await playlistStore.reorder(playlist.id, shown[from].id, positionOf(shown[toIndex].id));
    }

    /** Alt+Up / Alt+Down on a focused row: one place up or down; focus stays on the moved row. */
    async function onRowKey(event: KeyboardEvent, index: number) {
        if (!reorderable || !event.altKey || (event.key !== "ArrowUp" && event.key !== "ArrowDown")) return;
        const to = index + (event.key === "ArrowUp" ? -1 : 1);
        if (to < 0 || to >= shown.length) return;
        event.preventDefault();
        const trackId = shown[index].id;
        await playlistStore.reorder(playlist.id, trackId, positionOf(shown[to].id));
        await tick();
        document.querySelector<HTMLElement>(`[data-track="${trackId}"] button`)?.focus();
    }

    // --- Other sorts, or filtering: a drag attempt gets the notice ----------

    let attempt: { y: number; hinted: boolean } | null = null;
    let swallowClick = false;

    function onListDown(event: PointerEvent) {
        if (reorderable || event.button !== 0) return;
        attempt = { y: event.clientY, hinted: false };
        window.addEventListener("pointermove", onAttemptMove);
        window.addEventListener("pointerup", onAttemptUp, { once: true });
    }

    function onAttemptMove(event: PointerEvent) {
        if (!attempt || attempt.hinted || Math.abs(event.clientY - attempt.y) < 10) return;
        attempt.hinted = true;
        swallowClick = true;
        // One notice however often it is tried.
        if (playlistStore.sorted) {
            toast("Rows follow the sort here", {
                id: "playlist-order-hint",
                action: {
                    label: "Switch to Custom order",
                    onClick: () => playlistStore.setSort("custom", "asc"),
                },
            });
        } else {
            toast("Rows can be moved in the whole playlist only", {
                id: "playlist-order-hint",
                action: { label: "Clear filter", onClick: () => playlistStore.clearFilters() },
            });
        }
    }

    function onAttemptUp() {
        window.removeEventListener("pointermove", onAttemptMove);
        attempt = null;
        // The click fires after pointerup; let it be swallowed, then stop.
        setTimeout(() => (swallowClick = false));
    }

    function onListClick(event: MouseEvent) {
        if (!swallowClick) return;
        event.preventDefault();
        event.stopPropagation();
        swallowClick = false;
    }

    /** The solid control: one per screen, on the action everyone came for (S34, L53). */
    const solid =
        "h-(--lib-control) rounded-(--lib-radius) bg-(--lib-primary) px-(--lib-pad) text-(--lib-primary-fg) inline-flex shrink-0 items-center gap-2 text-[13px] font-medium transition-opacity hover:opacity-90 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-40";
</script>

{#snippet thumb()}
    <CoverArt
        seed={`playlist::${playlist.name}`}
        coverKey={playlist.coverKey}
        src={drawsAsArtist(playlist) && !playlist.coverKey ? playlist.artistRules[0].avatarUrl : null}
        class="size-5 {drawsAsArtist(playlist) ? 'rounded-full' : 'rounded-[4px]'}"
        glyph={false}
    />
{/snippet}

{#snippet head()}
    <PlaylistTitle
        bind:this={title}
        bind:lastLine
        {playlist}
        shownCount={shown.length}
        {totalCount}
        duration={filtering ? null : formatLibraryTotal(totalSecs)}
        {filtering}
        has={(trackId) => inPlaylist.has(trackId)}
    />
{/snippet}

<!-- Play, Shuffle, then the free space the head hands it, then the right-hand group. -->
{#snippet toolbarRow(free: Snippet)}
    <button
        type="button"
        class={solid}
        disabled={shown.length === 0}
        data-glow-spot="play"
        onclick={() => playlistStore.play(0)}
    >
        <PlayIcon class="size-4 fill-current" />
        Play
    </button>
    <button
        type="button"
        class="page-button disabled:opacity-40"
        disabled={shown.length === 0}
        aria-label="Shuffle"
        onclick={shuffle}
    >
        <ShuffleIcon class="size-4" />
        <span class="label">Shuffle</span>
    </button>

    {@render free()}

    <div class="flex shrink-0 items-center gap-2" data-glow-spot="tools">
        <PlaylistTools {playlist} {unclaimed} onrename={rename} />
    </div>
{/snippet}

<!-- Under the toolbar, pinned with it, only while tags filter (refresh S29e). -->
{#snippet filters()}
    <ActiveFilters filter={playlistStore} />
{/snippet}

<!-- The plain surface the band takes as it sticks (S43b). -->
{#snippet bandNeutral()}
    <div class="band-neutral" style:opacity={capped}></div>
{/snippet}

{#snippet backdrop()}
    {#if tones}
        <PlaylistBackdrop
            {tones}
            {kind}
            {headEnd}
            {mask}
            sheet={kind === "blur" ? titleHeight : null}
        />
        <!-- The band's fill and surface under the scrollbar's gutter, which the scroller cannot paint. -->
        <div
            class="page-gutter"
            style:top="{bandTop}px"
            style:width="{GUTTER}px"
            style:height="{pin}px"
            style:background={bandFill}
        >
            <div class="band-neutral" style:opacity={capped}></div>
        </div>
    {/if}
{/snippet}

<div
    class="contents"
    style:--muted-foreground={tones ? "color-mix(in oklch, var(--foreground) 78%, transparent)" : undefined}
    style:--filter-backing={tones ? "transparent" : undefined}
>
<PageFrame
    {pin}
    bind:scroller
    {onscroll}
    backdrop={tones ? backdrop : undefined}
    backdropScrolls
>
    <PageHeader
        title={head}
        row={toolbarRow}
        strip={playlistStore.selectedTagIds.length > 0 ? filters : undefined}
        watch={lastLine}
        docked={{
            name: playlist.name,
            meta: songs(filtering ? shown.length : totalCount),
            cover: thumb,
        }}
        {bandFill}
        bandFrost={false}
        bandLayer={tones ? bandNeutral : undefined}
        {glow}
        gap={playlistLook.look.gap}
        bind:pinHeight={pin}
        bind:titleHeight
    >
        <div class="px-5 pb-8">
            {#if shown.length === 0}
                <!-- S35g: say so, and the way to fill it (the title's line has the picker). -->
                <div class="flex flex-col items-start gap-1 px-3 py-6">
                    {#if filtering}
                        <p class="text-sm font-medium">Nothing in this playlist matches</p>
                        <p class="text-muted-foreground text-[13px]">Try a shorter filter, or clear the tag filters.</p>
                        <button type="button" class="page-button mt-3" onclick={() => playlistStore.clearFilters()}>
                            Clear filters
                        </button>
                    {:else}
                        <p class="text-sm font-medium">This playlist is empty</p>
                        <p class="text-muted-foreground text-[13px]">
                            {playlist.artistRules.length > 0
                                ? "It fills itself from artists: their songs in your library join it."
                                : "Add songs from your library above, or from the ⋯ menu on any row."}
                        </p>
                    {/if}
                </div>
            {:else}
                <SelectionBar order={ids} removeLabel="Remove from playlist" onRemove={removeSongs} />

                <!-- svelte-ignore a11y_no_static_element_interactions -->
                <!-- svelte-ignore a11y_click_events_have_key_events -->
                <div onpointerdown={onListDown} onclickcapture={onListClick}>
                    <!--
                      Keyed by track, not by position: these rows are dragged
                      into new positions, and the row picked up must be the
                      row that lands. Opening another playlist, filtering it or
                      re-sorting it are "a different list"; a drag is not.
                    -->
                    <VirtualList
                        rows={shown}
                        estimateSize={ROW_HEIGHT}
                        key={(track) => track.id}
                        resetKey="{playlist.id} {playlistStore.query} {playlistStore.sort} {playlistStore.direction}"
                    >
                        {#snippet row(track, index)}
                            <!-- svelte-ignore a11y_no_static_element_interactions -->
                            <div data-track={track.id} onkeydown={(e) => onRowKey(e, index)}>
                                <TrackRow
                                    {track}
                                    {index}
                                    onPlay={() => playlistStore.play(index)}
                                    selectable={ids}
                                    number={reorderable ? index + 1 : undefined}
                                    reorder={{
                                        enabled: reorderable,
                                        over: dragOver === index,
                                        onStart: () => (dragFrom = index),
                                        onOver: () => (dragOver = index),
                                        onLeave: () => {
                                            if (dragOver === index) dragOver = null;
                                        },
                                        onDrop: () => drop(index),
                                        onEnd: () => {
                                            dragFrom = null;
                                            dragOver = null;
                                        },
                                    }}
                                >
                                    {#snippet extra()}
                                        <DropdownMenu.Item onSelect={() => removeSongs([track.id])}>
                                            <XIcon />
                                            Remove from playlist
                                        </DropdownMenu.Item>
                                    {/snippet}
                                </TrackRow>
                            </div>
                        {/snippet}
                    </VirtualList>
                </div>
            {/if}
        </div>
    </PageHeader>
</PageFrame>
</div>

<style>
    /* Only carries the muted text's colour and the filter's backing over a backdrop. */
    .contents {
        display: contents;
    }

    .page-gutter {
        position: absolute;
        right: 0;
        overflow: hidden;
    }

    .band-neutral {
        position: absolute;
        inset: 0;
        background: var(--background);
    }
</style>
