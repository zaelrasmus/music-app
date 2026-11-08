<script lang="ts">
    import { onMount } from "svelte";
    import { Button } from "$components/ui/button";
    import PageShell from "$components/page-shell.svelte";
    import EmptyState from "$components/empty-state.svelte";
    import SearchField from "$components/search-field.svelte";
    import CoverArt from "$components/cover-art.svelte";
    import PlaylistPage from "$components/playlist/playlist-page.svelte";
    import { drawsAsArtist } from "$lib/playlists.svelte";
    import { PLAYLIST_GRID_SORTS } from "$lib/playlists.svelte";
    import ArrowUpNarrowWideIcon from "@lucide/svelte/icons/arrow-up-narrow-wide";
    import ArrowDownWideNarrowIcon from "@lucide/svelte/icons/arrow-down-wide-narrow";
    import { playlistStore } from "$lib/playlists.svelte";
    import { promptFor } from "$lib/prompt.svelte";
    import PlusIcon from "@lucide/svelte/icons/plus";
    import Trash2Icon from "@lucide/svelte/icons/trash-2";
    import ListMusicIcon from "@lucide/svelte/icons/list-music";

    /**
     * The Playlists list, or the open playlist's page
     * (`playlist/playlist-page.svelte`, refresh S35, port T21). The list
     * keeps its look until its own redesign (port T22).
     */
    const detail = $derived(playlistStore.open);

    async function create() {
        const name = await promptFor("New playlist", {
            label: "What should it be called?",
            placeholder: "Playlist name",
            confirmLabel: "Create",
        });
        if (name !== null) await playlistStore.create(name);
    }

    /**
     * The artist behind a single-artist playlist, if the library knows them.
     *
     * Only used for artwork. An explicitly set cover always wins -- picking a
     * different artist's face and uploading your own image are then the same
     * gesture, and there is no second place for a playlist's picture to live.
     */
    function artistAvatar(playlist: import("$lib/playlists.svelte").Playlist) {
        if (!drawsAsArtist(playlist)) return null;
        return playlist.artistRules[0].avatarUrl;
    }

    // Refreshed on every visit rather than only at startup: saving a track
    // by a new artist between visits would otherwise leave them missing from
    // the picker until the app was restarted.
    onMount(() => {
        void playlistStore.loadArtists();
    });

    /** What the flip will do next, in the words of the field it applies to. */
    const gridDirectionLabel = $derived.by(() => {
        const option = PLAYLIST_GRID_SORTS.find(
            (o) => o.id === playlistStore.gridSort,
        );
        if (!option) return "Reverse order";
        return playlistStore.gridDirection === "asc" ? option.asc : option.desc;
    });

    const kinds = [
        { id: "all", label: "All" },
        { id: "artists", label: "Artists" },
        { id: "other", label: "Playlists" },
    ] as const;
</script>

