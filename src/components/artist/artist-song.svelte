<script lang="ts">
    import SearchRow from "$components/search/search-row.svelte";
    import { catalogCountNoun, formatDay, sourceMark } from "$components/search/format";
    import { providerSearch } from "$lib/provider-search.svelte";
    import type { ArtistPage, CatalogTrack } from "$lib/artist-page.svelte";

    /**
     * A song on the artist page: `search/search-row.svelte` in the page's
     * catalogue (YTM's mark and plays on YouTube Music, a channel's 16:9
     * frames and views), playing the list it is in from here (`list`, in the
     * order on screen).
     *
     * `cell`: the release it is on (YouTube Music) or the day it was
     * uploaded (SoundCloud, YouTube), the other when that one is unknown.
     */
    interface Props {
        page: ArtistPage;
        track: CatalogTrack;
        /** The list exactly as shown, which is what plays on from this row. */
        list: CatalogTrack[];
        /** Whether the row has the release-or-day column. */
        cell?: boolean;
    }

    let { page, track, list, cell = false }: Props = $props();

    const source = $derived(page.source);

    function release() {
        const r = track.release;
        if (!r) return null;
        return r.year === null ? r.title : `${r.title} · ${r.year}`;
    }

    const day = $derived(track.uploadedAt === null ? null : formatDay(track.uploadedAt));
    const text = $derived(!cell ? undefined : source === "youtubeMusic" ? (release() ?? day) : (day ?? release()));
</script>

<SearchRow
    result={track}
    mark={source === "youtubeMusic" ? "YTM" : sourceMark(track.provider)}
    wide={source === "youtube"}
    noun={catalogCountNoun(source ?? track.provider)}
    cell={text}
    onplay={() => providerSearch.playFrom(list, track, page.header.title)}
/>
