<script lang="ts">
    import * as DropdownMenu from "$components/ui/dropdown-menu";
    import ChoiceMenu from "$components/library/choice-menu.svelte";
    import LibraryFilter from "$components/library/library-filter.svelte";
    import TagsPopover from "$components/library/tags-popover.svelte";
    import { directional, naturalDirection } from "$lib/library-view.svelte";
    import { PLAYLIST_SORT_OPTIONS, sortOption, type Direction, type Sort } from "$lib/sorting";
    import { playlistStore, type Playlist } from "$lib/playlists.svelte";
    import { downloads } from "$lib/downloads.svelte";
    import { transferStore } from "$lib/transfer.svelte";
    import { open } from "@tauri-apps/plugin-dialog";
    import ArrowDownWideNarrowIcon from "@lucide/svelte/icons/arrow-down-wide-narrow";
    import ArrowUpNarrowWideIcon from "@lucide/svelte/icons/arrow-up-narrow-wide";
    import BookmarkPlusIcon from "@lucide/svelte/icons/bookmark-plus";
    import ChevronDownIcon from "@lucide/svelte/icons/chevron-down";
    import DownloadIcon from "@lucide/svelte/icons/download";
    import EllipsisIcon from "@lucide/svelte/icons/ellipsis";
    import FileOutputIcon from "@lucide/svelte/icons/file-output";
    import ImageIcon from "@lucide/svelte/icons/image";
    import ImageOffIcon from "@lucide/svelte/icons/image-off";
    import PencilIcon from "@lucide/svelte/icons/pencil";
    import PinIcon from "@lucide/svelte/icons/pin";
    import PinOffIcon from "@lucide/svelte/icons/pin-off";
    import Trash2Icon from "@lucide/svelte/icons/trash-2";

    /**
     * The playlist toolbar's right group (refresh S35b), the library's
     * (`library-tools.svelte`) with ⋯ where the library has View: the filter
     * ("Filter playlist", this playlist only), Tags (this playlist's own tag
     * filter, `playlistStore`: a playlist's tags never narrow the library),
     * Sort ("Custom order" first, then the library's sorts without Default,
     * remembered), and ⋯.
     *
     * ⋯ holds what the core does to a playlist: Rename (in place, in the
     * title), a cover of your own or back to the generated one, Pin to
     * sidebar / Unpin, Download for offline, Export, Add N to library (only
     * when some songs are not in it) and Delete playlist (at once, as before:
     * the core has no undo for it).
     */
    interface Props {
        playlist: Playlist;
        /** Songs here not in the library; 0 while filtering (the count would be the filter's). */
        unclaimed: number;
        onrename: () => void;
    }

    let { playlist, unclaimed, onrename }: Props = $props();

    const option = $derived(sortOption(playlistStore.sort));

    /** Sort by, then (only when the field has two directions) its own words, the natural one first. */
    const sortGroups = $derived.by(() => {
        const groups = [
            {
                label: "Sort by",
                options: PLAYLIST_SORT_OPTIONS.map((o) => ({
                    value: o.id as string,
                    label: o.label,
                    hint: o.hint,
                })),
                value: playlistStore.sort as string,
                onselect: (v: string) => {
                    const sort = v as Sort;
                    if (sort === playlistStore.sort) return;
                    playlistStore.setSort(sort, directional(sort) ? naturalDirection(sort) : "asc");
                },
            },
        ];
        if (directional(playlistStore.sort)) {
            const natural = naturalDirection(playlistStore.sort);
            const other: Direction = natural === "asc" ? "desc" : "asc";
            groups.push({
                label: "Order",
                options: [natural, other].map((d) => ({
                    value: d,
                    label: d === "asc" ? option.asc : option.desc,
                    hint: undefined,
                })),
                value: playlistStore.direction,
                onselect: (v: string) => playlistStore.setSort(playlistStore.sort, v as Direction),
            });
        }
        return groups;
    });

    /**
     * Picks an image for the playlist.
     *
     * The file is copied into the cover store by the backend, not referenced
     * where it sits — a path into someone's pictures folder would break the
     * first time they moved it.
     */
    async function pickCover() {
        const picked = await open({
            multiple: false,
            directory: false,
            filters: [
                {
                    name: "Images",
                    extensions: ["jpg", "jpeg", "png", "webp", "gif", "bmp"],
                },
            ],
        });
        if (typeof picked !== "string") return;
        await playlistStore.setCover(playlist.id, picked);
    }

    async function remove() {
        await playlistStore.remove(playlist.id);
        playlistStore.close();
    }
