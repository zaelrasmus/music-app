<script lang="ts">
    import CoverArt from "$components/cover-art.svelte";
    import CoverPlay from "./cover-play.svelte";
    import NameField from "./name-field.svelte";
    import PlaylistMenu from "./playlist-menu.svelte";
    import { drawsAsArtist, type Playlist } from "$lib/playlists.svelte";
    import { KIND_LABELS, playlistKind } from "$lib/sidebar.svelte";

    /**
     * One playlist in the index's list (refresh S38c), ported from the lab's
     * `PlaylistListRow`, laid out like a library row (40px cover, 13px name
     * over a muted 11px line, muted 12px columns, the row's fill under the
     * pointer): cover, the name over its kind (where a track row has its
     * artist), songs, then ⋯ in the end slot. Same behaviour as a card: the
     * row is one button that opens the playlist (`data-nav`, Enter opens,
     * Space plays), Play over the cover under the pointer (the playing
     * playlist's bars there at rest), ⋯, Rename in place.
     *
     * The lab's Duration and Last played columns are not here: the core's
     * playlist record has neither (P10).
     */
    interface Props {
        playlist: Playlist;
        from: boolean;
        playing: boolean;
        renaming: boolean;
        onopen: () => void;
        onplay: () => void;
        onrenamestart: () => void;
        onrename: (name: string) => void;
        /** The field closed; `refocus`: by a key, so focus goes back to the row. */
        onrenameend: (refocus: boolean) => void;
        ondelete: () => void;
    }

    let { playlist, from, playing, renaming, onopen, onplay, onrenamestart, onrename, onrenameend, ondelete }: Props =
        $props();

    const artist = $derived(drawsAsArtist(playlist));
    const kind = $derived(KIND_LABELS[playlistKind(playlist)]);
    const songs = $derived(`${playlist.trackCount} ${playlist.trackCount === 1 ? "song" : "songs"}`);
</script>

<div class="row" class:from>
    <button
        type="button"
        class="open"
        data-nav
        data-id={playlist.id}
        aria-label="{playlist.name}, {kind}, {songs}"
        onclick={onopen}
    ></button>

    <span class="cover-box">
        <CoverArt
            seed={`playlist::${playlist.name}`}
            coverKey={playlist.coverKey}
            src={playlist.coverKey || !artist ? null : playlist.artistRules[0].avatarUrl}
            class="size-10 {artist ? 'rounded-full' : 'rounded-md'}"
            glyph={false}
        />
        <CoverPlay name={playlist.name} count={playlist.trackCount} {from} {playing} variant="list" {onplay} />
    </span>

    <span class="name-cell">
        {#if renaming}
            <NameField
                class="field"
                value={playlist.name}
                label="Rename {playlist.name}"
                leave="save"
                onsave={(name, via) => {
                    if (name !== playlist.name) onrename(name);
                    onrenameend(via === "key");
                }}
                oncancel={(via) => onrenameend(via === "key")}
            />
        {:else}
            <span class="name" title={playlist.name}>{playlist.name}</span>
        {/if}
        <span class="kind" aria-hidden="true">{kind}</span>
    </span>
    <span class="cell" aria-hidden="true">{songs}</span>

    <span class="more">
        <PlaylistMenu name={playlist.name} onrename={onrenamestart} {ondelete} />
    </span>
</div>

<style>
    .row {
        position: relative;
        display: grid;
        grid-template-columns: 40px minmax(0, 1fr) 80px 32px;
        align-items: center;
        column-gap: 12px;
        border-radius: 8px;
        padding: 8px 16px 8px 12px;
        transition: background-color 120ms var(--ease-standard);
    }

    .row:hover,
    .row:has(:global(.pill.open)) {
        background: color-mix(in oklch, var(--foreground) 4%, transparent);
    }

    .row.from {
        background: color-mix(in oklch, var(--foreground) 5.5%, transparent);
    }

    .open {
        position: absolute;
        inset: 0;
        z-index: 0;
        border-radius: 8px;
    }

    .open:focus-visible {
        outline: none;
        box-shadow: inset 0 0 0 2px var(--ring);
    }

    /* Everything but the controls lets the pointer through to the row's button. */
    .cover-box,
    .name-cell,
    .cell {
        position: relative;
        pointer-events: none;
    }

    .cover-box {
        width: 40px;
        height: 40px;
    }

    .cover-box :global(.cover-play),
    .more,
    .name-cell :global(.field) {
        z-index: 1;
        pointer-events: auto;
    }

    .name-cell :global(.field) {
        font-size: 13px;
    }

    .row:hover .cover-box :global(.cover-play),
    .row:focus-within .cover-box :global(.cover-play) {
        opacity: 1;
    }

    .name-cell {
        display: flex;
        min-width: 0;
        flex-direction: column;
        gap: 3px;
    }

    .name {
        overflow: hidden;
        font-size: 13px;
        line-height: 1.25;
        text-overflow: ellipsis;
        white-space: nowrap;
    }

    .from .name {
        font-weight: 500;
    }

    .kind {
        overflow: hidden;
        color: var(--muted-foreground);
        font-size: 11px;
        line-height: 1.25;
        text-overflow: ellipsis;
        white-space: nowrap;
    }

    .cell {
        overflow: hidden;
        color: var(--muted-foreground);
        font-size: 12px;
        font-variant-numeric: tabular-nums;
        text-overflow: ellipsis;
        white-space: nowrap;
    }

    /* The end slot: ⋯ under the pointer or with focus, as a track row's. */
    .more {
        position: relative;
        opacity: 0;
        transition: opacity 120ms var(--ease-standard);
    }

    .row:hover .more,
    .row:focus-within .more,
    .more:has(:global(.pill.open)) {
        opacity: 1;
    }

    .more :global(.pill) {
        width: 32px;
        min-width: 32px;
        height: 32px;
        border: none;
        background: transparent;
        padding: 0;
        color: var(--muted-foreground);
    }

    .more :global(.pill:hover),
    .more :global(.pill.open) {
        background: var(--accent);
        color: var(--foreground);
    }
</style>
