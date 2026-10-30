<script lang="ts">
    import ListMusicIcon from "@lucide/svelte/icons/list-music";
    import CoverArt from "$components/cover-art.svelte";
    import { coverSeed } from "$lib/cover";
    import type { NowPlaying } from "$lib/fullscreen/now-playing.svelte";

    /**
     * Cover, title and artist. In the split layout the cover is a rounded
     * square and the text sits left under it; centred (visualizer) it rounds
     * into a plain circle for the bars to stand around, and the text centres
     * under it. `disc` is the cover's box, for the halo to draw around.
     *
     * The cover is the app's real artwork (stored cover, then the provider's
     * thumbnail) over the generated gradient. No heart: the app has no likes
     * to store one in, and a heart that forgets is worse than none.
     */
    interface Props {
        centred: boolean;
        track: NowPlaying | null;
        disc?: HTMLElement | null;
    }

    let { centred, track, disc = $bindable(null) }: Props = $props();
</script>

<div class="flex w-full flex-col {centred ? 'items-center' : 'items-start'}">
    <div
        bind:this={disc}
        data-flip="scale"
        class="relative shrink-0 overflow-hidden shadow-[0_24px_60px_-12px_oklch(0_0_0/0.65)] transition-[border-radius] duration-[640ms] ease-(--fs-ease-emph) {centred
            ? 'rounded-[50%]'
            : 'rounded-[calc(var(--fs-cover)*0.045)]'}"
        style:width="var(--fs-cover)"
        style:height="var(--fs-cover)"
    >
        {#if track}
            <CoverArt
                seed={coverSeed(track)}
                coverKey={track.coverKey}
                src={track.remoteThumbnailUrl}
                class="size-full rounded-none"
            />
        {:else}
            <div class="bg-muted grid size-full place-items-center">
                <ListMusicIcon class="text-muted-foreground size-1/4" />
            </div>
        {/if}
        <div
            class="ring-foreground/10 pointer-events-none absolute inset-0 rounded-[inherit] ring-1 ring-inset"
            aria-hidden="true"
        ></div>
    </div>

    {#if track}
        <h2
            data-flip="scale"
            class="selectable max-w-full truncate leading-tight font-bold tracking-tight {centred
                ? 'mt-[calc(var(--fs-cover)*0.22)] text-[clamp(1.5rem,2.3cqw,2.125rem)]'
                : 'mt-[clamp(1.25rem,3.2cqh,2.25rem)] text-[clamp(1.375rem,1.9cqw,1.875rem)]'}"
        >
            {track.title}
        </h2>
        <p
            data-flip
            class="selectable text-muted-foreground mt-0.5 max-w-full truncate {centred ? 'text-lg' : 'text-base'}"
        >
            {track.artist ?? "Unknown artist"}{#if track.album}<span class="text-muted-foreground/70"
                    >{" · "}{track.album}</span
                >{/if}
        </p>
    {:else}
        <p class="text-muted-foreground mt-6 text-xl font-semibold">Nothing playing</p>
    {/if}
</div>