</script>

<LibraryFilter
    value={playlistStore.query}
    label="Filter playlist"
    oninput={(v) => playlistStore.setQuery(v)}
/>

<TagsPopover filter={playlistStore} />

<ChoiceMenu label="Sort: {option.label}" groups={sortGroups} width={224}>
    {#snippet trigger()}
        {#if directional(playlistStore.sort)}
            {#if playlistStore.direction === "desc"}
                <ArrowDownWideNarrowIcon class="text-muted-foreground size-4" />
            {:else}
                <ArrowUpNarrowWideIcon class="text-muted-foreground size-4" />
            {/if}
        {/if}
        <span>{option.label}</span>
        <ChevronDownIcon class="text-muted-foreground size-3.5" />
    {/snippet}
</ChoiceMenu>

<DropdownMenu.Root>
    <DropdownMenu.Trigger>
        {#snippet child({ props })}
            <button
                {...props}
                type="button"
                class="page-button square"
                aria-label="More for {playlist.name}"
                title="More for {playlist.name}"
            >
                <EllipsisIcon class="size-4" />
            </button>
        {/snippet}
    </DropdownMenu.Trigger>
    <DropdownMenu.Content align="end" class="w-52">
        <DropdownMenu.Item onSelect={onrename}>
            <PencilIcon />
            Rename
        </DropdownMenu.Item>
        <DropdownMenu.Item onSelect={pickCover}>
            <ImageIcon />
            {playlist.coverKey ? "Change cover…" : "Choose a cover…"}
        </DropdownMenu.Item>
        {#if playlist.coverKey}
            <DropdownMenu.Item onSelect={() => playlistStore.clearCover(playlist.id)}>
                <ImageOffIcon />
                Use generated art
            </DropdownMenu.Item>
        {/if}
        <DropdownMenu.Item onSelect={() => playlistStore.setPinned(playlist.id, !playlist.pinned, playlist.name)}>
            {#if playlist.pinned}
                <PinOffIcon />
                Unpin from sidebar
            {:else}
                <PinIcon />
                Pin to sidebar
            {/if}
        </DropdownMenu.Item>
        <DropdownMenu.Separator />
        <!-- Tracks already on this device are skipped rather than refused. -->
        <DropdownMenu.Item onSelect={() => downloads.queuePlaylist(playlist.id)}>
            <DownloadIcon />
            Download for offline
        </DropdownMenu.Item>
        <!-- The whole playlist, whatever filter is on: the file is for another device, not a view. -->
        <DropdownMenu.Item
            disabled={transferStore.busy}
            onSelect={() => transferStore.exportPlaylist(playlist.id, playlist.name)}
        >
            <FileOutputIcon />
            Export playlist…
        </DropdownMenu.Item>
        <!-- Shown only when there is something to claim, and it says how many. -->
        {#if unclaimed > 0}
            <DropdownMenu.Item onSelect={() => playlistStore.addAllToLibrary(playlist.id)}>
                <BookmarkPlusIcon />
                Add {unclaimed} to library
            </DropdownMenu.Item>
        {/if}
        <DropdownMenu.Separator />
        <DropdownMenu.Item onSelect={remove}>
            <Trash2Icon />
            Delete playlist
        </DropdownMenu.Item>
    </DropdownMenu.Content>
</DropdownMenu.Root>