{#if detail}
    <PlaylistPage {detail} />
{:else}
    <PageShell
        title="Playlists"
        badge={playlistStore.playlists.length > 0
            ? `${playlistStore.playlists.length}`
            : null}
        subtitle="Local files and streamed tracks in the same list."
    >
        {#snippet actions()}
            <Button size="sm" class="rounded-full" onclick={create}>
                <PlusIcon data-icon="inline-start" />
                New playlist
            </Button>
        {/snippet}

        <!--
          A name filter and the derived split.

          Both exist for the same reason: seventy playlists is a scroll, and
          the split is free -- a playlist is an artist because it fills itself
          from one, so nothing has to be tagged or kept up to date.

          Shown from the second playlist onwards. It was once gated at five, to
          spare a new library the clutter, which meant the person who asked for
          it could not find it -- a feature hidden until it is not needed is the
          same as one that is missing.
        -->
        {#if playlistStore.playlists.length > 1}
            <div class="mb-4 flex flex-wrap items-center gap-2 px-3">
                <SearchField
                    class="min-w-[12rem] max-w-xs flex-1"
                    value={playlistStore.listQuery}
                    placeholder="Find a playlist…"
                    oninput={(v) => (playlistStore.listQuery = v)}
                    onclear={() => (playlistStore.listQuery = "")}
                />

                <!--
                  Recently played by default, because with seventy of them that
                  is nearly always the one being looked for. Both orders start
                  empty on every playlist that existed before them, so they say
                  nothing useful until the app has been used for a while --
                  creation date breaks the tie until then.
                -->
                <div class="flex shrink-0 items-center gap-1">
                    <select
                        class="bg-muted text-foreground rounded-full px-3 py-1 text-xs"
                        aria-label="Order playlists by"
                        value={playlistStore.gridSort}
                        onchange={(e) =>
                            playlistStore.setGridSort(
                                e.currentTarget.value as (typeof PLAYLIST_GRID_SORTS)[number]["id"],
                            )}
                    >
                        {#each PLAYLIST_GRID_SORTS as option (option.id)}
                            <option value={option.id}>{option.label}</option>
                        {/each}
                    </select>

                    <!-- Labelled by what it will do, not by "asc": "Z – A" is
                         a thing you can want, "ascending" is a thing you have
                         to translate. -->
                    <button
                        type="button"
                        class="text-muted-foreground hover:bg-accent hover:text-foreground grid size-7 place-items-center rounded-full transition-colors"
                        aria-label={gridDirectionLabel}
                        title={gridDirectionLabel}
                        onclick={() => playlistStore.toggleGridDirection()}
                    >
                        {#if playlistStore.gridDirection === "asc"}
                            <ArrowUpNarrowWideIcon class="size-3.5" />
                        {:else}
                            <ArrowDownWideNarrowIcon class="size-3.5" />
                        {/if}
                    </button>
                </div>

                <div class="bg-muted flex shrink-0 items-center gap-0.5 rounded-full p-0.5">
                    {#each kinds as option (option.id)}
                        <button
                            type="button"
                            class="rounded-full px-3 py-1 text-xs transition-colors {playlistStore.kind ===
                            option.id
                                ? 'bg-background text-foreground shadow-sm'
                                : 'text-muted-foreground hover:text-foreground'}"
                            aria-pressed={playlistStore.kind === option.id}
                            onclick={() => (playlistStore.kind = option.id)}
                        >
                            {option.label}
                        </button>
                    {/each}
                </div>
            </div>
        {/if}

        {#if playlistStore.playlists.length === 0}
            <EmptyState
                icon={ListMusicIcon}
                title="No playlists yet"
                hint="Make one, then add tracks to it from the ⋯ menu on any row."
            >
                <Button size="sm" onclick={create}>
                    <PlusIcon data-icon="inline-start" />
                    New playlist
                </Button>
            </EmptyState>
        {:else}
            <!--
              Two shapes, and the mix is the point.

              This grid once used one shape deliberately, because a circle
              beside a square read as two different kinds of thing. There now
              *are* two kinds: a playlist that fills itself from an artist, and
              one whose contents somebody chose. A circle is a person and a
              square is a collection, which is the convention everywhere else,
              and at seventy items the shape separates them before a single
              name is read.

              Derived from the rules, never chosen. A shape the user could pick
              would stop being information the first time someone picked the
              one they liked the look of.
            -->
            <ul
                class="grid gap-x-5 gap-y-6 px-3 [grid-template-columns:repeat(auto-fill,minmax(9.5rem,1fr))]"
            >
                {#each playlistStore.visiblePlaylists as playlist (playlist.id)}
                    {@const avatar = artistAvatar(playlist)}
                    <li class="group/card relative">
                        <button
                            type="button"
                            class="flex w-full flex-col gap-2.5 text-left"
                            onclick={() => playlistStore.openPlaylist(playlist.id)}
                        >
                            <!-- The art is generated from the playlist's name,
                                 so each one is recognisable at a glance in a
                                 grid of otherwise identical cards. An artist
                                 playlist borrows the artist's own picture,
                                 unless a cover was set explicitly. -->
                            <CoverArt
                                seed={`playlist::${playlist.name}`}
                                coverKey={playlist.coverKey}
                                src={playlist.coverKey ? null : avatar}
                                class="aspect-square w-full transition-transform group-hover/card:scale-[1.02] {drawsAsArtist(
                                    playlist,
                                )
                                    ? 'rounded-full'
                                    : 'rounded-xl'}"
                                glyph={false}
                            />
                            <span class="flex min-w-0 flex-col gap-0.5">
                                <span class="truncate text-[13px] font-medium">
                                    {playlist.name}
                                </span>
                                <span class="text-muted-foreground text-xs">
                                    {playlist.trackCount}
                                    {playlist.trackCount === 1 ? "song" : "songs"}
                                    {#if drawsAsArtist(playlist)}
                                        · artist
                                    {/if}
                                </span>
                            </span>
                        </button>

                        <button
                            type="button"
                            class="text-white/80 hover:bg-black/70 hover:text-white absolute top-2 right-2 grid size-7 place-items-center rounded-full bg-black/50 opacity-0 backdrop-blur-sm transition-opacity group-hover/card:opacity-100 focus-visible:opacity-100"
                            aria-label="Delete {playlist.name}"
                            title="Delete {playlist.name}"
                            onclick={() => playlistStore.remove(playlist.id)}
                        >
                            <Trash2Icon class="size-3.5" />
                        </button>
                    </li>
                {/each}
            </ul>

            {#if playlistStore.visiblePlaylists.length === 0}
                <p class="text-muted-foreground px-3 py-8 text-center text-sm">
                    Nothing matches that.
                </p>
            {/if}
        {/if}
    </PageShell>
{/if}
