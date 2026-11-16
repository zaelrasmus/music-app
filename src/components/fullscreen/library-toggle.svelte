<script lang="ts">
    import CheckIcon from "@lucide/svelte/icons/check";
    import LoaderIcon from "@lucide/svelte/icons/loader-circle";
    import PlusIcon from "@lucide/svelte/icons/plus";
    import { player } from "$lib/player.svelte";
    import { providerSearch } from "$lib/provider-search.svelte";
    import { setInLibrary, trackStore } from "$lib/tracks.svelte";

    /**
     * "In your library", in the place the fullscreen design gave the heart
     * (port S15 W2.4, L27): a song in the library is a song you want, so a
     * separate like would say the same thing twice.
     *
     * The search rows' mark: a plus that files the playing track, a check
     * once it is in; the check takes it out again, in the track menu's words
     * ("Remove from library"). Through the same `setInLibrary` the track menu
     * uses, then a reload of the library list, which is what the rest of the
     * app reads.
     *
     * Whether it is in is read from `trackStore.tracks` (the core lists only
     * filed tracks there), so a track added from a search row, or a track
     * change, updates it with no state of its own.
     *
     * A local file is always in the library, so, as in the track menu, there
     * is nothing to offer: the slot stays, empty, so the title does not move
     * between a local track and a streamed one.
     */
    interface Props {
        title: string;
        source: string;
    }

    let { title, source }: Props = $props();

    /** The track the running request is for; the button waits only for its own. */
    let busyFor = $state<number | null>(null);

    const id = $derived(player.trackId);
    const local = $derived(source === "local");
    const filed = $derived(id !== null && trackStore.tracks.some((t) => t.id === id));
    const busy = $derived(id !== null && busyFor === id);

    async function toggle() {
        if (id === null || busy) return;
        const trackId = id;
        busyFor = trackId;
        try {
            if (!(await setInLibrary(trackId, !filed))) return;
            // The search rows behind keep their own marks; ask them again too.
            await Promise.all([trackStore.load(), providerSearch.refreshFiled()]);
        } finally {
            if (busyFor === trackId) busyFor = null;
        }
    }
</script>

{#if local || id === null}
    <span class="size-9 shrink-0" aria-hidden="true"></span>
{:else}
    <button
        type="button"
        class="hover:bg-foreground/10 focus-visible:ring-ring grid size-9 shrink-0 place-items-center rounded-full transition-[background-color,color,scale] duration-(--fs-quick) ease-(--fs-ease) focus-visible:ring-2 focus-visible:outline-none active:scale-90 disabled:active:scale-100 {filed
            ? 'text-foreground'
            : 'text-foreground/60 hover:text-foreground'}"
        aria-label={filed ? `${title} is in your library. Remove from library` : `Add ${title} to your library`}
        title={filed ? "In your library. Click to remove from library." : "Add to your library"}
        disabled={busy}
        onclick={toggle}
    >
        {#if busy}
            <LoaderIcon class="size-5 animate-spin" />
        {:else if filed}
            <CheckIcon class="size-5" />
        {:else}
            <PlusIcon class="size-5" />
        {/if}
    </button>
{/if}
