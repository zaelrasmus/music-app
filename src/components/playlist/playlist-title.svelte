<script lang="ts">
    import { tick } from "svelte";
    import CoverArt from "$components/cover-art.svelte";
    import AddPicker from "./add-picker.svelte";
    import { COVER_SIZE } from "./playlist-look";
    import { drawsAsArtist, playlistStore, type Playlist } from "$lib/playlists.svelte";
    import { playlistKind } from "$lib/sidebar.svelte";
    import { trackStore } from "$lib/tracks.svelte";
    import { coverSeed } from "$lib/cover";
    import XIcon from "@lucide/svelte/icons/x";

    /**
     * The playlist page's title block (refresh S35a, d), ported from the
     * lab's `PlaylistHeader`: the cover on the left (`COVER_SIZE`; round for
     * a playlist that fills itself from one artist, as everywhere in the
     * app); on its right, from the top: what kind of playlist it is (from the
     * record: artist rules make it Automatic, a source makes it Imported),
     * the name, the meta ("42 songs · 2 hr 31 min"; while filtering, "12 of
     * 42 songs") and, under it, the line only this kind has. The text sits on
     * the cover's bottom edge, so it leads straight into the toolbar.
     *
     * Rename in place: the name is a button; a click (or Rename in the ⋯
     * menu, `startRename`) swaps it for a field in the same type. Enter
     * saves, Escape cancels, an empty name is refused with a word under the
     * field; leaving the field saves a valid name and drops an empty one.
     *
     * Per kind (S35d): made by you, "Add songs" (a picker over the library);
     * automatic, "Filling from:" its artist rules as chips (× stops filling
     * from one; "+ Add artist" names another), six then "+N"; imported,
     * where it comes from. Sync is not here: the core cannot sync an import.
     * A playlist made by you also keeps today's way to fill it from an artist
     * ("+ Fill from an artist", the quiet link), which makes it automatic.
     *
     * Description (refresh S36f), under the name, muted 13px: two lines,
     * then "more" at the end of the second opens it whole ("less" folds it
     * back; shown only when the text is cut). A click on the text edits it
     * in place, a field in the same type and width: Enter or leaving the
     * field saves, Shift+Enter breaks a line, Escape cancels, saving it
     * empty clears it. None: "Add a description" in its place. Every kind,
     * as the lab does and as rename does; the core trims and caps it
     * (`DESCRIPTION_MAX_CHARS`, 300, the field's `maxlength` too).
     */
    interface Props {
        playlist: Playlist;
        /** The songs shown, and the playlist's whole count. */
        shownCount: number;
        totalCount: number;
        /** "2 hr 31 min" for what is shown; null while filtering. */
        duration: string | null;
        filtering: boolean;
        /** Ids already in the playlist, for the picker's "Added". */
        has: (trackId: number) => boolean;
        /** Over the Blurred cover: a scrim behind the text. */
        scrim?: boolean;
        /** The block's last line: the docked name waits until it has scrolled out. */
        lastLine?: HTMLElement | null;
    }

    let {
        playlist,
        shownCount,
        totalCount,
        duration,
        filtering,
        has,
        scrim = false,
        lastLine = $bindable(null),
    }: Props = $props();

    const SOURCES: Record<string, string> = { youtube: "YouTube", soundcloud: "SoundCloud" };

    const kind = $derived(playlistKind(playlist));
    const provider = $derived(
        playlist.source ? (SOURCES[playlist.source] ?? playlist.source) : null,
    );
    const kindLabel = $derived(
        kind === "automatic" ? "Automatic" : kind === "imported" ? `Imported from ${provider}` : "Playlist",
    );

    const songs = (n: number) => `${n} ${n === 1 ? "song" : "songs"}`;
    const meta = $derived(
        filtering
            ? `${shownCount} of ${songs(totalCount)}`
            : [songs(totalCount), duration].filter((m): m is string => !!m).join(" · "),
    );

    const round = $derived(drawsAsArtist(playlist));
    /** An artist playlist borrows the artist's picture, unless a cover was set. */
    const avatar = $derived(round && !playlist.coverKey ? playlist.artistRules[0].avatarUrl : null);

    let nameButton = $state<HTMLButtonElement | null>(null);
    let nameField = $state<HTMLInputElement | null>(null);
    let renaming = $state(false);
    let draft = $state("");
    let renameError = $state<string | null>(null);

    export async function startRename() {
        draft = playlist.name;
        renameError = null;
        renaming = true;
        await tick();
        nameField?.focus({ preventScroll: true });
        nameField?.select();
    }

    async function endRename(save: boolean) {
        if (!renaming) return;
        const name = draft.trim();
        if (save && name === "") {
            renameError = "A playlist needs a name.";
            return;
        }
        renaming = false;
        renameError = null;
        if (save && name !== playlist.name) await playlistStore.rename(playlist.id, name);
        await tick();
        nameButton?.focus({ preventScroll: true });
    }

    /** The core's limit (`DESCRIPTION_MAX_CHARS`). */
    const DESCRIPTION_MAX = 300;

    let describing = $state(false);
    let descriptionDraft = $state("");
    let descriptionField = $state<HTMLTextAreaElement | null>(null);
    let descriptionText = $state<HTMLElement | null>(null);
    let descriptionButton = $state<HTMLButtonElement | null>(null);
    /** The description shown whole ("more"); cut: it overflows two lines. */
    let descriptionOpen = $state(false);
    let descriptionCut = $state(false);

    /**
     * The playlist being described and its text when editing began. The page
     * is not keyed per playlist, so by the time the edit ends `playlist` may
     * be another one: the draft belongs to the playlist it was opened on.
     */
    let describingId: number | null = null;
    let describingFrom = "";

    async function startDescribe() {
        descriptionDraft = playlist.description ?? "";
        describingId = playlist.id;
        describingFrom = descriptionDraft;
        describing = true;
        await tick();
        descriptionField?.focus({ preventScroll: true });
        descriptionField?.setSelectionRange(descriptionDraft.length, descriptionDraft.length);
    }

    async function endDescribe(save: boolean) {
        if (!describing) return;
        describing = false;
        const id = describingId;
        describingId = null;
        const description = descriptionDraft.trim();
        if (save && id !== null && description !== describingFrom.trim()) {
            await playlistStore.describe(id, description);
        }
        await tick();
        descriptionButton?.focus({ preventScroll: true });
    }

    // Another playlist opened mid-edit: the draft was for the old one, so it
    // is dropped rather than saved to whichever playlist is showing now.
    $effect(() => {
        if (describing && describingId !== null && playlist.id !== describingId) {
            void endDescribe(false);
        }
    });

    /** Cut: measured while folded (the text's own height against its two-line box), on every change of text or width. */
    $effect(() => {
        const node = descriptionText;
        if (!node) return;
        void playlist.description;
        const measure = () => {
            if (!descriptionOpen) descriptionCut = node.scrollHeight > node.clientHeight + 1;
        };
        measure();
        const observer = new ResizeObserver(measure);
        observer.observe(node);
        return () => observer.disconnect();
    });

    /** Automatic: the first six artists, the rest behind "+N". */
    const ARTIST_CHIPS = 6;
    let allArtists = $state(false);
    const shownRules = $derived(
        allArtists ? playlist.artistRules : playlist.artistRules.slice(0, ARTIST_CHIPS),
    );

    function searchSongs(query: string) {
        return trackStore.tracks
            .filter(
                (t) =>
                    t.inLibrary !== false &&
                    (query === "" ||
                        t.title.toLowerCase().includes(query) ||
                        (t.artist ?? "").toLowerCase().includes(query)),
            )
            .map((t) => ({
                id: t.id,
                title: t.title,
                subtitle: t.artist ?? undefined,
                cover: { seed: coverSeed(t), coverKey: t.coverKey, src: t.remoteThumbnailUrl },
            }));
    }

    function searchArtists(query: string) {
        return playlistStore.artists
            .filter((a) => query === "" || a.name.toLowerCase().includes(query))
            .map((a) => ({
                id: a.artistKey,
                title: a.name,
                subtitle: songs(a.trackCount),
                cover: { seed: `artist::${a.name}`, round: true },
            }));
    }

    const ruled = (artistKey: string) => playlist.artistRules.some((r) => r.artistKey === artistKey);

    function addArtist(artistKey: string) {
        const artist = playlistStore.artists.find((a) => a.artistKey === artistKey);
        if (artist) void playlistStore.addArtistRule(playlist.id, artist.name);
    }
