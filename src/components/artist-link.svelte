<script lang="ts">
    import { providerSearch } from "$lib/provider-search.svelte";
    import { cn } from "$lib/utils";

    /**
     * A track's artist, as the way to their page.
     *
     * The name was already on every row; it just did nothing. Which page it
     * leads to depends on what the row knows — a stored channel, a lookup, or
     * a search for the name — and all of that is decided in one place, by
     * `openArtistOfTrack`. This is only the affordance.
     */
    interface Props {
        trackId: number;
        artist: string | null;
        /** "local", "youtube" or "soundcloud" — see below for why it matters. */
        source: string;
        /** Extra classes for the name itself. */
        class?: string;
    }

    let { trackId, artist, source, class: className = "" }: Props = $props();

    /**
     * Whether clicking this could lead anywhere.
     *
     * A named artist always can: worst case the name is searched for.
     *
     * A *nameless* one can too, as long as the track came from somewhere. Those
     * rows are the ones saved from a channel listing before anyone noticed
     * those listings name nobody — measured, 192 of 192 uploads on one channel
     * arrive with no uploader — and asking the provider who made it is exactly
     * what fills the hole in. So "Unknown artist" on a remote row is a button
     * that repairs the row, and the same words on a local file are a label,
     * because there is genuinely nothing to ask.
     */
    const leadsSomewhere = $derived(artist !== null || source !== "local");
</script>

{#if leadsSomewhere}
    <button
        type="button"
        class={cn(
            "hover:text-foreground truncate text-left underline-offset-2 transition-colors hover:underline",
            className,
        )}
        title={artist
            ? `See everything by ${artist}`
            : "Find out who made this"}
        onclick={(e) => {
            // The row underneath plays, selects and drags. None of that is
            // what was clicked.
            e.stopPropagation();
            e.preventDefault();
            providerSearch.openArtistOfTrack(trackId);
        }}
        ondblclick={(e) => e.stopPropagation()}
    >
        {artist ?? "Unknown artist"}
    </button>
{:else}
    <span class={cn("truncate", className)}>Unknown artist</span>
{/if}
