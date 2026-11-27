<script lang="ts">
    import type { Snippet } from "svelte";
    import { fade } from "svelte/transition";
    import ListMusicIcon from "@lucide/svelte/icons/list-music";
    import CoverArt from "$components/cover-art.svelte";
    import LibraryToggle from "$components/fullscreen/library-toggle.svelte";
    import { coverSeed } from "$lib/cover";
    import { DURATION } from "$lib/fullscreen/motion.svelte";
    import type { NowPlaying } from "$lib/fullscreen/now-playing.svelte";
    import type { Palette } from "$lib/fullscreen/palette";

    /**
     * Cover, title and artist. The cover is a rounded square in both layouts.
     * In the split layout the text sits left under it; centred (visualizer)
     * the text centres under it and the cover gains a thin border in a
     * gradient of the cover's colours with a soft glow of the same gradient
     * behind it -- one of the two glows the visualizer has (the other is its
     * line wave). A palette change crossfades the border.
     *
     * The cover is `art` -- the stage's one choice of artwork, the same URL
     * as the backdrop and the palette -- over the generated gradient.
     *
     * Beside the title, where the design had a heart, the "In your library"
     * toggle (`library-toggle.svelte`): the app keeps no likes, and a song in
     * the library is already a song you want (port S15 W2.4).
     *
     * `overlay` is drawn on the cover (the cover-source toggle); the cover
     * is its hover group (`group/cover`).
     */
    interface Props {
        centred: boolean;
        track: NowPlaying | null;
        art: string | null;
        palette: Palette;
        overlay?: Snippet;
    }

    let { centred, track, art, palette, overlay }: Props = $props();

    const border = $derived(`linear-gradient(135deg, ${palette.vivid}, ${palette.vivid2} 52%, ${palette.vivid3})`);
</script>

<div class="flex w-full flex-col {centred ? 'items-center' : 'items-start'}">
    <div
        data-flip="scale"
        class="cover group/cover relative shrink-0"
        style:width="var(--fs-cover)"
        style:height="var(--fs-cover)"
    >
        <!-- The border and its glow, drawn outside the cover's box. -->
        <div
            class="pointer-events-none absolute inset-0 transition-opacity duration-[640ms] ease-(--fs-ease) {centred
                ? 'opacity-100'
                : 'opacity-0'}"
            aria-hidden="true"
        >
            {#key border}
                <div class="absolute inset-0" transition:fade={{ duration: DURATION.slow * 3 }}>
                    <div class="glow" style:background-image={border}></div>
                    <div class="edge" style:background-image={border}></div>
                </div>
            {/key}
        </div>

        <div class="frame relative size-full overflow-hidden shadow-[0_24px_60px_-12px_oklch(0_0_0/0.65)]">
            {#if track}
                <CoverArt seed={coverSeed(track)} src={art} large class="size-full rounded-none" />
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

        {@render overlay?.()}
    </div>

    {#if track}
        <div
            data-flip="scale"
            class="flex max-w-full items-center gap-2 {centred
                ? 'mt-[clamp(1.5rem,4.5cqh,2.75rem)]'
                : 'mt-[clamp(1.25rem,3.2cqh,2.25rem)]'}"
        >
            <h2
                class="selectable min-w-0 truncate leading-tight font-bold tracking-tight {centred
                    ? 'text-[clamp(1.5rem,2.3cqw,2.125rem)]'
                    : 'text-[clamp(1.375rem,1.9cqw,1.875rem)]'}"
            >
                {track.title}
            </h2>
            <LibraryToggle title={track.title} source={track.source} />
        </div>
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

<style>
    .cover {
        --radius: calc(var(--fs-cover) * 0.045);
    }

    .frame {
        border-radius: var(--radius);
    }

    /* A 3px ring: the gradient, with the cover's own box cut out of it. */
    .edge {
        position: absolute;
        inset: -3px;
        padding: 3px;
        border-radius: calc(var(--radius) + 3px);
        mask:
            linear-gradient(#000 0 0) content-box exclude,
            linear-gradient(#000 0 0);
    }

    /* The same gradient, blurred, behind the cover. */
    .glow {
        position: absolute;
        inset: -6px;
        border-radius: calc(var(--radius) + 6px);
        filter: blur(22px);
        opacity: 0.55;
    }
</style>
