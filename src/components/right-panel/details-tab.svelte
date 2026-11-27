<script lang="ts">
    import * as library from "$lib/api/library";
    import ArtistLink from "$components/artist-link.svelte";
    import CoverArt from "$components/cover-art.svelte";
    import { ago, daysSince, playedAgo } from "$components/library/when";
    import { coverSeed } from "$lib/cover";
    import { covers } from "$lib/covers.svelte";
    import { player } from "$lib/player.svelte";
    import { queueStore } from "$lib/queue.svelte";
    import { trackStore, type Track } from "$lib/tracks.svelte";

    /**
     * The right panel's Details tab, ported from the lab's `DetailsTab`: the
     * playing track's cover, large, then what the library knows about it
     * (port S10, L17). Not the "Fill in missing details" review, which stays
     * a page reached from Settings.
     *
     * Only the fields the core sends: album, length, plays, date added, last
     * played, and where the track comes from (with whether it is kept, for a
     * streamed one). The lab's year and format are not stored by the core,
     * so they do not render (port rule 5); a field the track lacks is left
     * out rather than shown empty. No colour (refresh S15): the source is words,
     * not the coloured badge the rows use.
     *
     * The same identity rule as the player bar's `nowPlaying`:
     * `player.trackId` decides, and the queue entry only counts when it
     * agrees. The library row is preferred, since only it carries the album
     * and whether the track is kept, and it is reloaded when the library
     * changes; a fetch by id covers a streamed track the library does not
     * list. Until either answers, the queue entry draws what it can.
     */

    const PROVIDER_NAMES: Record<string, string> = {
        local: "Local file",
        youtube: "YouTube",
        soundcloud: "SoundCloud",
    };

    let asked: number | null = null;
    let fetched = $state<{ id: number; track: Track } | null>(null);

    const row = $derived.by((): Track | null => {
        const id = player.trackId;
        if (id === null) return null;
        return trackStore.tracks.find((t) => t.id === id) ?? (fetched?.id === id ? fetched.track : null);
    });

    const queued = $derived(queueStore.current?.trackId === player.trackId ? queueStore.current : null);

    // One ask per track; a failure re-arms only for the track that failed.
    $effect(() => {
        const id = player.trackId;
        if (id === null || row !== null || asked === id) return;
        asked = id;
        void library
            .trackDetails(id)
            .then((track) => {
                if (track) fetched = { id, track };
            })
            .catch(() => {
                if (asked === id) asked = null;
            });
    });

    const track = $derived(row ?? queued);
    const coverKey = $derived(covers.latest(player.trackId, row?.coverKey ?? queued?.coverKey));
    const remoteThumbnail = $derived(row?.remoteThumbnailUrl ?? queued?.remoteThumbnailUrl ?? null);

    // A saved song's stored cover may predate the larger copies; the core
    // fetches and stores a sharper one, and `coverKey` follows once it lands.
    $effect(() => {
        if (track) covers.upgrade(player.trackId, { coverKey, remoteThumbnailUrl: remoteThumbnail, source: track.source });
    });

    /** "YouTube · in your library"; a local file is always in it, so it says only where it is. */
    const origin = $derived.by(() => {
        if (!track) return "";
        const name = PROVIDER_NAMES[track.source] ?? track.source;
        if (track.source === "local" || !row) return name;
        return `${name} · ${row.inLibrary ? "in your library" : "not in your library"}`;
    });

    function formatTime(secs: number) {
        const total = Math.floor(secs);
        const m = Math.floor(total / 60);
        const s = total % 60;
        return `${m}:${String(s).padStart(2, "0")}`;
    }
</script>

<div class="h-full overflow-y-auto px-4 pt-4 pb-8">
    {#if track}
        <CoverArt
            seed={coverSeed(track)}
            coverKey={coverKey}
            src={remoteThumbnail}
            large
            class="aspect-square w-full rounded-xl"
        />

        <div class="mt-4 flex min-w-0 flex-col gap-0.5">
            <h3 class="selectable text-[19px] leading-tight font-bold tracking-[-0.01em] break-words">
                {track.title}
            </h3>
            <p class="text-muted-foreground flex min-w-0 text-[13px]">
                {#if player.trackId !== null}
                    <ArtistLink
                        trackId={player.trackId}
                        artist={track.artist}
                        source={track.source}
                        class="selectable"
                    />
                {/if}
            </p>
        </div>

        <dl class="mt-5 grid grid-cols-[auto_minmax(0,1fr)] gap-x-4 gap-y-2 text-[13px]">
            {#if row?.album}
                <dt class="text-muted-foreground">Album</dt>
                <dd class="selectable truncate" title={row.album}>{row.album}</dd>
            {/if}
            {#if track.durationSecs !== null && track.durationSecs > 0}
                <dt class="text-muted-foreground">Length</dt>
                <dd class="tabular-nums">{formatTime(track.durationSecs)}</dd>
            {/if}
            {#if row}
                <dt class="text-muted-foreground">Plays</dt>
                <dd class="tabular-nums">{row.playCount === 0 ? "Never" : row.playCount}</dd>
                <!-- A streamed track nobody kept was never added: its date is when it was first seen. -->
                {#if row.inLibrary}
                    <dt class="text-muted-foreground">Added</dt>
                    <dd>{ago(daysSince(row.dateAdded))}</dd>
                {/if}
                {#if row.lastPlayed !== null}
                    <dt class="text-muted-foreground">Last played</dt>
                    <dd>{playedAgo(row.lastPlayed)}</dd>
                {/if}
            {/if}
            <dt class="text-muted-foreground">Source</dt>
            <dd>{origin}</dd>
        </dl>
    {:else if player.trackId !== null}
        <!-- Playing, not yet describable: the player bar's honest label, not "Nothing playing". -->
        <p class="text-muted-foreground py-6 text-center text-[13px]">Loading track details…</p>
    {:else}
        <p class="text-muted-foreground py-6 text-center text-[13px]">Nothing playing.</p>
    {/if}
</div>