</script>

{#snippet artistPicker(label: string)}
    <AddPicker
        quiet
        {label}
        placeholder="Search artists"
        search={searchArtists}
        added={ruled}
        onadd={addArtist}
        empty="No artist by that name in the library."
        note="Their songs in the library join the playlist, now and later."
    />
{/snippet}

{#snippet description()}
    {#if describing}
        <textarea
            bind:this={descriptionField}
            bind:value={descriptionDraft}
            class="description description-field"
            aria-label="Playlist description"
            placeholder="Add a description"
            maxlength={DESCRIPTION_MAX}
            rows="2"
            onkeydown={(e) => {
                if (e.key === "Enter" && !e.shiftKey) {
                    e.preventDefault();
                    void endDescribe(true);
                } else if (e.key === "Escape") {
                    e.preventDefault();
                    e.stopPropagation();
                    void endDescribe(false);
                }
            }}
            onblur={() => void endDescribe(true)}
        ></textarea>
    {:else if playlist.description}
        <div class="description-row">
            <button
                bind:this={descriptionButton}
                type="button"
                class="description description-button"
                class:open={descriptionOpen}
                title="Click to edit the description"
                onclick={startDescribe}
            >
                <span bind:this={descriptionText} class="description-text">{playlist.description}</span>
            </button>
            {#if descriptionCut || descriptionOpen}
                <button
                    type="button"
                    class="description-more"
                    aria-expanded={descriptionOpen}
                    onclick={() => (descriptionOpen = !descriptionOpen)}
                >
                    {descriptionOpen ? "less" : "more"}
                </button>
            {/if}
        </div>
    {:else}
        <button
            bind:this={descriptionButton}
            type="button"
            class="description description-button description-empty"
            onclick={startDescribe}
        >
            Add a description
        </button>
    {/if}
{/snippet}

<div class="title-row" style:--cover="{COVER_SIZE}px">
    <CoverArt
        seed={`playlist::${playlist.name}`}
        coverKey={playlist.coverKey}
        src={avatar}
        class="cover {round ? 'rounded-full' : 'rounded-[10px]'}"
        glyph={false}
    />
    <div class="flex min-w-0 flex-1 flex-col">
        <div class="text-block" class:scrim class:editing={renaming || describing}>
            <span class="kind">{kindLabel}</span>
            {#if renaming}
                <input
                    bind:this={nameField}
                    bind:value={draft}
                    class="name name-field"
                    aria-label="Playlist name"
                    aria-invalid={renameError !== null}
                    aria-describedby={renameError ? "playlist-rename-error" : undefined}
                    oninput={() => (renameError = null)}
                    onkeydown={(e) => {
                        if (e.key === "Enter") {
                            e.preventDefault();
                            void endRename(true);
                        } else if (e.key === "Escape") {
                            e.preventDefault();
                            e.stopPropagation();
                            void endRename(false);
                        }
                    }}
                    onblur={() => void endRename(draft.trim() !== "")}
                />
            {:else}
                <h1 class="min-w-0">
                    <button
                        bind:this={nameButton}
                        type="button"
                        class="name name-button"
                        title="Click to rename"
                        onclick={startRename}
                    >
                        {playlist.name}
                    </button>
                </h1>
            {/if}
            {#if renameError}
                <p id="playlist-rename-error" class="text-destructive text-[12px]">{renameError}</p>
            {:else}
                {@render description()}
                <p class="text-muted-foreground mt-1 truncate text-[13px]">{meta}</p>
            {/if}
            <div class="mt-3" bind:this={lastLine}>
                {#if kind === "automatic"}
                    <div class="flex flex-wrap items-center gap-1.5">
                        <span class="text-muted-foreground mr-1 text-[12px]">Filling from:</span>
                        {#each shownRules as rule (rule.artistKey)}
                            <span class="artist-chip">
                                <span class="truncate">{rule.label}</span>
                                <button
                                    type="button"
                                    class="remove"
                                    aria-label="Stop filling from {rule.label}"
                                    title="Stop filling from {rule.label}"
                                    onclick={() => playlistStore.removeArtistRule(playlist.id, rule.artistKey)}
                                >
                                    <XIcon class="size-3" />
                                </button>
                            </span>
                        {/each}
                        {#if playlist.artistRules.length > ARTIST_CHIPS}
                            <button type="button" class="more-chip" onclick={() => (allArtists = !allArtists)}>
                                {allArtists ? "Fewer" : `+${playlist.artistRules.length - ARTIST_CHIPS}`}
                            </button>
                        {/if}
                        {@render artistPicker("Add artist")}
                    </div>
                {:else if kind === "imported"}
                    <span class="text-muted-foreground text-[12px]">From {provider}</span>
                {:else}
                    <div class="flex flex-wrap items-center gap-2">
                        <AddPicker
                            label="Add songs"
                            placeholder="Search the library"
                            search={searchSongs}
                            added={has}
                            onadd={(id) => playlistStore.addTracks(playlist.id, [id], true)}
                        />
                        {@render artistPicker("Fill from an artist")}
                    </div>
                {/if}
            </div>
        </div>
    </div>
</div>

<style>
    /* The cover and the text on one bottom line; a spacing below 0 (the raised panel's row, `--head-top`) moves the block, never the toolbar. */
    .title-row {
        container: playlist-title / inline-size;
        display: flex;
        align-items: flex-end;
        gap: 24px;
        margin-top: min(var(--head-top, 0px), 0px);
    }

    .title-row :global(.cover) {
        width: var(--cover);
        height: var(--cover);
        box-shadow: 0 10px 30px -12px rgb(0 0 0 / 0.55);
    }

    /* As wide as its text (the scrim's size); the column's width while the field is open. */
    .text-block {
        position: relative;
        display: flex;
        width: fit-content;
        min-width: 0;
        max-width: 100%;
        flex-direction: column;
    }

    .text-block.editing {
        width: auto;
    }

    /* Behind the text, under the cover too: a feathered patch, full strength over the text itself. */
    .text-block.scrim::before {
        position: absolute;
        inset: -28px -36px -24px -20px;
        z-index: -1;
        border-radius: 32px;
        background: color-mix(in srgb, var(--background) 50%, transparent);
        filter: blur(14px);
        content: "";
        pointer-events: none;
    }

    .kind {
        font-size: 12px;
        font-weight: 500;
        color: var(--muted-foreground);
    }

    /* The name: the page's identity; the field in the same type, so the swap does not move a line. */
    .name {
        display: block;
        max-width: 100%;
        overflow: hidden;
        margin-top: 2px;
        font-size: 36px;
        font-weight: 700;
        line-height: 1.15;
        letter-spacing: -0.02em;
        text-align: left;
        text-overflow: ellipsis;
        white-space: nowrap;
    }

    .name-button {
        border-radius: 6px;
        cursor: text;
    }

    .name-button:hover {
        text-decoration: underline;
        text-decoration-color: color-mix(in oklch, var(--foreground) 30%, transparent);
        text-decoration-thickness: 2px;
        text-underline-offset: 6px;
    }

    .name-button:focus-visible {
        outline: none;
        box-shadow: 0 0 0 2px var(--ring);
    }

    .name-field {
        width: 100%;
        border-radius: 0;
        background: transparent;
        color: inherit;
        outline: none;
        box-shadow: inset 0 -2px 0 color-mix(in oklch, var(--foreground) 40%, transparent);
    }

    .name-field[aria-invalid="true"] {
        box-shadow: inset 0 -2px 0 var(--destructive);
    }

    /* The description: muted 13px, two lines; the field takes the same box, so editing moves nothing but what grows. */
    .description {
        display: block;
        width: 100%;
        max-width: 44rem;
        margin-top: 4px;
        font-size: 13px;
        line-height: 20px;
        color: var(--muted-foreground);
        text-align: left;
    }

    .description-row {
        display: flex;
        max-width: 44rem;
        align-items: flex-end;
        gap: 8px;
    }

    .description-row .description {
        min-width: 0;
        flex: 1 1 auto;
    }

    .description-button {
        border-radius: 4px;
        cursor: text;
    }

    .description-button:hover .description-text,
    .description-empty:hover {
        color: var(--foreground);
    }

    .description-button:focus-visible,
    .description-more:focus-visible {
        outline: none;
        box-shadow: 0 0 0 2px var(--ring);
    }

    /* A line the user broke (Shift+Enter) stays broken. */
    .description-text {
        display: -webkit-box;
        overflow: hidden;
        white-space: pre-line;
        -webkit-box-orient: vertical;
        -webkit-line-clamp: 2;
        line-clamp: 2;
    }

    .open .description-text {
        display: block;
        -webkit-line-clamp: unset;
        line-clamp: unset;
    }

    .description-more {
        flex-shrink: 0;
        border-radius: 4px;
        font-size: 13px;
        font-weight: 600;
        line-height: 20px;
        color: var(--foreground);
    }

    .description-more:hover {
        text-decoration: underline;
    }

    .description-field {
        field-sizing: content;
        min-height: 40px;
        resize: none;
        border-radius: 0;
        background: transparent;
        color: var(--foreground);
        outline: none;
        box-shadow: inset 0 -1px 0 color-mix(in oklch, var(--foreground) 40%, transparent);
    }

    .description-field::placeholder {
        color: var(--muted-foreground);
    }

    /* Chips like the tag filters' (`TagChip` md), without a colour: an artist is not a tag. */
    .artist-chip {
        display: inline-flex;
        max-width: 11rem;
        height: 26px;
        align-items: center;
        gap: 4px;
        border-radius: 999px;
        background: color-mix(in oklch, var(--foreground) 8%, transparent);
        padding: 0 5px 0 10px;
        font-size: 12px;
        font-weight: 500;
    }

    .artist-chip .remove {
        display: grid;
        width: 16px;
        height: 16px;
        flex-shrink: 0;
        place-items: center;
        border-radius: 999px;
        opacity: 0.6;
        transition:
            opacity 120ms var(--ease-standard),
            background-color 120ms var(--ease-standard);
    }

    .artist-chip .remove:hover,
    .artist-chip .remove:focus-visible {
        opacity: 1;
        background: color-mix(in oklch, var(--foreground) 12%, transparent);
        outline: none;
    }

    .more-chip {
        height: 26px;
        border-radius: 999px;
        padding-inline: 9px;
        color: var(--muted-foreground);
        font-size: 12px;
        font-weight: 500;
    }

    .more-chip:hover {
        background: color-mix(in oklch, var(--foreground) 6%, transparent);
        color: var(--foreground);
    }

    /* A narrow page: the cover steps down so the name keeps its room. */
    @container playlist-title (max-width: 560px) {
        .title-row :global(.cover) {
            width: 112px;
            height: 112px;
        }

        .name {
            font-size: 28px;
        }
    }
</style>
