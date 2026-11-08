<script lang="ts">
    import { onMount } from "svelte";
    import PlaylistPage from "$components/playlist/playlist-page.svelte";
    import PlaylistsIndex from "$components/playlists/playlists-index.svelte";
    import { playlistStore } from "$lib/playlists.svelte";

    /**
     * The Playlists index (`playlists/playlists-index.svelte`, refresh S38,
     * port T22), or the open playlist's page (`playlist/playlist-page.svelte`,
     * refresh S35, port T21).
     */
    const detail = $derived(playlistStore.open);

    // Refreshed on every visit rather than only at startup: saving a track
    // by a new artist between visits would otherwise leave them missing from
    // the picker until the app was restarted.
    onMount(() => {
        void playlistStore.loadArtists();
    });
</script>

{#if detail}
    <PlaylistPage {detail} />
{:else}
    <PlaylistsIndex />
{/if}
