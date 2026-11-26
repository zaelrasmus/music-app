<script lang="ts">
    import CoverArt from "$components/cover-art.svelte";
    import CoverPlay from "./cover-play.svelte";
    import NameField from "./name-field.svelte";
    import PlaylistMenu from "./playlist-menu.svelte";
    import { drawsAsArtist, playlistStore, type Playlist } from "$lib/playlists.svelte";
    import { KIND_LABELS, playlistKind } from "$lib/sidebar.svelte";
    import PinIcon from "@lucide/svelte/icons/pin";

    /**
     * One playlist in the index's grid (refresh S38b), ported from the lab's
     * `PlaylistCard`: its cover, its name and "42 songs · Automatic".
     *
     * The cover is the app's (`CoverArt`): the one set on its page, the
     * artist's picture for a playlist that fills itself from one artist, or
     * art generated from its name. Round for that one-artist playlist, as
     * everywhere in the app (the lab draws every cover square).
     *
     * The whole card is one button that opens the playlist's page (`.open`,
     * laid over the card: a card holding the Play and ⋯ buttons cannot itself
     * be a button), and the target of the index's arrow keys (`data-nav`);
     * Enter opens, Space plays (the index handles both). Over the cover,
     * under the pointer or with focus: Play on the bottom-right corner
     * (`cover-play.svelte`) and ⋯ on the top-right. The playlist playing
     * shows the playing bars where Play appears; a pinned one has a small pin
     * before its line. ⋯: Rename, Pin to sidebar / Unpin, Delete.
     *
     * Rename swaps the name for a field in the same type (`name-field.svelte`).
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
        /** The field closed; `refocus`: by a key, so focus goes back to the card. */
        onrenameend: (refocus: boolean) => void;
        ondelete: () => void;
    }

    let { playlist, from, playing, renaming, onopen, onplay, onrenamestart, onrename, onrenameend, ondelete }: Props =
        $props();

    const artist = $derived(drawsAsArtist(playlist));
    const line = $derived(
        `${playlist.trackCount} ${playlist.trackCount === 1 ? "song" : "songs"} · ${KIND_LABELS[playlistKind(playlist)]}`,
    );
</script>

<div class="card" class:from>
    <button
        type="button"
        class="open"
        data-nav
        data-id={playlist.id}
        aria-label="{playlist.name}, {line}{playlist.pinned ? ', pinned' : ''}"
        onclick={onopen}
    ></button>

    <div class="cover-box">
        <CoverArt
            seed={`playlist::${playlist.name}`}
            coverKey={playlist.coverKey}
            src={playlist.coverKey || !artist ? null : playlist.artistRules[0].avatarUrl}
            class="cover size-full {artist ? 'rounded-full' : 'rounded-lg'}"
            glyph={false}
        />
        <CoverPlay name={playlist.name} count={playlist.trackCount} {from} {playing} variant="grid" {onplay} />
        <div class="more">
            <PlaylistMenu
                name={playlist.name}
                pinned={playlist.pinned}
                onrename={onrenamestart}
                onpin={() => playlistStore.setPinned(playlist.id, !playlist.pinned, playlist.name)}
                {ondelete}
            />
        </div>
    </div>

    <div class="text" aria-hidden={!renaming}>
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
        <span class="line">
            {#if playlist.pinned}<PinIcon class="pin" aria-label="Pinned" />{/if}<span class="truncate">{line}</span>
        </span>
    </div>
</div>

<style>
    /* The card's box: 8px around the cover and text, a faint fill under the pointer. */
    .card {
        position: relative;
        display: flex;
        min-width: 0;
        flex-direction: column;
        gap: 10px;
        border-radius: 12px;
        padding: 8px;
        transition: background-color 120ms var(--ease-standard);
    }

    .card:hover,
    .card:has(:global(.pill.open)) {
        background: color-mix(in oklch, var(--fill-ink) calc(5% * var(--fill-boost)), transparent);
    }

    /* The card's button, over all of it; the controls and the field sit above it. */
    .open {
        position: absolute;
        inset: 0;
        z-index: 0;
        border-radius: 12px;
    }

    .open:focus-visible {
        outline: none;
        box-shadow: inset 0 0 0 2px var(--ring);
    }

    .cover-box {
        position: relative;
        aspect-ratio: 1;
        pointer-events: none;
    }

    .cover-box :global(.cover) {
        position: absolute;
        inset: 0;
        box-shadow: 0 8px 24px -12px rgb(0 0 0 / 0.6);
    }

    .cover-box :global(.cover-play),
    .more {
        z-index: 1;
        pointer-events: auto;
    }

    /* Under the pointer, with focus, or while its menu is open: Play rises in, ⋯ shows; the bars give way to Play. */
    .card:hover .cover-box :global(.cover-play),
    .card:focus-within .cover-box :global(.cover-play) {
        opacity: 1;
        translate: 0 0;
    }

    .card:hover .cover-box :global(.bars-badge),
    .card:focus-within .cover-box :global(.bars-badge) {
        opacity: 0;
    }

    .more {
        position: absolute;
        top: 8px;
        right: 8px;
        opacity: 0;
        transition: opacity 120ms var(--ease-standard);
    }

    .card:hover .more,
    .card:focus-within .more,
    .more:has(:global(.pill.open)) {
        opacity: 1;
    }

    /* ⋯ over a picture: a dark round chip, whatever the toolbar's look. */
    .more :global(.pill) {
        width: 28px;
        min-width: 28px;
        height: 28px;
        border: none;
        border-radius: 999px;
        background: rgb(0 0 0 / 0.55);
        padding: 0;
        color: #fff;
    }

    .more :global(.pill:hover),
    .more :global(.pill.open) {
        background: rgb(0 0 0 / 0.75);
    }

    .text {
        position: relative;
        display: flex;
        min-width: 0;
        flex-direction: column;
        gap: 2px;
        padding-inline: 2px;
        pointer-events: none;
    }

    .text :global(.field) {
        pointer-events: auto;
        font-size: 13px;
        font-weight: 600;
        line-height: 18px;
    }

    .name {
        overflow: hidden;
        font-size: 13px;
        font-weight: 600;
        line-height: 18px;
        text-overflow: ellipsis;
        white-space: nowrap;
    }

    .line {
        display: flex;
        min-width: 0;
        align-items: center;
        gap: 4px;
        color: var(--muted-foreground);
        font-size: 12px;
        line-height: 16px;
    }

    .line :global(.pin) {
        width: 12px;
        height: 12px;
        flex-shrink: 0;
        rotate: 45deg;
        color: var(--foreground);
    }
</style>
