<script lang="ts">
    import { coverGradient } from "$lib/cover";
    import { covers } from "$lib/covers.svelte";
    import { largeArtCandidates, PLACEHOLDER_WIDTH } from "$lib/large-art";
    import { cn } from "$lib/utils";
    import MusicIcon from "@lucide/svelte/icons/music";

    interface Props {
        /** Text the generated art is derived from — usually artist + title. */
        seed: string;
        /**
         * A key into the cover store: embedded artwork, a fetched thumbnail,
         * or a playlist image the user picked. Null means there is none.
         */
        coverKey?: string | null;
        /** A remote URL, for search results that are not saved tracks yet. */
        src?: string | null;
        /** Tailwind size classes; the caller owns the dimensions. */
        class?: string;
        /** Hides the note glyph on small tiles, where it is just clutter. */
        glyph?: boolean;
        /**
         * Drawn big (fullscreen, the details panel): shows the image given at
         * once, and swaps in the provider's larger copy once it has loaded.
         */
        large?: boolean;
    }

    let {
        seed,
        coverKey = null,
        src = null,
        class: className = "size-10",
        glyph = true,
        large = false,
    }: Props = $props();

    const gradient = $derived(coverGradient(seed));

    /**
     * Stored artwork wins over a remote URL.
     *
     * Both can be present on a saved track — the thumbnail URL stays on the
     * row so the cover can be refetched — and the stored copy is the one that
     * works offline.
     */
    const source = $derived(covers.url(coverKey) ?? src);

    /**
     * Set when an image fails to load, so the gradient is all that shows.
     *
     * A cover can be swept out from under a row that is already on screen;
     * without this the browser would paint its own broken-image glyph over
     * perfectly good generated art.
     */
    let failed = $state(false);
    // Reset when the source changes, or one failure would poison the tile for
    // every track that later reuses this component instance.
    $effect(() => {
        source;
        failed = false;
    });

    /** A larger copy, fully loaded and decoded, once a large view has one. */
    let upgraded = $state<string | null>(null);

    /**
     * Looks for a larger copy in the background, best first.
     *
     * The small image stays up meanwhile: it is usually already in the cache
     * from the list or the player bar, so the cover never waits on the
     * network. Offline, a missing size or any other failure just leaves it.
     */
    $effect(() => {
        const larger = large && source ? largeArtCandidates(source).filter((url) => url !== source) : [];
        upgraded = null;
        if (larger.length === 0) return;

        let cancelled = false;
        void (async () => {
            for (const url of larger) {
                const width = await preload(url);
                if (cancelled) return;
                // YouTube answers a maxres it does not have with a 120x90 grey
                // picture rather than an error, so that counts as missing.
                if (width > PLACEHOLDER_WIDTH) {
                    upgraded = url;
                    return;
                }
            }
        })();
        return () => {
            cancelled = true;
        };
    });

    /** Loads and decodes an image off screen: its width, or 0 when it failed. */
    async function preload(url: string): Promise<number> {
        const img = new Image();
        img.src = url;
        try {
            await img.decode();
            return img.naturalWidth;
        } catch {
            return 0;
        }
    }

    const shown = $derived(upgraded ?? (failed ? null : source));
</script>

<!--
  The gradient stays behind the image rather than being replaced by it: a
  remote thumbnail can fail to load or arrive late, and a coloured tile is a
  better placeholder for that moment than an empty box that then pops.
-->
<div
    class={cn("relative shrink-0 overflow-hidden rounded-md", className)}
    style="background-image: {gradient}"
>
    {#if glyph}
        <MusicIcon
            class="absolute top-1/2 left-1/2 size-[42%] -translate-x-1/2 -translate-y-1/2 text-white/45"
        />
    {/if}

    {#if shown}
        <img
            src={shown}
            alt=""
            loading="lazy"
            decoding="async"
            class="relative size-full object-cover"
            onerror={() => {
                if (upgraded) upgraded = null;
                else failed = true;
            }}
        />
    {/if}
</div>
