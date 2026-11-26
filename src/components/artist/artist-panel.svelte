<script lang="ts">
    import type { ArtistPage, ArtistTab } from "$lib/artist-page.svelte";
    import ArtistGrid from "./artist-grid.svelte";
    import ArtistOverview from "./artist-overview.svelte";
    import ArtistSongs from "./artist-songs.svelte";

    /** The selected tab's panel, under the pinned tab bar (`artist-tabs.svelte`). */
    interface Props {
        page: ArtistPage;
        onselect: (tab: ArtistTab) => void;
    }

    let { page, onselect }: Props = $props();
</script>

<div class="panel" id="artist-panel" role="tabpanel" aria-labelledby="artist-tab-{page.tab}">
    {#if page.tab === "songs"}
        <ArtistSongs {page} />
    {:else if page.tab === "releases" || page.tab === "playlists" || page.tab === "videos"}
        <ArtistGrid {page} tab={page.tab} />
    {:else}
        <ArtistOverview {page} {onselect} />
    {/if}
</div>

<style>
    .panel {
        container: artist-panel / inline-size;
        padding-top: 4px;
    }
</style>
