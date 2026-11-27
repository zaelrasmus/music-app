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
         * Drawn big (fullscreen, the details panel): asks the provider for a
         * larger copy of a remote thumbnail, falling back to the one given.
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

    /** What to try, best first; only a large view asks for more than `source`. */
    const candidates = $derived(source ? (large ? largeArtCandidates(source) : [source]) : []);

    /**
     * Which candidate is showing; past the end when every one failed, so the
     * gradient is all that shows.
     *
     * A cover can be swept out from under a row that is already on screen;
     * without this the browser would paint its own broken-image glyph over
     * perfectly good generated art.
     */
    let attempt = $state(0);
    // Reset when the source changes, or one failure would poison the tile for
    // every track that later reuses this component instance.
    $effect(() => {
        candidates;
        attempt = 0;
    });

    const shown = $derived(candidates[attempt] ?? null);

    /**
     * YouTube answers a maxres it does not have with a 120x90 grey picture
     * rather than an error, so a larger copy that small is treated as missing.
     */
    function onload(event: Event) {
        const img = event.currentTarget as HTMLImageElement;
        if (attempt < candidates.length - 1 && img.naturalWidth <= PLACEHOLDER_WIDTH) attempt += 1;
    }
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
            {onload}
            onerror={() => (attempt += 1)}
        />
    {/if}
</div>
